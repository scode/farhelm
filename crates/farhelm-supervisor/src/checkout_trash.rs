//! Permanent cleanup of recorded retired checkouts, separate from archiving.
//!
//! The registry supplies deletion authority; directory names supplied by a
//! client never do. Directory admission protects checks and a journaled rename
//! into the private removal namespace. One supervisor-owned worker then frees
//! space without holding directory admission or a browse-worker permit.
//! Spare recovery reuses only the confined opened-tree traversal below; its
//! namespace ownership and trash rename remain in `spare_checkouts`.

use std::collections::HashSet;
use std::ffi::{CStr, CString};
use std::fs;
use std::os::fd::{AsFd, AsRawFd};
#[cfg(test)]
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, bail};
use farhelm_proto::{
    ArchivedCheckout, CheckoutTrashDeleted, CheckoutTrashIssue, CheckoutTrashListing,
};

use crate::db::Db;
use crate::store::{SessionPathEntry, TrashSession};
use crate::working_copies::{self, AllocationState, WorkingCopyError, WorkingCopyRow};
use rustix::fs::{AtFlags, Dir, Mode, OFlags};

/// One host shares this budget across all requested sizes, rather than granting
/// each checkout a new deadline. A blocked syscall may outlive it; the shared
/// directory worker permit remains held until that syscall returns.
pub(crate) const SIZE_BUDGET: Duration = Duration::from_secs(2);
const SIZE_ENTRY_CAP: usize = 100_000;
/// Three concurrent traversals (two reads and one delete) must leave descriptor
/// headroom for the supervisor on macOS's low default process limit.
const MAX_DEPTH: usize = 32;
/// A finite retry absorbs directory-iterator skips without following a writer
/// that continuously repopulates a checkout forever.
const REMOVAL_RESCANS: usize = 3;
/// Refuse an oversized selection before allocating per-ID state. The control
/// frame already bounds input bytes; this also bounds small-ID request work.
pub(crate) const DELETE_ID_CAP: usize = 10_000;

/// A colon cannot occur in generated checkout names. Four extra bytes leave
/// even a 250-byte archive collision name below the portable 255-byte limit.
/// Keeping the original name makes a pre-rename crash recoverable on this row.
const REMOVING_PREFIX: &str = ".rm:";

/// A reserved destination is durable deletion intent, not proof that its rename
/// completed or that a remover is currently running.
pub(crate) fn is_removing(row: &WorkingCopyRow) -> bool {
    row.archive_destination
        .as_deref()
        .is_some_and(|name| name.starts_with(REMOVING_PREFIX))
}

/// Journal the removal of the zero-member retired archive `id` inside the
/// caller's transaction: the same journal [`retire_archive`] writes before its
/// rename, which is durable deletion intent that startup resumes
/// ([`resume_retirements`]) and that a listing shows as being removed.
///
/// For a Delete that discards its checkout instead of archiving it (an
/// environment Delete that keeps the environment): written in the very
/// transaction that retires the row, so no committed state ever offers the
/// checkout back as an ordinary archive, even across a crash right after it.
/// The rename itself is finished afterwards by [`resume_journaled`].
pub(crate) fn journal_removal(conn: &rusqlite::Connection, id: &str) -> anyhow::Result<()> {
    let row = working_copies::get_working_copy(conn, id)?
        .with_context(|| format!("the discarded checkout {id} has no registry row"))?;
    let destination = format!("{REMOVING_PREFIX}{}", archive_name(&row)?);
    working_copies::repoint_retired(conn, &row, &destination)?;
    Ok(())
}

/// Finish journaled removals of `ids` the way startup does ([`resume_retirements`]),
/// returning the ids ready for the background remover and each failure. The
/// caller holds directory admission, as startup's caller does; a failure
/// keeps its journal, so the next startup retries it.
pub(crate) fn resume_journaled(
    db: &Db,
    ids: &[String],
    session_directories: &[SessionPathEntry],
) -> (Vec<String>, Vec<(String, anyhow::Error)>) {
    let mut queued = Vec::new();
    let mut failed = Vec::new();
    for id in ids {
        let row = match working_copies::get_working_copy(&db.lock(), id) {
            Ok(Some(row))
                if row.allocation_state == AllocationState::Retired && is_removing(&row) =>
            {
                row
            }
            Ok(_) => {
                failed.push((
                    id.clone(),
                    anyhow::anyhow!("the checkout is no longer journaled for removal"),
                ));
                continue;
            }
            Err(error) => {
                failed.push((id.clone(), error.into()));
                continue;
            }
        };
        let mut rename_started = false;
        match resume_retirement(db, &row, session_directories, &mut rename_started) {
            Ok(true) => queued.push(row.id),
            Ok(false) => {}
            Err(error) => failed.push((row.id, error)),
        }
    }
    (queued, failed)
}

/// Fence both sides of an accepted rename against new session admission. The
/// legacy spelling stays protected too: migration preserves recorded cwds.
/// These are recorded spellings; admission also derives their current canonical
/// root spellings before comparing a canonical candidate under its guard.
pub(crate) fn retirement_paths(row: &WorkingCopyRow) -> anyhow::Result<Vec<PathBuf>> {
    if row.allocation_state != AllocationState::Retired || !is_removing(row) {
        return Ok(Vec::new());
    }
    let hidden = archive_name(row)?;
    let original = hidden
        .strip_prefix(REMOVING_PREFIX)
        .context("missing removal prefix")?;
    let mut paths = Vec::with_capacity(4);
    for namespace in [
        working_copies::ARCHIVE_DIR_NAME,
        working_copies::LEGACY_ARCHIVE_DIR_NAME,
    ] {
        let parent = Path::new(&row.canonical_root).join(namespace);
        paths.push(parent.join(hidden));
        paths.push(parent.join(original));
    }
    Ok(paths)
}

/// The only paths that may become trash entries are single-component recorded
/// names beneath a root whose identity still matches allocation evidence.
fn archive_name(row: &WorkingCopyRow) -> anyhow::Result<&str> {
    let name = row
        .archive_destination
        .as_deref()
        .context("archive destination is missing")?;
    let mut components = Path::new(name).components();
    if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
        return Err(WorkingCopyError::WrongState(row.id.clone()).into());
    }
    Ok(name)
}

/// Hold the verified archive and its parent independently of path resolution.
/// `path` is only for display and the session cwd guard, never recursive I/O.
struct OpenArchive {
    parent: fs::File,
    directory: fs::File,
    name: CString,
    path: PathBuf,
}

/// Open one child without crossing symlinks or mount boundaries. Linux's
/// NO_XDEV covers same-device bind mounts too; comparing device numbers alone
/// would delete their external contents. An old Linux kernel may still list
/// identities, but traversal and permanent deletion require openat2 support.
pub(crate) fn open_child_dir(
    parent: impl AsFd,
    name: &CStr,
    confined: bool,
) -> std::io::Result<fs::File> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    #[cfg(target_os = "linux")]
    {
        use rustix::fs::ResolveFlags;
        match rustix::fs::openat2(
            parent.as_fd(),
            name,
            flags,
            Mode::empty(),
            ResolveFlags::NO_XDEV | ResolveFlags::NO_SYMLINKS | ResolveFlags::NO_MAGICLINKS,
        ) {
            Ok(fd) => Ok(fd.into()),
            Err(rustix::io::Errno::NOSYS | rustix::io::Errno::PERM) if !confined => {
                let fd = rustix::fs::openat(parent.as_fd(), name, flags, Mode::empty())?;
                if rustix::fs::fstat(&fd)?.st_dev != rustix::fs::fstat(parent)?.st_dev {
                    return Err(rustix::io::Errno::XDEV.into());
                }
                Ok(fd.into())
            }
            Err(error) => Err(error.into()),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = confined;
        let fd = rustix::fs::openat(parent.as_fd(), name, flags, Mode::empty())?;
        if rustix::fs::fstat(&fd)?.st_dev != rustix::fs::fstat(parent)?.st_dev {
            return Err(rustix::io::Errno::XDEV.into());
        }
        Ok(fd.into())
    }
}

/// Migrate before selecting a recorded archive beneath its verified opened root.
/// A missing new name proves absence only after legacy trash has been resolved;
/// migration and root errors remain uncertainty, so reads retain the record.
fn open_archive(
    db: &Db,
    row: &WorkingCopyRow,
    confined: bool,
) -> anyhow::Result<Option<OpenArchive>> {
    let name = CString::new(archive_name(row)?)?;
    let root = working_copies::verified_root_dir(row)?;
    // Allocation uses this same lock through mkdir and registry commit. Keep
    // its overlap check atomic with migration, then release it before opening
    // individual archives or measuring their contents.
    working_copies::migrate_legacy_archive(&db.lock(), row, &root)?;
    let path = Path::new(&row.canonical_root)
        .join(working_copies::ARCHIVE_DIR_NAME)
        .join(archive_name(row)?);
    let parent_name = CString::new(working_copies::ARCHIVE_DIR_NAME).expect("constant name");
    // Both opens have the same confinement and absence rules. Only a
    // failure at the second one belongs to the checkout itself.
    let open = |parent: &fs::File, component: &CStr, is_archive: bool| match open_child_dir(
        parent, component, confined,
    ) {
        Ok(directory) => Ok(Some(directory)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error)
            if matches!(error.raw_os_error(), Some(libc::ENOSYS | libc::EPERM)) && confined =>
        {
            bail!(
                "this system cannot confine permanent deletion to the archive (openat2 is unavailable or denied); folder left untouched"
            );
        }
        Err(error) => {
            let error = match error.raw_os_error() {
                Some(libc::ELOOP | libc::ENOTDIR) => {
                    anyhow::Error::from(WorkingCopyError::IdentityMismatch { path: path.clone() })
                }
                _ => error.into(),
            };
            Err(if is_archive {
                error.context(RemovalEntry::folder())
            } else {
                error
            })
        }
    };
    let Some(parent) = open(&root, &parent_name, false)? else {
        return Ok(None);
    };
    let Some(directory) = open(&parent, &name, true)? else {
        return Ok(None);
    };
    working_copies::verify_archived_handle(row, &directory, &path)
        .with_context(RemovalEntry::folder)?;
    Ok(Some(OpenArchive {
        parent,
        directory,
        name,
        path,
    }))
}

/// One open directory in a post-order removal. The explicit stack avoids
/// overflowing the Rust call stack on deeply nested checkouts; OS descriptor
/// exhaustion is a reported partial failure, never a traversal fallback.
struct RemovalFrame {
    entries: Dir,
    name: CString,
    identity: rustix::fs::Stat,
    rescans: usize,
}

/// Diagnostic context for a failed removal. Keep it separate from the cause
/// so the remover can recognize a permission failure from open or unlink.
/// Only the original names on the opened handles ever reach filesystem calls.
#[derive(Debug)]
pub(crate) struct RemovalEntry(String);

impl RemovalEntry {
    /// The archive already has a separate path in Trash. Repeating its private
    /// name here would make it look like an entry inside itself.
    fn folder() -> Self {
        Self("the folder itself".into())
    }

    /// Use the stack as it stood when the operation failed. After popping
    /// a directory for rmdir, its name is a child of the remaining stack,
    /// except when the stack is empty and we're removing the archive itself.
    fn at(stack: &[RemovalFrame], child: Option<&CStr>) -> Self {
        if stack.is_empty() || (stack.len() == 1 && child.is_none()) {
            return Self::folder();
        }
        Self(
            stack[1..]
                .iter()
                .map(|frame| frame.name.as_c_str())
                .chain(child)
                .map(CStr::to_string_lossy)
                .collect::<Vec<_>>()
                .join("/"),
        )
    }
}

impl std::fmt::Display for RemovalEntry {
    /// Leave 128 of the stuck reason's 512 characters for the refusal and
    /// advice, including when the refusal is formatted directly in the walk.
    /// This leaves room for a full 255-byte final component on either OS.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const LIMIT: usize = 512 - 128;
        let length = self.0.chars().count();
        if length > LIMIT {
            let suffix: String = self.0.chars().skip(length - LIMIT + 1).collect();
            write!(f, "…{suffix}")
        } else {
            f.write_str(&self.0)
        }
    }
}

/// Successful unlink operations, retained even when a later operation fails.
/// Files include symlinks and other non-directory entries; directories include
/// the selected tree's root. Retried directory scans never add to these counts.
#[derive(Default)]
pub(crate) struct RemovalCounts {
    pub(crate) files: u64,
    pub(crate) directories: u64,
}

