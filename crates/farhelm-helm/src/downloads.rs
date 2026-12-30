//! Authenticated file reads routed to the host that owns the session.
//! A relayed body streams through the helm, which never buffers it.
//! A native save streams progress while staging in Downloads and publishes
//! only after EOF. An explicit open request may dispatch only that completed save,
//! under one shared extension policy. Neither a hover nor a previous successful
//! read reserves a file.

use crate::sessions::{resolve_session_ref, route_active_session};
use crate::{AppState, DownloadGuard, http_error};
use axum::extract::{Path as AxPath, State};
use axum::response::IntoResponse;
use axum::{Json, body::Body};
use farhelm_common::files::{FaultSeam, RealFs, StagedStream};
use farhelm_proto::file_transfers::{
    DownloadProgressEvent as Event, DownloadReply, FileRequest, FileStat,
};
use farhelm_proto::open_extensions::OpenExtensions;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::mpsc;
use tokio::time::{Duration, Instant};

/// Weak owners bound tracking to live saves without delaying their ordinary cleanup.
/// None closes admission before Quit removes directories; creation and publication hold
/// the same lock, so Quit never finds a save half created or half published.
struct NativeStaging(Mutex<Option<Vec<Weak<tempfile::TempDir>>>>);
static NATIVE_STAGING: NativeStaging = NativeStaging(Mutex::new(Some(Vec::new())));

impl NativeStaging {
    /// Remove this process's partial saves even though hard exit skips their destructors.
    /// No transfer is awaited, only a publication already under way, which touches names
    /// and metadata. A completed publication outside staging survives.
    fn cleanup(&self) {
        // A poisoned lock still holds a valid list (a panic elsewhere cannot leave it half-written), and this runs
        // inside the desktop app's quit callback, where a panic aborts the app on macOS.
        let mut staging = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for directory in staging.take().unwrap_or_default() {
            if let Some(directory) = directory.upgrade()
                && let Err(error) = std::fs::remove_dir_all(directory.path())
                && error.kind() != std::io::ErrorKind::NotFound
            {
                tracing::warn!(%error, "could not remove download staging on quit");
            }
        }
    }
}

/// Call from the desktop app's quit path, before its event loop exits; the
/// desktop app's quit handler does (`farhelm-desktop`'s `run`). It runs
/// synchronously on the main thread inside that handler, so it must stay fast
/// (it only removes directories and waits for a publication already under way,
/// which touches names and metadata) and must not panic; a second call does
/// nothing, since the first closes admission for good.
/// Crashes and force-quits cannot run this process-local cleanup.
pub fn cleanup_native_downloads() {
    NATIVE_STAGING.cleanup();
}

/// Open only the completed save supplied by the helm, never a caller's path.
/// The native shell owns platform dispatch; tests inject an observer instead.
pub type FileOpener = Arc<dyn Fn(&Path) -> Result<(), String> + Send + Sync>;

/// The desktop's save directory and local-file dispatch travel together.
/// A server helm supplies neither, since its clients may be on other machines.
pub struct NativeDownloads {
    /// Publication and staging share this filesystem, so that a save's contents appear whole.
    pub directory: PathBuf,
    /// OS dispatch runs only after a successful save and extension admission.
    pub opener: FileOpener,
}

/// Admit only a saved file whose final extension is on the helm's current list.
///
/// An earlier hover is never authority to open: the list can change before
/// the click, and the host can change the file before publication.
fn may_open(path: &Path, list: &OpenExtensions) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| list.contains(extension))
}

/// Explain an admission refusal using the effective policy, including off.
fn open_refusal(list: &OpenExtensions) -> String {
    let allowed = list.normalized();
    if allowed.is_empty() {
        "opening downloaded files is turned off in settings".into()
    } else {
        format!("only these downloaded file types can be opened: {allowed}")
    }
}

/// Whether two paths end in the same extension, ASCII case-insensitively.
///
/// Opening is decided on the saved file, but the user chose it from the
/// hover's earlier disclosure of the requested path. The host resolves that
/// path again when the transfer starts, so an agent can swap the checked file
/// for a symlink to a file of another type between hover and click. Requiring
/// the saved file to keep the requested file's type means a click only ever
/// opens the kind of file the hover described. This matters when the list
/// includes a type whose default app can run code: changing a symlink after
/// hover must not silently turn a disclosed document into that file type.
fn same_type(requested: &Path, saved: &Path) -> bool {
    match (
        requested.extension().and_then(|e| e.to_str()),
        saved.extension().and_then(|e| e.to_str()),
    ) {
        (Some(requested), Some(saved)) => requested.eq_ignore_ascii_case(saved),
        _ => false,
    }
}

// Use R-X1SRH's shared types here so the two sides cannot drift apart.
// The request's path text is agent-provided data, never a
// shell expression; save mode is an explicit request to the desktop capability, which server helms refuse, and opening
// is meaningful only with a native save and never names a local path.

/// Resolve and inspect without moving bytes. The normal session-owner route
/// supplies the same disconnected-host refusal as other session operations.
/// Public references select the host/session pair here; the supervisor receives only its suffix.
pub(crate) async fn stat_file(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    Json(request): Json<FileRequest>,
) -> axum::response::Response {
    let result = async {
        let key = resolve_session_ref(&state, &id).await?;
        let (claim, client) = route_active_session(&state, &key).await?;
        let info = client.stat_file(&key.session_id, &request.path).await?;
        let host = state
            .manager
            .snapshots()
            .into_iter()
            .find(|row| row.id == claim.host)
            .map(|row| row.display_name())
            .unwrap_or_else(|| "host".into());
        let can_open = if state.file_opener.is_some() {
            let preferences = state.store.preferences().await?;
            let list = OpenExtensions::from_stored(preferences.open_extensions.as_deref());
            Some(
                info.status == farhelm_proto::DownloadFileStatus::Ready
                    && list.is_some_and(|list| may_open(Path::new(&info.path), &list)),
            )
        } else {
            None
        };
        Ok::<_, anyhow::Error>(FileStat {
            host,
            can_open,
            info,
        })
    }
    .await;
    match result {
        Ok(body) => Json(body).into_response(),
        Err(error) => http_error(error),
    }
}

/// Reopen on click. Admission failures still decide the HTTP status. After
/// admission a relay must reach clean EOF and a save must report `Saved`
/// (R-ESSR9). Neither can promise the opening length.
pub(crate) async fn download_file(
    State(state): State<Arc<AppState>>,
    AxPath(id): AxPath<String>,
    Json(request): Json<FileRequest>,
) -> axum::response::Response {
    if request.open && (!request.save_to_downloads || state.file_opener.is_none()) {
        return (
            axum::http::StatusCode::NOT_FOUND,
            "native file opening is unavailable\n",
        )
            .into_response();
    }
    if request.save_to_downloads && state.downloads_dir.is_none() {
        return (
            axum::http::StatusCode::NOT_FOUND,
            "native Downloads save is unavailable\n",
        )
            .into_response();
    }
    let result = async {
        let key = resolve_session_ref(&state, &id).await?;
        let (_, client) = route_active_session(&state, &key).await?;
        client.begin_download(&key.session_id, &request.path).await
    }
    .await;
    let download = match result {
        Ok(download) => download,
        Err(error) => return http_error(error),
    };
    if request.save_to_downloads {
        return save_response(download, state, request, RealFs);
    }
    relay(download)
}

/// Opening is a separate outcome within a successful save (R-NQW57).
/// Read the policy again even when the hover already offered to open.
async fn saved_reply(state: &AppState, request: &FileRequest, path: PathBuf) -> DownloadReply {
    let mut body = DownloadReply {
        path: path.to_string_lossy().into_owned(),
        opened: None,
        open_error: None,
    };
    if request.open {
        let policy =
            state.store.preferences().await.map(|preferences| {
                OpenExtensions::from_stored(preferences.open_extensions.as_deref())
            });
        let result = match policy {
            Err(error) => Err(format!("could not read opening settings: {error}")),
            Ok(None) => Err("opening settings are invalid; no file types can be opened".into()),
            Ok(Some(list)) if !may_open(&path, &list) => Err(open_refusal(&list)),
            Ok(Some(_)) if !same_type(Path::new(&request.path), &path) => Err(
                "the file changed type after it was checked, so it was saved but not opened".into(),
            ),
            Ok(Some(_)) => {
                let opener = state.file_opener.clone().unwrap();
                tokio::task::spawn_blocking(move || opener(&path))
                    .await
                    .unwrap_or_else(|error| Err(format!("file opener failed: {error}")))
            }
        };
        body.opened = Some(result.is_ok());
        body.open_error = result.err();
    }
    body
}

/// The relay still answers with the bytes themselves. A host error after
/// the headers invalidates the entire body.
fn relay(download: DownloadGuard) -> axum::response::Response {
    let filename = match basename(&download.info.path) {
        Ok(name) => name,
        Err(error) => return http_error(error),
    };
    let disposition = format!(
        "attachment; filename*=UTF-8''{}",
        percent_encoding::utf8_percent_encode(&filename, percent_encoding::NON_ALPHANUMERIC)
    );
    let stream = futures_util::stream::try_unfold(download, |mut download| async move {
        match download.recv().await? {
            Some(bytes) => Ok::<_, anyhow::Error>(Some((bytes, download))),
            None => Ok(None),
        }
    });
    (
        [
            (axum::http::header::CONTENT_TYPE, "application/octet-stream"),
            (
                axum::http::header::CONTENT_DISPOSITION,
                disposition.as_str(),
            ),
        ],
        Body::from_stream(stream),
    )
        .into_response()
}

/// A host path supplies a leaf name only. Even a malformed remote answer must
/// never turn desktop publication into a path outside the injected directory.
fn basename(path: &str) -> anyhow::Result<String> {
    let name = Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty() && !name.contains('\0'))
        .ok_or_else(|| anyhow::anyhow!("download has no usable file name"))?;
    Ok(name.into())
}

/// The desktop's naming convention preserves the final extension, including
/// dotfiles. No existence check precedes publication; taking a name fails when
/// it is taken, which resolves concurrent saves against this same sequence.
/// Numbered copies shorten only the stem to fit a 255-byte component, at a
/// UTF-8 boundary. The original name is untouched; an extension that leaves no
/// room for a stem keeps the existing filesystem refusal rather than changing
/// the file's type to make it fit.
fn candidates(name: String) -> impl Iterator<Item = String> {
    let path = Path::new(&name);
    let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
    let extension = path
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    std::iter::once(name).chain((1u64..).map(move |n| {
        let suffix = format!(" ({n}){extension}");
        let shortened = match 255usize.checked_sub(suffix.len()) {
            Some(limit) if limit > 0 => {
                let mut end = stem.len().min(limit);
                while !stem.is_char_boundary(end) {
                    end -= 1;
                }
                &stem[..end]
            }
            _ => &stem,
        };
        format!("{shortened}{suffix}")
    }))
}

