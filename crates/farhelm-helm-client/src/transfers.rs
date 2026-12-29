//! Plain-HTTP file transfers to the helm: the hover check of a file path a session printed (stat), saving that file
//! into the user's Downloads (download), reading a small file's contents into memory for the clipboard (download
//! bytes), and attaching a local file or pasted bytes to a session (upload).
//!
//! NOTE: None of this travels on the UI channel. Downloads and uploads are bulk data, which R-NBRS5 keeps off it: each
//! transfer is its own HTTP request, so a large upload never delays a click, and a failed transfer is that transfer's
//! own outcome, which the user retries. Stat is small, and the channel could carry it, but a channel command cannot be
//! cancelled on its own. A hover check sent there would keep running after the pointer left the link, counting against
//! the channel's watchdog all the while, and leaving cancels the check. As an HTTP request it is cancelled by dropping
//! its [`Transfer`] (R-JZJ55).
//!
//! Every request goes to the loopback [`HelmEndpoint`] the UI channel uses, with the device credential as a bearer
//! token. Saving and opening happen in the helm: the desktop app hands its embedded helm the Downloads directory and a
//! file opener, so a download here receives progress and the outcome (R-ESSR9), and none of the file's bytes pass
//! through this client. Two kinds of transfer do carry file bytes here. A download of bytes asks the same route to relay
//! the file instead of saving it, and stops reading at the caller's cap, so that copying a file into the clipboard
//! never touches Downloads. An upload's file is read from disk and streamed on this crate's runtime, because the GUI
//! may neither block nor start threads.
//!
//! [`Transfers`] is the GUI's handle. Each call returns a [`Transfer`], a future any executor can poll. Dropping it
//! abandons the request and closes its connection, and the helm then ends the transfer on its side: an unfinished
//! upload is aborted and an unfinished save is removed. A transfer dropped after its request went out whole may still
//! complete on the helm's side, though. An upload may be published: R-EH4TX says cancelling during final publication
//! can leave a complete attachment with no path acknowledged, so the GUI must treat a dropped upload's outcome as
//! unknown, not as undone. For a download, too, the GUI can miss a saved file (R-ESSR9).
//!
//! There are no deadlines here, and nothing ties a transfer to the UI channel's reset: the channel's watchdog is the
//! only per-request deadline the GUI has (R-5SWCC), and a download has no progress timer (R-PRFPG). A transfer to a
//! stalled host stays pending until the GUI drops it, so abandoning one (when the pointer leaves, a terminal closes, or
//! the channel resets) is the GUI's call. A save into Downloads outlives its terminal there (R-9XT34), so Cancel, a reset
//! or Quit can abandon one.
//!
//! Configuration bundles ([`Transfers::export_config`], [`Transfers::inspect_config_import`],
//! [`Transfers::import_config`]) ride the same plain HTTP for the same reason: a bundle is bulk data, up to
//! [`MAX_BUNDLE_BYTES`]. Unlike a download, an export's bytes do pass through this process: the helm answers the bundle
//! itself, and this client writes it to the path the user picked, privately and atomically (R-BX66A).
//!
//! [`TransferError`] keeps apart the facts the GUI's wording needs: the helm answered with a refusal, the request never
//! reached the helm, the answer was lost, or a file copy's body ended early after a success status.
//! For an upload, [`TransferError::upload_outcome`] turns those into the distinction R-632BV requires every failure to
//! state: definitely not published, or publication unknown.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::task::{Context, Poll};

use farhelm_proto::file_transfers::{
    DownloadProgressEvent, DownloadReply, FileRequest, UploadReply,
};
use farhelm_proto::gui_api::config_bundle::{
    ConfigBundleInspection, ConfigImportResult, ExportConfigRequest, MAX_BUNDLE_BYTES,
};
use farhelm_proto::ui_channel::ApiPath;
use futures_util::Stream;
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::io::AsyncReadExt;
use tokio::sync::{mpsc, oneshot, watch};

use crate::ws::HelmEndpoint;

/// How much of an upload is read from disk at a time. The helm rechunks the body for the supervisor anyway, so this
/// only bounds the memory one upload holds here.
const UPLOAD_READ_BYTES: usize = 64 * 1024;

/// The limit on one JSON answer or refusal. Each event in a save has its own limit since the number of progress
/// reports depends on how long the transfer takes.
const ANSWER_MAX_BYTES: usize = 4 * 1024 * 1024;

/// What the GUI shows for a refused credential. The helm's 401 body is a JSON object meant for code, not words for a
/// person, so it is replaced; [`TransferError::Refused`] keeps the 401 status for the GUI to branch on.
const CREDENTIAL_REFUSED: &str = "the helm did not accept this app's credential";

// ---------------------------------------------------------------------------
// What the GUI sees
// ---------------------------------------------------------------------------

/// The helm's answer to a hover check, as the helm itself writes it (the wire type is shared, see "The routes' wire
/// shapes" below). A refusal such as a folder or an oversized file is data here, not a [`TransferError`]: the request
/// succeeded and the host said no.
pub use farhelm_proto::file_transfers::FileStat;

/// The most recent byte count, initially zero with no known total. The host measured the size when it opened
/// the file, so even reaching or passing that size does not tell the GUI when to stop offering cancellation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DownloadProgress {
    pub received: u64,
    pub total: Option<u64>,
    /// The whole file arrived and the helm is putting it in place. The save can still fail (R-ESSR9).
    pub publishing: bool,
}

/// A save's progress, sampled independently of the future that owns the request. A slow or absent reader
/// never queues updates or holds up the transfer.
#[derive(Debug)]
pub struct DownloadProgressUpdates(watch::Receiver<DownloadProgress>);

impl DownloadProgressUpdates {
    /// Read the current state, even if the transfer has since ended. Only the transfer reports its outcome.
    pub fn latest(&self) -> DownloadProgress {
        *self.0.borrow()
    }
}

/// The writer held by the HTTP request, or by a GUI test standing in for the helm.
#[derive(Debug)]
pub struct DownloadProgressSender(watch::Sender<DownloadProgress>);