/// Remove entries reachable from the verified handle, without following links
/// or mounts. POSIX names can change during removal: a final rmdir can only
/// remove an empty directory, and recursive work always stays on opened objects.
fn remove_archive(archive: &OpenArchive, counts: &mut RemovalCounts) -> anyhow::Result<()> {
    remove_archive_with(archive, counts, &mut |parent, name| {
        open_child_dir(parent, name, true)
    })
}

/// Inject only the confined child-open boundary. Tests can model a mount refusal
/// without requiring mount privileges or replacing the deletion algorithm.
fn remove_archive_with(
    archive: &OpenArchive,
    counts: &mut RemovalCounts,
    open: &mut impl FnMut(std::os::fd::BorrowedFd<'_>, &CStr) -> std::io::Result<fs::File>,
) -> anyhow::Result<()> {
    remove_opened_tree_with(
        &archive.parent,
        &archive.directory,
        &archive.name,
        counts,
        open,
    )
}

/// Remove a tree whose caller already established ownership on these handles.
/// Names alone grant no authority: the caller must verify the selected object
/// and park it under a private trash name before entering this shared traversal.
/// Counts describe successful unlinks even when the traversal later fails.
pub(crate) fn remove_opened_tree(
    parent: &fs::File,
    directory: &fs::File,
    name: &CStr,
    counts: &mut RemovalCounts,
) -> anyhow::Result<()> {
    remove_opened_tree_with(parent, directory, name, counts, &mut |parent, name| {
        open_child_dir(parent, name, true)
    })
}

/// Keep mount-refusal injection on the same traversal used by archives and
/// spares. No error permits an unconfined or pathname-recursive fallback.
/// Counting follows successful mutations, so rescans add no filesystem work
/// and cannot count the same directory more than once.
pub(crate) fn remove_opened_tree_with(
    parent_directory: &fs::File,
    directory: &fs::File,
    name: &CStr,
    counts: &mut RemovalCounts,
    open: &mut impl FnMut(std::os::fd::BorrowedFd<'_>, &CStr) -> std::io::Result<fs::File>,
) -> anyhow::Result<()> {
    let metadata = rustix::fs::fstat(directory).with_context(RemovalEntry::folder)?;
    let mut stack = vec![RemovalFrame {
        entries: Dir::read_from(directory).with_context(RemovalEntry::folder)?,
        name: name.to_owned(),
        identity: metadata,
        rescans: 0,
    }];
    while !stack.is_empty() {
        let next = stack.last_mut().expect("nonempty stack").entries.next();
        if let Some(entry) = next {
            let entry = entry.with_context(|| RemovalEntry::at(&stack, None))?;
            let name = entry.file_name();
            if name.to_bytes() == b"." || name.to_bytes() == b".." {
                continue;
            }
            let at_child = || RemovalEntry::at(&stack, Some(name));
            let parent = stack
                .last()
                .expect("current directory")
                .entries
                .fd()
                .with_context(|| RemovalEntry::at(&stack, None))?;
            match open(parent, name) {
                Ok(child) => {
                    if stack.len() >= MAX_DEPTH {
                        bail!(
                            "Folder nesting exceeds the {MAX_DEPTH}-folder limit at {}. Deeper contents were left untouched.",
                            at_child()
                        );
                    }
                    let metadata = rustix::fs::fstat(&child).with_context(at_child)?;
                    let entries = Dir::new(child).with_context(at_child)?;
                    stack.push(RemovalFrame {
                        entries,
                        name: name.to_owned(),
                        identity: metadata,
                        rescans: 0,
                    });
                }
                Err(error) if matches!(error.raw_os_error(), Some(libc::ELOOP | libc::ENOTDIR)) => {
                    rustix::fs::unlinkat(parent, name, AtFlags::empty()).with_context(at_child)?;
                    counts.files += 1;
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) if error.raw_os_error() == Some(libc::EXDEV) => {
                    bail!(
                        "Something is mounted at {} inside this folder. The mount was left untouched. Unmount it before retrying.",
                        at_child()
                    );
                }
                Err(error) if error.raw_os_error() == Some(libc::ENOSYS) => {
                    bail!(
                        "this system cannot confine deletion to the archive (openat2 is unavailable)"
                    );
                }
                Err(error) => return Err(error).with_context(at_child),
            }
        } else {
            let mut completed = stack.pop().expect("completed directory");
            let at_directory = || RemovalEntry::at(&stack, Some(&completed.name));
            let parent = match stack.last() {
                Some(frame) => frame.entries.fd().with_context(at_directory)?,
                None => parent_directory.as_fd(),
            };
            // Refuse a moved/replaced name before final rmdir. A swap after this
            // check cannot lose file contents: rmdir refuses nonempty objects.
            let current = rustix::fs::statat(parent, &completed.name, AtFlags::SYMLINK_NOFOLLOW)
                .with_context(at_directory)?;
            if current.st_dev != completed.identity.st_dev
                || current.st_ino != completed.identity.st_ino
            {
                bail!(
                    "The name of {} changed during deletion. Its replacement was left untouched.",
                    at_directory()
                );
            }
            match rustix::fs::unlinkat(parent, &completed.name, AtFlags::REMOVEDIR) {
                Err(rustix::io::Errno::NOTEMPTY) if completed.rescans < REMOVAL_RESCANS => {
                    // Directory changes during iteration may skip entries on
                    // some filesystems. Reuse the verified descriptor; never
                    // reopen its name and inherit a replacement's authority.
                    completed.entries.rewind();
                    completed.rescans += 1;
                    stack.push(completed);
                }
                result => {
                    result.with_context(at_directory)?;
                    counts.directories += 1;
                }
            }
        }
    }
    Ok(())
}

/// Diagnostic paths never grant authority. Even a corrupt destination stays
/// visible to the user without being passed to a filesystem mutation.
fn diagnostic_path(row: &WorkingCopyRow) -> String {
    Path::new(&row.canonical_root)
        .join(working_copies::ARCHIVE_DIR_NAME)
        .join(row.archive_destination.as_deref().unwrap_or("<unknown>"))
        .display()
        .to_string()
}

/// A journal can outlive a refused rename. Show the original folder until
/// the hidden one exists, preferring the hidden one if both are present.
/// A listing is only a snapshot. Deletion still has to open and verify the
/// recorded object, even when this lookup found a directory (R-2CTJ5).
fn display_path(row: &WorkingCopyRow) -> String {
    let recorded = diagnostic_path(row);
    let Some(original) = archive_name(row)
        .ok()
        .and_then(|name| name.strip_prefix(REMOVING_PREFIX))
    else {
        return recorded;
    };
    // Stripping the journal prefix can expose a dot component in a corrupt row.
    if original.is_empty() || matches!(original, "." | "..") || original.contains('/') {
        return recorded;
    }
    let hidden = Path::new(&recorded);
    if hidden.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return recorded;
    }
    let visible = hidden.with_file_name(original);
    if visible.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return visible.display().to_string();
    }
    recorded
}

/// A confirmed Delete can forget unusable ownership evidence without touching
/// the folder. Passive reads retain these failures so transient root conditions
/// cannot permanently hide recoverable archives.
fn should_forget(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        cause
            .downcast_ref::<WorkingCopyError>()
            .is_some_and(|error| {
                matches!(
                    error,
                    WorkingCopyError::IdentityMismatch { .. }
                        | WorkingCopyError::DeviceChangedUnconfirmed { .. }
                        | WorkingCopyError::CreationTimeUnconfirmed { .. }
                        | WorkingCopyError::WrongState(_)
                ) || matches!(error, WorkingCopyError::Io(error) if error.kind() == std::io::ErrorKind::NotFound)
            })
            || cause
                .downcast_ref::<std::io::Error>()
                .is_some_and(|error| error.kind() == std::io::ErrorKind::NotFound)
    })
}

/// Read trash with one shared size budget, retaining every removal-intent row.
/// Ordinary archives keep existing semantics: prune confirmed absence under a
/// verified root, report uncertainty as issues. A passive read never settles an
/// interrupted retirement rename or loses a row for an inaccessible root.
pub(crate) fn list(db: &Db, measure_sizes: bool) -> anyhow::Result<CheckoutTrashListing> {
    let rows = working_copies::all_working_copies(&db.lock())?;
    let mut listing = CheckoutTrashListing {
        reports_retired: true,
        ..Default::default()
    };
    let deadline = Instant::now() + SIZE_BUDGET;
    let mut remaining = SIZE_ENTRY_CAP;
    for row in rows.into_iter().filter(|row| {
        row.allocation_state == AllocationState::Retired && row.archive_destination.is_some()
    }) {
        if is_removing(&row) {
            // The journal may still owe its rename, and an inaccessible root
            // cannot establish absence. Only recovery/removal settles these
            // records; a passive read must not resolve their notices by losing
            // the entry. Opening here grants size evidence only.
            let bytes = if measure_sizes {
                open_archive(db, &row, false)
                    .ok()
                    .flatten()
                    .and_then(|archive| {
                        disk_usage_dir(&archive.directory, deadline, &mut remaining)
                    })
            } else {
                None
            };
            listing.checkouts.push(listed_archive(&row, bytes));
            continue;
        }
        if let Some(message) = membership_refusal(db, &row.id)? {
            listing.issues.push(CheckoutTrashIssue {
                id: row.id.clone(),
                path: diagnostic_path(&row),
                message,
            });
            continue;
        }
        let opened = open_archive(db, &row, false);
        match opened {
            Ok(None) => working_copies::forget_retired_at(&db.lock(), &row)?,
            Ok(Some(archive)) => {
                let bytes = measure_sizes
                    .then(|| disk_usage_dir(&archive.directory, deadline, &mut remaining))
                    .flatten();
                listing.checkouts.push(listed_archive(&row, bytes));
            }
            Err(error) => {
                listing.issues.push(CheckoutTrashIssue {
                    id: row.id.clone(),
                    path: diagnostic_path(&row),
                    message: format!("left untouched: {error:#}"),
                });
            }
        }
    }
    listing.checkouts.sort_by(|a, b| {
        b.archived_at
            .cmp(&a.archived_at)
            .then_with(|| b.name.cmp(&a.name))
    });
    Ok(listing)
}

/// Registry metadata remains useful when a retained tree cannot be opened.
/// The label and timestamp use the original name even after the folder moves.
fn listed_archive(row: &WorkingCopyRow, bytes: Option<u64>) -> ArchivedCheckout {
    let destination = row
        .archive_destination
        .as_deref()
        .expect("filtered archive name");
    let name = destination
        .strip_prefix(REMOVING_PREFIX)
        .unwrap_or(destination);
    ArchivedCheckout {
        id: row.id.clone(),
        name: name.into(),
        repository: format!("{}/{}", row.repo_owner, row.repo_name),
        path: display_path(row),
        archived_at: archived_at(&row.original_basename, name),
        bytes,
        removing: is_removing(row),
        stuck: None,
    }
}

/// Permanently delete exactly the selected terminal records that still match.
/// `session_directories` is captured under directory admission and includes
/// retained stopped sessions, since those can restart in their recorded cwd.
#[cfg(test)]
fn delete(
    db: &Db,
    ids: &[String],
    session_directories: &[SessionPathEntry],
) -> anyhow::Result<CheckoutTrashDeleted> {
    delete_with(db, ids, session_directories, &mut remove_archive)
}

/// Request-wide measurements are repeated on every selected checkout's line.
/// Database timings include waiting for
/// the shared connection, and total time starts before directory admission.
pub(crate) struct DeleteTiming {
    pub(crate) started: Instant,
    pub(crate) admission: Duration,
    pub(crate) session_paths: Duration,
    rows: Duration,
}

impl Default for DeleteTiming {
    fn default() -> Self {
        Self {
            started: Instant::now(),
            admission: Duration::ZERO,
            session_paths: Duration::ZERO,
            rows: Duration::ZERO,
        }
    }
}

/// Report shared-read failures without converting them into per-record replies.
/// No archive path can be trusted before the registry read succeeds.
pub(crate) fn log_delete_read_failure(ids: &[String], timing: &DeleteTiming) {
    let mut seen = HashSet::new();
    for id in ids.iter().filter(|id| seen.insert(id.as_str())) {
        log_deletion(
            id,
            "",
            "failed",
            timing,
            Duration::ZERO,
            Duration::ZERO,
            Duration::ZERO,
            Duration::ZERO,
            &RemovalCounts::default(),
        );
    }
}