/// One owner keeps the stream and its private directory together through
/// blocking work. File teardown precedes directory teardown, including when
/// an async save is cancelled while a chunk write is still in progress.
/// Quit may briefly upgrade the directory's weak registration to remove it.
struct SaveFiles {
    file: StagedStream,
    directory: Arc<tempfile::TempDir>,
}

impl SaveFiles {
    /// Try both removals before reporting a failed save, even if the
    /// staged stream has already removed its file after a failed write.
    /// Run on the blocking pool, like the write itself.
    fn cleanup(self) -> anyhow::Result<()> {
        let stream = self.file.abandon(&RealFs);
        let directory = std::fs::remove_dir_all(self.directory.path());
        stream?;
        directory?;
        Ok(())
    }
}

/// The file can come from another machine, so a bare "disk full" can send the
/// user to the wrong disk. Only local filesystem operations go through here.
fn local_save_error(error: std::io::Error) -> anyhow::Error {
    use std::io::ErrorKind;

    let context = "couldn't save to Downloads on this computer";
    let reason = match error.kind() {
        ErrorKind::StorageFull => "the disk is full",
        #[cfg(target_os = "macos")]
        ErrorKind::PermissionDenied => {
            "permission denied. Check System Settings → Privacy & Security → Files and Folders to allow Farhelm access to Downloads"
        }
        #[cfg(not(target_os = "macos"))]
        ErrorKind::PermissionDenied => "permission denied",
        _ => return anyhow::anyhow!("{context} — {error}"),
    };
    // StagedStream folds cleanup failures into the first error's text.
    // Even when we replace that error's wording, keep every leftover name.
    let detail = error.to_string();
    let cleanup = detail
        .find("; could not remove ")
        .map_or("", |i| &detail[i..]);
    anyhow::anyhow!("{context} — {reason}{cleanup}")
}

/// Report the kind of failure without tempfile's randomly generated path.
/// Only a failed cleanup calls for telling the user about a staging path.
fn staging_directory(directory: &Path) -> anyhow::Result<tempfile::TempDir> {
    use std::os::unix::fs::PermissionsExt;
    tempfile::Builder::new()
        .prefix(".farhelm-download-")
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir_in(directory)
        .map_err(|error| local_save_error(error.kind().into()))
}

/// Async ownership must not turn a failed transfer into synchronous filesystem
/// cleanup on a Tokio worker. Drop schedules that cleanup on the blocking pool;
/// receive and write failures wait for that cleanup before reporting the error.
struct NativeSave(Option<SaveFiles>);

impl NativeSave {
    /// Request private permissions at creation rather than relying on umask.
    /// The temp directory shares the publication filesystem, which a hard link
    /// and a rename both need. The user can keep Downloads on any drive: exFAT
    /// and FAT on Linux accept these permissions and ignore them, so staging
    /// is not private there (R-ESSR9).
    fn create(directory: PathBuf, registry: &NativeStaging) -> anyhow::Result<Self> {
        let mut owners = registry.0.lock().unwrap();
        let owners = owners
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("the app is quitting"))?;
        std::fs::create_dir_all(&directory).map_err(local_save_error)?;
        let staging = Arc::new(staging_directory(&directory)?);
        owners.retain(|owner| owner.strong_count() > 0);
        owners.push(Arc::downgrade(&staging));
        let file = StagedStream::create(staging.path(), &directory, "download", &RealFs)
            .map_err(local_save_error)?;
        Ok(Self(Some(SaveFiles {
            file,
            directory: staging,
        })))
    }

    /// Consume and return the entire owner, so cancellation of the caller's
    /// await cannot remove the staging source while this blocking write runs.
    fn write_chunk(mut self, seam: &dyn FaultSeam, bytes: Vec<u8>) -> anyhow::Result<Self> {
        if let Err(error) = self.0.as_mut().unwrap().file.write_chunk(seam, &bytes) {
            let error = local_save_error(error);
            // Drop would only schedule removal. The error event must wait for it.
            if let Err(cleanup) = self.0.take().unwrap().cleanup() {
                return Err(error.context(format!("download cleanup failed: {cleanup}")));
            }
            return Err(error);
        }
        Ok(self)
    }

    /// Publish only a fully received stream. Ownership stays on the blocking
    /// thread through publication and cosmetic staging cleanup.
    ///
    /// A hard link publishes the staged file's own attributes. Where macOS
    /// keeps them in a companion, even a successful link leaves them behind.
    /// Mark the reservation too, since the contents can arrive before the
    /// companion moves, then check the result at the saved name (R-4NRBB).
    ///
    /// Quit skips destructors (R-NVVVC). Hold its cleanup lock from reservation
    /// through verification and any removal (R-SH24Q), leaving the potentially
    /// long flush outside the lock (R-WP6AH).
    fn publish(
        mut self,
        name: String,
        registry: &NativeStaging,
        seam: &dyn FaultSeam,
        download_mark: DownloadMark<'_>,
    ) -> anyhow::Result<PathBuf> {
        // Bindings drop in reverse, so an early return still ends the file before its directory.
        let SaveFiles {
            directory,
            mut file,
        } = self.0.take().unwrap();
        // A refused mark and a refused rename can both be PermissionDenied.
        // Remember which failed here. If removing the reservation fails too,
        // StagedStream rebuilds the error and only its kind and text survive.
        let mark_failed = std::cell::Cell::new(false);
        let refused = |error: std::io::Error| {
            mark_failed.set(true);
            std::io::Error::new(
                error.kind(),
                format!("couldn't mark the file as downloaded, so it wasn't saved — {error}"),
            )
        };
        let mark = |file: &Path| (download_mark.set)(file).map_err(refused);
        mark(file.temp_path())?;
        let separate = (download_mark.has_companion)(file.temp_path()).map_err(|error| {
            anyhow::anyhow!("couldn't check how the drive stores the macOS quarantine flag, so the file wasn't saved — {error}")
        })?;
        file.flush(seam).map_err(local_save_error)?;
        let owners = registry.0.lock().unwrap();
        let result = match *owners {
            Some(_) => file
                .publish_on_any_drive(seam, candidates(name), separate, &mark)
                .and_then(|saved| {
                    if separate && let Err(error) = (download_mark.verify)(&saved) {
                        mark_failed.set(true);
                        if let Err(cleanup) = seam.remove_temp(&saved) {
                            return Err(std::io::Error::other(format!(
                                "couldn't confirm {} is still marked as downloaded — {error}. Removing it also failed — {cleanup}. Don't open this file.",
                                saved.display()
                            )));
                        }
                        return Err(std::io::Error::other(format!(
                            "couldn't confirm the file is still marked as downloaded, so it was removed — {error}"
                        )));
                    }
                    Ok(saved)
                })
                .map_err(|error| {
                    if mark_failed.get() {
                        error.into()
                    } else {
                        local_save_error(error)
                    }
                }),
            None => {
                drop(file);
                Err(anyhow::anyhow!("the app is quitting"))
            }
        };
        // The staging folder goes while the lock is still held. A Quit waiting for it exits right after its cleanup,
        // which no longer sees a folder whose owner has let go of it.
        drop(directory);
        drop(owners);
        result
    }

    /// A reported transfer error waits for removal before returning a refusal.
    /// Attempt both removals even when one fails, preserving cleanup evidence.
    async fn cleanup(mut self) -> anyhow::Result<()> {
        let files = self.0.take().unwrap();
        tokio::task::spawn_blocking(move || files.cleanup()).await?
    }
}

impl Drop for NativeSave {
    fn drop(&mut self) {
        if let Some(files) = self.0.take() {
            tokio::task::spawn_blocking(move || drop(files));
        }
    }
}

/// Keep the save future in the response body. A spawned producer could
/// outlive Cancel indefinitely while waiting for a silent host (R-ESSR9).
/// One slot lets the future yield an event without queuing a progress history.
fn save_response(
    download: DownloadGuard,
    state: Arc<AppState>,
    request: FileRequest,
    seam: impl FaultSeam + Send + Sync + 'static,
) -> axum::response::Response {
    let (events, mut receiver) = mpsc::channel(1);
    let mut work = Box::pin(async move {
        let directory = state.downloads_dir.clone().unwrap();
        let outcome = match save_download(download, directory, &events, Arc::new(seam)).await {
            Ok(path) => Event::Saved(saved_reply(&state, &request, path).await),
            Err(error) => save_error(error),
        };
        let _ = events.send(outcome).await;
    });
    let mut done = false;
    let stream = futures_util::stream::poll_fn(move |cx| {
        if !done {
            done = work.as_mut().poll(cx).is_ready();
        }
        receiver.poll_recv(cx).map(|event| {
            event.map(|event| {
                let mut line = serde_json::to_vec(&event)?;
                line.push(b'\n');
                Ok::<_, serde_json::Error>(line)
            })
        })
    });
    (
        [(axum::http::header::CONTENT_TYPE, "application/x-ndjson")],
        Body::from_stream(stream),
    )
        .into_response()
}

/// The response already has its headers. Keep the same refusal and its
/// origin-sensitive status as the ordinary HTTP path (R-CMWST).
fn save_error(error: anyhow::Error) -> Event {
    let (_, status, message) = crate::refusal(&error);
    Event::Error {
        status: status.as_u16(),
        message,
    }
}

/// Flush an unreported count even if the next chunk never arrives. Each
/// new chunk replaces the pending count without postponing the deadline.
async fn report_progress(
    events: &mpsc::Sender<Event>,
    received: u64,
    total: Option<u64>,
    last: Instant,
) -> anyhow::Result<()> {
    tokio::time::sleep_until(last + Duration::from_millis(100)).await;
    events.send(Event::Progress { received, total }).await?;
    Ok(())
}

