//! Owned production and recovery of spares beneath a reserved checkout root.
//!
//! The supervisor remembers each outstanding owner namespace, not every build
//! and claim transition. A verified namespace owns only this repository's strict
//! private names; that covers a build killed before it could record its own
//! identity. A ready slot has separate recorded identity and is never adopted.
//! Takes need none of these records: their atomic rename preserves identity,
//! and their session/generation name lets startup protect a take whose launch
//! may still be running (R-T57RJ, R-X4J3N).
//! The runtime worker alone prepares and records builds; final publication is a
//! separate short operation so registration never waits for record durability.

use std::collections::HashSet;
use std::ffi::{CStr, CString};
use std::fs;
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, bail};
use farhelm_proto::github_checkout::GithubRepo;
use serde::{Deserialize, Serialize};

use crate::checkout_trash::{RemovalCounts, open_child_dir, remove_opened_tree};
use crate::working_copies::{DirectoryEvidence, SPARE_DIR_NAME, rename_at_noreplace};

/// A corrupt private record must not allocate without bound. Exhaustion is a
/// retained failure, never a truncated collection that forgets old locations.
const MAX_RECORD_BYTES: u64 = 16 * 1024 * 1024;
/// Bound both names retained in memory and directory-iterator work. Like the
/// working-copy occupancy scan, this budget includes the call proving EOF.
const MAX_NAMESPACE_ENTRIES: usize = 100_000;

/// Startup's already-observed launch evidence, kept separate from disk work.
/// `uncertain` protects all claims (a caller with no liveness evidence at
/// all); a per-launch uncertainty protects that exact generation rather than
/// borrowing another run's terminal.
#[derive(Default)]
pub(crate) struct LiveClaims {
    pub(crate) uncertain: bool,
    pub(crate) protected: HashSet<(String, i64)>,
}

impl LiveClaims {
    /// Unknown observations retain claims; positive liveness is fenced to the
    /// launch generation encoded in this exact private directory name.
    fn protects(&self, session: &str, generation: i64) -> bool {
        self.uncertain || self.protected.contains(&(session.to_owned(), generation))
    }
}

/// A record contains ownership evidence only. Old locations remain until
/// every generated object for this repository there has durably gone.
#[derive(Serialize, Deserialize)]
struct SpareRecord {
    locations: Vec<Namespace>,
}

/// The owner directory is the smallest shared recovery anchor. The ready
/// identity is recorded before publication, so an absent slot can still have
/// a private build or claim that startup must find in this same namespace.
#[derive(Clone, Serialize, Deserialize)]
struct Namespace {
    path: PathBuf,
    identity: DirectoryEvidence,
    ready: Option<DirectoryEvidence>,
}

/// Private names carry the lifecycle fact cleanup actually consumes. No
/// persistent build status or branch/remote information duplicates them.
#[derive(Debug, PartialEq, Eq)]
enum PrivateName {
    Building,
    Claimed { session: String, generation: i64 },
    Trash,
}

/// Accept only canonical UUIDs and generations produced by Farhelm. A prefix
/// match alone must never turn arbitrary user content into removable debris.
/// The colon cannot occur in a validated repository name, so a generated
/// private object cannot collide with another repository's ready slot.
fn private_name(repo: &str, name: &str) -> Option<PrivateName> {
    let suffix = name.strip_prefix(&format!(".{repo}:"))?;
    for (prefix, kind) in [
        ("building-", PrivateName::Building),
        ("trash-", PrivateName::Trash),
    ] {
        if let Some(id) = suffix.strip_prefix(prefix) {
            return canonical_uuid(id).then_some(kind);
        }
    }
    let claimed = suffix.strip_prefix("claimed-")?;
    let (session, generation) = claimed.rsplit_once('-')?;
    let parsed = generation.parse::<i64>().ok()?;
    (canonical_uuid(session) && parsed >= 0 && parsed.to_string() == generation).then(|| {
        PrivateName::Claimed {
            session: session.to_owned(),
            generation: parsed,
        }
    })
}

/// UUID parsing alone accepts several aliases; recovery accepts the one
/// spelling the private-name constructors use, without case or format aliases.
fn canonical_uuid(value: &str) -> bool {
    uuid::Uuid::parse_str(value).is_ok_and(|id| id.to_string() == value)
}

/// Use the same strict lifecycle alphabet for taking and startup recovery.
/// A legacy or malformed launch cannot claim a folder cleanup cannot protect.
pub(crate) fn claim_name(repo: &str, session: &str, generation: i64) -> Option<CString> {
    let name = format!(".{repo}:claimed-{session}-{generation}");
    if matches!(private_name(repo, &name), Some(PrivateName::Claimed { .. })) {
        CString::new(name).ok()
    } else {
        None
    }
}

/// A trash name hands an unused claim to the same confined remover the
/// supervisor uses for its own discards (R-3E8Q6, R-6CTF7).
pub(crate) fn trash_name(repo: &str) -> CString {
    CString::new(format!(".{repo}:trash-{}", uuid::Uuid::new_v4()))
        .expect("a validated repository name contains no NUL")
}

/// Finish spare recovery while the caller holds this repository's existing
/// nonblocking cache flock. A take doesn't take that lock, so only startup's
/// launch snapshot can authorize removing a claim (R-2RM31). Report actual
/// removals even if a later barrier fails and the record has to stay.
pub(crate) fn sweep(
    cache: &Path,
    repo: &GithubRepo,
    live: &LiveClaims,
    evict: bool,
    removed: &mut bool,
) -> anyhow::Result<()> {
    sweep_locations(cache, repo, live, &|_| evict, removed, &mut |namespace| {
        namespace.sync_all()
    })
}

/// Runtime never guesses whether a claim is abandoned: a shim can claim after
/// any terminal snapshot. Keep all claims until startup's exact reconciliation.
pub(crate) fn discard_except(
    cache: &Path,
    repo: &GithubRepo,
    root: Option<&Path>,
) -> anyhow::Result<()> {
    sweep_locations(
        cache,
        repo,
        &LiveClaims {
            uncertain: true,
            ..Default::default()
        },
        &|location| {
            root.is_none_or(|root| location.path.parent().and_then(Path::parent) != Some(root))
        },
        &mut false,
        &mut |namespace| namespace.sync_all(),
    )
}

/// Apply one writer's retention policy without changing the recovery record's
/// authority or the durability barrier before forgetting removed directories.
fn sweep_locations(
    cache: &Path,
    repo: &GithubRepo,
    live: &LiveClaims,
    evict: &impl Fn(&Namespace) -> bool,
    removed: &mut bool,
    sync_namespace: &mut impl FnMut(&fs::File) -> std::io::Result<()>,
) -> anyhow::Result<()> {
    let record_path = cache.with_extension("spare.json");
    let file = match fs::File::open(&record_path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    file.take(MAX_RECORD_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_RECORD_BYTES {
        bail!("spare ownership record exceeds the {MAX_RECORD_BYTES}-byte limit; folders retained");
    }
    let record: SpareRecord =
        serde_json::from_slice(&bytes).context("reading spare ownership record")?;
    let mut retained = Vec::new();
    let mut first_failure = None;
    for original in record.locations {
        let mut location = original.clone();
        let remove_ready = evict(&location);
        match sweep_namespace(
            &mut location,
            repo,
            live,
            remove_ready,
            removed,
            |namespace| namespace_names(namespace, MAX_NAMESPACE_ENTRIES),
            sync_namespace,
        ) {
            Ok(false) => {}
            Ok(true) => retained.push(location),
            Err(error) => {
                // The caller logs the returned failure. Log only the ones
                // that won't reach it through that path.
                if first_failure.is_none() {
                    first_failure = Some(format!("{}: {error:#}", location.path.display()));
                } else {
                    tracing::warn!(
                        repository = %format!("{}/{}", repo.owner, repo.name),
                        path = ?location.path, error = ?format!("{error:#}"),
                        "another spare location could not be cleaned up"
                    );
                }
                // A later cleanup or durability failure may follow ready
                // removal. Keep the old identity until its deletion is durable.
                retained.push(original);
            }
        }
    }
    // Persist successful per-location progress even if another location failed.
    // Losing one old-root cleanup must not forget its still-live claim.
    if retained.is_empty() {
        fs::remove_file(&record_path)?;
        fs::File::open(record_path.parent().context("record parent missing")?)?.sync_all()?;
    } else {
        write_record(
            cache,
            &SpareRecord {
                locations: retained,
            },
        )
        .inspect_err(|_| {
            // The record error now goes to the caller instead.
            if let Some(error) = &first_failure {
                tracing::warn!(
                    repository = %format!("{}/{}", repo.owner, repo.name),
                    ?error, "spare location could not be cleaned up before record write failed"
                );
            }
        })?;
    }
    if let Some(error) = first_failure {
        bail!("Could not remove ready checkouts: {error}");
    }
    Ok(())
}

/// A private builder's expected target, independent of session credentials and
/// scheduling. The helper checks it after the cache flock, so startup can remove
/// an orphan safely even if its login initialization finishes much later.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct BuildTarget {
    namespace: PathBuf,
    namespace_identity: DirectoryEvidence,
    name: String,
    identity: DirectoryEvidence,
    repo: GithubRepo,
}

impl BuildTarget {
    /// Git receives only the path whose opened identity the helper verified.
    pub(crate) fn path(&self) -> PathBuf {
        self.namespace.join(&self.name)
    }

    /// Refuse a removed/replaced target without creating anything. This must be
    /// called under the existing cache flock before init, fetch or clone.
    pub(crate) fn verify(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            matches!(
                private_name(&self.repo.name, &self.name),
                Some(PrivateName::Building)
            ),
            "invalid building name"
        );
        let location = Namespace {
            path: self.namespace.clone(),
            identity: self.namespace_identity,
            ready: None,
        };
        let namespace =
            open_namespace(&location, &self.repo)?.context("building namespace disappeared")?;
        let directory = open_child_dir(&namespace, &CString::new(self.name.as_str())?, true)?;
        self.identity.verify(&directory)?;
        Ok(())
    }
}