/// Emit the one completion event shared by success, refusal and partial failure.
/// Peer-controlled strings use Debug formatting so control characters stay data.
#[allow(clippy::too_many_arguments)]
fn log_deletion(
    id: &str,
    path: &str,
    outcome: &str,
    timing: &DeleteTiming,
    checks: Duration,
    opening: Duration,
    removal: Duration,
    update: Duration,
    counts: &RemovalCounts,
) {
    tracing::info!(
        checkout_id = ?id, path = ?path, outcome,
        total_ms = timing.started.elapsed().as_millis() as u64,
        admission_ms = timing.admission.as_millis() as u64,
        session_paths_ms = timing.session_paths.as_millis() as u64,
        working_copies_ms = timing.rows.as_millis() as u64,
        record_checks_ms = checks.as_millis() as u64,
        open_verify_ms = opening.as_millis() as u64,
        rename_ms = removal.as_millis() as u64,
        record_update_ms = update.as_millis() as u64,
        files_removed = counts.files, directories_removed = counts.directories,
        "permanent checkout trash deletion finished"
    );
}

/// Retire selected archives while preserving timings captured under admission.
/// Total time is measured from the request's start through each completion;
/// later entries in a batch therefore include time spent on earlier entries.
pub(crate) fn delete_timed(
    db: &Db,
    ids: &[String],
    session_directories: &[SessionPathEntry],
    timing: DeleteTiming,
) -> anyhow::Result<RetiredBatch> {
    delete_with_timing(db, ids, session_directories, timing)
}

/// Only successfully parked IDs enter this process's remover queue. The owned
/// admission worker enqueues them before returning, even if its caller is gone.
pub(crate) struct RetiredBatch {
    pub(crate) reply: CheckoutTrashDeleted,
    pub(crate) queued: Vec<String>,
    /// Keep the cause of a refused retirement separate from the reply. The bell can outlive the
    /// folder and needs the typed permission error without the reply's current location (R-20W3N).
    pub(crate) retirement_errors: std::collections::HashMap<String, anyhow::Error>,
}

/// Keep result bookkeeping on the real delete path while tests inject only
/// the removal boundary. Per-record failures must not hide earlier outcomes.
#[cfg(test)]
fn delete_with(
    db: &Db,
    ids: &[String],
    session_directories: &[SessionPathEntry],
    remove: &mut impl FnMut(&OpenArchive, &mut RemovalCounts) -> anyhow::Result<()>,
) -> anyhow::Result<CheckoutTrashDeleted> {
    let mut batch = delete_timed(db, ids, session_directories, DeleteTiming::default())?;
    // Legacy guard/traversal tests exercise both phases synchronously. Tests of
    // prompt acceptance call delete_timed directly and hold the real worker.
    for id in batch.queued {
        if let Err(error) = remove_retired_with(db, &id, remove) {
            batch.reply.removed.retain(|removed| removed != &id);
            batch.reply.issues.push(CheckoutTrashIssue {
                id,
                path: String::new(),
                message: format!("permanent deletion did not complete; some contents may already be gone: {error:#}"),
            });
        }
    }
    Ok(batch.reply)
}

/// Keep every early per-record exit inside the completion-log boundary.
/// A shared registry failure still returns the original request error, after
/// emitting one failure event per distinct id with an unavailable (empty) path.
fn delete_with_timing(
    db: &Db,
    ids: &[String],
    session_directories: &[SessionPathEntry],
    mut timing: DeleteTiming,
) -> anyhow::Result<RetiredBatch> {
    let read = Instant::now();
    let rows = working_copies::all_working_copies(&db.lock());
    timing.rows = read.elapsed();
    let rows = rows.inspect_err(|_| log_delete_read_failure(ids, &timing))?;
    let rows: std::collections::HashMap<_, _> =
        rows.iter().map(|row| (row.id.as_str(), row)).collect();
    let mut reply = CheckoutTrashDeleted::default();
    let mut retirement_errors = std::collections::HashMap::new();
    let mut queued = Vec::new();
    let mut seen = HashSet::new();
    for id in ids.iter().filter(|id| seen.insert(id.as_str())) {
        let counts = RemovalCounts::default();
        let mut checks = Duration::ZERO;
        let mut opening = Duration::ZERO;
        let mut removal = Duration::ZERO;
        let mut update = Duration::ZERO;
        let mut status = "refused";
        let path = rows
            .get(id.as_str())
            .map(|row| diagnostic_path(row))
            .unwrap_or_default();
        let checked = Instant::now();
        (|| {
            let Some(row) = rows.get(id.as_str()).copied().filter(|row| {
                row.allocation_state == AllocationState::Retired
                    && row.archive_destination.is_some()
            }) else {
                reply.issues.push(CheckoutTrashIssue {
                    id: id.clone(),
                    path: String::new(),
                    message: "no recorded archive with this id; nothing was touched".into(),
                });
                checks = checked.elapsed();
                return;
            };
            let membership = membership_refusal(db, id);
            checks = checked.elapsed();
            let refusal = match membership {
                Ok(message) => message,
                Err(error) => {
                    status = "failed";
                    Some(format!(
                        "folder left untouched: could not check session references: {error:#}"
                    ))
                }
            };
            if let Some(message) = refusal {
                reply.issues.push(CheckoutTrashIssue {
                    id: id.clone(),
                    path: display_path(row),
                    message,
                });
                return;
            }
            let mut removal_started = false;
            // A first Delete can change the recorded name even on failure.
            // Keep that observation local to this reply (R-2CTJ5).
            let mut current = row.clone();
            let opened_at = Instant::now();
            let outcome = if is_removing(row) {
                resume_retirement(db, row, session_directories, &mut removal_started).map(
                    |queued| {
                        removal_started = queued;
                    },
                )
            } else {
                open_archive(db, row, true).and_then(|archive| {
                    let Some(archive) = archive else {
                        opening = opened_at.elapsed();
                        return Ok(());
                    };
                    guard_session_paths(row, &archive, session_directories)?;
                    removal_started = true;
                    opening = opened_at.elapsed();
                    let removing = Instant::now();
                    let mut journal = Duration::ZERO;
                    let result = retire_archive(db, &mut current, &archive, &mut journal);
                    removal = removing.elapsed().saturating_sub(journal);
                    update = journal;
                    result
                })
            };
            if !removal_started {
                opening = opened_at.elapsed();
            }
            match outcome {
                Ok(()) => {
                    if removal_started {
                        status = "retired";
                        queued.push(id.clone());
                        reply.removed.push(id.clone());
                        return;
                    }
                    let updating = Instant::now();
                    let forgotten = working_copies::forget_retired(&db.lock(), id);
                    update = updating.elapsed();
                    status = "failed";
                    match forgotten {
                    Ok(()) => {
                        status = if removal_started { "removed" } else { "record_dropped" };
                        reply.removed.push(id.clone());
                    },
                    Err(error) => reply.issues.push(CheckoutTrashIssue {
                        id: id.clone(), path: display_path(row),
                        message: format!("folder removed or already absent, but its trash record could not be dropped: {error:#}"),
                    }),
                }
                }
                Err(error) => {
                    status = if removal_started { "failed" } else { "refused" };
                    // Verification can fail after the rename. Resolve once here
                    // so every part of this reply describes the same observation.
                    let location = display_path(&current);
                    let forgotten = if !removal_started && should_forget(&error) {
                        let updating = Instant::now();
                        let result = working_copies::forget_retired(&db.lock(), id);
                        update = updating.elapsed();
                        match result {
                            Ok(()) => {
                                status = "record_dropped";
                                reply.removed.push(id.clone());
                                true
                            }
                            Err(bookkeeping) => {
                                status = "failed";
                                reply.issues.push(CheckoutTrashIssue {
                                id: id.clone(), path: location.clone(),
                                message: format!("folder left untouched; its trash record could not be dropped: {bookkeeping:#}"),
                            });
                                false
                            }
                        }
                    } else {
                        false
                    };
                    let message = if removal_started {
                        let message = format!(
                            "Could not start deleting this folder: {error:#}. Trash lists it at {location}."
                        );
                        retirement_errors.insert(id.clone(), error);
                        message
                    } else if forgotten {
                        format!("folder left untouched; Farhelm no longer tracks it: {error:#}")
                    } else {
                        format!("Folder left untouched — {error:#}")
                    };
                    reply.issues.push(CheckoutTrashIssue {
                        id: id.clone(),
                        path: location,
                        message,
                    });
                }
            }
        })();
        log_deletion(
            id, &path, status, &timing, checks, opening, removal, update, &counts,
        );
    }
    Ok(RetiredBatch {
        reply,
        queued,
        retirement_errors,
    })
}

/// Name one blocker consistently across listing, Delete and recovery, even
/// when SQLite returns the rows in a different order. A restored database can predate a
/// Restart. Explain why a stopped session still counts without claiming to know
/// whether a later launch is running.
fn blocking_sessions_message<'a>(
    mut sessions: impl Iterator<Item = &'a TrashSession>,
) -> Option<String> {
    let mut first = sessions.next()?;
    let mut all_ended = first.ended;
    let mut others = 0usize;
    for session in sessions {
        if session.id < first.id {
            first = session;
        }
        all_ended &= session.ended;
        others += 1;
    }
    let title = first.title.trim();
    let title = if title.is_empty() { &first.id } else { title };
    let reminder = if all_ended {
        " Stopped sessions still need their folders."
    } else {
        ""
    };
    // The next sentence asks the user to delete a session. A bare prefix
    // could be mistaken for another session's full title.
    let subject = if title.chars().nth(120).is_some() {
        format!("The session '{title:.119}…'")
    } else {
        format!("The session '{title}'")
    };
    Some(if others == 0 {
        format!("{subject} still uses this folder.{reminder} Delete that session first.")
    } else {
        let plural = if others == 1 { "" } else { "s" };
        format!(
            "{subject} and {others} other session{plural} still use this folder.{reminder} Delete those sessions first."
        )
    })
}

/// Membership protects the checkout independently of the session's recorded cwd.
fn membership_refusal(db: &Db, id: &str) -> anyhow::Result<Option<String>> {
    let sessions = working_copies::member_sessions(&db.lock(), id)?;
    Ok(blocking_sessions_message(sessions.iter()))
}

/// Retained stopped sessions protect their raw, canonical and pre-migration
/// archive spellings. This runs under admission before the folder moves away.
fn guard_session_paths(
    row: &WorkingCopyRow,
    archive: &OpenArchive,
    session_directories: &[SessionPathEntry],
) -> anyhow::Result<()> {
    let current_path = fs::canonicalize(&archive.path).ok();
    let legacy_path = Path::new(&row.canonical_root)
        .join(working_copies::LEGACY_ARCHIVE_DIR_NAME)
        .join(archive.name.to_str()?);
    let blockers = session_directories
        .iter()
        .filter(|entry| {
            entry.paths.iter().any(|cwd| {
                cwd.starts_with(&archive.path)
                    || cwd.starts_with(&legacy_path)
                    || current_path
                        .as_ref()
                        .is_some_and(|current| cwd.starts_with(current))
            })
        })
        .map(|entry| &entry.session);
    if let Some(message) = blocking_sessions_message(blockers) {
        bail!(message);
    }
    Ok(())
}

/// Journal the original name before its no-replace move. Both names stay on the
/// same verified parent descriptor. Recovery never scans or adopts neighbours.
/// Keep the caller's copy in sync with each successful journal write so a
/// failure after the move can identify the folder under its new name.
fn retire_archive(
    db: &Db,
    row: &mut WorkingCopyRow,
    archive: &OpenArchive,
    journal: &mut Duration,
) -> anyhow::Result<()> {
    let destination = format!("{REMOVING_PREFIX}{}", archive_name(row)?);
    let started = Instant::now();
    let persisted = working_copies::repoint_retired(&db.lock(), row, &destination);
    *journal = started.elapsed();
    persisted?;
    row.archive_destination = Some(destination);
    finish_retirement(db, row, archive, true)
}