impl DownloadProgressSender {
    /// Replace the previous count, even if the GUI hasn't seen it yet.
    pub fn update(&self, received: u64, total: Option<u64>) {
        self.0.send_modify(|progress| {
            progress.received = received;
            progress.total = total;
        });
    }

    /// End the offer to cancel while keeping the final byte count.
    pub fn publishing(&self) {
        self.0.send_modify(|progress| progress.publishing = true);
    }
}

/// A completed save into Downloads: where the file is, and what came of the request to open it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedDownload {
    /// The saved file's local path, under a no-clobber name (`report (1).pdf`) when the plain one was taken.
    pub path: String,
    pub open: OpenOutcome,
}

/// Opening never turns a save into a failure: the helm has already published the file when it decides this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenOutcome {
    /// The download did not ask to open the file.
    NotAsked,
    Opened,
    /// The helm refused to open it or the opener failed, in the helm's words (the type is not on the list, say).
    NotOpened(String),
}

/// Why a transfer did not produce its answer. The variants are facts about how far the request got, which is what
/// decides an upload's [`UploadOutcome`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TransferError {
    /// A save can report a refusal in the stream itself (R-ESSR9). Use that event's status and message as given.
    /// For an HTTP error status, `message` is the trimmed body, empty when absent or lost after the status. For a
    /// 401 (a refused credential) it is a fixed sentence instead, since that body is JSON for code.
    #[error("the helm refused with HTTP {status}: {message}")]
    Refused { status: u16, message: String },
    /// The helm answered an upload with an error status and marked it as definitely not published
    /// ([`farhelm_proto::http::UPLOAD_OUTCOME_HEADER`]). Like [`TransferError::Refused`] otherwise. Its own variant
    /// because the mark belongs to uploads alone, and it is what makes a 5xx a definite failure.
    #[error("the helm refused with HTTP {status}: {message}")]
    UnpublishedUpload { status: u16, message: String },
    /// The request never reached the helm: nothing was listening, or it could not be built. The latter includes a
    /// configuration file or an export's destination whose path is not valid UTF-8, refused before any I/O (R-039HR).
    #[error("the request did not reach the helm: {0}")]
    NotSent(String),
    /// The request went out and no complete answer came back: the connection died, or this crate's runtime stopped.
    #[error("the connection to the helm was lost: {0}")]
    Lost(String),
    /// A file copy got a success status but no complete file. A read on the host may have failed. Keep the HTTP
    /// cause for the log, since it can't say which end of the relay failed.
    #[error("the file could not be read to the end: {0}")]
    BodyCutShort(String),
    /// The helm answered success with a body that is not the route's answer.
    #[error("the helm's answer could not be read: {0}")]
    BadReply(String),
    /// A download of bytes ([`Transfers::download_bytes`]) found the file longer than the caller's cap, and stopped
    /// reading there. Kept apart from [`TransferError::BadReply`] because nothing is broken: the file is simply too
    /// big for what the caller wants it for, and the GUI says so in those words. A configuration file to inspect or
    /// import that is over [`MAX_BUNDLE_BYTES`] ends the same way, before any of it is sent.
    #[error("the file is larger than {max_bytes} bytes")]
    TooLarge { max_bytes: usize },
    /// An upload's local file could not be opened or read, or changed size while it was read. Its bytes never all
    /// reached the helm. A configuration file to inspect or import ends the same way.
    #[error("the file could not be read: {0}")]
    File(String),
    /// A configuration export arrived whole but saving it failed or could not be confirmed (R-BX66A).
    /// Kept apart from [`TransferError::File`] so that a full disk or a read-only folder isn't blamed on reading.
    #[error("the file could not be saved: {0}")]
    NotSaved(String),
}

/// What a failed upload says about the attachment, as R-632BV requires every failure to state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadOutcome {
    NotPublished,
    Unknown,
}

impl TransferError {
    /// Whether an upload that failed this way may still have published its attachment on the host.
    ///
    /// The helm publishes only after the whole body arrived and the supervisor committed it, so a request that never
    /// arrived or whose body was cut short ([`TransferError::NotSent`], [`TransferError::File`]) published nothing. A
    /// lost answer or an unreadable success may follow a publication. A 4xx is the helm refusing the request itself
    /// (no session, no `Content-Length`, a size the supervisor rejected at commit), so nothing was published. A 5xx is
    /// not safe to read that way: the helm also answers 5xx when its connection to the supervisor dies during the
    /// commit, when the file may already be published. When the helm does know, it marks the answer
    /// ([`TransferError::UnpublishedUpload`]), and then the status doesn't matter. Any other status is not one the helm
    /// sends, so it is unknown.
    ///
    /// Errors specific to file copies and configuration transfers read as unknown, the conservative answer.
    pub fn upload_outcome(&self) -> UploadOutcome {
        match self {
            TransferError::NotSent(_)
            | TransferError::File(_)
            | TransferError::UnpublishedUpload { .. } => UploadOutcome::NotPublished,
            TransferError::Refused { status, .. } if (400..500).contains(status) => {
                UploadOutcome::NotPublished
            }
            TransferError::Refused { .. }
            | TransferError::Lost(_)
            | TransferError::BodyCutShort(_)
            | TransferError::BadReply(_)
            | TransferError::TooLarge { .. }
            | TransferError::NotSaved(_) => UploadOutcome::Unknown,
        }
    }
}

/// The GUI's handle on file transfers. Clones share one HTTP client and its connection pool. Get one from
/// [`crate::HelmConnection::transfers`], or from `fake::transfers::FakeTransfers` in GUI tests.
///
/// The GUI owns abandonment: a transfer runs until it is answered or its [`Transfer`] is dropped, with no deadline
/// and no tie to the UI channel, so a GUI that resets after a broken channel drops the transfers it no longer wants
/// (see the module docs).
#[derive(Clone)]
pub struct Transfers {
    requests: mpsc::UnboundedSender<Request>,
}

impl Transfers {
    /// Check `path` as `session`'s host resolves it (against the session's working directory and home), moving no
    /// bytes. `session` is the session's served id, as the sessions collection keys it.
    pub fn stat(&self, session: &str, path: &str) -> Transfer<FileStat> {
        self.send(|reply| Request::Stat {
            session: session.to_owned(),
            path: path.to_owned(),
            reply,
        })
    }