/// Opened producer handles stay private to the supervisor. The shell/clone
/// helper receives only immutable target evidence and cannot publish or delete.
pub(crate) struct PreparedBuild {
    pub(crate) target: BuildTarget,
    namespace: fs::File,
}

impl PreparedBuild {
    /// Recheck the opened building and publish with no replacement. Its caller
    /// serializes this short identity/rename step with policy registration;
    /// record persistence and the namespace durability barrier stay outside.
    pub(crate) fn publish(&self) -> anyhow::Result<()> {
        self.publish_using(|namespace, from, to| {
            rename_at_noreplace(namespace.as_raw_fd(), from, namespace.as_raw_fd(), to)
        })
    }

    /// Mediate the actual rename so tests can take its result before this call
    /// returns. Success is irreversible: a shim may immediately remove the ready
    /// name, so a later path lookup cannot revoke publication or token retirement.
    fn publish_using(
        &self,
        rename: impl FnOnce(&fs::File, &CStr, &CStr) -> std::io::Result<()>,
    ) -> anyhow::Result<()> {
        let source = open_child_dir(
            &self.namespace,
            &CString::new(self.target.name.as_str())?,
            true,
        )?;
        self.target.identity.verify(&source)?;
        rename(
            &self.namespace,
            &CString::new(self.target.name.as_str())?,
            &CString::new(self.target.repo.name.as_str())?,
        )?;
        Ok(())
    }

    /// Record intent durably before the slot can exist. A stale policy can still
    /// reject the rename afterwards; recovery then removes the private building.
    pub(crate) fn record_ready(
        &self,
        cache: &Path,
        seam: &dyn crate::files::FaultSeam,
    ) -> anyhow::Result<()> {
        self.target.verify()?;
        let mut record = read_record(cache)?;
        let location = record
            .locations
            .iter_mut()
            .find(|location| location.path == self.target.namespace)
            .context("building namespace ownership disappeared")?;
        location.identity.verify(&self.namespace)?;
        location.ready = Some(self.target.identity);
        write_record_with(cache, &record, seam)
    }

    /// Durability follows publication outside the short policy gate. The ready
    /// identity was already durable, so a failed barrier retains cleanup authority.
    /// A take may already have moved ready to its claim; sync the retained parent
    /// without requiring that consumable name to remain present.
    pub(crate) fn sync_published(&self) -> anyhow::Result<()> {
        self.namespace.sync_all()?;
        Ok(())
    }
}

/// Bound producer reads exactly as recovery does. There is one runtime record
/// writer, and startup finishes before that worker starts.
fn read_record(cache: &Path) -> anyhow::Result<SpareRecord> {
    let file = match fs::File::open(cache.with_extension("spare.json")) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(SpareRecord {
                locations: Vec::new(),
            });
        }
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    file.take(MAX_RECORD_BYTES + 1).read_to_end(&mut bytes)?;
    anyhow::ensure!(
        bytes.len() as u64 <= MAX_RECORD_BYTES,
        "spare ownership record exceeds its limit"
    );
    Ok(serde_json::from_slice(&bytes)?)
}

/// Producer updates preserve every outstanding old location. Unlike a job
/// record, these bytes only authorize recovery of filesystem objects.
fn write_record(cache: &Path, record: &SpareRecord) -> anyhow::Result<()> {
    write_record_with(cache, record, &crate::files::RealFs)
}

/// The existing file seam lets lifecycle tests hold the real durability barrier,
/// rather than a parallel readiness flag that could drift from publication.
fn write_record_with(
    cache: &Path,
    record: &SpareRecord,
    seam: &dyn crate::files::FaultSeam,
) -> anyhow::Result<()> {
    let bytes = serde_json::to_vec(record)?;
    anyhow::ensure!(
        bytes.len() as u64 <= MAX_RECORD_BYTES,
        "spare ownership record exceeds its limit"
    );
    crate::files::write_durable_sync(&cache.with_extension("spare.json"), &bytes, seam)?;
    Ok(())
}

/// Create/open a reserved child without accepting a symlink or mount crossing.
/// mkdir's EEXIST is only permission to open and verify, never to follow it.
fn ensure_child(parent: &fs::File, name: &CStr) -> anyhow::Result<fs::File> {
    // SAFETY: the descriptor is owned and the component is NUL-terminated.
    if unsafe { libc::mkdirat(parent.as_raw_fd(), name.as_ptr(), 0o700) } != 0 {
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::AlreadyExists {
            return Err(error.into());
        }
    }
    Ok(open_child_dir(parent, name, true)?)
}