/// The opening size is advisory. Only successful EOF commits the save
/// to publication, even when the host has sent more bytes than it advertised.
async fn save_download(
    mut download: DownloadGuard,
    directory: PathBuf,
    events: &mpsc::Sender<Event>,
    seam: Arc<dyn FaultSeam + Send + Sync>,
) -> anyhow::Result<PathBuf> {
    let total = download.info.size;
    let mut received = 0;
    let mut reported = 0;
    events.send(Event::Progress { received, total }).await?;
    let mut last = Instant::now();
    let name = basename(&download.info.path)?;
    let mut save =
        tokio::task::spawn_blocking(move || NativeSave::create(directory, &NATIVE_STAGING))
            .await??;
    loop {
        // Keep the same read across a progress update. It may have taken
        // a chunk and still owe the supervisor its credit.
        let next = download.recv();
        tokio::pin!(next);
        let chunk = tokio::select! {
            biased;
            sent = report_progress(events, received, total, last), if received != reported => {
                sent?;
                last = Instant::now();
                reported = received;
                next.await
            }
            chunk = &mut next => chunk,
        };
        match chunk {
            Ok(Some(bytes)) => {
                received += bytes.len() as u64;
                let writer = seam.clone();
                save =
                    tokio::task::spawn_blocking(move || save.write_chunk(writer.as_ref(), bytes))
                        .await??;
            }
            Ok(None) => break,
            Err(error) => {
                if received != reported {
                    events.send(Event::Progress { received, total }).await?;
                }
                if let Err(cleanup) = save.cleanup().await {
                    return Err(error.context(format!("download cleanup failed: {cleanup}")));
                }
                return Err(error);
            }
        }
    }
    if received != reported {
        events.send(Event::Progress { received, total }).await?;
    }
    // Queue Publishing and hand the whole file to the blocking pool in
    // the same poll. By the time the reader sees it, dropping the body
    // can no longer interrupt publication (R-ESSR9).
    events.send(Event::Publishing).await?;
    tokio::task::spawn_blocking(move || {
        save.publish(name, &NATIVE_STAGING, seam.as_ref(), SYSTEM_MARK)
    })
    .await?
}

/// Keep all three platform calls together so tests can exercise a drive
/// that stores the mark separately, including one that loses it at rename.
struct DownloadMark<'a> {
    /// Mark the complete staged file and any empty reservation before publication.
    set: &'a dyn Fn(&Path) -> std::io::Result<()>,
    /// Meaningful only after `set` on this staged file. A lookup error must fail the save.
    has_companion: &'a dyn Fn(&Path) -> std::io::Result<bool>,
    /// Only for a companion mark. Check it at the saved name after the rename.
    verify: &'a dyn Fn(&Path) -> std::io::Result<()>,
}

#[cfg(any(not(target_os = "macos"), test))]
const NO_MARK: DownloadMark<'static> = DownloadMark {
    set: &|_| Ok(()),
    has_companion: &|_| Ok(false),
    verify: &|_| unreachable!("only a companion mark needs verification"),
};

#[cfg(not(target_os = "macos"))]
const SYSTEM_MARK: DownloadMark<'static> = NO_MARK;

#[cfg(target_os = "macos")]
const SYSTEM_MARK: DownloadMark<'static> = DownloadMark {
    set: &mark_as_downloaded,
    has_companion: &|file| companion(file).try_exists(),
    verify: &verify_download_mark,
};

/// Give a file the mark that browsers give their downloads on a Mac, so that
/// macOS warns before it runs a program that came from a host, whoever opens
/// it (R-4NRBB). Other systems have no such mark.
#[cfg(target_os = "macos")]
fn mark_as_downloaded(file: &Path) -> std::io::Result<()> {
    let value = quarantine_value(std::time::SystemTime::now());
    rustix::fs::setxattr(
        file,
        QUARANTINE,
        value.as_bytes(),
        rustix::fs::XattrFlags::empty(),
    )?;
    Ok(())
}

/// A companion's existence alone says nothing about the attribute it holds.
/// Read the mark through macOS and check for the flags we wrote (R-4NRBB).
#[cfg(target_os = "macos")]
fn verify_download_mark(file: &Path) -> std::io::Result<()> {
    let mut value = [0u8; 64];
    let kept = match rustix::fs::getxattr(file, QUARANTINE, &mut value[..]) {
        Ok(length) => value[..length].starts_with(QUARANTINE_PREFIX.as_bytes()),
        Err(rustix::io::Errno::NOATTR) => false,
        Err(error) => return Err(error.into()),
    };
    if !kept {
        return Err(std::io::Error::other(
            "the drive didn't keep the macOS quarantine flag",
        ));
    }
    Ok(())
}

/// Where macOS keeps the attributes of `file` on a drive that can't store them
/// in the file itself, such as one formatted as exFAT or FAT.
#[cfg(any(target_os = "macos", test))]
fn companion(file: &Path) -> PathBuf {
    let mut name = std::ffi::OsString::from("._");
    name.push(file.file_name().unwrap_or_default());
    file.with_file_name(name)
}

/// The extended attribute that holds the mark.
#[cfg(target_os = "macos")]
const QUARANTINE: &str = "com.apple.quarantine";

/// Include the separator so verification compares the entire flags field.
#[cfg(any(target_os = "macos", test))]
const QUARANTINE_PREFIX: &str = "0081;";

/// The mark's value: flags, the time in hexadecimal seconds and the app that
/// saved the file, then an event ID that may be empty.
///
/// Apple documents none of this. Published descriptions read `0081` as
/// "downloaded, check still due", and browsers write the same form. Nobody has
/// seen on a Mac yet that this value brings the usual warning.
#[cfg(any(target_os = "macos", test))]
fn quarantine_value(now: std::time::SystemTime) -> String {
    let seconds = now
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    format!("{QUARANTINE_PREFIX}{seconds:08x};Farhelm;")
}

#[cfg(test)]
mod tests {
    /// A user downloading from another host needs to know where to free
    /// space or grant access. A local I/O failure still reports status 500.
    #[farhelm_testtrace::test]
    fn local_save_failures_name_the_disk_and_the_permission_to_check() {
        use std::io::ErrorKind;
        #[cfg(target_os = "macos")]
        let permission = "permission denied. Check System Settings → Privacy & Security → Files and Folders to allow Farhelm access to Downloads";
        #[cfg(not(target_os = "macos"))]
        let permission = "permission denied";
        for (kind, reason) in [
            (ErrorKind::StorageFull, "the disk is full"),
            (ErrorKind::PermissionDenied, permission),
            (ErrorKind::Other, "other failure"),
        ] {
            for cleanup in ["", "; could not remove staged temp file leftover: locked"] {
                let error = std::io::Error::new(kind, format!("other failure{cleanup}"));
                assert_eq!(
                    save_error(local_save_error(error)),
                    Event::Error {
                        status: 500,
                        message: format!(
                            "couldn't save to Downloads on this computer — {reason}{cleanup}"
                        ),
                    }
                );
            }
        }
    }