    /// Save `path` from `session`'s host into Downloads, and with `open` also open the saved file with its default
    /// app. The host reopens the file, so this does not rely on an earlier [`Transfers::stat`]. The helm refuses `open`
    /// unless it has a native opener, which only the desktop app's helm has.
    ///
    /// Dropping the transfer abandons the save. Dropping just its progress updates has no effect.
    pub fn download(
        &self,
        session: &str,
        path: &str,
        open: bool,
    ) -> (Transfer<SavedDownload>, DownloadProgressUpdates) {
        let (progress, updates) = watch::channel(DownloadProgress::default());
        let transfer = self.send(|reply| Request::Download {
            session: session.to_owned(),
            path: path.to_owned(),
            open,
            progress: DownloadProgressSender(progress),
            reply,
        });
        (transfer, DownloadProgressUpdates(updates))
    }

    /// Read `path` from `session`'s host into memory, as long as it is at most `max_bytes` long, for a caller that
    /// wants the contents themselves (copying a file into the clipboard) rather than a file in Downloads.
    ///
    /// It is the download route asked to relay instead of save, so the host reopens and checks the file as it does
    /// for a save, and its own download limit still applies. The cap is enforced on the stream as it arrives: reading
    /// stops, and the connection is dropped, at the first chunk that would pass `max_bytes`, which ends the transfer
    /// with [`TransferError::TooLarge`] having held no more than `max_bytes` here. The helm promises no length up front
    /// (the file may change while it is read), so the cap cannot be checked before reading. A host read that fails
    /// after the helm sent its headers ends the body early and comes back as [`TransferError::BodyCutShort`].
    pub fn download_bytes(&self, session: &str, path: &str, max_bytes: usize) -> Transfer<Vec<u8>> {
        self.send(|reply| Request::DownloadBytes {
            session: session.to_owned(),
            path: path.to_owned(),
            max_bytes,
            reply,
        })
    }

    /// Attach the local file `file` to `session`, proposing `filename` as its name on the host (the supervisor
    /// sanitizes it, and an empty proposal gets a generated name). Answers the attachment's absolute host path. The
    /// file is read as it is sent; see [`TransferError::File`] for one that changes meanwhile.
    pub fn upload(&self, session: &str, file: PathBuf, filename: &str) -> Transfer<String> {
        self.upload_from(session, UploadSource::File(file), filename)
    }

    /// Attach `bytes` to `session`, as [`Transfers::upload`] does a file, with the same outcome rules and the same
    /// cancellation: dropping the transfer mid-body stops the body short. For data that exists only in memory, such as
    /// a pasted image, which the GUI cannot write to a file of its own.
    pub fn upload_bytes(&self, session: &str, bytes: Vec<u8>, filename: &str) -> Transfer<String> {
        self.upload_from(session, UploadSource::Bytes(bytes), filename)
    }

    fn upload_from(&self, session: &str, source: UploadSource, filename: &str) -> Transfer<String> {
        self.send(|reply| Request::Upload {
            session: session.to_owned(),
            source,
            filename: filename.to_owned(),
            reply,
        })
    }

    /// Export this helm's configuration to `destination`. The two opt-ins are independent. Credentials travel
    /// unencrypted. SSH host outbound tunnels let those hosts reach services on the importing machine.
    ///
    /// The file appears whole or not at all: the bundle is read into memory (at most [`MAX_BUNDLE_BYTES`]), written
    /// to a new mode-0600 file beside `destination`, synced, and renamed over it. An answer that ends early, a refused
    /// export or a failed write leaves `destination` as it was. R-BX66A covers uncertain renames and what can
    /// remain after cleanup, including [`cleanup_partial_exports`] on quit. A path that is not valid UTF-8 is
    /// refused before anything is sent (R-039HR).
    pub fn export_config(
        &self,
        include_credentials: bool,
        include_ssh_host_tunnels: bool,
        destination: PathBuf,
    ) -> Transfer<()> {
        self.send(|reply| Request::ExportConfig {
            request: ExportConfigRequest {
                include_credentials,
                include_ssh_host_tunnels,
            },
            destination,
            reply,
        })
    }

    /// Ask the helm what importing the configuration file `file` would do: what it holds, its digest, the version it
    /// came from, and what would refuse importing it now. Changes nothing anywhere.
    ///
    /// The file is streamed to the helm as it is read, refused here when it is over [`MAX_BUNDLE_BYTES`] or its path
    /// is not valid UTF-8. The answer's `bundle_sha256` is what [`Transfers::import_config`] must send back, so the
    /// import applies only the file the user saw summarized (R-D49ES).
    pub fn inspect_config_import(&self, file: PathBuf) -> Transfer<ConfigBundleInspection> {
        self.send(|reply| Request::InspectConfigImport { file, reply })
    }

    /// Replace this helm's configuration with the file `file`, which must still have the digest `expected_sha256`
    /// that its inspection reported; with `allow_version_mismatch`, also when it came from another Farhelm version.
    ///
    /// The file is sent as [`Transfers::inspect_config_import`] sends it. The helm imports only once the whole body
    /// arrived, so [`TransferError::NotSent`], [`TransferError::File`], [`TransferError::TooLarge`] and a refusal mean
    /// nothing was imported; a lost answer means the outcome is unknown, and dropping the transfer after the body went
    /// out whole does not stop the import.
    pub fn import_config(
        &self,
        file: PathBuf,
        expected_sha256: &str,
        allow_version_mismatch: bool,
    ) -> Transfer<ConfigImportResult> {
        self.send(|reply| Request::ImportConfig {
            file,
            expected_sha256: expected_sha256.to_owned(),
            allow_version_mismatch,
            reply,
        })
    }

    fn send<T>(&self, request: impl FnOnce(Reply<T>) -> Request) -> Transfer<T> {
        let (reply, answer) = oneshot::channel();
        // If the serving task is gone, the request drops with its reply and the future answers `Lost`.
        let _ = self.requests.send(request(reply));
        Transfer { answer }
    }
}