/// Remember namespace authority before mkdir can strand a building directory.
/// An occupied ready slot starts no work. Old-root cleanup is the worker's prior
/// step. Old roots keep their records and an occupied ready slot is never adopted.
/// A namespace replaced at the current root is recorded afresh (R-9D0NT).
pub(crate) fn prepare(
    cache: &Path,
    repo: &GithubRepo,
    root: &Path,
    expected_root: DirectoryEvidence,
) -> anyhow::Result<Option<PreparedBuild>> {
    anyhow::ensure!(root.is_absolute(), "checkout root must be absolute");
    let root_file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(root)?;
    expected_root
        .verify(&root_file)
        .context("accepted checkout root was replaced")?;
    let reserved = ensure_child(&root_file, &CString::new(SPARE_DIR_NAME)?)?;
    let namespace = ensure_child(&reserved, &CString::new(repo.owner.as_str())?)?;
    let identity = DirectoryEvidence::capture(&namespace)?;
    let path = root.join(SPARE_DIR_NAME).join(&repo.owner);
    let mut record = read_record(cache)?;
    if let Some(existing) = record
        .locations
        .iter_mut()
        .find(|location| location.path == path)
    {
        // Someone deleted the namespace, and the lookup above or another
        // repository of this owner made a new one. The old ready checkout went
        // with it, and the new folder is Farhelm's (R-AT4SS), so its identity
        // takes the old one's place. An occupied ready slot in it is refused
        // below for want of a recorded identity, before the record is written.
        if existing.identity.verify(&namespace).is_err() {
            existing.identity = identity;
            existing.ready = None;
        }
    } else {
        record.locations.push(Namespace {
            path: path.clone(),
            identity,
            ready: None,
        });
    }
    match open_child_dir(&namespace, &CString::new(repo.name.as_str())?, true) {
        Ok(ready) => {
            let expected = record
                .locations
                .iter()
                .find(|location| location.path == path)
                .and_then(|location| location.ready)
                .context("occupied spare has no recorded identity")?;
            expected.verify(&ready)?;
            return Ok(None);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    fs::create_dir_all(cache.parent().context("cache parent missing")?)?;
    // Parent namespace entries must survive before the independent state-tree
    // record can claim them. A crash after the record then has a valid anchor.
    root_file.sync_all()?;
    reserved.sync_all()?;
    namespace.sync_all()?;
    write_record(cache, &record)?;
    let name = format!(".{}:building-{}", repo.name, uuid::Uuid::new_v4());
    let component = CString::new(name.as_str())?;
    // A fresh building UUID is exclusive, unlike shared reserved ancestors.
    // SAFETY: namespace is owned and component is a single NUL-terminated name.
    if unsafe { libc::mkdirat(namespace.as_raw_fd(), component.as_ptr(), 0o700) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    let building = open_child_dir(&namespace, &component, true)?;
    let target = BuildTarget {
        namespace: path,
        namespace_identity: identity,
        name,
        identity: DirectoryEvidence::capture(&building)?,
        repo: repo.clone(),
    };
    namespace.sync_all()?;
    Ok(Some(PreparedBuild { target, namespace }))
}

/// Open the accepted checkout root, then confine every reserved child lookup
/// below it. A checkout root may itself be on a separate mounted filesystem;
/// NO_XDEV starts here, just as it does for archived checkout removal.
/// Missing reserved containers are positive absence: this cleanup never removes
/// them, so no mutation of their entries awaits our namespace durability barrier.
fn open_namespace(location: &Namespace, repo: &GithubRepo) -> anyhow::Result<Option<fs::File>> {
    let owner = location
        .path
        .file_name()
        .context("namespace owner missing")?;
    let reserved = location.path.parent().context("namespace parent missing")?;
    let root = reserved.parent().context("checkout root missing")?;
    if !location.path.is_absolute()
        || location
            .path
            .components()
            .any(|part| matches!(part, Component::ParentDir))
        || owner != std::ffi::OsStr::new(&repo.owner)
        || reserved.file_name() != Some(std::ffi::OsStr::new(SPARE_DIR_NAME))
    {
        bail!("spare record is outside its reserved repository namespace");
    }
    let root = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(root)?;
    let opened = (|| {
        let reserved = open_child_dir(&root, &CString::new(SPARE_DIR_NAME)?, true)?;
        open_child_dir(&reserved, &CString::new(repo.owner.as_str())?, true)
    })();
    let namespace = match opened {
        Ok(namespace) => namespace,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    location
        .identity
        .verify(&namespace)
        .context("spare namespace was replaced")?;
    Ok(Some(namespace))
}

/// Cleanup recognizes only this repository's ready slot and generated names.
/// Other repositories and unknown files in the shared owner directory stay
/// untouched, and cannot by themselves keep this repository's record alive.
/// The return value says whether to retain the location. Independently,
/// `removed` records any completed tree removal across all locations,
/// including one followed by an error here or in the record update.
/// Only the initial listing is injectable. A claim can win the race with
/// that snapshot, so retirement always relies on a fresh listing.
///
/// A folder that can't be removed (nested too deeply, say, or write-protected)
/// doesn't stop the removal of the others (R-RAE6N). The sweep still fails in the
/// end, with the first failure, so the caller keeps the location recorded and a
/// later cleanup tries them all again (R-MYDGV). Further failures are logged here,
/// so a folder that never goes away can't hide a new problem with another one.
fn sweep_namespace(
    location: &mut Namespace,
    repo: &GithubRepo,
    live: &LiveClaims,
    evict: bool,
    removed: &mut bool,
    list: impl FnOnce(&fs::File) -> anyhow::Result<Vec<CString>>,
    sync_namespace: &mut impl FnMut(&fs::File) -> std::io::Result<()>,
) -> anyhow::Result<bool> {
    let Some(namespace) = open_namespace(location, repo)? else {
        return Ok(false);
    };
    let names = list(&namespace)?;
    let mut first_failure = None;
    let mut failures = 0;
    for name in names {
        let swept = (|| -> anyhow::Result<()> {
            let Ok(text) = name.to_str() else {
                return Ok(());
            };
            if text == repo.name {
                let expected = location
                    .ready
                    .context("ready spare has no recorded identity")?;
                let directory = match open_child_dir(&namespace, &name, true) {
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                    result => result?,
                };
                expected
                    .verify(&directory)
                    .context("ready spare was replaced")?;
                if evict && discard_child(&namespace, &name, expected, repo, &location.path)? {
                    *removed = true;
                    location.ready = None;
                }
            } else if let Some(kind) = private_name(&repo.name, text) {
                if let PrivateName::Claimed {
                    session,
                    generation,
                } = &kind
                    && live.protects(session, *generation)
                {
                    return Ok(());
                }
                // Dedicated namespace ownership covers even a mkdir whose process
                // died before recording a per-tree identity. Verify the anchor
                // first, then capture the actual child before parking and removing.
                let directory = open_child_dir(&namespace, &name, true)?;
                let expected = DirectoryEvidence::capture(&directory)?;
                *removed |= discard_child(&namespace, &name, expected, repo, &location.path)?;
            }
            Ok(())
        })();
        if let Err(error) = swept {
            failures += 1;
            let error = error.context(format!("cleaning up {name:?}"));
            if first_failure.is_none() {
                first_failure = Some(error);
            } else {
                tracing::warn!(
                    repository = %format!("{}/{}", repo.owner, repo.name),
                    path = ?location.path, error = ?format!("{error:#}"),
                    "another spare folder could not be cleaned up"
                );
            }
        }
    }
    // The caller keeps the original evidence on a failure, so nothing is about to
    // be forgotten and the barrier below has nothing to protect yet.
    if let Some(error) = first_failure {
        let folders = if failures == 1 { "folder" } else { "folders" };
        return Err(error.context(format!("Could not remove {failures} checkout {folders}")));
    }
    // Re-read after removal: directory iteration during mutation can skip an
    // entry, and absence of the ready slot alone never proves a root empty.
    let remains = namespace_names(&namespace, MAX_NAMESPACE_ENTRIES)?
        .iter()
        .any(|name| {
            name.to_str()
                .is_ok_and(|name| name == repo.name || private_name(&repo.name, name).is_some())
        });
    // Checkout roots and private records may live on different filesystems.
    // Sync the namespace before a record forgets a ready identity or location,
    // including an absence-only retry after a prior failed barrier.
    sync_namespace(&namespace)
        .context("syncing spare namespace before retiring ownership evidence")?;
    Ok(remains)
}

/// Collect child components from an opened namespace, without reopening its
/// pathname or following anything it contains. A read failure keeps the record.
fn namespace_names(namespace: &fs::File, cap: usize) -> anyhow::Result<Vec<CString>> {
    let mut names = Vec::new();
    let mut entries = rustix::fs::Dir::read_from(namespace)?;
    for _ in 0..cap {
        let Some(entry) = entries.next() else {
            return Ok(names);
        };
        let entry = entry?;
        let name = entry.file_name();
        if name.to_bytes() != b"." && name.to_bytes() != b".." {
            names.push(name.to_owned());
        }
    }
    bail!(
        "spare namespace scan reached its {cap}-entry limit without proving completion; record retained"
    )
}

/// Rename before recursively removing, then verify the opened moved object.
/// Return false only if the ready slot disappeared before we could park
/// it. A take races both the open and the rename (R-KK22G). After the
/// rename, even a missing directory is a failure. An ordinary replacement
/// never inherits a previous object's authority.
/// The completion event uses the selected name and namespace, even after the
/// object has moved; it retains partial traversal counts on removal failure.
fn discard_child(
    namespace: &fs::File,
    name: &CStr,
    expected: DirectoryEvidence,
    repo: &GithubRepo,
    location: &Path,
) -> anyhow::Result<bool> {
    let started = Instant::now();
    let mut counts = RemovalCounts::default();
    let mut removal = Duration::ZERO;
    let ready_gone = |error: &std::io::Error| {
        name.to_bytes() == repo.name.as_bytes() && error.kind() == std::io::ErrorKind::NotFound
    };
    let result = (|| {
        let selected = match open_child_dir(namespace, name, true) {
            Err(error) if ready_gone(&error) => return Ok(false),
            result => result?,
        };
        expected.verify(&selected)?;
        let trash = trash_name(&repo.name);
        match rename_at_noreplace(namespace.as_raw_fd(), name, namespace.as_raw_fd(), &trash) {
            Err(error) if ready_gone(&error) => return Ok(false),
            result => result?,
        }
        let moved = open_child_dir(namespace, &trash, true)?;
        expected.verify(&moved)?;
        let removing = Instant::now();
        let result = remove_opened_tree(namespace, &moved, &trash, &mut counts);
        removal = removing.elapsed();
        // The folder is still there, under this name and no longer the selected
        // one, so the message has to say where to find it.
        result.with_context(|| format!("removing it as {trash:?}"))?;
        Ok(true)
    })();
    tracing::info!(
        repository = ?format!("{}/{}", repo.owner, repo.name),
        spare_name = ?name, path = ?location,
        outcome = match &result {
            Ok(true) => "removed",
            Ok(false) => "already gone",
            Err(_) => "failed",
        },
        total_ms = started.elapsed().as_millis() as u64,
        removal_ms = removal.as_millis() as u64,
        files_removed = counts.files, directories_removed = counts.directories,
        "spare checkout removal finished"
    );
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    /// A parked spare retains its original name in diagnostics, so an operator
    /// can identify the selected object rather than a newly minted trash UUID.
    #[farhelm_testtrace::test]
    fn discard_logs_original_spare_name_and_counts() {
        let mut fixture = Fixture::new(31);
        let ready = fixture.ready();
        assert_eq!(fs::read(ready.join("marker")).unwrap(), b"ready spare");
        let namespace = fs::File::open(&fixture.location.path).unwrap();
        discard_child(
            &namespace,
            c"repo",
            fixture.location.ready.unwrap(),
            &fixture.repo,
            &fixture.location.path,
        )
        .unwrap();
        assert!(!ready.exists());
        let lines = farhelm_testtrace::current_capture()
            .unwrap()
            .matching("spare checkout removal finished")
            .unwrap();
        assert_eq!(lines.len(), 1);
        let fields = &lines[0].fields;
        assert_eq!(
            fields.get("repository"),
            Some(&format!("{:?}", "example/repo"))
        );
        assert_eq!(fields.get("spare_name"), Some(&format!("{:?}", c"repo")));
        assert_eq!(
            fields.get("path"),
            Some(&format!("{:?}", fixture.location.path))
        );
        assert_eq!(fields.get("outcome").map(String::as_str), Some("removed"));
        assert_eq!(fields.get("files_removed").map(String::as_str), Some("1"));
        assert_eq!(
            fields.get("directories_removed").map(String::as_str),
            Some("1")
        );
    }

    /// Producer publication must leave either private building content or an
    /// identity-recorded ready slot, never an unrecorded partially built slot.
    #[farhelm_testtrace::test]
    fn producer_records_before_publication_and_skips_occupied_slot() {
        let fixture = Fixture::new(1);
        let root = fixture.location.path.parent().unwrap().parent().unwrap();
        let root_identity = DirectoryEvidence::capture(&fs::File::open(root).unwrap()).unwrap();
        let prepared = prepare(&fixture.cache, &fixture.repo, root, root_identity)
            .unwrap()
            .unwrap();
        let record = fixture.record();
        assert_eq!(record.locations.len(), 1);
        assert!(record.locations[0].ready.is_none());
        assert!(prepared.target.path().is_dir());
        assert!(!fixture.location.path.join(&fixture.repo.name).exists());
        fs::write(prepared.target.path().join("content"), "complete clone").unwrap();
        prepared
            .record_ready(&fixture.cache, &crate::files::RealFs)
            .unwrap();
        assert!(fixture.record().locations[0].ready.is_some());
        prepared.publish().unwrap();
        prepared.sync_published().unwrap();
        assert_eq!(
            fs::read_to_string(
                fixture
                    .location
                    .path
                    .join(&fixture.repo.name)
                    .join("content")
            )
            .unwrap(),
            "complete clone"
        );
        assert!(
            prepare(&fixture.cache, &fixture.repo, root, root_identity)
                .unwrap()
                .is_none()
        );
    }

    /// Deleting the hidden folder of ready checkouts must not stop Farhelm from
    /// preparing new ones (R-9D0NT). The folder is shared by an owner's
    /// repositories: whichever of them is prepared first makes it anew, and the
    /// others then find a folder their records don't know. Before, each of those
    /// refused it on every later attempt.
    ///
    /// Specified: after the deletion, preparing the second repository succeeds
    /// and records the new folder's identity with no ready checkout. The first
    /// one's ready checkout, already published in that folder, is untouched. An
    /// occupied ready slot without a recorded identity is still refused, and the
    /// record then stays as it was.
    #[farhelm_testtrace::test]
    fn a_replaced_namespace_at_the_current_root_is_recorded_afresh() {
        let fixture = Fixture::new(1);
        let namespace = &fixture.location.path;
        let hidden = namespace.parent().unwrap();
        let root = hidden.parent().unwrap();
        let root_identity = DirectoryEvidence::capture(&fs::File::open(root).unwrap()).unwrap();
        let other_repo =
            farhelm_proto::github_checkout::parse_github_repo("example/other").unwrap();
        let other_cache = crate::repo_cache::path(&fixture.state, &other_repo);
        let publish = |cache: &Path, repo: &GithubRepo, marker: &str| {
            let prepared = prepare(cache, repo, root, root_identity).unwrap().unwrap();
            fs::write(prepared.target.path().join("marker"), marker).unwrap();
            prepared.record_ready(cache, &crate::files::RealFs).unwrap();
            prepared.publish().unwrap();
        };
        publish(&fixture.cache, &fixture.repo, "before");
        publish(&other_cache, &other_repo, "before");
        let old = fixture.record().locations[0].clone();
        assert!(old.ready.is_some(), "premise: a ready checkout is recorded");

        // Parked rather than deleted, so the new folder can't get the old one's
        // inode number and the identities are sure to differ.
        fs::rename(hidden, root.join("parked")).unwrap();
        publish(&other_cache, &other_repo, "after");
        let new = DirectoryEvidence::capture(&fs::File::open(namespace).unwrap()).unwrap();
        assert_ne!(new, old.identity, "premise: the folder was replaced");

        // A ready slot that no record explains is refused before anything is
        // written, so the old evidence is still there afterwards.
        let slot = namespace.join(&fixture.repo.name);
        fs::create_dir(&slot).unwrap();
        assert!(prepare(&fixture.cache, &fixture.repo, root, root_identity).is_err());
        let kept = fixture.record();
        assert_eq!(kept.locations.len(), 1);
        assert_eq!(kept.locations[0].identity, old.identity);
        assert_eq!(kept.locations[0].ready, old.ready);
        fs::remove_dir(&slot).unwrap();

        let prepared = prepare(&fixture.cache, &fixture.repo, root, root_identity)
            .unwrap()
            .expect("a building folder in the new namespace");
        assert!(prepared.target.path().is_dir());
        let record = fixture.record();
        assert_eq!(record.locations.len(), 1);
        assert_eq!(record.locations[0].identity, new);
        assert_eq!(record.locations[0].ready, None);
        assert_eq!(
            fs::read_to_string(namespace.join("other/marker")).unwrap(),
            "after"
        );
    }

    /// A leftover that Farhelm can't delete must cost disk space and nothing else
    /// (R-RAE6N, R-MYDGV). Before, the first such folder ended the cleanup, so the
    /// ones after it stayed too, and the failure ended every later attempt to
    /// prepare a ready checkout for that repository.
    ///
    /// Specified: with one unfinished build nested deeper than the remover goes,
    /// one that holds a write-protected folder with a file in it, and an ordinary
    /// one, a single cleanup parks the first two under trash names and removes the
    /// third. It reports a failure and keeps the location recorded, and preparing
    /// then succeeds in that same location. Two undeletable folders make the test
    /// independent of the order in which the directory lists them: a cleanup that
    /// ends at its first failure can park only one. Both failures name the folder
    /// as it is on disk now, one in the error and one in the log. Once the
    /// write-protected folder can be deleted, the next cleanup removes it.
    #[farhelm_testtrace::test]
    fn undeletable_leftovers_stop_neither_the_cleanup_nor_the_next_build() {
        use std::os::unix::fs::PermissionsExt;

        let fixture = Fixture::new(1);
        let deep = fixture.building();
        let nested = "d/".repeat(40);
        fs::create_dir_all(deep.join(&nested)).unwrap();
        let protected = fixture.building();
        let locked = protected.join("locked");
        fs::create_dir(&locked).unwrap();
        fs::write(locked.join("file"), "kept").unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();
        assert!(
            fs::remove_file(locked.join("file")).is_err(),
            "premise: this account can't delete from a write-protected folder"
        );
        let ordinary = fixture.building();
        fixture.remember(vec![fixture.location.clone()]);

        let swept = discard_except(&fixture.cache, &fixture.repo, None);

        let left: Vec<PathBuf> = fs::read_dir(&fixture.location.path)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        // Give the temporary directory's own cleanup its access back before any
        // assertion can end the test.
        for path in &left {
            let locked = path.join("locked");
            if locked.exists() {
                fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();
            }
        }
        let error = format!("{:#}", swept.unwrap_err());
        assert!(error.contains("2 checkout folders"), "{error}");
        assert_eq!(left.len(), 2, "the ordinary leftover is gone: {left:?}");
        for path in &left {
            let name = path.file_name().unwrap().to_str().unwrap();
            assert_eq!(
                private_name("repo", name),
                Some(PrivateName::Trash),
                "{name}"
            );
        }
        assert!(left.iter().any(|path| path.join(&nested).is_dir()));
        assert!(left.iter().any(|path| path.join("locked/file").is_file()));
        assert!(!deep.exists() && !protected.exists() && !ordinary.exists());
        let record = fixture.record();
        assert_eq!(record.locations.len(), 1);
        assert_eq!(record.locations[0].identity, fixture.location.identity);

        let logged = farhelm_testtrace::current_capture()
            .unwrap()
            .matching("another spare folder could not be cleaned up")
            .unwrap();
        assert_eq!(logged.len(), 1);
        let messages = [error.as_str(), logged[0].fields["error"].as_str()];
        for path in &left {
            let name = path.file_name().unwrap().to_str().unwrap();
            assert!(
                messages.iter().any(|message| message.contains(name)),
                "{name} is named in {messages:?}"
            );
        }

        assert!(discard_except(&fixture.cache, &fixture.repo, None).is_err());
        let left: Vec<PathBuf> = fs::read_dir(&fixture.location.path)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(left.len(), 1, "only the deep one is left: {left:?}");
        assert!(left[0].join(&nested).is_dir());

        let hidden = fixture.location.path.parent().unwrap();
        let root = hidden.parent().unwrap();
        let root_identity = DirectoryEvidence::capture(&fs::File::open(root).unwrap()).unwrap();
        let prepared = prepare(&fixture.cache, &fixture.repo, root, root_identity)
            .unwrap()
            .expect("a building folder beside the leftover");
        assert!(prepared.target.path().is_dir());
    }

    /// A slow record fsync is not permission to publish a replacement observed
    /// later at the same generated name. Final rename retains the identity check.
    #[farhelm_testtrace::test]
    fn producer_refuses_building_replaced_after_ready_record() {
        let fixture = Fixture::new(1);
        let root = fixture.location.path.parent().unwrap().parent().unwrap();
        let expected = DirectoryEvidence::capture(&fs::File::open(root).unwrap()).unwrap();
        let prepared = prepare(&fixture.cache, &fixture.repo, root, expected)
            .unwrap()
            .unwrap();
        prepared
            .record_ready(&fixture.cache, &crate::files::RealFs)
            .unwrap();
        let old = fixture
            .location
            .path
            .join(format!(".repo:trash-{}", uuid::Uuid::new_v4()));
        fs::rename(prepared.target.path(), &old).unwrap();
        fs::create_dir(prepared.target.path()).unwrap();
        fs::write(prepared.target.path().join("foreign"), "replacement").unwrap();
        assert!(prepared.publish().is_err());
        assert!(!fixture.location.path.join(&fixture.repo.name).exists());
        assert_eq!(
            fs::read_to_string(prepared.target.path().join("foreign")).unwrap(),
            "replacement"
        );
        assert!(old.is_dir());
    }

    /// The ready name belongs to takers immediately after rename, even before
    /// publication returns. A successful claim must not turn publication into
    /// failure or skip its later parent barrier, which would lose replenishment.
    #[farhelm_testtrace::test]
    fn publication_and_barrier_accept_a_slot_taken_before_publish_returns() {
        let fixture = Fixture::new(1);
        let root = fixture.location.path.parent().unwrap().parent().unwrap();
        let identity = DirectoryEvidence::capture(&fs::File::open(root).unwrap()).unwrap();
        let prepared = prepare(&fixture.cache, &fixture.repo, root, identity)
            .unwrap()
            .unwrap();
        fs::write(prepared.target.path().join("complete"), "owned clone").unwrap();
        prepared
            .record_ready(&fixture.cache, &crate::files::RealFs)
            .unwrap();
        let claim = claim_name(&fixture.repo.name, &uuid::Uuid::new_v4().to_string(), 0).unwrap();
        prepared
            .publish_using(|namespace, from, to| {
                rename_at_noreplace(namespace.as_raw_fd(), from, namespace.as_raw_fd(), to)?;
                // This seam owns the real publication syscall, then performs the
                // shim's real claim before publication can make any later lookup.
                rename_at_noreplace(namespace.as_raw_fd(), to, namespace.as_raw_fd(), &claim)
            })
            .unwrap();
        assert!(!fixture.location.path.join(&fixture.repo.name).exists());
        assert_eq!(
            fs::read(
                fixture
                    .location
                    .path
                    .join(claim.to_str().unwrap())
                    .join("complete")
            )
            .unwrap(),
            b"owned clone"
        );
        prepared.sync_published().unwrap();
    }

    /// Runtime off/root cleanup cannot prove a claim abandoned: a live shim may
    /// claim after any snapshot. Keep its location until exact startup cleanup.
    #[farhelm_testtrace::test]
    fn runtime_discard_keeps_all_claims_for_startup() {
        let mut fixture = Fixture::new(1);
        let ready = fixture.ready();
        let claim = fixture.claim(&uuid::Uuid::new_v4().to_string(), 0);
        let building = fixture.building();
        fixture.remember(vec![fixture.location.clone()]);
        discard_except(&fixture.cache, &fixture.repo, None).unwrap();
        assert!(!ready.exists());
        assert!(!building.exists());
        assert!(claim.join("partial").is_file());
        assert_eq!(fixture.record().locations.len(), 1);
        sweep(
            &fixture.cache,
            &fixture.repo,
            &LiveClaims::default(),
            false,
            &mut false,
        )
        .unwrap();
        assert!(!claim.exists());
        assert!(!fixture.cache.with_extension("spare.json").exists());
    }

    /// Keep cache locks, private records, checkout roots and all retained
    /// content in one owned temporary tree. No child or test environment changes.
    struct Fixture {
        _directory: tempfile::TempDir,
        state: PathBuf,
        cache: PathBuf,
        repo: GithubRepo,
        location: Namespace,
    }

    impl Fixture {
        /// Backdate the real cache lock so eviction uses the production clock
        /// and flock path, not a parallel test-only retention implementation.
        fn new(age_days: u64) -> Self {
            let directory = tempfile::tempdir().unwrap();
            let root = directory.path().canonicalize().unwrap();
            let state = root.join("state");
            let repo = farhelm_proto::github_checkout::parse_github_repo("example/repo").unwrap();
            let cache = crate::repo_cache::path(&state, &repo);
            let lock = crate::repo_cache::acquire(&cache).unwrap();
            fs::create_dir(&cache).unwrap();
            fs::write(cache.join("objects"), "cache objects").unwrap();
            let modified = SystemTime::now() - Duration::from_secs(age_days * 24 * 60 * 60);
            fs::File::open(cache.with_extension("lock"))
                .unwrap()
                .set_times(fs::FileTimes::new().set_modified(modified))
                .unwrap();
            assert_eq!(lock.modified().unwrap(), modified);
            drop(lock);
            let path = root
                .join("checkouts")
                .join(SPARE_DIR_NAME)
                .join(&repo.owner);
            fs::create_dir_all(&path).unwrap();
            let identity = DirectoryEvidence::capture(&fs::File::open(&path).unwrap()).unwrap();
            let location = Namespace {
                path,
                identity,
                ready: None,
            };
            Self {
                _directory: directory,
                state,
                cache,
                repo,
                location,
            }
        }

        /// Establish the ready identity before testing its retention or removal.
        /// The marker distinguishes replacement content from the original spare.
        fn ready(&mut self) -> PathBuf {
            let path = self.location.path.join(&self.repo.name);
            fs::create_dir(&path).unwrap();
            fs::write(path.join("marker"), "ready spare").unwrap();
            self.location.ready =
                Some(DirectoryEvidence::capture(&fs::File::open(&path).unwrap()).unwrap());
            path
        }

        /// A partial builder may have no per-tree record. Only the verified
        /// namespace and this strict generated name authorize its recovery.
        fn building(&self) -> PathBuf {
            let path = self
                .location
                .path
                .join(format!(".repo:building-{}", uuid::Uuid::new_v4()));
            fs::create_dir(&path).unwrap();
            fs::write(path.join("partial"), "partial clone").unwrap();
            path
        }

        /// Claim names bind cleanup to one accepted launch, not a session's
        /// newer generation. A marker makes unintended recursive removal visible.
        fn claim(&self, session: &str, generation: i64) -> PathBuf {
            let path = self
                .location
                .path
                .join(format!(".repo:claimed-{session}-{generation}"));
            fs::create_dir(&path).unwrap();
            fs::write(path.join("partial"), "claimed clone").unwrap();
            path
        }

        /// Write only the ownership premise needed by recovery tests. Producer
        /// tests above use prepare/record_ready rather than this fixture shortcut.
        fn remember(&self, locations: Vec<Namespace>) {
            fs::write(
                self.cache.with_extension("spare.json"),
                serde_json::to_vec(&SpareRecord { locations }).unwrap(),
            )
            .unwrap();
        }

        /// Read back retained recovery evidence after the actual sweep wrote it.
        /// Tests must distinguish a retained location from content left untracked.
        fn record(&self) -> SpareRecord {
            serde_json::from_slice(&fs::read(self.cache.with_extension("spare.json")).unwrap())
                .unwrap()
        }
    }

    /// Recovery accepts the exact generated grammar, never a convenient
    /// substring, UUID alias, negative generation or another repository's name.
    #[farhelm_testtrace::test]
    fn private_names_are_strict_and_repository_scoped() {
        let session = uuid::Uuid::new_v4().to_string();
        assert_eq!(
            private_name("repo", &format!(".repo:building-{session}")),
            Some(PrivateName::Building)
        );
        assert_eq!(
            private_name("repo", &format!(".repo:trash-{session}")),
            Some(PrivateName::Trash)
        );
        assert_eq!(
            private_name("repo", &format!(".repo:claimed-{session}-7")),
            Some(PrivateName::Claimed {
                session: session.clone(),
                generation: 7
            })
        );
        for name in [
            format!(".other:building-{session}"),
            format!("prefix.repo:building-{session}"),
            format!(".repo:building-{}", session.replace('-', "")),
            format!(".repo:claimed-{session}-07"),
            format!(".repo:claimed-{session}--1"),
            format!(".repo:trash-{session}-extra"),
            format!(".repo.building-{session}"),
        ] {
            assert_eq!(private_name("repo", &name), None, "{name}");
        }
    }

    /// Repository names can look exactly like the old private grammar. Their
    /// ready slots must survive another repository's eviction even though both
    /// records share one owner namespace and the other repository's cache is locked.
    #[farhelm_testtrace::test]
    fn generated_names_preserve_other_repository_ready_slots() {
        let id = uuid::Uuid::new_v4();
        for old_basename in [
            format!(".repo.building-{id}"),
            format!(".repo.trash-{id}"),
            format!(".repo.claimed-{id}-7"),
        ] {
            let mut fixture = Fixture::new(31);
            let ready = fixture.ready();
            let building = fixture.building();
            let claim = fixture.claim(&uuid::Uuid::new_v4().to_string(), 7);
            fixture.remember(vec![fixture.location.clone()]);
            let other_repo = farhelm_proto::github_checkout::parse_github_repo(&format!(
                "example/{old_basename}"
            ))
            .expect("the real repository parser accepts the old generated-looking basename");
            assert_eq!(other_repo.name, old_basename);
            assert!(
                farhelm_proto::github_checkout::parse_github_repo(&format!(
                    "example/.repo:building-{id}"
                ),)
                .is_err(),
                "the new private delimiter must be outside the repository alphabet"
            );
            let other_cache = crate::repo_cache::path(&fixture.state, &other_repo);
            let other_lock = crate::repo_cache::acquire(&other_cache).unwrap();
            let contender =
                crate::launch::PreparationLock::open(&other_cache.with_extension("lock")).unwrap();
            assert!(
                !contender.try_acquire().unwrap(),
                "the other repository is independently in use"
            );
            let other_ready = fixture.location.path.join(&other_repo.name);
            fs::create_dir(&other_ready).unwrap();
            fs::write(other_ready.join("marker"), "other repository ready").unwrap();
            let other_identity =
                DirectoryEvidence::capture(&fs::File::open(&other_ready).unwrap()).unwrap();
            let other_record = other_cache.with_extension("spare.json");
            let mut other_location = fixture.location.clone();
            other_location.ready = Some(other_identity);
            let other_bytes = serde_json::to_vec(&SpareRecord {
                locations: vec![other_location],
            })
            .unwrap();
            fs::write(&other_record, &other_bytes).unwrap();
            assert!(ready.exists() && building.exists() && claim.exists());
            assert_eq!(
                fs::read_to_string(other_ready.join("marker")).unwrap(),
                "other repository ready"
            );
            other_identity
                .verify(&fs::File::open(&other_ready).unwrap())
                .unwrap();

            crate::repo_cache::sweep(&fixture.state, &LiveClaims::default()).unwrap();

            assert!(!ready.exists() && !building.exists() && !claim.exists());
            assert!(!fixture.cache.exists());
            assert!(!fixture.cache.with_extension("spare.json").exists());
            assert_eq!(
                fs::read_to_string(other_ready.join("marker")).unwrap(),
                "other repository ready"
            );
            other_identity
                .verify(&fs::File::open(&other_ready).unwrap())
                .unwrap();
            assert_eq!(fs::read(&other_record).unwrap(), other_bytes);
            drop(other_lock);
        }
    }

    /// A take can claim the listed ready slot without the sweep's lock.
    /// Losing that race leaves the claim and its location intact and
    /// counts as neither a removal nor a failed clear.
    #[farhelm_testtrace::test]
    fn take_between_listing_and_removal_keeps_the_claim_without_failing() {
        let mut fixture = Fixture::new(1);
        let ready = fixture.ready();
        let claim = claim_name("repo", &uuid::Uuid::new_v4().to_string(), 3).unwrap();
        let claimed = fixture.location.path.join(claim.to_str().unwrap());
        assert!(ready.join("marker").is_file() && !claimed.exists());
        let mut removed = false;
        let retained = sweep_namespace(
            &mut fixture.location,
            &fixture.repo,
            &LiveClaims {
                uncertain: true,
                ..Default::default()
            },
            true,
            &mut removed,
            |namespace| {
                let names = namespace_names(namespace, MAX_NAMESPACE_ENTRIES)?;
                assert!(names.iter().any(|name| name.as_c_str() == c"repo"));
                let fd = namespace.as_raw_fd();
                rename_at_noreplace(fd, c"repo", fd, &claim)?;
                Ok(names)
            },
            &mut |namespace| namespace.sync_all(),
        )
        .unwrap();
        assert!(retained && !removed);
        assert!(!ready.exists());
        assert_eq!(fs::read(claimed.join("marker")).unwrap(), b"ready spare");
    }

    /// A failed record replacement displaces the location failure in the
    /// caller's result. Both diagnostics must survive that combination.
    #[farhelm_testtrace::test]
    fn failed_record_write_logs_the_displaced_location_error() {
        let fixture = Fixture::new(1);
        fixture.remember(vec![fixture.location.clone()]);
        let record = fixture.cache.with_extension("spare.json");
        assert!(record.is_file());
        let error = sweep_locations(
            &fixture.cache,
            &fixture.repo,
            &LiveClaims::default(),
            &|_| true,
            &mut false,
            &mut |_| {
                // The record has been read. A directory in its place
                // refuses the staged file's rename even when run as root.
                fs::remove_file(&record)?;
                fs::create_dir(&record)?;
                assert!(record.is_dir());
                Err(std::io::Error::other("fixture namespace barrier failed"))
            },
        )
        .unwrap_err();
        assert!(
            error
                .downcast_ref::<std::io::Error>()
                .unwrap()
                .raw_os_error()
                .is_some()
        );
        let lines = farhelm_testtrace::current_capture()
            .unwrap()
            .matching("spare location could not be cleaned up before record write failed")
            .unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].fields["repository"], "example/repo");
        assert!(lines[0].fields["error"].contains("fixture namespace barrier failed"));
    }

    /// Deletion can succeed while its directory fsync fails. Both that first
    /// failure and an absence-only retry must retain the original ready identity
    /// and location until the checkout filesystem confirms the mutation durable.
    #[farhelm_testtrace::test]
    fn namespace_sync_failure_retains_original_evidence_until_durable_retry() {
        let mut fixture = Fixture::new(31);
        let ready = fixture.ready();
        fixture.remember(vec![fixture.location.clone()]);
        let record_path = fixture.cache.with_extension("spare.json");
        let original = fs::read(&record_path).unwrap();
        assert_eq!(
            fs::read_to_string(ready.join("marker")).unwrap(),
            "ready spare"
        );
        let mut failed_barriers = 0;
        for attempt in 0..2 {
            if attempt == 1 {
                assert!(
                    !ready.exists(),
                    "the second attempt must be an absence-only retry"
                );
                assert!(
                    namespace_names(&fs::File::open(&fixture.location.path).unwrap(), 16)
                        .unwrap()
                        .is_empty()
                );
            }
            let mut removed = false;
            let result = sweep_locations(
                &fixture.cache,
                &fixture.repo,
                &LiveClaims::default(),
                &|_| true,
                &mut removed,
                &mut |namespace| {
                    fixture.location.identity.verify(namespace).unwrap();
                    assert!(
                        !ready.exists(),
                        "removal must precede the actual namespace barrier"
                    );
                    failed_barriers += 1;
                    Err(std::io::Error::other("injected namespace fsync failure"))
                },
            );
            assert!(result.is_err());
            assert_eq!(removed, attempt == 0);
            assert_eq!(failed_barriers, attempt + 1);
            assert!(!ready.exists());
            assert_eq!(fs::read(&record_path).unwrap(), original);
            let retained = fixture.record();
            assert_eq!(retained.locations.len(), 1);
            assert_eq!(retained.locations[0].path, fixture.location.path);
            assert_eq!(retained.locations[0].ready, fixture.location.ready);
        }
        let mut successful_barriers = 0;
        sweep_locations(
            &fixture.cache,
            &fixture.repo,
            &LiveClaims::default(),
            &|_| true,
            &mut false,
            &mut |namespace| {
                fixture.location.identity.verify(namespace).unwrap();
                successful_barriers += 1;
                namespace.sync_all()
            },
        )
        .unwrap();
        assert_eq!(successful_barriers, 1);
        assert!(!ready.exists());
        assert!(!record_path.exists());
    }

    /// A namespace replacement must not transfer the old record's authority,
    /// even when its replacement contains perfectly generated cleanup names.
    #[farhelm_testtrace::test]
    fn replaced_namespace_and_invalid_record_paths_are_retained() {
        let fixture = Fixture::new(31);
        let building = fixture.building();
        fixture.remember(vec![fixture.location.clone()]);
        let parked = fixture.location.path.with_file_name("parked");
        fs::rename(&fixture.location.path, &parked).unwrap();
        fs::create_dir(&fixture.location.path).unwrap();
        let replacement = fixture.building();
        assert!(
            sweep(
                &fixture.cache,
                &fixture.repo,
                &LiveClaims::default(),
                true,
                &mut false
            )
            .is_err()
        );
        assert_eq!(
            fs::read_to_string(replacement.join("partial")).unwrap(),
            "partial clone"
        );
        assert!(
            parked
                .join(building.file_name().unwrap())
                .join("partial")
                .exists()
        );
        assert_eq!(fixture.record().locations.len(), 1);

        let mut invalid = fixture.location.clone();
        invalid.path = parked;
        fixture.remember(vec![invalid]);
        assert!(
            sweep(
                &fixture.cache,
                &fixture.repo,
                &LiveClaims::default(),
                true,
                &mut false
            )
            .is_err()
        );
        assert!(replacement.join("partial").exists());
    }

    /// Namespace ownership does not adopt a replacement ready slot. Its own
    /// recorded identity is required independently of private-leftover recovery.
    #[farhelm_testtrace::test]
    fn replaced_ready_spare_is_not_adopted() {
        let mut fixture = Fixture::new(31);
        let ready = fixture.ready();
        fixture.remember(vec![fixture.location.clone()]);
        fs::rename(&ready, fixture.location.path.join("saved-original")).unwrap();
        fs::create_dir(&ready).unwrap();
        fs::write(ready.join("marker"), "replacement").unwrap();
        assert!(
            sweep(
                &fixture.cache,
                &fixture.repo,
                &LiveClaims::default(),
                true,
                &mut false
            )
            .is_err()
        );
        assert_eq!(
            fs::read_to_string(ready.join("marker")).unwrap(),
            "replacement"
        );
        assert_eq!(fixture.record().locations[0].ready, fixture.location.ready);
    }

    /// Following a reserved-container symlink would select the same recorded
    /// owner inode while escaping confinement. The lookup itself must refuse it.
    #[farhelm_testtrace::test]
    fn reserved_ancestor_symlink_is_refused_even_with_matching_namespace_identity() {
        let fixture = Fixture::new(31);
        let building = fixture.building();
        fixture.remember(vec![fixture.location.clone()]);
        let container = fixture.location.path.parent().unwrap();
        let parked = container.with_file_name("parked-spares");
        fs::rename(container, &parked).unwrap();
        std::os::unix::fs::symlink(&parked, container).unwrap();
        assert_eq!(
            DirectoryEvidence::capture(&fs::File::open(&fixture.location.path).unwrap()).unwrap(),
            fixture.location.identity
        );
        assert!(
            sweep(
                &fixture.cache,
                &fixture.repo,
                &LiveClaims::default(),
                true,
                &mut false
            )
            .is_err()
        );
        assert!(building.join("partial").exists());
        assert_eq!(fixture.record().locations.len(), 1);
    }

    /// A mount-like child-open refusal stops the actual shared recursive
    /// remover. Never substitute a pathname delete after confinement fails.
    #[farhelm_testtrace::test]
    fn confined_spare_removal_keeps_mount_contents() {
        let fixture = Fixture::new(31);
        let name = CString::new(format!(".repo:trash-{}", uuid::Uuid::new_v4())).unwrap();
        let trash = fixture.location.path.join(name.to_str().unwrap());
        fs::create_dir(&trash).unwrap();
        fs::create_dir(trash.join("mounted")).unwrap();
        fs::write(trash.join("mounted/precious"), "outside mount").unwrap();
        let parent = fs::File::open(&fixture.location.path).unwrap();
        let directory = open_child_dir(&parent, &name, true).unwrap();
        let mut refused = false;
        let result = crate::checkout_trash::remove_opened_tree_with(
            &parent,
            &directory,
            &name,
            &mut RemovalCounts::default(),
            &mut |parent, name| {
                if name.to_bytes() == b"mounted" {
                    refused = true;
                    Err(std::io::Error::from_raw_os_error(libc::EXDEV))
                } else {
                    open_child_dir(parent, name, true)
                }
            },
        );
        assert!(
            refused,
            "the real traversal must reach the injected mount boundary"
        );
        assert!(result.is_err());
        assert_eq!(
            fs::read_to_string(trash.join("mounted/precious")).unwrap(),
            "outside mount"
        );
    }

    /// Even without a held cache lock, a launch may be using a claim.
    /// Every runtime mode must keep it and its recovery evidence (R-2RM31).
    /// The lock, while held, protects the entire repository.
    #[farhelm_testtrace::test]
    fn runtime_sweeps_skip_locks_and_protect_every_claim() {
        use crate::repo_cache::{SweepMode, acquire, open_lock, sweep_runtime};
        for mode in [
            SweepMode::Age30Days,
            SweepMode::DiscardReadyOnly,
            SweepMode::ClearAll,
        ] {
            let mut fixture = Fixture::new(if mode == SweepMode::Age30Days { 31 } else { 1 });
            let ready = fixture.ready();
            let claim = fixture.claim(&uuid::Uuid::new_v4().to_string(), 3);
            fixture.remember(vec![fixture.location.clone()]);
            let lock = acquire(&fixture.cache).unwrap();
            assert!(!open_lock(&fixture.cache).unwrap().try_acquire().unwrap());
            assert!(claim.join("partial").is_file() && ready.join("marker").is_file());
            assert!(fixture.cache.join("objects").is_file());

            let sweep = || sweep_runtime(&fixture.state, mode, |_| false);
            let skipped = sweep();
            assert_eq!(skipped.skipped_busy, 1);
            assert_eq!(skipped.cleared_repos, 0);
            assert_eq!(skipped.failures, 0);
            assert!(claim.join("partial").is_file() && ready.join("marker").is_file());
            assert!(fixture.cache.join("objects").is_file());
            drop(lock);

            let cleared = sweep();
            assert_eq!(cleared.cleared_repos, 1);
            assert_eq!(cleared.failures, 0);
            assert!(!ready.exists());
            assert_eq!(fixture.cache.exists(), mode == SweepMode::DiscardReadyOnly);
            assert!(claim.join("partial").is_file());
            assert_eq!(fixture.record().locations.len(), 1);
            assert_eq!(sweep(), farhelm_proto::CheckoutCacheClearResult::default());
            assert!(claim.join("partial").is_file());
        }
    }

    /// The worker may still owe a build while the cache lock is free.
    /// The daily sweep skips that repository. Once eligible, both copies
    /// share the same observation of the lock's age.
    #[farhelm_testtrace::test]
    fn daily_sweep_skips_pending_and_uses_the_cache_clock() {
        use crate::repo_cache::{SweepMode, sweep_runtime};
        for age in [1, 31] {
            let mut fixture = Fixture::new(age);
            let ready = fixture.ready();
            fixture.remember(vec![fixture.location.clone()]);
            assert!(ready.is_dir() && fixture.cache.is_dir());
            let skipped = sweep_runtime(&fixture.state, SweepMode::Age30Days, |repo| {
                repo == "example/repo"
            });
            assert_eq!(skipped.skipped_busy, 1);
            assert!(ready.is_dir() && fixture.cache.is_dir());
            let report = sweep_runtime(&fixture.state, SweepMode::Age30Days, |_| false);
            assert_eq!(report.failures, 0);
            assert_eq!(report.cleared_repos, u32::from(age == 31));
            assert_eq!(ready.exists(), age == 1);
            assert_eq!(fixture.cache.exists(), age == 1);
        }
    }

    /// Ready spares follow the cache's real thirty-day age; private building
    /// debris is removed on either startup, with no separate retention clock.
    #[farhelm_testtrace::test]
    fn cache_eviction_and_spare_retention_share_the_same_observation() {
        for age in [1, 31] {
            let mut fixture = Fixture::new(age);
            let ready = fixture.ready();
            let building = fixture.building();
            fixture.remember(vec![fixture.location.clone()]);
            assert!(ready.join("marker").exists() && building.join("partial").exists());
            crate::repo_cache::sweep(&fixture.state, &LiveClaims::default()).unwrap();
            assert!(!building.exists());
            assert_eq!(ready.exists(), age == 1);
            assert_eq!(fixture.cache.exists(), age == 1);
            assert_eq!(
                fixture.cache.with_extension("spare.json").exists(),
                age == 1
            );
            assert!(fixture.cache.with_extension("lock").exists());
        }
    }

    /// A surviving clone's existing cache flock excludes both eviction and
    /// spare cleanup. Once released, the same sweep can recover both trees.
    #[farhelm_testtrace::test]
    fn held_cache_lock_skips_all_spare_cleanup() {
        let mut fixture = Fixture::new(31);
        let ready = fixture.ready();
        let building = fixture.building();
        fixture.remember(vec![fixture.location.clone()]);
        let lock = crate::repo_cache::acquire(&fixture.cache).unwrap();
        let contender =
            crate::launch::PreparationLock::open(&fixture.cache.with_extension("lock")).unwrap();
        assert!(!contender.try_acquire().unwrap());
        crate::repo_cache::sweep(&fixture.state, &LiveClaims::default()).unwrap();
        assert!(ready.join("marker").exists() && building.join("partial").exists());
        assert!(fixture.cache.exists());
        drop(lock);
        crate::repo_cache::sweep(&fixture.state, &LiveClaims::default()).unwrap();
        assert!(!ready.exists() && !building.exists() && !fixture.cache.exists());
    }

    /// Exact live launch evidence protects its claim through cache eviction.
    /// A different generation is not live merely because its session is.
    #[farhelm_testtrace::test]
    fn live_claim_survives_but_dead_generation_is_cleaned() {
        let fixture = Fixture::new(31);
        let session = uuid::Uuid::new_v4().to_string();
        let live_claim = fixture.claim(&session, 7);
        let dead_claim = fixture.claim(&session, 6);
        fixture.remember(vec![fixture.location.clone()]);
        let mut live = LiveClaims::default();
        live.protected.insert((session, 7));
        crate::repo_cache::sweep(&fixture.state, &live).unwrap();
        assert!(live_claim.join("partial").exists());
        assert!(!dead_claim.exists());
        assert!(!fixture.cache.exists());
        assert_eq!(fixture.record().locations.len(), 1);
        crate::repo_cache::sweep(&fixture.state, &LiveClaims::default()).unwrap();
        assert!(!live_claim.exists());
        assert!(!fixture.cache.with_extension("spare.json").exists());
    }

    /// Failed liveness observation retains every possible claim, while a
    /// generated orphan builder still has no live-clone protection to inherit.
    #[farhelm_testtrace::test]
    fn uncertain_liveness_retains_claims_without_retaining_orphan_builds() {
        let fixture = Fixture::new(1);
        let claim = fixture.claim(&uuid::Uuid::new_v4().to_string(), 1);
        let building = fixture.building();
        fixture.remember(vec![fixture.location.clone()]);
        let live = LiveClaims {
            uncertain: true,
            ..Default::default()
        };
        crate::repo_cache::sweep(&fixture.state, &live).unwrap();
        assert!(claim.join("partial").exists());
        assert!(!building.exists());
        assert_eq!(fixture.record().locations.len(), 1);
    }

    /// A new checkout root must not overwrite the only pointer to an old
    /// live claim. Retire the old location only after its generated objects go.
    #[farhelm_testtrace::test]
    fn old_root_is_remembered_until_its_live_claim_is_gone() {
        let fixture = Fixture::new(1);
        let session = uuid::Uuid::new_v4().to_string();
        let claim = fixture.claim(&session, 2);
        let root = fixture.location.path.ancestors().nth(3).unwrap();
        let new_path = root
            .join("new-checkouts")
            .join(SPARE_DIR_NAME)
            .join(&fixture.repo.owner);
        fs::create_dir_all(new_path.join("repo")).unwrap();
        fs::write(new_path.join("repo/marker"), "new ready").unwrap();
        let new_location = Namespace {
            identity: DirectoryEvidence::capture(&fs::File::open(&new_path).unwrap()).unwrap(),
            ready: Some(
                DirectoryEvidence::capture(&fs::File::open(new_path.join("repo")).unwrap())
                    .unwrap(),
            ),
            path: new_path.clone(),
        };
        fixture.remember(vec![fixture.location.clone(), new_location]);
        let mut live = LiveClaims::default();
        live.protected.insert((session, 2));
        crate::repo_cache::sweep(&fixture.state, &live).unwrap();
        assert!(claim.exists());
        assert_eq!(fixture.record().locations.len(), 2);
        crate::repo_cache::sweep(&fixture.state, &LiveClaims::default()).unwrap();
        assert!(!claim.exists());
        assert_eq!(fixture.record().locations.len(), 1);
        assert_eq!(fixture.record().locations[0].path, new_path);
        assert_eq!(
            fs::read_to_string(new_path.join("repo/marker")).unwrap(),
            "new ready"
        );
    }

    /// Missing ready content is not an empty namespace: unrecorded generated
    /// builders are recovered, while near-matching and other-repo names remain.
    #[farhelm_testtrace::test]
    fn generated_orphans_are_cleaned_without_adopting_unknown_names() {
        let fixture = Fixture::new(1);
        let building = fixture.building();
        let unknown = fixture.location.path.join(".repo:building-not-a-uuid");
        let other = fixture
            .location
            .path
            .join(format!(".other:building-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&unknown).unwrap();
        fs::create_dir(&other).unwrap();
        fixture.remember(vec![fixture.location.clone()]);
        assert!(!fixture.location.path.join("repo").exists());
        crate::repo_cache::sweep(&fixture.state, &LiveClaims::default()).unwrap();
        assert!(!building.exists());
        assert!(unknown.exists() && other.exists());
        assert!(!fixture.cache.with_extension("spare.json").exists());
    }

    /// Resource refusal retains ownership and content rather than parsing a
    /// truncated record or treating an incomplete namespace as empty. The
    /// oversized record is otherwise a valid one, so only the byte limit
    /// (R-RX9VA) can refuse it.
    #[farhelm_testtrace::test]
    fn oversized_record_and_incomplete_namespace_scan_fail_closed() {
        let fixture = Fixture::new(1);
        let building = fixture.building();
        fixture.remember(vec![fixture.location.clone()]);
        let record_path = fixture.cache.with_extension("spare.json");
        let mut oversized = fs::read(&record_path).unwrap();
        oversized.resize(usize::try_from(MAX_RECORD_BYTES).unwrap() + 1, b' ');
        assert!(serde_json::from_slice::<SpareRecord>(&oversized).is_ok());
        fs::write(&record_path, &oversized).unwrap();
        let error = sweep(
            &fixture.cache,
            &fixture.repo,
            &LiveClaims::default(),
            false,
            &mut false,
        )
        .expect_err("an oversized record was accepted");
        assert!(
            error
                .to_string()
                .contains(&format!("exceeds the {MAX_RECORD_BYTES}-byte limit")),
            "{error:#}"
        );
        assert!(
            fs::read(&record_path).unwrap() == oversized,
            "the refused record must stay as it was"
        );
        assert_eq!(
            fs::read_to_string(building.join("partial")).unwrap(),
            "partial clone"
        );
        let namespace = fs::File::open(&fixture.location.path).unwrap();
        assert!(namespace_names(&namespace, 1).is_err());
        assert_eq!(
            namespace_names(&namespace, 16).unwrap(),
            vec![CString::new(building.file_name().unwrap().to_str().unwrap()).unwrap()]
        );
        assert!(building.join("partial").exists());
    }
}