/// Finish only the journaled rename and verify its new name before granting
/// recursive authority. A swap at the source can move a stranger, but cannot
/// make that stranger eligible for removal.
/// Only a first-time Delete can roll back a definite no-move refusal. Recovery
/// already owes accepted cleanup: retaining its journal preserves the next
/// startup's retry and both-name admission fence, without granting any new
/// authority over the original or hidden directory.
fn finish_retirement(
    db: &Db,
    row: &mut WorkingCopyRow,
    archive: &OpenArchive,
    restore_on_refusal: bool,
) -> anyhow::Result<()> {
    let destination = CString::new(archive_name(row)?)?;
    if let Err(error) = working_copies::rename_at_noreplace(
        archive.parent.as_raw_fd(),
        &archive.name,
        archive.parent.as_raw_fd(),
        &destination,
    ) {
        if restore_on_refusal
            && (error.kind() == std::io::ErrorKind::AlreadyExists
                || working_copies::rename_refused_without_moving(&error))
        {
            // Only the rename's own definite refusal authorizes rollback. A
            // later open/identity/fsync error may follow a completed move.
            let original = archive_name(row)?
                .strip_prefix(REMOVING_PREFIX)
                .context("missing removal prefix")?;
            working_copies::repoint_retired(&db.lock(), row, original)?;
            row.archive_destination = Some(original.to_owned());
        }
        return Err(error.into());
    }
    let moved = open_child_dir(&archive.parent, &destination, true)?;
    let moved_path = archive.path.with_file_name(archive_name(row)?);
    working_copies::verify_archived_handle(row, &moved, &moved_path)?;
    archive.parent.sync_all()?;
    Ok(())
}

/// Settle interrupted retirements once before accepting new admissions. A
/// journal written before a crash can still name an unmoved ordinary archive;
/// recheck sessions before completing that rename. Report each failure to the
/// caller for this run's memory; only explicit Retry or a later startup retries.
pub(crate) fn resume_retirements(
    db: &Db,
    session_directories: &[SessionPathEntry],
    failed: &mut impl FnMut(&str, &anyhow::Error),
) -> Vec<String> {
    let rows = match working_copies::all_working_copies(&db.lock()) {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(%error, "could not read background trash removal records at startup");
            return Vec::new();
        }
    };
    let mut queued = Vec::new();
    for row in rows
        .into_iter()
        .filter(|row| row.allocation_state == AllocationState::Retired && is_removing(row))
    {
        let mut rename_started = false;
        let result = resume_retirement(db, &row, session_directories, &mut rename_started);
        match result {
            Ok(true) => queued.push(row.id),
            Ok(false) => {}
            Err(error) => {
                failed(&row.id, &error);
                tracing::warn!(checkout_id = ?row.id, path = ?diagnostic_path(&row), error = %format!("{error:#}"), "background trash retirement could not resume; retained until next startup")
            }
        }
    }
    queued
}

/// Recheck both sides of an interrupted rename under directory admission.
/// Startup and explicit Retry share this boundary: a journal is deletion
/// intent, not proof of either the move or the absence of retained sessions.
fn resume_retirement(
    db: &Db,
    row: &WorkingCopyRow,
    session_directories: &[SessionPathEntry],
    rename_started: &mut bool,
) -> anyhow::Result<bool> {
    if let Some(message) = membership_refusal(db, &row.id)? {
        bail!(message);
    }
    if let Some(archive) = open_archive(db, row, true)? {
        guard_session_paths(row, &archive, session_directories)?;
        return Ok(true);
    }
    let mut original = row.clone();
    original.archive_destination = Some(
        archive_name(row)?
            .strip_prefix(REMOVING_PREFIX)
            .context("missing removal prefix")?
            .to_string(),
    );
    let Some(archive) = open_archive(db, &original, true)? else {
        working_copies::forget_retired(&db.lock(), &row.id)?;
        return Ok(false);
    };
    guard_session_paths(&original, &archive, session_directories)?;
    // Even a failing verification can follow a completed move. Callers must
    // retain that journal instead of treating the failure as an initial open
    // refusal whose unusable ownership record can be deliberately forgotten.
    *rename_started = true;
    finish_retirement(db, &mut row.clone(), &archive, false)?;
    Ok(true)
}

/// Attempt a parked tree exactly once. All failures retain its hidden record;
/// only explicit Retry or the next supervisor start queues another attempt.
/// No directory admission is held during recursive removal.
pub(crate) fn remove_retired(db: &Db, id: &str) -> anyhow::Result<()> {
    remove_retired_with(db, id, &mut remove_archive)
}

/// Tests inject the actual removal boundary, keeping descriptor confinement,
/// record checks and completion logging on the production path.
fn remove_retired_with(
    db: &Db,
    id: &str,
    remove: &mut impl FnMut(&OpenArchive, &mut RemovalCounts) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let started = Instant::now();
    let mut counts = RemovalCounts::default();
    let mut path = String::new();
    let result = (|| {
        let Some(row) = working_copies::get_working_copy(&db.lock(), id)? else {
            return Ok(());
        };
        path = diagnostic_path(&row);
        if row.allocation_state != AllocationState::Retired || !is_removing(&row) {
            bail!("checkout has not been retired for background removal");
        }
        if let Some(message) = membership_refusal(db, id)? {
            bail!(message);
        }
        if let Some(archive) = open_archive(db, &row, true)? {
            remove(&archive, &mut counts)?;
            archive.parent.sync_all()?;
        }
        working_copies::forget_retired(&db.lock(), id).context(
            "folder removed or already absent, but its trash record could not be dropped",
        )?;
        Ok::<_, anyhow::Error>(())
    })();
    tracing::info!(checkout_id = ?id, path = ?path,
        outcome = if result.is_ok() { "removed" } else { "failed" },
        removal_ms = started.elapsed().as_millis() as u64,
        files_removed = counts.files, directories_removed = counts.directories,
        "background checkout trash removal finished");
    result
}

/// Convert the native stat block count without assuming its signedness.
/// macOS uses a signed field while Linux rustix uses an unsigned field.
#[allow(clippy::useless_conversion)]
fn allocated_bytes(metadata: &rustix::fs::Stat) -> Option<u64> {
    u64::try_from(metadata.st_blocks).ok()?.checked_mul(512)
}

/// Observe an entry without following links or accepting data from a mount.
/// Size accounting and spare-take preflight share this boundary: Linux O_PATH
/// observes a symlink itself and refuses even same-device file binds; macOS's
/// no-follow device check covers its mounts. This grants no delete authority.
pub(crate) fn entry_metadata(parent: impl AsFd, name: &CStr) -> std::io::Result<rustix::fs::Stat> {
    #[cfg(target_os = "linux")]
    {
        let fd = rustix::fs::openat2(
            parent,
            name,
            OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::empty(),
            rustix::fs::ResolveFlags::NO_XDEV
                | rustix::fs::ResolveFlags::NO_SYMLINKS
                | rustix::fs::ResolveFlags::NO_MAGICLINKS,
        )?;
        Ok(rustix::fs::fstat(fd)?)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let metadata = rustix::fs::statat(parent.as_fd(), name, AtFlags::SYMLINK_NOFOLLOW)?;
        if metadata.st_dev != rustix::fs::fstat(parent)?.st_dev {
            return Err(rustix::io::Errno::XDEV.into());
        }
        Ok(metadata)
    }
}

/// Count disk blocks using opened directories and no-follow entry observations.
/// Any incomplete scan has no total. Mount boundaries likewise make the size
/// unknown: the confirmation must never count external mounted data as trash.
fn disk_usage_dir(directory: &fs::File, deadline: Instant, remaining: &mut usize) -> Option<u64> {
    if Instant::now() >= deadline || *remaining == 0 {
        return None;
    }
    *remaining -= 1;
    // Probe confinement even for empty trees and trees containing only files.
    // A listing may use the old-kernel identity fallback; a size must not imply
    // that the unavailable mount-boundary guarantee was actually exercised.
    let confined = open_child_dir(directory, c".", true).ok()?;
    let metadata = rustix::fs::fstat(&confined).ok()?;
    let mut identities = HashSet::from([(metadata.st_dev, metadata.st_ino)]);
    let mut bytes = allocated_bytes(&metadata)?;
    let mut stack = vec![Dir::new(confined).ok()?];
    while !stack.is_empty() {
        if Instant::now() >= deadline {
            return None;
        }
        let next = stack.last_mut()?.next();
        let Some(entry) = next else {
            stack.pop();
            continue;
        };
        let entry = entry.ok()?;
        let name = entry.file_name();
        if name.to_bytes() == b"." || name.to_bytes() == b".." {
            continue;
        }
        if *remaining == 0 {
            return None;
        }
        *remaining -= 1;
        let parent = stack.last()?.fd().ok()?;
        let metadata = entry_metadata(parent, name).ok()?;
        if identities.insert((metadata.st_dev, metadata.st_ino)) {
            bytes = bytes.checked_add(allocated_bytes(&metadata)?)?;
        }
        if rustix::fs::FileType::from_raw_mode(metadata.st_mode) == rustix::fs::FileType::Directory
        {
            if stack.len() >= MAX_DEPTH {
                return None;
            }
            let child = open_child_dir(parent, name, true).ok()?;
            let opened = rustix::fs::fstat(&child).ok()?;
            if opened.st_dev != metadata.st_dev || opened.st_ino != metadata.st_ino {
                return None;
            }
            stack.push(Dir::new(child).ok()?);
        }
    }
    Some(bytes)
}

/// Tests enter through a no-follow handle just as the verified listing does.
#[cfg(test)]
fn disk_usage(path: &Path, deadline: Instant, remaining: &mut usize) -> Option<u64> {
    use std::os::unix::fs::OpenOptionsExt;
    let directory = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)
        .ok()?;
    disk_usage_dir(&directory, deadline, remaining)
}