/// One transfer's answer. Runtime-agnostic; dropping it abandons the transfer (see the module docs).
#[derive(Debug)]
pub struct Transfer<T> {
    answer: oneshot::Receiver<Result<T, TransferError>>,
}

impl<T> Future for Transfer<T> {
    type Output = Result<T, TransferError>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.answer).poll(cx).map(|answer| {
            answer.unwrap_or_else(|_| {
                Err(TransferError::Lost(
                    "the helm client stopped before answering".into(),
                ))
            })
        })
    }
}

/// Where an upload's bytes come from.
#[derive(Clone, PartialEq, Eq)]
pub enum UploadSource {
    /// A local file, streamed from disk as the request goes out.
    File(PathBuf),
    /// Bytes already in memory, streamed in chunks the same way.
    Bytes(Vec<u8>),
}

impl std::fmt::Debug for UploadSource {
    /// Prints a byte count rather than the bytes, so a failing assertion on a pasted image stays readable.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UploadSource::File(path) => f.debug_tuple("File").field(path).finish(),
            UploadSource::Bytes(bytes) => f
                .debug_tuple("Bytes")
                .field(&format_args!("{} bytes", bytes.len()))
                .finish(),
        }
    }
}

// ---------------------------------------------------------------------------
// Serving requests
// ---------------------------------------------------------------------------

pub(crate) type Reply<T> = oneshot::Sender<Result<T, TransferError>>;

/// A transfer as the GUI asked for it. The fake receives these directly; the real side serves them over HTTP.
pub(crate) enum Request {
    Stat {
        session: String,
        path: String,
        reply: Reply<FileStat>,
    },
    Download {
        session: String,
        path: String,
        open: bool,
        progress: DownloadProgressSender,
        reply: Reply<SavedDownload>,
    },
    DownloadBytes {
        session: String,
        path: String,
        max_bytes: usize,
        reply: Reply<Vec<u8>>,
    },
    Upload {
        session: String,
        source: UploadSource,
        filename: String,
        reply: Reply<String>,
    },
    ExportConfig {
        request: ExportConfigRequest,
        destination: PathBuf,
        reply: Reply<()>,
    },
    InspectConfigImport {
        file: PathBuf,
        reply: Reply<ConfigBundleInspection>,
    },
    ImportConfig {
        file: PathBuf,
        expected_sha256: String,
        allow_version_mismatch: bool,
        reply: Reply<ConfigImportResult>,
    },
}

/// A handle and the receiver its requests arrive on.
pub(crate) fn request_channel() -> (Transfers, mpsc::UnboundedReceiver<Request>) {
    let (requests, received) = mpsc::unbounded_channel();
    (Transfers { requests }, received)
}

/// Serve transfers to `endpoint` on the current tokio runtime, until every [`Transfers`] clone is dropped. Panics
/// outside a runtime.
pub(crate) fn spawn(endpoint: HelmEndpoint) -> Transfers {
    let (transfers, requests) = request_channel();
    tokio::spawn(serve(endpoint, requests));
    transfers
}

/// Hand each request its own task, so a long upload never holds up a hover check behind it.
async fn serve(endpoint: HelmEndpoint, mut requests: mpsc::UnboundedReceiver<Request>) {
    // The helm is always loopback, so a system proxy setting must not catch these requests, and a redirect would only
    // ever lead away from it. Building can fail on a machine without CA certificates (see reqwest's entry in the
    // workspace manifest), even for plain HTTP; then every transfer says so instead of the app failing to start.
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|error| {
            TransferError::NotSent(format!("could not set up HTTP: {}", cause(error)))
        });
    while let Some(request) = requests.recv().await {
        tokio::spawn(run(client.clone(), endpoint.clone(), request));
    }
}

/// Run one transfer to its answer, or stop it as soon as the GUI drops its [`Transfer`].
async fn run(
    client: Result<reqwest::Client, TransferError>,
    endpoint: HelmEndpoint,
    request: Request,
) {
    match request {
        Request::Stat {
            session,
            path,
            reply,
        } => {
            let body = FileRequest {
                path,
                save_to_downloads: false,
                open: false,
            };
            let segments = ["sessions", session.as_str(), "files", "stat"];
            finish(reply, async {
                post_json(&client?, &endpoint, &segments, &body).await
            })
            .await;
        }
        Request::Download {
            session,
            path,
            open,
            progress,
            reply,
        } => {
            // The GUI is a desktop app: it always asks for the helm's native save, never an octet body to save itself.
            let body = FileRequest {
                path,
                save_to_downloads: true,
                open,
            };
            let segments = ["sessions", session.as_str(), "files", "download"];
            finish(reply, async {
                let response = post_json_request(&client?, &endpoint, &segments, &body).await?;
                read_save(check_status(response).await?, progress).await
            })
            .await;
        }
        Request::DownloadBytes {
            session,
            path,
            max_bytes,
            reply,
        } => {
            // No save and no open: the helm then relays the file's bytes as the answer's body.
            let body = FileRequest {
                path,
                save_to_downloads: false,
                open: false,
            };
            let segments = ["sessions", session.as_str(), "files", "download"];
            finish(reply, async {
                let response = post_json_request(&client?, &endpoint, &segments, &body).await?;
                let response = check_status(response).await?;
                read_capped(response, max_bytes, || TransferError::TooLarge {
                    max_bytes,
                })
                .await
                // Only here has a successful answer already started relaying the host's file. Losing its body
                // can mean the host stopped sending, even with the helm still running (R-2G1PC, R-R73TB).
                .map_err(|error| match error {
                    TransferError::Lost(cause) => TransferError::BodyCutShort(cause),
                    other => other,
                })
            })
            .await;
        }
        Request::Upload {
            session,
            source,
            filename,
            reply,
        } => {
            finish(reply, async {
                upload(&client?, &endpoint, &session, source, &filename).await
            })
            .await;
        }
        Request::ExportConfig {
            request,
            destination,
            reply,
        } => {
            finish(reply, async {
                export_config(&client?, &endpoint, request, &destination).await
            })
            .await;
        }
        Request::InspectConfigImport { file, reply } => {
            finish(reply, async {
                let path = ApiPath::api(&["config", "import", "inspect"]).map_err(invalid_path)?;
                post_bundle(&client?, &endpoint, &path, &file).await
            })
            .await;
        }
        Request::ImportConfig {
            file,
            expected_sha256,
            allow_version_mismatch,
            reply,
        } => {
            finish(reply, async {
                let allow = if allow_version_mismatch {
                    "true"
                } else {
                    "false"
                };
                let path = ApiPath::api(&["config", "import"])
                    .and_then(|path| {
                        path.with_query(&[
                            ("expected_sha256", expected_sha256.as_str()),
                            ("allow_version_mismatch", allow),
                        ])
                    })
                    .map_err(invalid_path)?;
                post_bundle(&client?, &endpoint, &path, &file).await
            })
            .await;
        }
    }
}