    /// Downloads can disappear after create_dir_all. The failed attempt
    /// to stage there mustn't send the user looking for a hidden directory.
    #[farhelm_testtrace::test]
    fn a_staging_failure_omits_the_random_folder_name() {
        let parent = tempfile::tempdir().unwrap();
        let downloads = parent.path().join("missing");
        assert!(!downloads.try_exists().unwrap());
        let error = staging_directory(&downloads).unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.starts_with("couldn't save to Downloads on this computer — "),
            "{message}"
        );
        assert!(!message.contains(".farhelm-download-"), "{message}");
    }

    /// Quit removes live partial bytes without waiting for Drop, closes admission,
    /// and leaves completed saves and another owner's staging untouched.
    #[farhelm_testtrace::test]
    async fn quit_cleans_only_owned_staging_and_refuses_new_saves() {
        let downloads = tempfile::tempdir().unwrap();
        let registry = NativeStaging(Mutex::new(Some(Vec::new())));
        let other = NativeStaging(Mutex::new(Some(Vec::new())));
        let create = |registry| NativeSave::create(downloads.path().into(), registry).unwrap();
        let save = create(&registry)
            .write_chunk(&RealFs, b"partial".to_vec())
            .unwrap();
        let staging = save.0.as_ref().unwrap().directory.path().to_path_buf();
        let partial = std::fs::read_dir(&staging)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(std::fs::read(partial).unwrap(), b"partial");
        let foreign = create(&other)
            .write_chunk(&RealFs, b"other".to_vec())
            .unwrap();
        let foreign_path = foreign.0.as_ref().unwrap().directory.path().to_path_buf();
        let published = create(&registry)
            .write_chunk(&RealFs, b"complete".to_vec())
            .unwrap()
            .publish("saved.txt".into(), &registry, &RealFs, SYSTEM_MARK)
            .unwrap();
        registry.cleanup();
        assert!(!staging.exists());
        assert!(foreign_path.exists());
        assert_eq!(std::fs::read(published).unwrap(), b"complete");
        assert!(matches!(
            NativeSave::create(downloads.path().join("new"), &registry),
            Err(error) if error.to_string() == "the app is quitting"
        ));
        assert!(!downloads.path().join("new").exists());
        foreign.cleanup().await.unwrap();
    }

    /// A drive without hard links, on which Quit arrives in the middle of a
    /// publication: during the rename, a second thread starts the cleanup. The
    /// seam checks that the save holds the lock which that cleanup needs.
    struct QuitDuringRename {
        registry: Arc<NativeStaging>,
        fail: bool,
        quit: Mutex<Option<std::thread::JoinHandle<()>>>,
    }

    impl FaultSeam for QuitDuringRename {
        fn fsync_file(&self, file: &std::fs::File) -> std::io::Result<()> {
            assert!(
                self.registry.0.try_lock().is_ok(),
                "Quit doesn't have to wait for a large file's flush"
            );
            RealFs.fsync_file(file)
        }
        fn link(&self, _: &Path, _: &Path) -> std::io::Result<()> {
            Err(std::io::ErrorKind::PermissionDenied.into())
        }
        fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
            assert_eq!(
                std::fs::read(to).unwrap(),
                b"",
                "the premise: the name is reserved"
            );
            // Asked before the cleanup starts, so only the save can be holding it.
            assert!(
                self.registry.0.try_lock().is_err(),
                "the save holds the lock that Quit's cleanup needs"
            );
            let registry = Arc::clone(&self.registry);
            *self.quit.lock().unwrap() = Some(std::thread::spawn(move || registry.cleanup()));
            if self.fail {
                return Err(std::io::Error::other("injected failure at rename"));
            }
            RealFs.rename(from, to)
        }
        fn remove_temp(&self, path: &Path) -> std::io::Result<()> {
            assert!(path.exists(), "Quit has removed nothing yet");
            RealFs.remove_temp(path)
        }
    }

    /// On a drive without hard links a save's name first appears as an empty
    /// file. Quit runs no destructors, so if it could fall between that and
    /// the rename, the user would find an empty file in Downloads after an
    /// ordinary Quit (R-NVVVC, R-SH24Q).
    ///
    /// Specified: a Quit that arrives during the rename waits for it, and when
    /// the rename fails also for the removal of the reservation. The save then
    /// is whole, or has failed and left nothing, its staging folder included.
    /// A save whose publication starts after Quit's cleanup fails and creates
    /// no name. Quit never waits for the flush, which can be long (R-WP6AH).
    #[farhelm_testtrace::test]
    async fn quit_never_falls_between_reservation_and_rename() {
        for fail in [false, true] {
            let downloads = tempfile::tempdir().unwrap();
            let registry = Arc::new(NativeStaging(Mutex::new(Some(Vec::new()))));
            let seam = QuitDuringRename {
                registry: Arc::clone(&registry),
                fail,
                quit: Mutex::new(None),
            };
            let create = || {
                NativeSave::create(downloads.path().into(), &registry)
                    .unwrap()
                    .write_chunk(&RealFs, b"complete".to_vec())
                    .unwrap()
            };
            let (save, late) = (create(), create());
            let saved = save.publish("saved.txt".into(), &registry, &seam, SYSTEM_MARK);
            let quit = seam.quit.lock().unwrap().take();
            quit.expect("the premise: Quit came during the rename")
                .join()
                .unwrap();
            let name = downloads.path().join("saved.txt");
            if fail {
                assert_eq!(
                    saved.unwrap_err().to_string(),
                    "couldn't save to Downloads on this computer — injected failure at rename"
                );
                assert!(!name.exists());
            } else {
                assert_eq!(saved.unwrap(), name);
                assert_eq!(std::fs::read(&name).unwrap(), b"complete");
            }

            let refused = late.publish("late.txt".into(), &registry, &RealFs, SYSTEM_MARK);
            assert_eq!(refused.unwrap_err().to_string(), "the app is quitting");
            let left = std::fs::read_dir(downloads.path()).unwrap().count();
            assert_eq!(left, usize::from(!fail), "nothing but a whole save is left");
        }
    }

    /// macOS reads the mark's fields by position, so a malformed value could
    /// silently mean no warning. Specified: four fields, the flags, the time in
    /// hexadecimal of at least eight digits, the app's name and an empty ID.
    #[farhelm_testtrace::test]
    fn the_download_mark_has_the_usual_form() {
        let at = |seconds| std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds);
        assert_eq!(quarantine_value(at(0x694d_0a2f)), "0081;694d0a2f;Farhelm;");
        assert_eq!(quarantine_value(at(1)), "0081;00000001;Farhelm;");
    }

    /// The maintainer decided that a save whose file can't be marked is
    /// refused: a file saved without the mark would open without the warning,
    /// and nobody would know (R-4NRBB).
    ///
    /// Specified: on a drive without hard links, the mark goes on the complete
    /// staged file before anything appears in Downloads, and on the name taken
    /// there while it is still empty. When either fails, the save fails with
    /// the reason and leaves neither a file nor its staging folder.
    #[farhelm_testtrace::test]
    async fn a_save_that_cannot_be_marked_fails_and_leaves_no_file() {
        for fails_at in [1, 2] {
            let downloads = tempfile::tempdir().unwrap();
            let saved = downloads.path().join("saved.txt");
            let registry = NativeStaging(Mutex::new(Some(Vec::new())));
            let marked = std::cell::Cell::new(0);
            let error = NativeSave::create(downloads.path().into(), &registry)
                .unwrap()
                .write_chunk(&RealFs, b"complete".to_vec())
                .unwrap()
                .publish(
                    "saved.txt".into(),
                    &registry,
                    &WithoutLinks,
                    DownloadMark {
                        set: &|file| {
                            marked.set(marked.get() + 1);
                            let content: &[u8] = [b"complete" as &[u8], b""][marked.get() - 1];
                            assert_eq!(std::fs::read(file).unwrap(), content);
                            assert_eq!(file == saved, marked.get() == 2);
                            assert_eq!(saved.exists(), marked.get() == 2);
                            if marked.get() == fails_at {
                                return Err(std::io::Error::other("no attributes here"));
                            }
                            Ok(())
                        },
                        ..NO_MARK
                    },
                )
                .unwrap_err()
                .to_string();
            assert_eq!(marked.get(), fails_at, "nothing goes on after a failure");
            assert_eq!(
                error,
                "couldn't mark the file as downloaded, so it wasn't saved — no attributes here"
            );
            assert_eq!(std::fs::read_dir(downloads.path()).unwrap().count(), 0);
        }
    }

    /// Both failures leave an empty reservation in Downloads. Even after
    /// cleanup rebuilds the error, a refused mark must keep its warning and
    /// a refused rename must point to local access. Both must name the file.
    #[farhelm_testtrace::test]
    async fn a_leftover_reservation_keeps_the_reason_publication_failed() {
        use std::io::{Error, ErrorKind};
        // Refuse cleanup only for the reserved name. The stream must
        // still be able to remove its separate, complete staged copy.
        struct StuckReservation<'a>(&'a Path);
        impl FaultSeam for StuckReservation<'_> {
            fn rename(&self, _: &Path, to: &Path) -> std::io::Result<()> {
                assert_eq!(to, self.0);
                Err(Error::new(ErrorKind::PermissionDenied, "rename refused"))
            }

            fn remove_temp(&self, path: &Path) -> std::io::Result<()> {
                if path == self.0 {
                    assert!(std::fs::read(path)?.is_empty());
                    return Err(Error::other("locked"));
                }
                RealFs.remove_temp(path)
            }
        }
        for fail_mark in [true, false] {
            let downloads = tempfile::tempdir().unwrap();
            let saved = downloads.path().join("saved.txt");
            let registry = NativeStaging(Mutex::new(Some(Vec::new())));
            let mark = DownloadMark {
                has_companion: &|_| Ok(true),
                set: &|file| {
                    if fail_mark && file == saved {
                        return Err(Error::new(ErrorKind::PermissionDenied, "mark refused"));
                    }
                    Ok(())
                },
                ..NO_MARK
            };
            let error = NativeSave::create(downloads.path().into(), &registry)
                .unwrap()
                .write_chunk(&RealFs, b"complete".to_vec())
                .unwrap()
                .publish(
                    "saved.txt".into(),
                    &registry,
                    &StuckReservation(&saved),
                    mark,
                )
                .unwrap_err()
                .to_string();
            assert!(std::fs::read(&saved).unwrap().is_empty());
            let reason = if fail_mark {
                "couldn't mark the file as downloaded, so it wasn't saved — mark refused"
            } else {
                "couldn't save to Downloads on this computer — permission denied"
            };
            assert!(error.starts_with(reason), "{error}");
            assert!(
                error.ends_with(&format!(
                    "; could not remove the empty file {}: locked",
                    saved.display()
                )),
                "{error}"
            );
        }
    }

    /// Force the reservation even when the staged file has no companion.
    struct WithoutLinks;
    impl FaultSeam for WithoutLinks {
        fn link(&self, _: &Path, _: &Path) -> std::io::Result<()> {
            Err(std::io::ErrorKind::Unsupported.into())
        }
    }

    /// The test stands in for macOS creating a companion file. A link
    /// would strand it, so even a trial link is a bug (R-4NRBB).
    struct CompanionDrive;
    impl FaultSeam for CompanionDrive {
        fn link(&self, _: &Path, _: &Path) -> std::io::Result<()> {
            panic!("attempted a hard link on a drive with companion files")
        }
        fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
            assert!(std::fs::read(to).unwrap().is_empty());
            assert_eq!(std::fs::read(companion(from)).unwrap(), b"mark");
            assert_eq!(std::fs::read(companion(to)).unwrap(), b"mark");
            RealFs.rename(from, to)
        }
    }

    /// The saved name needs its own mark before it gets the contents, and
    /// the save must check that name afterwards even when the rename worked.
    #[farhelm_testtrace::test]
    async fn a_mark_kept_apart_from_the_file_is_never_left_behind() {
        let downloads = tempfile::tempdir().unwrap();
        let saved = downloads.path().join("saved.txt");
        let registry = NativeStaging(Mutex::new(Some(Vec::new())));
        let verified = std::cell::Cell::new(false);
        let mark = DownloadMark {
            set: &|file| std::fs::write(companion(file), b"mark"),
            has_companion: &|file| companion(file).try_exists(),
            verify: &|file| {
                assert_eq!(file, saved);
                assert_eq!(std::fs::read(file)?, b"complete");
                assert_eq!(std::fs::read(companion(file))?, b"mark");
                verified.set(true);
                Ok(())
            },
        };
        let result = NativeSave::create(downloads.path().into(), &registry)
            .unwrap()
            .write_chunk(&RealFs, b"complete".to_vec())
            .unwrap()
            .publish("saved.txt".into(), &registry, &CompanionDrive, mark)
            .unwrap();
        assert!(verified.get());
        assert_eq!(result, saved);
        assert_eq!(std::fs::read(saved).unwrap(), b"complete");
    }

    /// Mistaking a failed companion lookup for an absent file would allow
    /// linking. Fail the save and report the I/O error instead.
    #[farhelm_testtrace::test]
    async fn a_failed_companion_lookup_refuses_the_save() {
        let downloads = tempfile::tempdir().unwrap();
        let registry = NativeStaging(Mutex::new(Some(Vec::new())));
        let mark = DownloadMark {
            set: &|file| std::fs::write(companion(file), b"mark"),
            has_companion: &|file| {
                assert_eq!(std::fs::read(companion(file))?, b"mark");
                Err(std::io::Error::other("lookup failed"))
            },
            ..NO_MARK
        };
        let error = NativeSave::create(downloads.path().into(), &registry)
            .unwrap()
            .write_chunk(&RealFs, b"complete".to_vec())
            .unwrap()
            .publish("saved.txt".into(), &registry, &CompanionDrive, mark)
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "couldn't check how the drive stores the macOS quarantine flag, so the file wasn't saved — lookup failed"
        );
        assert_eq!(std::fs::read_dir(downloads.path()).unwrap().count(), 0);
    }

    /// Quit hard-exits after cleanup. If the drive loses the mark or
    /// can't read it back, cleanup must still wait for removal (R-SH24Q).
    #[farhelm_testtrace::test]
    async fn quit_waits_for_removal_when_the_download_mark_cannot_be_verified() {
        // A spawned Quit alone could miss an early unlock by scheduling
        // luck. Check the lock at the removal too.
        struct Removal<'a> {
            registry: &'a NativeStaging,
        }
        impl FaultSeam for Removal<'_> {
            fn remove_temp(&self, path: &Path) -> std::io::Result<()> {
                assert!(self.registry.0.try_lock().is_err());
                RealFs.remove_temp(path)
            }
        }
        for reason in ["mark missing", "attribute read failed"] {
            let downloads = tempfile::tempdir().unwrap();
            let registry = Arc::new(NativeStaging(Mutex::new(Some(Vec::new()))));
            let saved = downloads.path().join("saved.txt");
            let quit = std::cell::Cell::new(None);
            let mark = DownloadMark {
                has_companion: &|_| Ok(true),
                verify: &|file| {
                    assert_eq!(file, saved);
                    assert_eq!(std::fs::read(file)?, b"complete");
                    assert!(
                        registry.0.try_lock().is_err(),
                        "only the save can hold the lock"
                    );
                    let registry = Arc::clone(&registry);
                    let saved = saved.clone();
                    quit.set(Some(std::thread::spawn(move || {
                        registry.cleanup();
                        assert!(
                            !saved.try_exists().unwrap(),
                            "Quit would leave an unverified file"
                        );
                    })));
                    Err(std::io::Error::other(reason))
                },
                ..NO_MARK
            };
            let error = NativeSave::create(downloads.path().into(), &registry)
                .unwrap()
                .write_chunk(&RealFs, b"complete".to_vec())
                .unwrap()
                .publish(
                    "saved.txt".into(),
                    &registry,
                    &Removal {
                        registry: &registry,
                    },
                    mark,
                )
                .unwrap_err();
            quit.take()
                .expect("Quit during verification")
                .join()
                .unwrap();
            assert_eq!(
                error.to_string(),
                format!(
                    "couldn't confirm the file is still marked as downloaded, so it was removed — {reason}"
                )
            );
            assert_eq!(std::fs::read_dir(downloads.path()).unwrap().count(), 0);
        }
    }

    /// A failed removal leaves the unverified file within reach. The refusal
    /// must identify it, explain both failures and warn against opening it
    /// even when removal fails with the usual Downloads permission error.
    #[farhelm_testtrace::test]
    async fn a_failed_removal_names_the_unverified_download() {
        struct FailedRemoval<'a> {
            saved: &'a Path,
        }
        impl FaultSeam for FailedRemoval<'_> {
            fn remove_temp(&self, path: &Path) -> std::io::Result<()> {
                assert_eq!(path, self.saved);
                assert_eq!(std::fs::read(path)?, b"complete");
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "removal failed",
                ))
            }
        }
        let downloads = tempfile::tempdir().unwrap();
        let registry = NativeStaging(Mutex::new(Some(Vec::new())));
        let saved = downloads.path().join("saved.txt");
        let mark = DownloadMark {
            has_companion: &|_| Ok(true),
            verify: &|_| Err(std::io::Error::other("mark missing")),
            ..NO_MARK
        };
        let error = NativeSave::create(downloads.path().into(), &registry)
            .unwrap()
            .write_chunk(&RealFs, b"complete".to_vec())
            .unwrap()
            .publish(
                "saved.txt".into(),
                &registry,
                &FailedRemoval { saved: &saved },
                mark,
            )
            .unwrap_err()
            .to_string();
        assert_eq!(std::fs::read(&saved).unwrap(), b"complete");
        assert!(error.starts_with("couldn't confirm "), "{error}");
        for part in [
            "mark missing",
            "removal failed",
            saved.to_str().unwrap(),
            "Don't open",
        ] {
            assert!(error.contains(part), "{error}");
        }
    }

    /// Fail unless `file` has the download mark.
    #[cfg(target_os = "macos")]
    fn assert_marked(file: &Path) {
        let mut value = [0u8; 64];
        let length = rustix::fs::getxattr(file, QUARANTINE, &mut value[..])
            .unwrap_or_else(|error| panic!("{} has no mark: {error}", file.display()));
        let value = std::str::from_utf8(&value[..length]).unwrap();
        assert!(
            value.starts_with("0081;") && value.ends_with(";Farhelm;"),
            "{value}"
        );
    }

    /// The mark has to be there from the moment the contents have their saved
    /// name: a file opened in between would open without the warning
    /// (R-4NRBB).
    ///
    /// Specified: with hard links and without, the staged file already has the
    /// mark when it is published, a name taken without hard links has it before
    /// the contents, and the saved file has it afterwards. A missing mark
    /// gets a download-specific explanation even on a real Mac.
    #[cfg(target_os = "macos")]
    #[farhelm_testtrace::test]
    async fn a_saved_file_carries_the_download_mark_from_the_start() {
        struct Publishing {
            links: bool,
        }
        impl FaultSeam for Publishing {
            fn link(&self, from: &Path, to: &Path) -> std::io::Result<()> {
                assert_marked(from);
                if !self.links {
                    return Err(std::io::ErrorKind::Unsupported.into());
                }
                RealFs.link(from, to)
            }
            fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
                assert!(!self.links || companion(from).try_exists().unwrap());
                assert_marked(from);
                assert_marked(to);
                RealFs.rename(from, to)
            }
        }
        let unmarked = tempfile::NamedTempFile::new().unwrap();
        let mut value = [0u8; 64];
        assert_eq!(
            rustix::fs::getxattr(unmarked.path(), QUARANTINE, &mut value[..]),
            Err(rustix::io::Errno::NOATTR)
        );
        let error = verify_download_mark(unmarked.path()).unwrap_err();
        assert_eq!(
            error.to_string(),
            "the drive didn't keep the macOS quarantine flag"
        );
        for links in [true, false] {
            let downloads = tempfile::tempdir().unwrap();
            let registry = NativeStaging(Mutex::new(Some(Vec::new())));
            let saved = NativeSave::create(downloads.path().into(), &registry)
                .unwrap()
                .write_chunk(&RealFs, b"complete".to_vec())
                .unwrap()
                .publish(
                    "saved.txt".into(),
                    &registry,
                    &Publishing { links },
                    SYSTEM_MARK,
                )
                .unwrap();
            assert_eq!(std::fs::read(&saved).unwrap(), b"complete");
            verify_download_mark(&saved).unwrap();
            assert_marked(&saved);
        }
    }

    /// Build this fixture's public reference from its registered entry, keeping wire IDs bare.
    fn session_path(harness: &crate::rest_harness::Harness, path: &str) -> String {
        let prefix = "/api/sessions/";
        let Some(suffix) = path.strip_prefix(prefix) else {
            return path.to_string();
        };
        let entry = harness
            .manager
            .snapshots()
            .into_iter()
            .find(|host| host.kind == crate::store::HostKind::Local)
            .expect("the fixture has a local host")
            .entry_uuid;
        format!("{prefix}{entry}:{suffix}")
    }

    use super::*;
    use crate::rest_harness::{FakeSupervisor, session, spliced_helm_listing};
    use axum::http::{Request, StatusCode};
    use farhelm_proto::{ControlMsg, DownloadFileInfo, DownloadFileStatus, Frame};
    use futures_util::StreamExt;
    use tower::ServiceExt;

    /// Collision numbering must keep ordinary names and the final extension
    /// stable, including compound extensions and leading-dot names.
    #[farhelm_testtrace::test]
    fn numbered_names_keep_the_existing_convention() {
        for (name, first, second) in [
            ("report.pdf", "report (1).pdf", "report (2).pdf"),
            ("archive.tar.gz", "archive.tar (1).gz", "archive.tar (2).gz"),
            (".env", ".env (1)", ".env (2)"),
        ] {
            assert_eq!(
                candidates(name.into()).take(3).collect::<Vec<_>>(),
                [name, first, second]
            );
        }
    }

    /// A real no-clobber publication must save a second copy even when the
    /// original leaf fills the byte limit. Multibyte stems must stay valid UTF-8
    /// and existing bytes must survive; candidate generation alone proves neither.
    #[farhelm_testtrace::test]
    fn long_numbered_names_publish_without_overwriting_the_original() {
        for (stem, shortened) in [
            ("a".repeat(251), "a".repeat(247)),
            (format!("{}a", "é".repeat(125)), "é".repeat(123)),
        ] {
            let downloads = tempfile::tempdir().unwrap();
            let name = format!("{stem}.pdf");
            let original = downloads.path().join(&name);
            assert_eq!(
                name.len(),
                255,
                "fixture starts at the component byte limit"
            );
            std::fs::write(&original, b"existing").unwrap();
            assert_eq!(std::fs::read(&original).unwrap(), b"existing");
            assert_eq!(candidates(name.clone()).next().unwrap(), name);
            let staging = tempfile::tempdir_in(downloads.path()).unwrap();
            let mut stream =
                StagedStream::create(staging.path(), downloads.path(), "download", &RealFs)
                    .unwrap();
            stream.write_chunk(&RealFs, b"second copy").unwrap();
            let saved = stream
                .publish_on_any_drive(&RealFs, candidates(name), false, &|_| Ok(()))
                .unwrap();
            assert_eq!(saved, downloads.path().join(format!("{shortened} (1).pdf")));
            assert!(saved.file_name().unwrap().to_str().unwrap().len() <= 255);
            assert_eq!(std::fs::read(saved).unwrap(), b"second copy");
            assert_eq!(std::fs::read(original).unwrap(), b"existing");
        }
    }

    /// More collision digits consume the same fixed component budget. An
    /// extension that leaves no stem space is not silently shortened or dropped.
    #[farhelm_testtrace::test]
    fn numbered_names_budget_for_digits_without_changing_oversized_extensions() {
        let name = format!("{}.pdf", "a".repeat(251));
        assert_eq!(
            candidates(name).nth(10).unwrap(),
            format!("{} (10).pdf", "a".repeat(246))
        );
        for extension in ["x".repeat(250), "x".repeat(251)] {
            let name = format!("a.{extension}");
            assert_eq!(
                candidates(name).nth(1).unwrap(),
                format!("a (1).{extension}")
            );
        }
    }

    /// Drive the real router rather than a handler call, including the JSON
    /// extractor and device authentication supplied by the REST harness.
    fn request(operation: &str, save: bool) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri(format!("/api/sessions/sess-1/files/{operation}"))
            .header("host", "127.0.0.1:7433")
            .header("content-type", "application/json")
            .body(Body::from(
                serde_json::json!({"path": "out/report.pdf", "save_to_downloads": save})
                    .to_string(),
            ))
            .unwrap()
    }

    /// A stale client's bare ID must fail locally, even while an identically named session
    /// is routable. The silent peer distinguishes refusal from supervisor-side validation.
    #[farhelm_testtrace::test]
    async fn bare_file_targets_are_refused_before_supervisor_dispatch() {
        let (client, server) = tokio::io::duplex(64 * 1024);
        let (observe, peer) = crate::rest_harness::silent_supervisor(server);
        let h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
        let host = h
            .manager
            .snapshots()
            .into_iter()
            .find(|host| host.kind == crate::store::HostKind::Local)
            .unwrap()
            .id;
        crate::sessions::route_session(&h.state, &crate::store::SessionKey::new(host, "sess-1"))
            .await
            .expect("premise: the matching bare suffix is routable");
        for operation in ["stat", "download"] {
            let response = h.router().oneshot(request(operation, false)).await.unwrap();
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
            let body = axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap();
            assert!(
                String::from_utf8(body.to_vec())
                    .unwrap()
                    .contains("full session ID")
            );
        }
        observe.send(()).unwrap();
        peer.await.unwrap();
    }

    /// Qualify only this fixture's selected request, leaving raw builders available for refusals.
    fn qualified(
        harness: &crate::rest_harness::Harness,
        mut request: Request<Body>,
    ) -> Request<Body> {
        *request.uri_mut() = session_path(harness, &request.uri().to_string())
            .parse()
            .unwrap();
        request
    }

    /// Open metadata is deliberately smaller than the body: HTTP must neither
    /// truncate growth below the cap nor advertise the stale opening length.
    fn info() -> DownloadFileInfo {
        DownloadFileInfo {
            path: "/work/report.pdf".into(),
            size: Some(3),
            status: DownloadFileStatus::Ready,
        }
    }

    /// Script one real download exchange. Waiting for credit proves the body
    /// reached its consumer before the terminal outcome, including failure.
    async fn reply_download(peer: &mut FakeSupervisor, failure: bool) {
        reply_download_with_info(peer, failure, "out/report.pdf", info()).await;
    }

    /// A host's admitted basename, rather than the caller's spelling, controls
    /// native publication. Vary it to exercise opening after name allocation.
    /// `requested` is the path the helm must forward unchanged to the host.
    async fn reply_download_with_info(
        peer: &mut FakeSupervisor,
        failure: bool,
        requested: &str,
        info: DownloadFileInfo,
    ) {
        let ControlMsg::BeginDownload {
            req_id,
            session_id,
            path,
            channel,
        } = peer.recv().await
        else {
            panic!("expected session-host begin");
        };
        assert_eq!(session_id, "sess-1");
        assert_eq!(path, requested);
        peer.send(&ControlMsg::DownloadStarted {
            req_id,
            channel,
            info,
        })
        .await;
        peer.send_frame(&Frame::data(channel, b"report-body".to_vec()))
            .await;
        assert!(
            matches!(peer.recv().await, ControlMsg::DownloadAck { channel: ack, received: 11 } if ack == channel)
        );
        peer.send(&ControlMsg::DownloadEnded {
            channel,
            reason: failure.then(|| "read failed sentinel".into()),
        })
        .await;
    }

    /// Host refusal states must stay typed and the disclosed path must come
    /// from that host, rather than from the request or the helm filesystem.
    /// Pin the bytes so a change to the shared types cannot silently change
    /// the refusal spelling or add an opening hint without an opener.
    #[farhelm_testtrace::test]
    async fn stat_routes_and_returns_fresh_host_evidence() {
        let (client, server) = tokio::io::duplex(65536);
        let peer = tokio::spawn(async move {
            let mut peer = FakeSupervisor::accept(server).await;
            let ControlMsg::StatFile {
                req_id,
                session_id,
                path,
            } = peer.recv().await
            else {
                panic!("expected stat");
            };
            assert_eq!(session_id, "sess-1");
            assert_eq!(path, "out/report.pdf");
            let mut answer = info();
            answer.status = DownloadFileStatus::TooLarge;
            answer.size = Some(100_000_001);
            peer.send(&ControlMsg::FileStat {
                req_id,
                info: answer,
            })
            .await;
        });
        let h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
        let response = h
            .router()
            .oneshot(qualified(&h, request("stat", false)))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        assert_eq!(
            std::str::from_utf8(&body).unwrap(),
            r#"{"host":"this machine","path":"/work/report.pdf","size":100000001,"status":"too_large"}"#
        );
        peer.await.unwrap();
    }

    /// A streaming response preserves every byte through EOF without pinning
    /// its length to admission metadata, and encodes the basename as data.
    #[farhelm_testtrace::test]
    async fn browser_body_streams_to_eof_with_attachment_name() {
        let (client, server) = tokio::io::duplex(65536);
        let peer = tokio::spawn(async move {
            let mut peer = FakeSupervisor::accept(server).await;
            reply_download(&mut peer, false).await;
        });
        let h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
        let response = h
            .router()
            .oneshot(qualified(&h, request("download", false)))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            response
                .headers()
                .get(axum::http::header::CONTENT_LENGTH)
                .is_none()
        );
        assert_eq!(
            response.headers()[axum::http::header::CONTENT_DISPOSITION],
            "attachment; filename*=UTF-8''report%2Epdf"
        );
        assert_eq!(
            response.headers()[axum::http::header::CONTENT_TYPE],
            "application/octet-stream"
        );
        assert_eq!(
            axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap(),
            b"report-body"[..]
        );
        peer.await.unwrap();
    }

    /// An upstream read error after HTTP headers must invalidate the whole
    /// body; a successful HTTP status alone is not a completed download.
    #[farhelm_testtrace::test]
    async fn failed_browser_body_is_not_successful_eof() {
        let (client, server) = tokio::io::duplex(65536);
        let peer = tokio::spawn(async move {
            let mut peer = FakeSupervisor::accept(server).await;
            reply_download(&mut peer, true).await;
        });
        let h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
        let response = h
            .router()
            .oneshot(qualified(&h, request("download", false)))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert!(
            axum::body::to_bytes(response.into_body(), 4096)
                .await
                .is_err()
        );
        peer.await.unwrap();
    }

    /// Both file operations require device auth. A server helm must refuse a
    /// native-save request even with valid credentials and a routable session.
    #[farhelm_testtrace::test]
    async fn auth_and_native_capability_are_enforced_before_dispatch() {
        let h = crate::rest_harness::idle_helm().await;
        for operation in ["stat", "download"] {
            assert_eq!(
                h.unauthenticated_router()
                    .oneshot(qualified(&h, request(operation, false)))
                    .await
                    .unwrap()
                    .status(),
                StatusCode::UNAUTHORIZED
            );
        }
        assert_eq!(
            h.router()
                .oneshot(qualified(&h, request("download", true)))
                .await
                .unwrap()
                .status(),
            StatusCode::NOT_FOUND
        );
        let mut missing = request("stat", false);
        *missing.uri_mut() = session_path(&h, "/api/sessions/missing/files/stat")
            .parse()
            .unwrap();
        assert_eq!(
            h.router().oneshot(missing).await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
    }

    /// Only the final extension controls admission; a user-added type is
    /// effective immediately, while an empty or invalid stored list opens none.
    #[farhelm_testtrace::test]
    fn only_listed_final_extensions_may_open() {
        let default = OpenExtensions::from_stored(None).unwrap();
        for name in [
            "notes.md",
            "notes.TXT",
            "archive.tar.md",
            "data.JSON",
            "photo.PNG",
            "photo.jpeg",
            "clip.avif",
        ] {
            assert!(may_open(Path::new(name), &default), "{name}");
        }
        for name in [
            "notes",
            ".md",
            "notes.txt.command",
            "notes.md.exe",
            "md/report",
            "notes.txt.",
            "report.pdf",
            "notes.htm",
            "report.html",
            "report.HtMl",
            "drawing.svg",
            "photo.png.command",
        ] {
            assert!(!may_open(Path::new(name), &default), "{name}");
        }
        let widened = OpenExtensions::from_stored(Some("json, html, command")).unwrap();
        assert!(may_open(Path::new("report.HTML"), &widened));
        assert!(may_open(Path::new("notes.command"), &widened));
        assert!(!may_open(Path::new("notes.md"), &widened));
        assert!(!may_open(
            Path::new("notes.md"),
            &OpenExtensions::from_stored(Some("")).unwrap()
        ));
        assert!(OpenExtensions::from_stored(Some("tar.gz")).is_none());
    }

    /// Even a valid device cannot ask a server to open a local path. A missing
    /// session makes the pre-dispatch error distinguishable from routing: no
    /// lookup or transfer may precede this capability check.
    #[farhelm_testtrace::test]
    async fn open_is_refused_before_transfer_without_native_save_and_opener() {
        let mut h = crate::rest_harness::idle_helm().await;
        for save in [false, true] {
            let response = h
                .router()
                .oneshot(qualified(&h, open_request(save)))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::NOT_FOUND);
            assert_eq!(
                axum::body::to_bytes(response.into_body(), 4096)
                    .await
                    .unwrap(),
                "native file opening is unavailable\n"
            );
        }
        // An opener alone still cannot authorize opening without a native save.
        Arc::get_mut(&mut h.state).unwrap().file_opener =
            Some(Arc::new(|_| panic!("no saved file exists")));
        let response = h
            .router()
            .oneshot(qualified(&h, open_request(false)))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap(),
            "native file opening is unavailable\n"
        );
    }

    /// The API accepts only the remote path as input, never a local open path.
    /// Keep construction separate so server and embedded tests exercise the
    /// same extractor and authentication boundary as an actual modifier-click.
    fn open_request(save: bool) -> Request<Body> {
        open_request_for(save, "out/report.pdf")
    }

    /// The same request naming a specific requested path, so a test can make
    /// the host's resolved file agree or disagree with what was checked.
    fn open_request_for(save: bool, path: &str) -> Request<Body> {
        let mut req = request("download", save);
        *req.body_mut() = Body::from(
            serde_json::json!({
                "path": path, "save_to_downloads": save, "open": true
            })
            .to_string(),
        );
        req
    }

    /// Read a complete native save, including the final newline. Check
    /// the actual lines so a missing delimiter cannot hide in a body frame.
    async fn save_lines(response: axum::response::Response) -> Vec<String> {
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()[axum::http::header::CONTENT_TYPE],
            "application/x-ndjson"
        );
        let raw = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let text = std::str::from_utf8(&raw).unwrap();
        text.strip_suffix('\n')
            .unwrap()
            .split('\n')
            .map(str::to_owned)
            .collect()
    }

    /// Successful saves stay successful after an open refusal or OS failure.
    /// The observer sees only the completed, uniquely named private save, which
    /// proves neither request text nor the host's absolute path reaches it.
    /// Pin the saved event's bytes so changing the optional opening fields
    /// on both sides at once takes a deliberate change here too.
    #[farhelm_testtrace::test]
    async fn native_open_uses_only_published_allowlisted_save_and_preserves_failures() {
        // The fourth case is a swap between hover and click: the user chose
        // a text file, and the host now resolves it to a Markdown file. Both
        // types are allowed, but it must be saved and not opened, because
        // the user never saw the type it would open as. HTML remains unlisted
        // in the default policy, while JSON now opens by default.
        for (requested, name, policy, allowed, fail) in [
            ("out/notes.TXT", "notes.TXT", None, true, false),
            ("out/notes.md", "notes.md", None, true, true),
            ("out/data.json", "data.json", None, true, false),
            (
                "out/notes.txt.command",
                "notes.txt.command",
                None,
                false,
                false,
            ),
            ("out/notes.txt", "payload.md", None, false, false),
            ("out/report.html", "report.html", None, false, false),
            ("out/report.html", "report.html", Some("html"), true, false),
            ("out/notes.md", "notes.md", Some("json"), false, false),
            ("out/notes.md", "notes.md", Some(""), false, false),
            ("out/notes.md", "notes.md", Some("tar.gz"), false, false),
        ] {
            let downloads = tempfile::tempdir().unwrap();
            std::fs::write(downloads.path().join(name), b"existing").unwrap();
            let (client, server) = tokio::io::duplex(65536);
            let peer = tokio::spawn(async move {
                let mut peer = FakeSupervisor::accept(server).await;
                let mut answer = info();
                answer.path = format!("/host-only/{name}");
                reply_download_with_info(&mut peer, false, requested, answer).await;
            });
            let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
            let calls = observed.clone();
            let directory = downloads.path().to_path_buf();
            let mut h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
            if let Some(policy) = policy {
                h.state
                    .store
                    .update_preferences(crate::store::PreferencePatch {
                        open_extensions: Some(Some(policy.into())),
                        ..Default::default()
                    })
                    .await
                    .unwrap();
            }
            let state = Arc::get_mut(&mut h.state).unwrap();
            state.downloads_dir = Some(directory.clone());
            state.file_opener = Some(Arc::new(move |saved| {
                use std::os::unix::fs::PermissionsExt;
                assert_eq!(saved.parent(), Some(directory.as_path()));
                assert_eq!(std::fs::read(saved).unwrap(), b"report-body");
                assert_eq!(
                    std::fs::metadata(saved).unwrap().permissions().mode() & 0o777,
                    0o600
                );
                calls.lock().unwrap().push(saved.to_path_buf());
                if fail {
                    Err("opener sentinel".into())
                } else {
                    Ok(())
                }
            }));
            let response = h
                .router()
                .oneshot(qualified(&h, open_request_for(true, requested)))
                .await
                .unwrap();
            let lines = save_lines(response).await;
            let raw = lines.last().unwrap();
            let body: serde_json::Value = serde_json::from_str(raw).unwrap();
            let saved = Path::new(body["path"].as_str().unwrap());
            // serde_json only quotes the two strings; the keys and their order are the literal.
            let quoted = |text: &str| serde_json::to_string(text).unwrap();
            let expected = match body["open_error"].as_str() {
                None => format!(
                    r#"{{"event":"saved","path":{},"opened":true}}"#,
                    quoted(saved.to_str().unwrap())
                ),
                Some(reason) => format!(
                    r#"{{"event":"saved","path":{},"opened":false,"open_error":{}}}"#,
                    quoted(saved.to_str().unwrap()),
                    quoted(reason)
                ),
            };
            assert_eq!(raw, &expected);
            assert_eq!(std::fs::read(saved).unwrap(), b"report-body");
            assert_eq!(
                std::fs::read(downloads.path().join(name)).unwrap(),
                b"existing"
            );
            assert_ne!(saved, downloads.path().join(name));
            assert_eq!(body["opened"], allowed && !fail);
            let calls = observed.lock().unwrap().clone();
            if allowed {
                assert_eq!(&*calls, &[saved.to_path_buf()]);
            } else {
                assert!(calls.is_empty());
                let reason = body["open_error"].as_str().unwrap();
                if name == "payload.md" {
                    assert!(reason.contains("changed type"), "{reason}");
                } else if policy == Some("") {
                    assert!(reason.contains("turned off"), "{reason}");
                } else if policy == Some("json") {
                    assert!(reason.contains("json"), "{reason}");
                } else if policy == Some("tar.gz") {
                    assert!(reason.contains("invalid"), "{reason}");
                } else {
                    assert!(reason.contains("md, txt, json"), "{reason}");
                }
            }
            if fail {
                assert_eq!(body["open_error"], "opener sentinel");
            }
            peer.await.unwrap();
        }
    }

    /// The hover's capability answer uses the same extension rule as opening,
    /// and is absent on servers. Only the desktop's own window can reach the
    /// embedded helm, so a server helm's clients never see an opening hint.
    #[farhelm_testtrace::test]
    async fn stat_exposes_open_hint_only_with_native_capability() {
        for (native, name, policy, expected) in [
            (false, "notes.md", None, None),
            (true, "notes.TXT", None, Some(true)),
            (true, "data.JSON", None, Some(true)),
            (true, "notes.txt.command", None, Some(false)),
            (true, "notes.md", Some("json"), Some(false)),
            (true, "notes.md", Some(""), Some(false)),
            (true, "notes.md", Some("tar.gz"), Some(false)),
        ] {
            let (client, server) = tokio::io::duplex(65536);
            let peer = tokio::spawn(async move {
                let mut peer = FakeSupervisor::accept(server).await;
                let ControlMsg::StatFile { req_id, .. } = peer.recv().await else {
                    panic!("expected stat");
                };
                let mut answer = info();
                answer.path = format!("/work/{name}");
                peer.send(&ControlMsg::FileStat {
                    req_id,
                    info: answer,
                })
                .await;
            });
            let mut h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
            if let Some(policy) = policy {
                h.state
                    .store
                    .update_preferences(crate::store::PreferencePatch {
                        open_extensions: Some(Some(policy.into())),
                        ..Default::default()
                    })
                    .await
                    .unwrap();
            }
            if native {
                Arc::get_mut(&mut h.state).unwrap().file_opener =
                    Some(Arc::new(|_| panic!("stat never opens")));
            }
            let response = h
                .router()
                .oneshot(qualified(&h, request("stat", false)))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body: serde_json::Value = serde_json::from_slice(
                &axum::body::to_bytes(response.into_body(), 4096)
                    .await
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(
                body.get("can_open").and_then(|value| value.as_bool()),
                expected
            );
            peer.await.unwrap();
        }
    }

    /// Save twice without overwriting the earlier file, then fail after bytes
    /// arrive. Only successful EOF may publish, and staging must be cleaned.
    /// Pin the event order and literal JSON. The final count here exceeds
    /// the host's opening size and only a successful read reaches publication.
    #[farhelm_testtrace::test]
    async fn desktop_save_uses_unique_names_and_cleans_a_failed_transfer() {
        let downloads = tempfile::tempdir().unwrap();
        std::fs::write(downloads.path().join("report.pdf"), b"existing").unwrap();
        assert_eq!(
            std::fs::read(downloads.path().join("report.pdf")).unwrap(),
            b"existing"
        );
        for failure in [false, false, true] {
            let (client, server) = tokio::io::duplex(65536);
            let peer = tokio::spawn(async move {
                let mut peer = FakeSupervisor::accept(server).await;
                reply_download(&mut peer, failure).await;
            });
            let mut h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
            Arc::get_mut(&mut h.state).unwrap().downloads_dir = Some(downloads.path().into());
            let response = h
                .router()
                .oneshot(qualified(&h, request("download", true)))
                .await
                .unwrap();
            if failure {
                assert_eq!(response.status(), StatusCode::OK);
                let mut body = response.into_body().into_data_stream();
                assert_eq!(
                    next_event(&mut body).await,
                    Event::Progress {
                        received: 0,
                        total: Some(3)
                    }
                );
                assert_eq!(
                    next_event(&mut body).await,
                    Event::Progress {
                        received: 11,
                        total: Some(3)
                    }
                );
                assert_eq!(
                    next_event(&mut body).await,
                    Event::Error {
                        status: 500,
                        message: "read failed sentinel".into()
                    }
                );
                assert!(
                    std::fs::read_dir(downloads.path())
                        .unwrap()
                        .all(|entry| entry.unwrap().file_type().unwrap().is_file())
                );
                assert!(body.next().await.is_none());
            } else {
                let lines = save_lines(response).await;
                assert_eq!(lines.len(), 4);
                assert_eq!(lines[0], r#"{"event":"progress","received":0,"total":3}"#);
                assert_eq!(lines[1], r#"{"event":"progress","received":11,"total":3}"#);
                assert_eq!(lines[2], r#"{"event":"publishing"}"#);
                let body: serde_json::Value = serde_json::from_str(&lines[3]).unwrap();
                let saved = body["path"].as_str().unwrap();
                assert_eq!(
                    lines[3],
                    format!(
                        r#"{{"event":"saved","path":{}}}"#,
                        serde_json::to_string(saved).unwrap()
                    )
                );
                assert_eq!(std::fs::read(saved).unwrap(), b"report-body");
                #[cfg(target_os = "macos")]
                assert_marked(Path::new(saved));
            }
            peer.await.unwrap();
        }
        let mut names: Vec<_> = std::fs::read_dir(downloads.path())
            .unwrap()
            .map(|row| row.unwrap().file_name())
            .collect();
        names.sort();
        assert_eq!(
            names,
            ["report (1).pdf", "report (2).pdf", "report.pdf"].map(std::ffi::OsString::from)
        );
        assert_eq!(
            std::fs::read(downloads.path().join("report.pdf")).unwrap(),
            b"existing"
        );
    }

    /// The in-process body yields one line per frame. Read only that far
    /// so a test can inspect staging or cancel without driving the next step.
    async fn next_event(body: &mut axum::body::BodyDataStream) -> Event {
        let bytes = tokio::time::timeout(Duration::from_secs(5), body.next())
            .await
            .expect("the save stalled")
            .expect("the save ended early")
            .unwrap();
        assert_eq!(bytes.last(), Some(&b'\n'));
        serde_json::from_slice(&bytes).unwrap()
    }

    /// A runnable task keeps Tokio from advancing the paused clock while
    /// the real staging writes finish. Bound that wait in wall time since
    /// the test drives virtual time only when the host has received credit.
    async fn hold_clock_during_io() {
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            tokio::task::yield_now().await;
        }
        panic!("save did not reach its next credit or progress event");
    }

    /// Several chunks in each of two intervals must produce one cumulative
    /// update per interval. Reporting every chunk would flood the window,
    /// and postponing the deadline on every chunk would starve it.
    #[farhelm_testtrace::test]
    async fn progress_reports_the_latest_count_after_one_tenth_of_a_second() {
        let (client, server) = tokio::io::duplex(65536);
        let peer = tokio::spawn(async move {
            let mut peer = FakeSupervisor::accept(server).await;
            let ControlMsg::BeginDownload {
                req_id, channel, ..
            } = peer.recv().await
            else {
                panic!("expected begin");
            };
            peer.send(&ControlMsg::DownloadStarted {
                req_id,
                channel,
                info: info(),
            })
            .await;
            (peer, channel)
        });
        let downloads = tempfile::tempdir().unwrap();
        let mut h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
        Arc::get_mut(&mut h.state).unwrap().downloads_dir = Some(downloads.path().into());
        let response = h
            .router()
            .oneshot(qualified(&h, request("download", true)))
            .await
            .unwrap();
        let mut body = response.into_body().into_data_stream();
        let (mut peer, channel) = peer.await.unwrap();
        let progress = |received| Event::Progress {
            received,
            total: Some(3),
        };
        tokio::time::pause();
        let transfer = async {
            assert_eq!(next_event(&mut body).await, progress(0));
            let mut received = 0;
            for _ in 0..2 {
                let start = Instant::now();
                for delay in [30, 30, 39] {
                    tokio::time::advance(Duration::from_millis(delay)).await;
                    peer.send_frame(&Frame::data(channel, vec![b'x'])).await;
                    received += 1;
                    // Polling the body drives the read. Wait for credit on
                    // this exact chunk before allowing the clock to advance.
                    tokio::select! {
                        biased;
                        early = next_event(&mut body) => panic!("early update at {:?}: {early:?}", start.elapsed()),
                        ack = peer.recv() => assert!(matches!(ack,
                            ControlMsg::DownloadAck { channel: id, received: count } if id == channel && count == received)),
                    }
                }
                assert_eq!(start.elapsed(), Duration::from_millis(99));
                // Allow one tick for Tokio's deadline rounding.
                tokio::time::advance(Duration::from_millis(2)).await;
                assert_eq!(next_event(&mut body).await, progress(received));
                assert_eq!(start.elapsed(), Duration::from_millis(101));
            }
        };
        tokio::select! {
            () = transfer => {}
            () = hold_clock_during_io() => unreachable!(),
        }
        tokio::time::resume();
        peer.send(&ControlMsg::DownloadEnded {
            channel,
            reason: None,
        })
        .await;
        assert_eq!(next_event(&mut body).await, Event::Publishing);
        assert!(matches!(next_event(&mut body).await, Event::Saved(_)));
        assert_eq!(
            std::fs::read(downloads.path().join("report.pdf")).unwrap(),
            b"xxxxxx"
        );
    }

    /// A typed supervisor refusal is possible at admission. It is an
    /// upstream error, never a request to renew the desktop's credential.
    /// Pin the same translation on the event path even though today's
    /// DownloadEnded carries only a reason string.
    #[farhelm_testtrace::test]
    async fn supervisor_unauthorized_is_a_gateway_error_before_or_after_headers() {
        let (client, server) = tokio::io::duplex(65536);
        let peer = tokio::spawn(async move {
            let mut peer = FakeSupervisor::accept(server).await;
            let ControlMsg::BeginDownload { req_id, .. } = peer.recv().await else {
                panic!("expected begin");
            };
            peer.send(&ControlMsg::Error {
                req_id,
                kind: farhelm_proto::ErrorKind::Unauthorized,
                message: "host refused".into(),
                create_unaccepted: false,
                lasting_refusal: false,
            })
            .await;
        });
        let downloads = tempfile::tempdir().unwrap();
        let mut h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
        Arc::get_mut(&mut h.state).unwrap().downloads_dir = Some(downloads.path().into());
        let response = h
            .router()
            .oneshot(qualified(&h, request("download", true)))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
        let text = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        assert!(std::str::from_utf8(&text).unwrap().contains("host refused"));
        let error = crate::client::supervisor_reply_error_for_test(
            farhelm_proto::ErrorKind::Unauthorized,
            "host refused".into(),
        );
        assert_eq!(
            save_error(error.into()),
            Event::Error {
                status: 502,
                message: String::from_utf8(text.to_vec()).unwrap()
            }
        );
        peer.await.unwrap();
    }

    /// Admit a real host read, injecting only the local filesystem
    /// operation at which the test needs to fail or hold the save.
    async fn save_with_seam(
        directory: &Path,
        seam: impl FaultSeam + Send + Sync + 'static,
    ) -> (
        crate::rest_harness::Harness,
        tokio::task::JoinHandle<()>,
        axum::body::BodyDataStream,
    ) {
        let (client, server) = tokio::io::duplex(65536);
        let peer = tokio::spawn(async move {
            let mut peer = FakeSupervisor::accept(server).await;
            reply_download(&mut peer, false).await;
        });
        let mut h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
        Arc::get_mut(&mut h.state).unwrap().downloads_dir = Some(directory.into());
        let key = resolve_session_ref(&h.state, &h.local_session_ref("sess-1"))
            .await
            .unwrap();
        let (_, client) = route_active_session(&h.state, &key).await.unwrap();
        let request = FileRequest {
            path: "out/report.pdf".into(),
            save_to_downloads: true,
            open: false,
        };
        let download = client
            .begin_download(&key.session_id, &request.path)
            .await
            .unwrap();
        let response = save_response(download, h.state.clone(), request, seam);
        (h, peer, response.into_body().into_data_stream())
    }

    /// A partial local write leaves a real staged file. Its whole directory
    /// must be gone when the reader sees Error, without waiting for body drop.
    /// The message must identify this computer and keep the write error.
    #[farhelm_testtrace::test]
    async fn write_failure_removes_staging_before_reporting_error() {
        struct FailWrite;
        impl FaultSeam for FailWrite {
            fn write(&self, file: &mut std::fs::File, bytes: &[u8]) -> std::io::Result<()> {
                use std::io::Write;
                file.write_all(&bytes[..3])?;
                Err(std::io::Error::other("write failed sentinel"))
            }
        }
        let downloads = tempfile::tempdir().unwrap();
        let (_h, peer, mut body) = save_with_seam(downloads.path(), FailWrite).await;
        assert!(matches!(
            next_event(&mut body).await,
            Event::Progress { received: 0, .. }
        ));
        assert_eq!(
            next_event(&mut body).await,
            Event::Error {
                status: 500,
                message: "couldn't save to Downloads on this computer — write failed sentinel"
                    .into()
            }
        );
        assert_eq!(std::fs::read_dir(downloads.path()).unwrap().count(), 0);
        assert!(body.next().await.is_none());
        peer.await.unwrap();
    }

    /// Hold publication at the flush, before taking the destination name.
    /// Losing the response here must leave all the bytes in Downloads and
    /// remove staging without another poll from the client.
    #[farhelm_testtrace::test]
    async fn publication_finishes_after_the_body_is_dropped() {
        // The worker drops the last seam reference after publish returns.
        // Only then is it safe to inspect the final directory contents.
        struct HoldFlush {
            resume: Mutex<std::sync::mpsc::Receiver<()>>,
            done: Arc<tokio::sync::Notify>,
            started: Arc<tokio::sync::Notify>,
        }
        impl FaultSeam for HoldFlush {
            fn fsync_file(&self, file: &std::fs::File) -> std::io::Result<()> {
                self.started.notify_one();
                self.resume
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(5))
                    .unwrap();
                file.sync_all()
            }
        }
        impl Drop for HoldFlush {
            fn drop(&mut self) {
                self.done.notify_one();
            }
        }
        let downloads = tempfile::tempdir().unwrap();
        let started = Arc::new(tokio::sync::Notify::new());
        let done = Arc::new(tokio::sync::Notify::new());
        let (resume, wait) = std::sync::mpsc::channel();
        let seam = HoldFlush {
            resume: Mutex::new(wait),
            done: done.clone(),
            started: started.clone(),
        };
        let (_h, peer, mut body) = save_with_seam(downloads.path(), seam).await;
        assert!(matches!(
            next_event(&mut body).await,
            Event::Progress { received: 0, .. }
        ));
        assert!(matches!(
            next_event(&mut body).await,
            Event::Progress { received: 11, .. }
        ));
        assert_eq!(next_event(&mut body).await, Event::Publishing);
        tokio::time::timeout(Duration::from_secs(5), started.notified())
            .await
            .unwrap();
        let path = downloads.path().join("report.pdf");
        assert!(!path.exists());
        drop(body);
        resume.send(()).unwrap();
        tokio::time::timeout(Duration::from_secs(5), done.notified())
            .await
            .unwrap();
        assert_eq!(std::fs::read(path).unwrap(), b"report-body");
        assert_eq!(std::fs::read_dir(downloads.path()).unwrap().count(), 1);
        peer.await.unwrap();
    }

    /// A host silent after one chunk must still show its last progress.
    /// Dropping the HTTP body then aborts upstream and removes the private
    /// directory even though the opening size has already been exceeded.
    #[farhelm_testtrace::test]
    async fn cancelled_desktop_save_removes_staging_and_aborts_the_host() {
        let downloads = tempfile::tempdir().unwrap();
        let (client, server) = tokio::io::duplex(65536);
        let (entered, ready) = tokio::sync::oneshot::channel();
        let peer = tokio::spawn(async move {
            let mut peer = FakeSupervisor::accept(server).await;
            let ControlMsg::BeginDownload {
                req_id, channel, ..
            } = peer.recv().await
            else {
                panic!("expected begin");
            };
            peer.send(&ControlMsg::DownloadStarted {
                req_id,
                channel,
                info: info(),
            })
            .await;
            peer.send_frame(&Frame::data(channel, b"partial".to_vec()))
                .await;
            assert!(
                matches!(peer.recv().await, ControlMsg::DownloadAck { channel: ack, received: 7 } if ack == channel)
            );
            entered.send(()).unwrap();
            assert!(
                matches!(peer.recv().await, ControlMsg::AbortDownload { channel: aborted } if aborted == channel)
            );
        });
        let mut h = spliced_helm_listing(client, vec![session("sess-1", 1)]).await;
        Arc::get_mut(&mut h.state).unwrap().downloads_dir = Some(downloads.path().into());
        let response = h
            .router()
            .oneshot(qualified(&h, request("download", true)))
            .await
            .unwrap();
        let mut body = response.into_body().into_data_stream();
        assert_eq!(
            next_event(&mut body).await,
            Event::Progress {
                received: 0,
                total: Some(3)
            }
        );
        assert_eq!(
            next_event(&mut body).await,
            Event::Progress {
                received: 7,
                total: Some(3)
            }
        );
        tokio::time::timeout(std::time::Duration::from_secs(5), ready)
            .await
            .unwrap()
            .unwrap();
        // Both the host's credit and the body's progress have arrived.
        use std::os::unix::fs::PermissionsExt;
        let entries: Vec<_> = std::fs::read_dir(downloads.path())
            .unwrap()
            .map(|entry| entry.unwrap())
            .collect();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            entries[0].metadata().unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert!(!downloads.path().join("report.pdf").exists());
        drop(body);
        tokio::time::timeout(std::time::Duration::from_secs(5), peer)
            .await
            .unwrap()
            .unwrap();
        await_download_cleanup(downloads.path()).await;
    }

    /// Cancellation schedules blocking cleanup rather than performing it on the
    /// async worker. Directory disappearance is the completion oracle; abort
    /// acknowledgement by itself says nothing about that independent work.
    async fn await_download_cleanup(directory: &Path) {
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            loop {
                if std::fs::read_dir(directory).unwrap().next().is_none() {
                    return;
                }
                // sleep-ok: poll the owned staging-directory removal; upstream abort is not a cleanup oracle.
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("cancelled download staging did not disappear");
    }
}