/// Decode only the timestamp following the separately recorded original name.
/// Collision suffixes cannot be mistaken for date text; invalid dates get no
/// time rather than being normalized into another day.
fn archived_at(original: &str, destination: &str) -> Option<i64> {
    let suffix = destination.strip_prefix(original)?.strip_prefix('-')?;
    let stamp = suffix.get(..16)?;
    if stamp
        .bytes()
        .enumerate()
        .any(|(index, byte)| index != 8 && index != 15 && !byte.is_ascii_digit())
    {
        return None;
    }
    if stamp.as_bytes().get(8) != Some(&b'T') || stamp.as_bytes().get(15) != Some(&b'Z') {
        return None;
    }
    if suffix.len() != 16
        && !(suffix.len() == 49
            && suffix.as_bytes()[16] == b'-'
            && suffix[17..].bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return None;
    }
    let year: i64 = stamp.get(..4)?.parse().ok()?;
    let month: i64 = stamp.get(4..6)?.parse().ok()?;
    let day: i64 = stamp.get(6..8)?.parse().ok()?;
    let hour: i64 = stamp.get(9..11)?.parse().ok()?;
    let minute: i64 = stamp.get(11..13)?.parse().ok()?;
    let second: i64 = stamp.get(13..15)?.parse().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return None;
    }
    // Hinnant's March-first civil-to-days conversion, inverse of the shared
    // formatter. Round-tripping rejects invalid leap days and month lengths.
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let days = era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468;
    if farhelm_proto::time::civil_from_days(days) != (year, month as u32, day as u32) {
        return None;
    }
    Some(days * 86400 + hour * 3600 + minute * 60 + second)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::SessionStore;
    use crate::working_copies::PlannedWorkingCopy;
    use std::os::unix::fs::symlink;

    /// Supply only the original spelling to exercise the path guard without
    /// help from canonicalization or a checkout membership.
    fn retained(cwd: PathBuf) -> SessionPathEntry {
        SessionPathEntry {
            session: TrashSession {
                id: "s1".into(),
                title: "Recovery".into(),
                ended: true,
            },
            paths: vec![cwd],
        }
    }

    /// Listing and recovery can encounter the same blockers in either order.
    /// Name the lowest ID either way. Even when every stored row has an exit,
    /// explain the general rule without presenting a saved exit as live status.
    #[farhelm_testtrace::test]
    fn a_group_of_blockers_needs_an_exit_for_every_session() {
        let first = TrashSession {
            id: "a".into(),
            title: "Repair".into(),
            ended: true,
        };
        let second = TrashSession {
            id: "b".into(),
            title: "Other".into(),
            ended: true,
        };
        let third = TrashSession {
            id: "c".into(),
            title: " ".into(),
            ended: false,
        };
        assert_eq!(
            blocking_sessions_message([&second, &first].into_iter()).unwrap(),
            "The session 'Repair' and 1 other session still use this folder. Stopped sessions still need their folders. Delete those sessions first."
        );
        assert_eq!(
            blocking_sessions_message([&first, &second, &third].into_iter()).unwrap(),
            "The session 'Repair' and 2 other sessions still use this folder. Delete those sessions first."
        );
        assert_eq!(
            blocking_sessions_message(std::iter::once(&third)).unwrap(),
            "The session 'c' still uses this folder. Delete that session first."
        );
    }

    /// Distinguish a complete title at the limit from a longer title with
    /// the same prefix, counting characters even when each takes several bytes.
    #[farhelm_testtrace::test]
    fn only_a_shortened_blocker_title_ends_in_an_ellipsis() {
        let mut session = TrashSession {
            id: "a".into(),
            title: "界".repeat(120),
            ended: false,
        };
        assert_eq!(
            blocking_sessions_message(std::iter::once(&session)).unwrap(),
            format!(
                "The session '{}' still uses this folder. Delete that session first.",
                session.title
            )
        );
        session.title.push_str(" (recovery)");
        assert_eq!(
            blocking_sessions_message(std::iter::once(&session)).unwrap(),
            format!(
                "The session '{}…' still uses this folder. Delete that session first.",
                "界".repeat(119)
            )
        );
    }

    /// Real allocation and archival establish ownership evidence; tests do not
    /// fabricate matching inode numbers or bypass the registry's lifecycle.
    struct Fixture {
        _scratch: tempfile::TempDir,
        db: Db,
        root: PathBuf,
        archive: PathBuf,
        id: String,
    }

    impl Fixture {
        /// Retirement keeps this journal destination, so disappearance from the
        /// visible trash can be distinguished from actual recursive removal.
        fn parked(&self) -> PathBuf {
            self.archive.with_file_name(format!(
                "{REMOVING_PREFIX}{}",
                self.archive.file_name().unwrap().to_str().unwrap()
            ))
        }
        /// Build a retired checkout containing an observable uncommitted file.
        /// The kept original inode makes replacement tests independent of inode
        /// reuse and of whether this filesystem supports birth timestamps.
        async fn new() -> Self {
            let scratch = tempfile::tempdir().unwrap();
            let root = scratch.path().join("checkouts");
            fs::create_dir(&root).unwrap();
            let root = root.canonicalize().unwrap();
            let store = SessionStore::open(&scratch.path().join("sessions.sqlite"), true)
                .await
                .unwrap();
            let id = "recorded-archive".to_string();
            let archive = {
                let conn = store.conn.lock();
                working_copies::record_planned(
                    &conn,
                    &PlannedWorkingCopy {
                        id: id.clone(),
                        canonical_root: root.to_str().unwrap().into(),
                        repo_owner: "acme".into(),
                        repo_name: "project".into(),
                        original_basename: "project-1".into(),
                        origin_session_id: "deleted-origin".into(),
                        root_identity: None,
                        preparation_snapshot: None,
                    },
                )
                .unwrap();
                working_copies::allocate(&conn, &id, None).unwrap();
                fs::write(root.join("project-1/work"), b"uncommitted work").unwrap();
                let outcome = working_copies::archive_move(&conn, &id).unwrap();
                let working_copies::ArchiveOutcome::Archived { destination } = outcome else {
                    panic!("fixture archive must move");
                };
                working_copies::remove_member(&conn, "deleted-origin", &id).unwrap();
                working_copies::retire(&conn, &id).unwrap();
                root.join(working_copies::ARCHIVE_DIR_NAME)
                    .join(destination)
            };
            assert_eq!(fs::read(archive.join("work")).unwrap(), b"uncommitted work");
            assert_eq!(
                working_copies::get_working_copy(&store.conn.lock(), &id)
                    .unwrap()
                    .unwrap()
                    .allocation_state,
                AllocationState::Retired
            );
            Self {
                _scratch: scratch,
                db: store.conn.clone(),
                root,
                archive,
                id,
            }
        }

        /// Reproduce the old namespace without inventing ownership evidence.
        /// The same archived inode and bare destination survive the simulated
        /// upgrade, so the first list/delete must migrate before checking absence.
        async fn legacy() -> Self {
            let mut fixture = Self::new().await;
            let name = fixture.archive.file_name().unwrap().to_owned();
            let legacy = fixture.root.join(working_copies::LEGACY_ARCHIVE_DIR_NAME);
            fs::rename(fixture.root.join(working_copies::ARCHIVE_DIR_NAME), &legacy).unwrap();
            fixture.archive = legacy.join(name);
            assert!(fixture.archive.join("work").is_file());
            assert!(!fixture.root.join(working_copies::ARCHIVE_DIR_NAME).exists());
            fixture
        }
    }

    /// Completion logs expose the actual traversal's counts without changing
    /// deletion authority. A nested directory and symlink distinguish files
    /// from directories and prove that links are counted, not followed.
    #[farhelm_testtrace::test]
    async fn deletion_logs_one_completion_with_counts() {
        let fixture = Fixture::new().await;
        fs::create_dir(fixture.archive.join("nested")).unwrap();
        fs::write(fixture.archive.join("nested/file"), b"data").unwrap();
        std::os::unix::fs::symlink("work", fixture.archive.join("link")).unwrap();
        assert!(fixture.archive.join("nested/file").is_file());
        let reply = delete(&fixture.db, &[fixture.id.clone(), fixture.id.clone()], &[]).unwrap();
        assert_eq!(reply.removed, vec![fixture.id.clone()]);
        assert!(reply.issues.is_empty());
        assert!(!fixture.archive.exists());
        let lines = farhelm_testtrace::current_capture()
            .unwrap()
            .matching("background checkout trash removal finished")
            .unwrap();
        assert_eq!(lines.len(), 1);
        let fields = &lines[0].fields;
        assert_eq!(
            fields.get("checkout_id"),
            Some(&format!("{:?}", fixture.id))
        );
        assert_eq!(
            fields.get("path"),
            Some(&format!("{:?}", fixture.parked().display().to_string()))
        );
        assert_eq!(fields.get("outcome").map(String::as_str), Some("removed"));
        assert_eq!(fields.get("files_removed").map(String::as_str), Some("3"));
        assert_eq!(
            fields.get("directories_removed").map(String::as_str),
            Some("2")
        );
        assert!(fields.get("removal_ms").unwrap().parse::<u64>().is_ok());
    }

    /// Moving the files aside is acceptance, not evidence of freed space. The
    /// listed record and marker survive until the separate remover finishes.
    #[farhelm_testtrace::test]
    async fn retirement_hides_the_tree_but_retains_its_recovery_record() {
        let fixture = Fixture::new().await;
        let old = working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
            .unwrap()
            .unwrap();
        let batch = delete_timed(
            &fixture.db,
            std::slice::from_ref(&fixture.id),
            &[],
            DeleteTiming::default(),
        )
        .unwrap();
        assert_eq!(batch.reply.removed, std::slice::from_ref(&fixture.id));
        assert_eq!(batch.queued, std::slice::from_ref(&fixture.id));
        assert!(batch.reply.issues.is_empty());
        assert!(!fixture.archive.exists());
        assert_eq!(
            fs::read(fixture.parked().join("work")).unwrap(),
            b"uncommitted work"
        );
        let listing = list(&fixture.db, true).unwrap();
        assert!(listing.reports_retired);
        assert_eq!(listing.checkouts.len(), 1);
        assert!(listing.checkouts[0].removing);
        // Reproduce the missing-path prune of a list whose snapshot predates
        // retirement. Its old destination must not erase the new journal.
        working_copies::forget_retired_at(&fixture.db.lock(), &old).unwrap();
        let row = working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
            .unwrap()
            .unwrap();
        assert!(is_removing(&row));
        let duplicate = delete_timed(
            &fixture.db,
            std::slice::from_ref(&fixture.id),
            &[],
            DeleteTiming::default(),
        )
        .unwrap();
        assert!(
            duplicate.queued == [fixture.id.clone()],
            "Retry admission reuses the recorded destination without another prefix"
        );
        remove_retired(&fixture.db, &fixture.id).unwrap();
        assert!(!fixture.parked().exists());
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_none()
        );
    }

    /// A process can stop on either side of the journaled rename. Recovery
    /// derives both names from the same retained row, then removes only its tree.
    #[farhelm_testtrace::test]
    async fn startup_resumes_both_sides_of_the_retirement_rename() {
        for renamed in [false, true] {
            let fixture = Fixture::new().await;
            let row = working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .unwrap();
            let destination = format!("{REMOVING_PREFIX}{}", archive_name(&row).unwrap());
            working_copies::repoint_retired(&fixture.db.lock(), &row, &destination).unwrap();
            if renamed {
                fs::rename(&fixture.archive, fixture.parked()).unwrap();
            }
            assert_eq!(
                fs::read(
                    if renamed {
                        fixture.parked()
                    } else {
                        fixture.archive.clone()
                    }
                    .join("work")
                )
                .unwrap(),
                b"uncommitted work"
            );
            assert_eq!(
                resume_retirements(&fixture.db, &[], &mut |_, _| {}),
                std::slice::from_ref(&fixture.id)
            );
            assert!(!fixture.archive.exists());
            assert_eq!(
                fs::read(fixture.parked().join("work")).unwrap(),
                b"uncommitted work"
            );
            remove_retired(&fixture.db, &fixture.id).unwrap();
            assert!(!fixture.parked().exists());
            assert!(
                working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                    .unwrap()
                    .is_none()
            );
        }
    }

    /// A recreated visible folder must not displace the hidden name in
    /// the listing or give a passive read authority over either tree.
    #[farhelm_testtrace::test]
    async fn listing_prefers_the_hidden_folder_when_both_names_exist() {
        let fixture = Fixture::new().await;
        journal_removal(&fixture.db.lock(), &fixture.id).unwrap();
        fs::rename(&fixture.archive, fixture.parked()).unwrap();
        fs::create_dir(&fixture.archive).unwrap();
        assert!(fixture.parked().join("work").is_file());
        let listing = list(&fixture.db, false).unwrap();
        assert_eq!(
            listing.checkouts[0].path,
            fixture.parked().to_str().unwrap()
        );
        assert!(fixture.archive.is_dir() && fixture.parked().is_dir());
    }

    /// Startup and Retry protect a retained session on either side of rename,
    /// even without registry membership, as before the admission fence existed.
    #[farhelm_testtrace::test]
    async fn startup_preserves_retained_session_paths_on_both_sides_of_retirement() {
        for renamed in [false, true] {
            let fixture = Fixture::new().await;
            fs::create_dir(fixture.archive.join("retained")).unwrap();
            let row = working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .unwrap();
            let destination = format!("{REMOVING_PREFIX}{}", archive_name(&row).unwrap());
            working_copies::repoint_retired(&fixture.db.lock(), &row, &destination).unwrap();
            if renamed {
                fs::rename(&fixture.archive, fixture.parked()).unwrap();
            }
            let current = if renamed {
                fixture.parked()
            } else {
                fixture.archive.clone()
            };
            assert_eq!(
                working_copies::member_count(&fixture.db.lock(), &fixture.id).unwrap(),
                0
            );
            assert_eq!(fs::read(current.join("work")).unwrap(), b"uncommitted work");
            assert!(
                resume_retirements(
                    &fixture.db,
                    &[retained(current.join("retained"))],
                    &mut |_, _| {}
                )
                .is_empty()
            );
            let retry = delete_timed(
                &fixture.db,
                std::slice::from_ref(&fixture.id),
                &[retained(current.join("retained"))],
                DeleteTiming::default(),
            )
            .unwrap();
            assert!(retry.queued.is_empty() && retry.reply.removed.is_empty());
            assert_eq!(retry.reply.issues[0].path, current.to_str().unwrap());
            assert_eq!(
                list(&fixture.db, false).unwrap().checkouts[0].path,
                current.to_str().unwrap()
            );
            assert!(
                retry.reply.issues[0]
                    .message
                    .contains("The session 'Recovery' still uses this folder. Stopped sessions still need their folders.")
            );
            assert_eq!(fs::read(current.join("work")).unwrap(), b"uncommitted work");
            assert!(
                working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                    .unwrap()
                    .is_some()
            );
        }
    }

    /// A reserved-name collision is foreign, even when empty. Refusal restores
    /// the visible original record and never replaces or traverses the occupant.
    #[farhelm_testtrace::test]
    async fn retirement_collision_leaves_both_trees_and_restores_the_record() {
        let fixture = Fixture::new().await;
        fs::create_dir(fixture.parked()).unwrap();
        fs::write(fixture.parked().join("foreign"), b"keep foreign").unwrap();
        let batch = delete_timed(
            &fixture.db,
            std::slice::from_ref(&fixture.id),
            &[],
            DeleteTiming::default(),
        )
        .unwrap();
        assert!(batch.reply.removed.is_empty() && batch.queued.is_empty());
        assert_eq!(batch.reply.issues.len(), 1);
        assert_eq!(Path::new(&batch.reply.issues[0].path), fixture.archive);
        assert_eq!(
            fs::read(fixture.archive.join("work")).unwrap(),
            b"uncommitted work"
        );
        assert_eq!(
            fs::read(fixture.parked().join("foreign")).unwrap(),
            b"keep foreign"
        );
        assert_eq!(list(&fixture.db, false).unwrap().checkouts.len(), 1);
    }

    /// A name-based rename can race replacement after the source was verified.
    /// Reopening the moved name must refuse that foreign tree before recursion.
    /// Naming the folder in the diagnostic must preserve the identity error
    /// that an ordinary Delete uses to recognize unusable ownership evidence.
    /// The reply and the verifier must both use the name after the move.
    #[farhelm_testtrace::test]
    async fn retirement_rechecks_the_object_actually_moved() {
        let fixture = Fixture::new().await;
        let row = working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
            .unwrap()
            .unwrap();
        let opened = open_archive(&fixture.db, &row, true).unwrap().unwrap();
        let kept = fixture.archive.with_extension("kept");
        fs::rename(&fixture.archive, &kept).unwrap();
        fs::create_dir(&fixture.archive).unwrap();
        fs::write(fixture.archive.join("foreign"), b"foreign work").unwrap();
        assert_ne!(
            opened.directory.metadata().unwrap().ino(),
            fs::metadata(&fixture.archive).unwrap().ino()
        );
        let mut journal = Duration::ZERO;
        let mut current = row.clone();
        let refused = retire_archive(&fixture.db, &mut current, &opened, &mut journal).unwrap_err();
        assert!(!fixture.archive.exists());
        assert_eq!(Path::new(&display_path(&current)), fixture.parked());
        assert!(
            refused
                .to_string()
                .contains(&fixture.parked().display().to_string())
        );
        let pending = working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
            .unwrap()
            .unwrap();
        assert!(is_removing(&pending));
        let error = remove_retired(&fixture.db, &fixture.id).unwrap_err();
        assert_eq!(error.to_string(), "the folder itself");
        assert!(
            should_forget(&error),
            "identity mismatch must remain in the error chain"
        );
        assert_eq!(
            fs::read(fixture.parked().join("foreign")).unwrap(),
            b"foreign work"
        );
        assert_eq!(fs::read(kept.join("work")).unwrap(), b"uncommitted work");
    }

    /// Prefix selection must handle a maximum-length collision name and must
    /// not confuse an ordinary dot-prefixed repository with removal intent.
    #[farhelm_testtrace::test]
    async fn retirement_marker_is_disjoint_and_fits_the_longest_archive_component() {
        for name in [
            format!("{}-20260101T000000Z-{}", "x".repeat(200), "a".repeat(32)),
            ".rm-project-20260101T000000Z".into(),
        ] {
            let fixture = Fixture::new().await;
            let row = working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .unwrap();
            let source = fixture.archive.with_file_name(&name);
            fs::rename(&fixture.archive, &source).unwrap();
            working_copies::repoint_retired(&fixture.db.lock(), &row, &name).unwrap();
            assert_eq!(list(&fixture.db, false).unwrap().checkouts.len(), 1);
            let batch = delete_timed(
                &fixture.db,
                std::slice::from_ref(&fixture.id),
                &[],
                DeleteTiming::default(),
            )
            .unwrap();
            assert_eq!(batch.queued, std::slice::from_ref(&fixture.id));
            let parked = source.with_file_name(format!("{REMOVING_PREFIX}{name}"));
            assert!(parked.file_name().unwrap().len() <= 255);
            assert_eq!(fs::read(parked.join("work")).unwrap(), b"uncommitted work");
            remove_retired(&fixture.db, &fixture.id).unwrap();
            assert!(!parked.exists());
        }
    }

    /// A failed traversal remains listed and recoverable, never forgotten or
    /// retried by listing. Startup can explicitly grant one more attempt.
    #[farhelm_testtrace::test]
    async fn failed_background_removal_retains_the_journal_until_next_startup() {
        let fixture = Fixture::new().await;
        let batch = delete_timed(
            &fixture.db,
            std::slice::from_ref(&fixture.id),
            &[],
            DeleteTiming::default(),
        )
        .unwrap();
        assert_eq!(batch.queued, std::slice::from_ref(&fixture.id));
        let error = remove_retired_with(&fixture.db, &fixture.id, &mut |archive, _| {
            assert!(archive.path.join("work").is_file());
            Err(std::io::Error::from_raw_os_error(libc::EACCES).into())
        })
        .unwrap_err();
        assert!(error.downcast_ref::<std::io::Error>().is_some());
        assert_eq!(list(&fixture.db, false).unwrap().checkouts.len(), 1);
        assert_eq!(
            fs::read(fixture.parked().join("work")).unwrap(),
            b"uncommitted work"
        );
        assert_eq!(
            resume_retirements(&fixture.db, &[], &mut |_, _| {}),
            std::slice::from_ref(&fixture.id)
        );
        remove_retired(&fixture.db, &fixture.id).unwrap();
        assert!(!fixture.parked().exists());
    }

    /// Refusals need the same completion trail as successful deletion, and
    /// peer-controlled ids must not inject physical lines into plain-text logs.
    #[farhelm_testtrace::test]
    async fn deletion_logs_refused_unknown_id_with_escaped_text() {
        let fixture = Fixture::new().await;
        let id = "unknown\ncheckout".to_string();
        let reply = delete(&fixture.db, std::slice::from_ref(&id), &[]).unwrap();
        assert!(reply.removed.is_empty());
        assert_eq!(reply.issues.len(), 1);
        assert!(fixture.archive.join("work").is_file());
        let lines = farhelm_testtrace::current_capture()
            .unwrap()
            .matching("permanent checkout trash deletion finished")
            .unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].fields.get("checkout_id"), Some(&format!("{id:?}")));
        assert_eq!(
            lines[0].fields.get("outcome").map(String::as_str),
            Some("refused")
        );
        assert_eq!(
            lines[0].fields.get("files_removed").map(String::as_str),
            Some("0")
        );
    }

    /// A root unavailable at startup must not lose legacy trash to a later
    /// passive read's missing-archive prune. Its first successful read migrates.
    #[farhelm_testtrace::test]
    async fn listing_migrates_legacy_trash_when_an_unreachable_root_returns() {
        let fixture = Fixture::legacy().await;
        let unavailable = fixture.root.with_extension("unavailable");
        fs::rename(&fixture.root, &unavailable).unwrap();
        let failed = list(&fixture.db, false).unwrap();
        assert!(failed.checkouts.is_empty());
        assert_eq!(failed.issues.len(), 1);
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_some()
        );
        fs::rename(&unavailable, &fixture.root).unwrap();
        let listing = list(&fixture.db, true).unwrap();
        assert!(listing.issues.is_empty());
        assert_eq!(listing.checkouts.len(), 1);
        assert_eq!(listing.checkouts[0].id, fixture.id);
        let migrated = fixture
            .root
            .join(working_copies::ARCHIVE_DIR_NAME)
            .join(fixture.archive.file_name().unwrap());
        assert_eq!(listing.checkouts[0].path, migrated.to_str().unwrap());
        assert_eq!(
            fs::read(migrated.join("work")).unwrap(),
            b"uncommitted work"
        );
        assert!(
            !fixture
                .root
                .join(working_copies::LEGACY_ARCHIVE_DIR_NAME)
                .exists()
        );
    }

    /// Delete can be the first post-upgrade operation; migration must precede
    /// its absence check rather than forgetting a still-present legacy archive.
    #[farhelm_testtrace::test]
    async fn deletion_migrates_legacy_trash_before_removing_the_selected_archive() {
        let fixture = Fixture::legacy().await;
        let deleted = delete(&fixture.db, std::slice::from_ref(&fixture.id), &[]).unwrap();
        assert!(deleted.issues.is_empty());
        assert_eq!(
            deleted.removed.as_slice(),
            std::slice::from_ref(&fixture.id)
        );
        assert!(
            !fixture
                .root
                .join(working_copies::LEGACY_ARCHIVE_DIR_NAME)
                .exists()
        );
        assert!(
            fs::read_dir(fixture.root.join(working_copies::ARCHIVE_DIR_NAME))
                .unwrap()
                .next()
                .is_none()
        );
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_none()
        );
    }

    /// A passive read never creates an empty trash directory, including when
    /// it legitimately prunes a recorded archive absent from both namespaces.
    #[farhelm_testtrace::test]
    async fn listing_missing_trash_does_not_create_a_new_namespace() {
        let fixture = Fixture::new().await;
        fs::remove_dir_all(fixture.root.join(working_copies::ARCHIVE_DIR_NAME)).unwrap();
        let listing = list(&fixture.db, false).unwrap();
        assert!(listing.checkouts.is_empty() && listing.issues.is_empty());
        assert!(!fixture.root.join(working_copies::ARCHIVE_DIR_NAME).exists());
        assert!(
            !fixture
                .root
                .join(working_copies::LEGACY_ARCHIVE_DIR_NAME)
                .exists()
        );
    }

    /// Migration does not rewrite retained sessions. Their old exact directory
    /// and subdirectory spellings must still prevent permanent deletion.
    #[farhelm_testtrace::test]
    async fn legacy_spelled_session_directories_protect_a_migrated_archive() {
        for subdirectory in [false, true] {
            let fixture = Fixture::legacy().await;
            let cwd = if subdirectory {
                fixture.archive.join("retained")
            } else {
                fixture.archive.clone()
            };
            fs::create_dir_all(&cwd).unwrap();
            let deleted = delete(
                &fixture.db,
                std::slice::from_ref(&fixture.id),
                &[retained(cwd)],
            )
            .unwrap();
            assert!(deleted.removed.is_empty());
            assert_eq!(deleted.issues.len(), 1);
            assert!(
                deleted.issues[0]
                    .message
                    .contains("The session 'Recovery' still uses this folder. Stopped sessions still need their folders.")
            );
            let listing = list(&fixture.db, false).unwrap();
            assert_eq!(listing.checkouts.len(), 1);
            assert_eq!(
                fs::read(Path::new(&listing.checkouts[0].path).join("work")).unwrap(),
                b"uncommitted work"
            );
            assert!(!fixture.archive.exists());
        }
    }

    /// A historical active checkout at the legacy container must never move.
    /// Neither listing nor Delete may mistake its blocked migration for absence
    /// and forget a separately recorded archive still inside that directory.
    #[farhelm_testtrace::test]
    async fn blocked_legacy_migration_retains_the_archive_record_and_active_checkout() {
        let fixture = Fixture::new().await;
        let legacy = fixture.root.join(working_copies::LEGACY_ARCHIVE_DIR_NAME);
        let active = "historical-legacy-checkout";
        {
            let conn = fixture.db.lock();
            working_copies::record_planned(
                &conn,
                &PlannedWorkingCopy {
                    id: active.into(),
                    canonical_root: fixture.root.to_str().unwrap().into(),
                    repo_owner: "acme".into(),
                    repo_name: "old".into(),
                    original_basename: working_copies::LEGACY_ARCHIVE_DIR_NAME.into(),
                    origin_session_id: "retained-origin".into(),
                    root_identity: None,
                    preparation_snapshot: None,
                },
            )
            .unwrap();
            working_copies::allocate(&conn, active, None).unwrap();
        }
        fs::write(legacy.join("retained-work"), b"active checkout").unwrap();
        let archived = legacy.join(fixture.archive.file_name().unwrap());
        fs::rename(&fixture.archive, &archived).unwrap();
        fs::remove_dir(fixture.root.join(working_copies::ARCHIVE_DIR_NAME)).unwrap();
        let before = fs::metadata(&legacy).unwrap().ino();
        let listing = list(&fixture.db, false).unwrap();
        assert!(listing.checkouts.is_empty());
        assert_eq!(listing.issues.len(), 1);
        let deleted = delete(&fixture.db, std::slice::from_ref(&fixture.id), &[]).unwrap();
        assert!(deleted.removed.is_empty());
        assert_eq!(deleted.issues.len(), 1);
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_some()
        );
        assert_eq!(fs::metadata(&legacy).unwrap().ino(), before);
        assert_eq!(
            fs::read(legacy.join("retained-work")).unwrap(),
            b"active checkout"
        );
        assert_eq!(
            fs::read(archived.join("work")).unwrap(),
            b"uncommitted work"
        );
        assert!(!fixture.root.join(working_copies::ARCHIVE_DIR_NAME).exists());
    }

    /// A count is ownership-backed rather than a scan of arbitrary neighbours.
    /// Gone folders disappear from both the listing and its persisted records.
    #[farhelm_testtrace::test]
    async fn listing_counts_only_existing_recorded_archives_and_prunes_missing() {
        let fixture = Fixture::new().await;
        let neighbour = fixture
            .root
            .join(working_copies::ARCHIVE_DIR_NAME)
            .join("foreign");
        fs::create_dir(&neighbour).unwrap();
        fs::write(neighbour.join("work"), b"foreign work").unwrap();
        let listing = list(&fixture.db, false).unwrap();
        assert_eq!(listing.checkouts.len(), 1);
        assert_eq!(listing.checkouts[0].id, fixture.id);
        assert_eq!(listing.checkouts[0].bytes, None);
        assert_eq!(listing.checkouts[0].repository, "acme/project");
        assert!(listing.checkouts[0].archived_at.is_some());
        fs::remove_dir_all(&fixture.archive).unwrap();
        assert!(list(&fixture.db, false).unwrap().checkouts.is_empty());
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_none()
        );
        assert_eq!(fs::read(neighbour.join("work")).unwrap(), b"foreign work");
    }

    /// A path reused by another directory must never inherit the old archive's
    /// deletion authority. Keep the original inode alive to prove the premise.
    #[farhelm_testtrace::test]
    async fn listing_retains_a_replaced_archive_until_confirmed_deletion() {
        let fixture = Fixture::new().await;
        let original = fixture.archive.with_extension("kept-original");
        fs::rename(&fixture.archive, &original).unwrap();
        fs::create_dir(&fixture.archive).unwrap();
        fs::write(fixture.archive.join("foreign"), b"foreign work").unwrap();
        assert_ne!(
            fs::metadata(&original).unwrap().ino(),
            fs::metadata(&fixture.archive).unwrap().ino()
        );
        let listing = list(&fixture.db, true).unwrap();
        assert!(listing.checkouts.is_empty());
        assert_eq!(listing.issues.len(), 1);
        assert!(
            listing.issues[0]
                .path
                .contains(fixture.archive.file_name().unwrap().to_str().unwrap())
        );
        assert_eq!(
            fs::read(fixture.archive.join("foreign")).unwrap(),
            b"foreign work"
        );
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_some()
        );
        let deleted = delete(&fixture.db, std::slice::from_ref(&fixture.id), &[]).unwrap();
        assert_eq!(deleted.removed, vec![fixture.id.clone()]);
        assert_eq!(deleted.issues.len(), 1);
        assert_eq!(
            fs::read(fixture.archive.join("foreign")).unwrap(),
            b"foreign work"
        );
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_none()
        );
    }

    /// Retirement with a retained member is corrupt evidence, not permission
    /// to remove a folder. Refuse before mutation and keep both its record and
    /// sentinel. Even without a matching session row, name the member by ID
    /// and make no claim about whether it stopped.
    #[farhelm_testtrace::test]
    async fn retained_membership_refuses_a_corrupt_retired_record() {
        let fixture = Fixture::new().await;
        working_copies::add_member(&fixture.db.lock(), "retained", &fixture.id).unwrap();
        assert_eq!(
            working_copies::member_count(&fixture.db.lock(), &fixture.id).unwrap(),
            1
        );
        let listing = list(&fixture.db, false).unwrap();
        assert!(listing.checkouts.is_empty());
        assert_eq!(listing.issues.len(), 1);
        let reply = delete(&fixture.db, std::slice::from_ref(&fixture.id), &[]).unwrap();
        assert!(reply.removed.is_empty());
        assert_eq!(reply.issues.len(), 1);
        let expected = "The session 'retained' still uses this folder. Delete that session first.";
        assert_eq!(listing.issues[0].message, expected);
        assert_eq!(reply.issues[0].message, expected);
        assert_eq!(
            fs::read(fixture.archive.join("work")).unwrap(),
            b"uncommitted work"
        );
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_some()
        );
    }

    /// Real OS confinement refuses a separate mount without mutating it.
    /// Assert the substrate premise first so a platform fixture change cannot
    /// turn a passing call into supposed mount-boundary coverage.
    #[farhelm_testtrace::test]
    fn confined_open_refuses_a_real_mount_boundary() {
        let root = fs::File::open("/").unwrap();
        #[cfg(target_os = "linux")]
        let child_name = c"proc";
        #[cfg(not(target_os = "linux"))]
        let child_name = c"dev";
        let child = Path::new("/").join(child_name.to_str().unwrap());
        assert_ne!(
            root.metadata().unwrap().dev(),
            fs::metadata(&child).unwrap().dev()
        );
        let error = open_child_dir(&root, child_name, true).unwrap_err();
        assert_eq!(error.raw_os_error(), Some(libc::EXDEV));
        assert!(child.is_dir());
    }

    /// Opening a child can fail before we know whether it's a directory.
    /// Keep the OS error for permission advice and the relative name for
    /// finding it. A host without openat2 can't blame that same entry.
    #[farhelm_testtrace::test]
    async fn a_failed_child_open_names_the_entry_unless_confinement_is_unavailable() {
        let fixture = Fixture::new().await;
        let row = working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
            .unwrap()
            .unwrap();
        for errno in [libc::EACCES, libc::ENOSYS] {
            let archive = open_archive(&fixture.db, &row, true).unwrap().unwrap();
            assert!(fixture.archive.join("work").is_file());
            let mut refused = false;
            let error =
                remove_archive_with(&archive, &mut RemovalCounts::default(), &mut |_, name| {
                    assert_eq!(name, c"work");
                    refused = true;
                    Err(std::io::Error::from_raw_os_error(errno))
                })
                .unwrap_err();
            assert!(refused);
            if errno == libc::EACCES {
                assert_eq!(
                    error.downcast_ref::<RemovalEntry>().unwrap().to_string(),
                    "work"
                );
                assert_eq!(
                    error
                        .downcast_ref::<std::io::Error>()
                        .unwrap()
                        .raw_os_error(),
                    Some(errno)
                );
            } else {
                assert!(error.to_string().contains("openat2"));
                assert!(!error.to_string().contains("work"));
            }
        }
    }

    /// A reported mount refusal identifies the nested mount so the user can
    /// unmount it and retry. Only the confined open fails artificially.
    /// Traversal and unlink still use the actual archive descriptors.
    #[farhelm_testtrace::test]
    async fn removal_leaves_a_refused_mount_subtree_untouched() {
        let fixture = Fixture::new().await;
        let mount = fixture.archive.join("build/volume");
        fs::create_dir_all(&mount).unwrap();
        fs::write(mount.join("sentinel"), b"external mounted work").unwrap();
        assert_eq!(
            fs::read(mount.join("sentinel")).unwrap(),
            b"external mounted work"
        );
        let mut boundary_observed = false;
        let reply = delete_with(
            &fixture.db,
            std::slice::from_ref(&fixture.id),
            &[],
            &mut |archive, counts| {
                remove_archive_with(archive, counts, &mut |parent, name| {
                    if name == c"volume" {
                        boundary_observed = true;
                        Err(std::io::Error::from_raw_os_error(libc::EXDEV))
                    } else {
                        open_child_dir(parent, name, true)
                    }
                })
            },
        )
        .unwrap();
        assert!(boundary_observed);
        assert!(reply.removed.is_empty());
        assert_eq!(reply.issues.len(), 1);
        assert!(
            reply.issues[0]
                .message
                .contains("some contents may already be gone")
        );
        assert!(
            reply.issues[0]
                .message
                .contains("mounted at build/volume inside this folder")
        );
        assert_eq!(
            fs::read(fixture.parked().join("build/volume/sentinel")).unwrap(),
            b"external mounted work"
        );
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_some()
        );
    }

    /// Deep archives must fail before exhausting the supervisor's process-wide
    /// descriptors. Name the first directory that would exceed the limit so
    /// the user can find the untouched subtree. Keep its record for recovery.
    /// An incomplete size must never become a complete confirmation total.
    #[farhelm_testtrace::test]
    async fn traversal_depth_preserves_descriptor_headroom() {
        let fixture = Fixture::new().await;
        let mut deepest = fixture.archive.clone();
        for _ in 0..MAX_DEPTH {
            deepest = deepest.join("nested");
            fs::create_dir(&deepest).unwrap();
        }
        fs::write(deepest.join("sentinel"), b"deep work").unwrap();
        assert_eq!(fs::read(deepest.join("sentinel")).unwrap(), b"deep work");
        assert_eq!(list(&fixture.db, true).unwrap().checkouts[0].bytes, None);
        let reply = delete(&fixture.db, std::slice::from_ref(&fixture.id), &[]).unwrap();
        assert!(reply.removed.is_empty());
        assert_eq!(reply.issues.len(), 1);
        let relative = deepest.strip_prefix(&fixture.archive).unwrap();
        assert!(reply.issues[0].message.contains(&format!(
            "nesting exceeds the 32-folder limit at {}.",
            relative.display()
        )));
        assert_eq!(
            fs::read(fixture.parked().join(relative).join("sentinel")).unwrap(),
            b"deep work"
        );
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_some()
        );
    }

    /// A post-removal bookkeeping error must preserve that checkout's outcome
    /// and continue reporting later selections. Inject corruption at the actual
    /// removal boundary so the guarded registry deletion really refuses.
    #[farhelm_testtrace::test]
    async fn bookkeeping_failure_is_reported_without_losing_batch_results() {
        let fixture = Fixture::new().await;
        let reply = delete_with(
            &fixture.db,
            &[fixture.id.clone(), "unknown-id".into()],
            &[],
            &mut |archive, counts| {
                remove_archive(archive, counts)?;
                working_copies::add_member(&fixture.db.lock(), "corrupt", &fixture.id)?;
                Ok(())
            },
        )
        .unwrap();
        assert!(!fixture.archive.exists());
        assert!(reply.removed.is_empty());
        assert_eq!(reply.issues.len(), 2);
        assert!(
            reply
                .issues
                .iter()
                .any(|issue| issue.message.contains("record could not be dropped"))
        );
        assert!(reply.issues.iter().any(|issue| issue.id == "unknown-id"));
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_some()
        );
    }

    /// Renaming an ancestor after ownership verification must not transfer
    /// deletion authority to the replacement path. Open descriptors continue
    /// removing the original archive, and the stranger keeps its sentinel.
    #[farhelm_testtrace::test]
    async fn removal_uses_the_verified_handle_after_an_ancestor_replacement() {
        let fixture = Fixture::new().await;
        let row = working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
            .unwrap()
            .unwrap();
        let archive = open_archive(&fixture.db, &row, true).unwrap().unwrap();
        let old_root = fixture.root.with_extension("opened-original");
        fs::rename(&fixture.root, &old_root).unwrap();
        fs::create_dir(&fixture.root).unwrap();
        fs::create_dir(fixture.root.join(working_copies::ARCHIVE_DIR_NAME)).unwrap();
        fs::create_dir(&fixture.archive).unwrap();
        fs::write(fixture.archive.join("foreign"), b"keep this replacement").unwrap();
        assert_ne!(
            archive.directory.metadata().unwrap().ino(),
            fs::metadata(&fixture.archive).unwrap().ino()
        );
        assert_eq!(
            fs::read(fixture.archive.join("foreign")).unwrap(),
            b"keep this replacement"
        );
        remove_archive(&archive, &mut RemovalCounts::default()).unwrap();
        assert_eq!(
            fs::read(fixture.archive.join("foreign")).unwrap(),
            b"keep this replacement"
        );
        assert!(
            !old_root
                .join(working_copies::ARCHIVE_DIR_NAME)
                .join(archive.name.to_str().unwrap())
                .exists()
        );
    }

    /// A root can be temporarily unavailable, so passive reads retain its
    /// diagnostic. Explicit emptying may discard that unusable record without
    /// deleting either the old root or a replacement folder.
    #[farhelm_testtrace::test]
    async fn listing_retains_a_missing_root_until_confirmed_deletion() {
        let fixture = Fixture::new().await;
        let moved_root = fixture.root.with_extension("unavailable");
        fs::rename(&fixture.root, &moved_root).unwrap();
        assert!(!fixture.root.exists());
        assert_eq!(
            fs::read(
                moved_root
                    .join(working_copies::ARCHIVE_DIR_NAME)
                    .join(fixture.archive.file_name().unwrap())
                    .join("work")
            )
            .unwrap(),
            b"uncommitted work"
        );
        let listing = list(&fixture.db, false).unwrap();
        assert!(listing.checkouts.is_empty());
        assert_eq!(listing.issues.len(), 1);
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_some()
        );
        let reply = delete(&fixture.db, std::slice::from_ref(&fixture.id), &[]).unwrap();
        assert_eq!(reply.removed, vec![fixture.id.clone()]);
        assert_eq!(reply.issues.len(), 1);
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            fs::read(
                moved_root
                    .join(working_copies::ARCHIVE_DIR_NAME)
                    .join(fixture.archive.file_name().unwrap())
                    .join("work")
            )
            .unwrap(),
            b"uncommitted work"
        );
    }

    /// Permanent deletion must remove the archive, not its symlink targets or
    /// nearby folders. Both survivors carry sentinels checked after removal.
    #[farhelm_testtrace::test]
    async fn deletion_preserves_unrecorded_neighbours_and_symlink_targets() {
        let fixture = Fixture::new().await;
        let foreign = fixture.root.join("foreign");
        fs::create_dir(&foreign).unwrap();
        fs::write(foreign.join("sentinel"), b"keep").unwrap();
        symlink(&foreign, fixture.archive.join("outside")).unwrap();
        let neighbour = fixture.archive.with_extension("neighbour");
        fs::create_dir(&neighbour).unwrap();
        fs::write(neighbour.join("sentinel"), b"neighbour").unwrap();
        assert!(
            fs::symlink_metadata(fixture.archive.join("outside"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        let reply = delete(&fixture.db, std::slice::from_ref(&fixture.id), &[]).unwrap();
        assert_eq!(reply.removed, vec![fixture.id.clone()]);
        assert!(reply.issues.is_empty());
        assert!(!fixture.archive.exists());
        assert_eq!(fs::read(foreign.join("sentinel")).unwrap(), b"keep");
        assert_eq!(fs::read(neighbour.join("sentinel")).unwrap(), b"neighbour");
        assert!(
            working_copies::get_working_copy(&fixture.db.lock(), &fixture.id)
                .unwrap()
                .is_none()
        );
    }

    /// Recovery sessions retain their cwd through a refused empty operation.
    /// The component boundary must not mistake a similarly prefixed neighbour
    /// for a session inside the archive.
    #[farhelm_testtrace::test]
    async fn deletion_refuses_a_session_inside_the_archive() {
        let fixture = Fixture::new().await;
        let nested = fixture.archive.join("recover");
        fs::create_dir(&nested).unwrap();
        let reply = delete(
            &fixture.db,
            std::slice::from_ref(&fixture.id),
            &[retained(nested)],
        )
        .unwrap();
        assert!(reply.removed.is_empty());
        assert_eq!(reply.issues.len(), 1);
        assert_eq!(
            reply.issues[0].message,
            "Folder left untouched — The session 'Recovery' still uses this folder. Stopped sessions still need their folders. Delete that session first."
        );
        assert_eq!(
            fs::read(fixture.archive.join("work")).unwrap(),
            b"uncommitted work"
        );
        let neighbour = fixture.archive.with_extension("other");
        let reply = delete(
            &fixture.db,
            std::slice::from_ref(&fixture.id),
            &[retained(neighbour)],
        )
        .unwrap();
        assert_eq!(reply.removed, vec![fixture.id]);
    }

    /// Populate the stored columns both guards rely on without registering
    /// membership. A retained cwd alone must suffice to block removal.
    async fn insert_recovery(
        store: &SessionStore,
        id: &str,
        title: &str,
        cwd: &Path,
        canonical: Option<&Path>,
        outcome: crate::store::LastOutcome,
    ) {
        store
            .insert_session(
                crate::store::StoredSession {
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    id: id.into(),
                    title: title.into(),
                    created_at: 1,
                    last_activity_at: 1,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: cwd.display().to_string(),
                    launch: farhelm_proto::SessionLaunch::plain_command("exit 0"),
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome,
                    canonical_cwd: canonical.map(|path| path.display().to_string()),
                    captured_conversation: None,
                    generation: 0,
                    agent_instance: None,
                    launch_scoped: false,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                },
                None,
            )
            .await
            .unwrap();
    }

    /// A stored error alone says nothing about a direct agent's liveness.
    /// Both guards must name the session without calling it stopped, and a
    /// match on both spellings must count only once.
    #[farhelm_testtrace::test]
    async fn an_error_does_not_prove_a_blocking_session_stopped() {
        let fixture = Fixture::new().await;
        let store = SessionStore {
            conn: fixture.db.clone(),
        };
        insert_recovery(
            &store,
            "failed",
            "  Rescue work  ",
            &fixture.archive,
            Some(&fixture.archive),
            crate::store::LastOutcome::Error {
                detail: "lost contact".into(),
            },
        )
        .await;
        let paths = crate::store::session_directory_entries(&fixture.db.lock()).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(
            working_copies::member_count(&fixture.db.lock(), &fixture.id).unwrap(),
            0
        );
        let reply = delete(&fixture.db, std::slice::from_ref(&fixture.id), &paths).unwrap();
        let expected =
            "The session 'Rescue work' still uses this folder. Delete that session first.";
        assert!(reply.removed.is_empty());
        assert!(reply.issues[0].message.contains(expected));
        working_copies::add_member(&fixture.db.lock(), "failed", &fixture.id).unwrap();
        assert_eq!(
            list(&fixture.db, false).unwrap().issues[0].message,
            expected
        );
        assert_eq!(
            fs::read(fixture.archive.join("work")).unwrap(),
            b"uncommitted work"
        );
    }

    /// A stopped recovery session entered through a symlink still protects its
    /// actual archived folder. An unrelated cwd that is now a file must neither
    /// abort collection nor hide that protected directory.
    #[farhelm_testtrace::test]
    async fn stored_session_paths_protect_recovery_through_a_symlink() {
        let fixture = Fixture::new().await;
        let recovery = fixture.archive.join("recover");
        fs::create_dir(&recovery).unwrap();
        let alias = fixture.root.join("alias");
        symlink(&recovery, &alias).unwrap();
        assert_eq!(alias.canonicalize().unwrap(), recovery);
        let file_cwd = fixture.root.join("not-a-folder");
        fs::write(&file_cwd, b"file").unwrap();
        assert!(fs::canonicalize(file_cwd.join("nested")).is_err());
        let store = SessionStore {
            conn: fixture.db.clone(),
        };
        for (id, cwd, canonical) in [
            ("recovery", alias.clone(), Some(recovery.clone())),
            ("unrelated", file_cwd.join("nested"), None),
        ] {
            insert_recovery(
                &store,
                id,
                id,
                &cwd,
                canonical.as_deref(),
                crate::store::LastOutcome::Exited {
                    exit_code: Some(0),
                    annotation: Some(farhelm_proto::STOP_ANNOTATION.into()),
                },
            )
            .await;
        }
        assert!(store.session("recovery").await.unwrap().is_some());
        let paths = crate::store::session_directory_entries(&fixture.db.lock()).unwrap();
        let protected = paths
            .iter()
            .find(|entry| entry.session.id == "recovery")
            .unwrap();
        assert_eq!(protected.paths, [alias, recovery]);
        assert!(
            paths
                .iter()
                .any(|entry| entry.paths.contains(&file_cwd.join("nested")))
        );
        let reply = delete(&fixture.db, std::slice::from_ref(&fixture.id), &paths).unwrap();
        assert!(reply.removed.is_empty());
        assert_eq!(reply.issues.len(), 1);
        assert!(reply.issues[0].message.contains(
            "The session 'recovery' still uses this folder. Stopped sessions still need their folders. Delete that session first."
        ));
        assert_eq!(
            fs::read(fixture.archive.join("work")).unwrap(),
            b"uncommitted work"
        );
    }

    /// Both a symlink at the archive name and a replaced root are foreign,
    /// even when the old checkout itself is still present under that root.
    #[farhelm_testtrace::test]
    async fn deletion_refuses_symlink_archives_and_replaced_roots() {
        for replace_root in [false, true] {
            let fixture = Fixture::new().await;
            if replace_root {
                let original = fixture.root.with_extension("original");
                fs::rename(&fixture.root, &original).unwrap();
                fs::create_dir(&fixture.root).unwrap();
                fs::create_dir(fixture.root.join(working_copies::ARCHIVE_DIR_NAME)).unwrap();
                fs::rename(
                    original
                        .join(working_copies::ARCHIVE_DIR_NAME)
                        .join(fixture.archive.file_name().unwrap()),
                    &fixture.archive,
                )
                .unwrap();
                assert_ne!(
                    fs::metadata(&original).unwrap().ino(),
                    fs::metadata(&fixture.root).unwrap().ino()
                );
            } else {
                let original = fixture.archive.with_extension("original");
                fs::rename(&fixture.archive, &original).unwrap();
                symlink(&original, &fixture.archive).unwrap();
                assert!(
                    fs::symlink_metadata(&fixture.archive)
                        .unwrap()
                        .file_type()
                        .is_symlink()
                );
            }
            let reply = delete(&fixture.db, std::slice::from_ref(&fixture.id), &[]).unwrap();
            assert_eq!(reply.removed, vec![fixture.id]);
            assert_eq!(reply.issues.len(), 1);
            assert_eq!(
                fs::read(fixture.archive.join("work")).unwrap(),
                b"uncommitted work"
            );
        }
    }

    /// Disk usage counts allocated blocks once for hardlinks and does not
    /// inspect a symlink's target. Budget exhaustion yields unknown, not a
    /// partial byte count that the dialog might present as complete.
    #[farhelm_testtrace::test]
    async fn sizes_use_disk_blocks_and_have_one_finite_scan_budget() {
        let fixture = Fixture::new().await;
        let outside = fixture.root.join("outside");
        fs::write(&outside, vec![0_u8; 65536]).unwrap();
        fs::hard_link(
            fixture.archive.join("work"),
            fixture.archive.join("hardlink"),
        )
        .unwrap();
        symlink(&outside, fixture.archive.join("link")).unwrap();
        let names: std::collections::BTreeSet<_> = fs::read_dir(&fixture.archive)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(
            names,
            ["work", "hardlink", "link"]
                .into_iter()
                .map(std::ffi::OsString::from)
                .collect()
        );
        let expected = fs::symlink_metadata(&fixture.archive).unwrap().blocks() * 512
            + fs::symlink_metadata(fixture.archive.join("work"))
                .unwrap()
                .blocks()
                * 512
            + fs::symlink_metadata(fixture.archive.join("link"))
                .unwrap()
                .blocks()
                * 512;
        let listing = list(&fixture.db, true).unwrap();
        assert_eq!(listing.checkouts[0].bytes, Some(expected));
        assert_eq!(disk_usage(&fixture.archive, Instant::now(), &mut 100), None);
        assert_eq!(
            disk_usage(&fixture.archive, Instant::now() + SIZE_BUDGET, &mut 1),
            None
        );
    }

    /// Archived time comes from a recorded rename, not the directory's mtime
    /// (which recovered work can change). Names may contain their own dates.
    #[farhelm_testtrace::test]
    fn archive_time_requires_the_recorded_prefix_and_a_valid_calendar_date() {
        assert_eq!(
            archived_at("project-1", "project-1-19700101T000000Z"),
            Some(0)
        );
        assert_eq!(
            archived_at(
                "project-20240101T000000Z",
                "project-20240101T000000Z-20240229T120000Z"
            ),
            Some(1709208000)
        );
        assert_eq!(
            archived_at(
                "project",
                "project-20240229T120000Z-0123456789abcdef0123456789abcdef"
            ),
            Some(1709208000)
        );
        for name in [
            "other-20240229T120000Z",
            "project-20230229T120000Z",
            "project-20241301T000000Z",
            "project-20240101T240000Z",
            "project-20240101T000000Z-bad",
        ] {
            assert_eq!(archived_at("project", name), None, "{name}");
        }
    }
}