/// Answer `reply` with `work`'s result, or drop `work` (and with it the request's connection) once nobody waits.
async fn finish<T>(mut reply: Reply<T>, work: impl Future<Output = Result<T, TransferError>>) {
    let result = tokio::select! {
        result = work => Some(result),
        () = reply.closed() => None,
    };
    if let Some(result) = result {
        let _ = reply.send(result);
    }
}

// ---------------------------------------------------------------------------
// The routes' wire shapes
// ---------------------------------------------------------------------------
//
// NOTE: The bodies are `farhelm_proto::file_transfers` types, the same ones the helm encodes and decodes, so neither
// side restates the other's. Their literal JSON is pinned in that module and again here, by the stub server's answers
// and the exact request bytes; the real-helm test (`tests/real_helm.rs`) checks the helm decodes the request before it
// refuses. What stays local is the GUI's reading of an answer: a save becomes a [`SavedDownload`] with an
// [`OpenOutcome`], and an upload answer without a path is refused.

/// A save answer read for the GUI: `opened` is present only when the request asked to open, and `open_error` only when
/// that open failed.
impl From<DownloadReply> for SavedDownload {
    fn from(reply: DownloadReply) -> SavedDownload {
        let open = match reply.opened {
            None => OpenOutcome::NotAsked,
            Some(true) => OpenOutcome::Opened,
            Some(false) => OpenOutcome::NotOpened(reply.open_error.unwrap_or_default()),
        };
        SavedDownload {
            path: reply.path,
            open,
        }
    }
}

fn url(endpoint: &HelmEndpoint, path: &ApiPath) -> String {
    format!("http://{}{}", endpoint.addr, path.as_str())
}

fn invalid_path(error: crate::PathError) -> TransferError {
    TransferError::NotSent(format!("invalid request path: {error}"))
}

/// What went wrong with a request, as text for the user: reqwest's own phrase and every cause under it.
///
/// `reqwest::Error`'s own `Display` does the opposite of what a user needs. It names the URL, which here is always the
/// app's internal loopback address, and leaves out the cause, such as a refused connection.
fn cause(error: reqwest::Error) -> String {
    format!("{:#}", anyhow::Error::new(error.without_url()))
}

/// Classify a request that got no response. Only a failed connect proves the helm saw nothing of it.
fn send_failed(error: reqwest::Error) -> TransferError {
    if error.is_connect() || error.is_builder() {
        TransferError::NotSent(cause(error))
    } else {
        TransferError::Lost(cause(error))
    }
}

/// POST `body` as JSON to the route named by `segments`, and decode its answer.
async fn post_json<T: DeserializeOwned>(
    client: &reqwest::Client,
    endpoint: &HelmEndpoint,
    segments: &[&str],
    body: &FileRequest,
) -> Result<T, TransferError> {
    read_answer(post_json_request(client, endpoint, segments, body).await?).await
}

/// POST `body` as JSON to the route named by `segments`, with the device credential, and hand back the response
/// whatever its status. Stat, download and download of bytes send a [`FileRequest`] this way; a configuration export
/// sends its [`ExportConfigRequest`].
async fn post_json_request(
    client: &reqwest::Client,
    endpoint: &HelmEndpoint,
    segments: &[&str],
    body: &impl Serialize,
) -> Result<reqwest::Response, TransferError> {
    let path = ApiPath::api(segments).map_err(invalid_path)?;
    client
        .post(url(endpoint, &path))
        .bearer_auth(endpoint.secret())
        .json(body)
        .send()
        .await
        .map_err(send_failed)
}

/// A successful HTTP status only starts the save's event stream (R-ESSR9). Until a complete outcome line arrives,
/// even clean HTTP EOF leaves the fate of the save unknown. Keep this read inside the transfer so dropping it
/// closes the response body, including while a host has stopped sending bytes.
async fn read_save(
    mut response: reqwest::Response,
    progress: DownloadProgressSender,
) -> Result<SavedDownload, TransferError> {
    let mut line = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| TransferError::Lost(cause(error)))?
    {
        // HTTP chunks can split a JSON value anywhere or carry several events. Bound the unfinished line before
        // copying any more of it. The newline itself doesn't count towards the JSON limit.
        for part in chunk.split_inclusive(|byte| *byte == b'\n') {
            let complete = part.strip_suffix(b"\n");
            let bytes = complete.unwrap_or(part);
            if bytes.len() > ANSWER_MAX_BYTES - line.len() {
                return Err(TransferError::BadReply(format!(
                    "a download status update is over {ANSWER_MAX_BYTES} bytes"
                )));
            }
            line.extend_from_slice(bytes);
            if complete.is_none() {
                continue;
            }
            let event = serde_json::from_slice(&line)
                .map_err(|error| TransferError::BadReply(error.to_string()))?;
            match event {
                DownloadProgressEvent::Progress { received, total } => {
                    progress.update(received, total)
                }
                DownloadProgressEvent::Publishing => progress.publishing(),
                DownloadProgressEvent::Saved(saved) => return Ok(saved.into()),
                DownloadProgressEvent::Error { status, message } => {
                    return Err(TransferError::Refused { status, message });
                }
            }
            line.clear();
        }
    }
    Err(TransferError::Lost(
        "the download ended before the helm confirmed whether the file was saved".into(),
    ))
}

/// Decode a response: an error status is the helm's refusal, anything else must be the route's JSON answer.
async fn read_answer<T: DeserializeOwned>(response: reqwest::Response) -> Result<T, TransferError> {
    let body = read_capped(check_status(response).await?, ANSWER_MAX_BYTES, || {
        TransferError::BadReply(format!(
            "the helm's answer is over {ANSWER_MAX_BYTES} bytes"
        ))
    })
    .await?;
    serde_json::from_slice(&body).map_err(|error| TransferError::BadReply(error.to_string()))
}

/// Pass a success response on; turn any other status into the helm's refusal, with its words. The helm writes a
/// refusal as a line of plain text, except a 401's, which is JSON for code and is replaced by [`CREDENTIAL_REFUSED`].
/// A refusal the helm marked as a definitely unpublished upload keeps that fact, which only the header says.
async fn check_status(response: reqwest::Response) -> Result<reqwest::Response, TransferError> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let unpublished = response
        .headers()
        .get(farhelm_proto::http::UPLOAD_OUTCOME_HEADER)
        .is_some_and(|outcome| {
            outcome == farhelm_proto::http::UPLOAD_OUTCOME_DEFINITELY_UNPUBLISHED
        });
    // The status alone is the refusal; a body lost or oversized after it only costs the helm's words.
    let message = if status == reqwest::StatusCode::UNAUTHORIZED {
        CREDENTIAL_REFUSED.to_owned()
    } else {
        // Any failure to read the words, the cap included, leaves the message empty, so the error the cap would
        // raise is never seen and only has to satisfy the signature.
        let body = read_capped(response, ANSWER_MAX_BYTES, || {
            TransferError::BadReply(String::new())
        })
        .await
        .unwrap_or_default();
        String::from_utf8_lossy(&body).trim().to_owned()
    };
    let status = status.as_u16();
    Err(if unpublished {
        TransferError::UnpublishedUpload { status, message }
    } else {
        TransferError::Refused { status, message }
    })
}

/// Read a whole body, up to `max_bytes`, failing with `over_cap()` at the first chunk that would pass it. Nothing past
/// the cap is kept: the chunk that crosses it is refused before it is copied, and dropping the response on that error
/// closes the connection, which stops the helm sending the rest.
async fn read_capped(
    mut response: reqwest::Response,
    max_bytes: usize,
    over_cap: impl FnOnce() -> TransferError,
) -> Result<Vec<u8>, TransferError> {
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| TransferError::Lost(cause(error)))?
    {
        if body.len() + chunk.len() > max_bytes {
            return Err(over_cap());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Send `source` to the session's attachments route and answer the host path the helm reports.
async fn upload(
    client: &reqwest::Client,
    endpoint: &HelmEndpoint,
    session: &str,
    source: UploadSource,
    filename: &str,
) -> Result<String, TransferError> {
    use futures_util::StreamExt;

    let path = ApiPath::api(&["sessions", session, "attachments"])
        .and_then(|path| path.with_query(&[("filename", filename)]))
        .map_err(invalid_path)?;
    // Set only when a file's read fails mid-body, which is the one failure reqwest cannot name.
    let failure = Arc::new(OnceLock::new());
    // R-Y217D. hyper can keep polling the body after an early answer. Keep the sender through read_answer so
    // ending a short request can't cost us the refusal's words or its publication outcome (R-632BV). Dropping
    // this future also drops the sender, so abandoning a transfer stops the same reads.
    let (_stop, stopped) = oneshot::channel::<()>();
    let (body, size) = match source {
        UploadSource::Bytes(bytes) => {
            let size = bytes.len() as u64;
            // Streamed, not handed over whole: hyper writes a whole body to its end even after the caller's future is
            // dropped, which would publish an abandoned paste. A stream stops when it is dropped with the request.
            let body = if bytes.is_empty() {
                reqwest::Body::from(Vec::new())
            } else {
                reqwest::Body::wrap_stream(memory_chunks(bytes).take_until(stopped))
            };
            (body, size)
        }
        UploadSource::File(file) => {
            let (body, size) = FileBody::open(&file, Arc::clone(&failure))
                .await
                .map_err(|error| TransferError::File(error.to_string()))?;
            // hyper never polls a body declared empty, so an empty file goes out as an empty body;
            // `FileBody::open` has already made its growth check.
            let body = if size == 0 {
                reqwest::Body::from(Vec::new())
            } else {
                reqwest::Body::wrap_stream(body.into_stream().take_until(stopped))
            };
            (body, size)
        }
    };
    // The helm declares the attachment's size to the supervisor from `Content-Length` and refuses a request without
    // one, so the streamed body carries the size measured at open rather than going out chunked.
    let response = client
        .post(url(endpoint, &path))
        .bearer_auth(endpoint.secret())
        .header(reqwest::header::CONTENT_LENGTH, size)
        .body(body)
        .send()
        .await
        .map_err(|error| match failure.get() {
            Some(reason) => TransferError::File(reason.clone()),
            None => send_failed(error),
        })?;
    let reply: UploadReply = read_answer(response).await?;
    if reply.path.is_empty() {
        return Err(TransferError::BadReply(
            "the upload answer carried no path".into(),
        ));
    }
    Ok(reply.path)
}

// ---------------------------------------------------------------------------
// Configuration bundles
// ---------------------------------------------------------------------------

/// Refuse a local path that is not valid UTF-8 before touching it (R-039HR), naming it with the bytes it cannot decode
/// replaced; that text is only shown, never used as a path. The refusal is [`TransferError::NotSent`], whose words are
/// right for a file to import and for a destination to export to alike.
fn utf8_path(path: &Path) -> Result<&Path, TransferError> {
    match path.to_str() {
        Some(_) => Ok(path),
        None => Err(TransferError::NotSent(format!(
            "the path {} is not valid UTF-8, which Farhelm does not support",
            path.display()
        ))),
    }
}

/// Fetch the helm's export and write it to `destination`. Nothing reaches `destination` unless the whole answer
/// arrived: a cut-short or capped body fails in [`read_capped`] before the writer runs.
async fn export_config(
    client: &reqwest::Client,
    endpoint: &HelmEndpoint,
    request: ExportConfigRequest,
    destination: &Path,
) -> Result<(), TransferError> {
    let destination = utf8_path(destination)?.to_path_buf();
    let response = post_json_request(client, endpoint, &["config", "export"], &request).await?;
    let bundle = read_capped(check_status(response).await?, MAX_BUNDLE_BYTES, || {
        TransferError::BadReply(format!(
            "the exported configuration is over {MAX_BUNDLE_BYTES} bytes"
        ))
    })
    .await?;
    // Keep file I/O off the runtime workers. Dropping the transfer lets the blocking
    // write finish its own cleanup (R-BX66A).
    // Quitting can interrupt it, so EXPORT_STAGING also tracks the name for the quit path.
    tokio::task::spawn_blocking(move || {
        use std::io::Write as _;
        write_private_atomically(&destination, &EXPORT_STAGING, |file| {
            file.write_all(&bundle)
        })
    })
    .await
    .map_err(|error| TransferError::NotSaved(error.to_string()))?
    .map_err(|error| TransferError::NotSaved(error.to_string()))
}

/// The temporary files of the exports being written now, so that quitting can remove them (R-BX66A).
///
/// `None` once the app is quitting: no export starts after that. Creating a file and recording it happen under one
/// lock, so the quit path misses none. Writing, syncing and renaming happen without it, so Quit waits for a file to be
/// created at most, never for its write. The helm has the same arrangement for downloads (`NativeStaging` in its
/// `downloads.rs`). The two stay apart because that one tracks directories owned by its tasks, and sharing a type would
/// take more code than it saves.
struct ExportStaging(Mutex<Option<Vec<PathBuf>>>);

/// This process's exports. Tests use a registry of their own, since closing this one is for good.
static EXPORT_STAGING: ExportStaging = ExportStaging::new();

impl ExportStaging {
    const fn new() -> ExportStaging {
        ExportStaging(Mutex::new(Some(Vec::new())))
    }

    /// A poisoned lock still holds a valid list, and this crate must not panic (R-PYF94).
    fn files(&self) -> MutexGuard<'_, Option<Vec<PathBuf>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Create `temporary` exclusively with mode 0600 and record it, or refuse when the app is quitting.
    fn create(&self, temporary: &Path) -> std::io::Result<std::fs::File> {
        use std::os::unix::fs::OpenOptionsExt as _;
        let mut files = self.files();
        let Some(files) = files.as_mut() else {
            return Err(std::io::Error::other("Farhelm is quitting"));
        };
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(temporary)?;
        files.push(temporary.to_owned());
        Ok(file)
    }

    /// The writer has finished its cleanup (R-BX66A). Quit no longer owns this name.
    fn forget(&self, temporary: &Path) {
        if let Some(files) = self.files().as_mut() {
            files.retain(|file| file != temporary);
        }
    }

    /// Refuse every later export and remove the files of those still being written. Such a write then fails at its
    /// rename and leaves its destination alone. One that renamed its file just before leaves nothing to remove.
    fn cleanup(&self) {
        let files = self.files().take().unwrap_or_default();
        for file in files {
            if let Err(error) = std::fs::remove_file(&file)
                && error.kind() != std::io::ErrorKind::NotFound
            {
                tracing::warn!(%error, "could not remove a partial configuration export on quit");
            }
        }
    }
}

/// Try to unlink each active export by name. R-BX66A covers files the quit path cannot reach.
///
/// The desktop app's quit path calls this, because quitting runs no destructors (R-BX66A) and waits for no transfer
/// (R-W5BYY). It runs on the main thread, so it only removes files and never panics. It refuses every later export in
/// this process, so call it only when quitting. A crash or a force-quit can still leave a file behind.
pub fn cleanup_partial_exports() {
    EXPORT_STAGING.cleanup();
}

/// Write what `fill` writes to `destination`, as a mode-0600 file that appears whole or not at all.
///
/// The bytes go to a new temporary file in the destination's directory (so the rename cannot cross filesystems),
/// created exclusively with mode 0600 and set to 0600 again by descriptor in case the creation mode was masked
/// differently, then synced and renamed over `destination`. The bundle may hold credentials, so no moment exists when
/// another user could read a partial or a complete copy (R-2CQ24). Keep the handle through rename so a moved folder
/// cannot strand the bytes after an ordinary failure (R-BX66A). An error normally leaves the destination unchanged,
/// but a rename can publish the file and still report failure. Directory sync is best effort: the file's contents
/// are already durable, and a failure there would only leave the old name visible after a crash.
///
/// `staging` tracks the original name while the write runs so quitting can try to remove it. `fill` is a closure so
/// that a test can quit in the middle of the write.
fn write_private_atomically(
    destination: &Path,
    staging: &ExportStaging,
    fill: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let name = destination
        .file_name()
        .ok_or_else(|| std::io::Error::other("the destination names no file"))?;
    let directory = match destination.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let mut temporary_name = std::ffi::OsString::from(".");
    temporary_name.push(name);
    temporary_name.push(format!(".{}.partial", uuid::Uuid::new_v4().simple()));
    let temporary = directory.join(temporary_name);

    let mut file = staging.create(&temporary)?;
    let prepared = fill_and_sync(&mut file, fill);
    let tried_rename = prepared.is_ok();
    let written = prepared.and_then(|()| std::fs::rename(&temporary, destination));
    // Prefer unlinking. Only a rename attempt could have put this file at the
    // destination, where truncation would destroy a finished export.
    if written.is_err()
        && std::fs::remove_file(&temporary).is_err()
        && (!tried_rename || safe_to_empty(&file, destination))
        && let Err(error) = file.set_len(0).and_then(|()| file.sync_all())
    {
        tracing::warn!(%error, "could not empty and sync a partial configuration export");
    }
    staging.forget(&temporary);
    written?;
    if let Ok(directory) = std::fs::File::open(directory) {
        let _ = directory.sync_all();
    }
    Ok(())
}

/// A network drive can lose the reply after publishing the export. Only empty the open file if
/// the destination is absent or names a different file. R-BX66A covers a subsequent folder move.
fn safe_to_empty(file: &std::fs::File, destination: &Path) -> bool {
    use std::io::ErrorKind;
    use std::os::unix::fs::MetadataExt as _;
    // Rename replaces the link itself, even when its target cannot be inspected.
    let result = match std::fs::symlink_metadata(destination) {
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return true;
        }
        Err(error) => Err(error),
        Ok(dest) => file
            .metadata()
            .map(|source| (source.dev(), source.ino()) != (dest.dev(), dest.ino())),
    };
    result.unwrap_or_else(|error| {
        tracing::warn!(%error, "could not tell whether the configuration export was published");
        false
    })
}

/// Set the private mode, write and sync before rename. Even a failed write can leave credentials
/// on disk, so keep the caller's handle for cleanup.
fn fill_and_sync(
    file: &mut std::fs::File,
    fill: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>,
) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    fill(file)?;
    file.sync_all()
}

/// POST the configuration file `file` to the bundle route `path`, streamed from disk with its size declared, and decode
/// the answer.
///
/// Streaming (rather than a whole-buffer body) is what makes dropping an import before its body is out stop it: hyper
/// writes a buffered body to its end even after the caller's future is gone, and the helm would then import a file
/// whose transfer the GUI abandoned. [`FileBody`] also guarantees the helm never receives a whole body from a file that
/// changed size while it was read.
async fn post_bundle<T: DeserializeOwned>(
    client: &reqwest::Client,
    endpoint: &HelmEndpoint,
    path: &ApiPath,
    file: &Path,
) -> Result<T, TransferError> {
    let file = utf8_path(file)?;
    let failure = Arc::new(OnceLock::new());
    let (body, size) = FileBody::open(file, Arc::clone(&failure))
        .await
        .map_err(|error| TransferError::File(error.to_string()))?;
    if size > MAX_BUNDLE_BYTES as u64 {
        return Err(TransferError::TooLarge {
            max_bytes: MAX_BUNDLE_BYTES,
        });
    }
    // An empty file is never a bundle, but the helm says so in its own words; hyper never polls a body declared empty.
    let body = if size == 0 {
        reqwest::Body::from(Vec::new())
    } else {
        reqwest::Body::wrap_stream(body.into_stream())
    };
    let response = client
        .post(url(endpoint, path))
        .bearer_auth(endpoint.secret())
        .header(reqwest::header::CONTENT_TYPE, "application/gzip")
        .header(reqwest::header::CONTENT_LENGTH, size)
        .body(body)
        .send()
        .await
        .map_err(|error| match failure.get() {
            Some(reason) => TransferError::File(reason.clone()),
            None => send_failed(error),
        })?;
    read_answer(response).await
}

/// `bytes` as a stream of [`UPLOAD_READ_BYTES`] chunks, holding no copy beyond the chunk being sent.
fn memory_chunks(bytes: Vec<u8>) -> impl Stream<Item = std::io::Result<Vec<u8>>> + Send + 'static {
    futures_util::stream::unfold((bytes, 0), |(bytes, start)| async move {
        let end = (start + UPLOAD_READ_BYTES).min(bytes.len());
        (start < bytes.len()).then(|| (Ok(bytes[start..end].to_vec()), (bytes, end)))
    })
}

/// An upload's body, read from disk as the request goes out.
///
/// It sends exactly the size it declared, or fails before the helm has all of it. The helm publishes only once the
/// declared length has arrived, so a file that shrinks or grows while it is read must never complete the body: the
/// growth check runs before the last chunk is handed over (for an empty file, in [`FileBody::open`], since an empty
/// body is never read), which is what lets [`TransferError::File`] promise that nothing was published.
struct FileBody {
    file: tokio::fs::File,
    /// Bytes still to send. The stream ends when this reaches zero, after the last chunk or a failure.
    remaining: u64,
    /// Why reading failed, for the error the request then ends with (reqwest reports only that the body failed).
    failure: Arc<OnceLock<String>>,
}

impl FileBody {
    /// Open a regular file, answering the body and its size. An empty file is checked for growth here. A read that
    /// fails later records its reason in `failure`.
    async fn open(path: &Path, failure: Arc<OnceLock<String>>) -> std::io::Result<(FileBody, u64)> {
        // Checked before opening, following symlinks, because opening a FIFO waits for a writer that may never come.
        // The check after opening is the one that counts: the path can change in between.
        if !tokio::fs::metadata(path).await?.is_file() {
            return Err(not_regular());
        }
        let mut file = tokio::fs::File::open(path).await?;
        let metadata = file.metadata().await?;
        if !metadata.is_file() {
            return Err(not_regular());
        }
        if metadata.len() == 0 && file.read(&mut [0u8; 1]).await? != 0 {
            return Err(changed_size());
        }
        let body = FileBody {
            file,
            remaining: metadata.len(),
            failure,
        };
        Ok((body, metadata.len()))
    }

    fn into_stream(self) -> impl Stream<Item = std::io::Result<Vec<u8>>> + Send + 'static {
        futures_util::stream::unfold(self, |mut body| async move {
            if body.remaining == 0 {
                return None;
            }
            let chunk = body.next_chunk().await;
            if let Err(error) = &chunk {
                let _ = body.failure.set(error.to_string());
                body.remaining = 0;
            }
            Some((chunk, body))
        })
    }

    /// Read the next chunk; call only while bytes remain. The last one comes only after the file proved no longer.
    async fn next_chunk(&mut self) -> std::io::Result<Vec<u8>> {
        let length = usize::try_from(self.remaining).map_or(UPLOAD_READ_BYTES, |remaining| {
            remaining.min(UPLOAD_READ_BYTES)
        });
        let mut chunk = vec![0; length];
        self.file
            .read_exact(&mut chunk)
            .await
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::UnexpectedEof => changed_size(),
                _ => error,
            })?;
        self.remaining -= length as u64;
        if self.remaining == 0 && self.file.read(&mut [0u8; 1]).await? != 0 {
            return Err(changed_size());
        }
        Ok(chunk)
    }
}

fn not_regular() -> std::io::Error {
    std::io::Error::other("it is not a regular file")
}

/// Shared by attachment uploads and configuration-file transfers, so it names neither.
fn changed_size() -> std::io::Error {
    std::io::Error::other("the file changed size while it was being read")
}

#[cfg(test)]
mod tests;
