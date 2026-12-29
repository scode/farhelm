//! Host-local Git objects shared only while a fresh checkout is prepared.
//!
//! Terminal preparations and background builders fetch and clone under the same per-repository flock that the
//! startup and runtime sweeps try before eviction. Unlinking the lock file
//! would split waiting shims and new arrivals across different lock inodes.
//! Checkouts dissociate from the cache before releasing this lock, so eviction
//! never affects an existing checkout. Each physical cache gets its own path
//! because a Git child can outlive the process that held Farhelm's flock.
//! Spare recovery shares the sweep's lock and age observation, but uses its
//! own recorded namespace authority and the checkout trash's confined remover.

use std::collections::HashMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use farhelm_proto::CheckoutCacheClearResult;
use uuid::Uuid;

use crate::launch::PreparationLock;
use crate::spare_checkouts::LiveClaims;

/// Derive the stable cache key from an already validated repo. The lock and
/// spare record keep their names across both upgrades and cache replacements.
pub(crate) fn path(state_dir: &Path, repo: &farhelm_proto::github_checkout::GithubRepo) -> PathBuf {
    state_dir
        .join("repo-cache")
        .join(&repo.owner)
        .join(format!("{}.git", repo.name))
}

/// Serialize cache mutation and checkout copying, after the preparation lock.
/// Git children never inherit this guard, even if a launch is interrupted.
pub(crate) fn acquire(cache: &Path) -> std::io::Result<PreparationLock> {
    let lock = open_lock(cache)?;
    lock.acquire()?;
    Ok(lock)
}

const SELECTOR_SUFFIX: &str = ":current";
const GENERATION_PREFIX: &str = ":gen-";

/// A colon is forbidden in a GitHub repo name and reserves private siblings
/// without overlapping another repository's cache key.
fn private_path(cache: &Path, suffix: &str) -> PathBuf {
    let mut path = cache.as_os_str().to_os_string();
    path.push(suffix);
    path.into()
}

/// Accept only names produced by the cache and staged-write code. The same
/// check keeps a selector's contents from naming anything outside this repo.
fn is_canonical_uuid(text: &str) -> bool {
    Uuid::parse_str(text).is_ok_and(|uuid| uuid.to_string() == text)
}

/// Read the selected physical path under the repo's flock. An absent record
/// leaves the legacy path as the only possible existing cache. A malformed
/// record gives the sweep no authority to delete this repo's generations.
pub(crate) fn current(cache: &Path, _held: &PreparationLock) -> io::Result<Option<PathBuf>> {
    let selector = private_path(cache, SELECTOR_SUFFIX);
    let metadata = match selector.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let invalid = || io::Error::new(ErrorKind::InvalidData, "invalid repository cache selector");
    if !metadata.is_file() || metadata.len() != uuid::fmt::Hyphenated::LENGTH as u64 {
        return Err(invalid());
    }
    let id = fs::read_to_string(selector)?;
    if !is_canonical_uuid(&id) {
        return Err(invalid());
    }
    Ok(Some(private_path(
        cache,
        &format!("{GENERATION_PREFIX}{id}"),
    )))
}

/// Keep the error that stopped the refresh intact. A fetch can fail in the
/// selected cache and the rebuild can then fail before Git even starts. The
/// launcher needs to distinguish those outcomes without parsing diagnostics.
#[derive(Debug)]
pub(crate) enum RefreshFailure<E> {
    Local(String),
    Prepare {
        path: PathBuf,
        first: Option<E>,
        last: E,
    },
}

/// Refresh a selected cache in place using Git's own locking. If that fails,
/// prepare one fresh generation before changing the selection. An upgrade
/// also builds in a fresh path, leaving the legacy cache available on failure.
pub(crate) fn refresh<E>(
    cache: &Path,
    held: &PreparationLock,
    mut prepare: impl FnMut(&Path) -> Result<(), E>,
) -> Result<PathBuf, RefreshFailure<E>> {
    let previous = current(cache, held)
        .map_err(|e| RefreshFailure::Local(format!("could not read cache selection: {e}")))?;
    let mut previous_error = None;
    if let Some(path) = &previous
        && path
            .symlink_metadata()
            .is_ok_and(|metadata| metadata.is_dir())
    {
        match prepare(path) {
            Ok(()) => return Ok(path.clone()),
            Err(error) => previous_error = Some(error),
        }
    }

    let id = Uuid::new_v4().to_string();
    let fresh = private_path(cache, &format!("{GENERATION_PREFIX}{id}"));
    // Reserve the new name before Git runs. Even an unexpected UUID collision
    // must fail here instead of opening another generation in place.
    fs::create_dir(&fresh)
        .map_err(|e| RefreshFailure::Local(format!("could not create cache directory: {e}")))?;
    if let Err(error) = prepare(&fresh) {
        retire(&fresh);
        return Err(RefreshFailure::Prepare {
            path: fresh,
            first: previous_error,
            last: error,
        });
    }

    // An error syncing the parent can happen after the selector rename. Keep
    // both paths in that case so whichever selection persists remains usable.
    crate::files::write_durable_sync(
        &private_path(cache, SELECTOR_SUFFIX),
        id.as_bytes(),
        &crate::files::RealFs,
    )
    .map_err(|e| RefreshFailure::Local(format!("could not publish cache selection: {e}")))?;
    if let Some(path) = previous {
        retire(&path);
    }
    retire(cache);
    Ok(fresh)
}

/// An unselected generation can be removed even if an old Git child is still
/// using its path. No future generation is installed under that name.
fn retire(path: &Path) {
    if let Err(error) = remove_if_present(path) {
        tracing::warn!(?path, %error, "obsolete repository cache retained for a later sweep");
    }
}

/// Open the same permanent cache lock without waiting for another owner. The
/// runtime builder uses try_acquire so a credential prompt in a visible clone
/// cannot strand an unbounded blocking worker across cancellation or shutdown.
pub(crate) fn open_lock(cache: &Path) -> std::io::Result<PreparationLock> {
    let parent = cache.parent().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "cache has no parent")
    })?;
    std::fs::create_dir_all(parent)?;
    PreparationLock::open(&cache.with_extension("lock"))
}

/// All three policies skip a held lock. Only the age sweep consults the
/// last-use clock and the worker's pending launches (R-47P4S, R-9D6XX).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SweepMode {
    Age30Days,
    DiscardReadyOnly,
    ClearAll,
}

/// Only startup has evidence about surviving launch shims (R-2RM31).
/// Preserve its first I/O error after sweeping every independent repository.
pub(crate) fn sweep(state_dir: &Path, live: &LiveClaims) -> io::Result<()> {
    run_sweep(state_dir, SweepPolicy::startup(live))
        .first_failure
        .map_or(Ok(()), Err)
}

/// Run on the spare worker between attempts. A launch can claim a spare
/// without the cache lock, so every claim stays protected at runtime.
pub(crate) fn sweep_runtime(
    state_dir: &Path,
    mode: SweepMode,
    pending: impl Fn(&str) -> bool,
) -> CheckoutCacheClearResult {
    let live = LiveClaims {
        uncertain: true,
        ..Default::default()
    };
    run_sweep(
        state_dir,
        SweepPolicy {
            mode,
            live: &live,
            pending: &pending,
        },
    )
    .result
}

/// The daily check asks about pending work for each owner/repository as
/// it reaches that lock. A snapshot can go stale during a long deletion.
struct SweepPolicy<'a> {
    mode: SweepMode,
    live: &'a LiveClaims,
    pending: &'a dyn Fn(&str) -> bool,
}

impl<'a> SweepPolicy<'a> {
    /// The worker hasn't started yet, so there are no pending attempts.
    fn startup(live: &'a LiveClaims) -> Self {
        Self {
            mode: SweepMode::Age30Days,
            live,
            pending: &|_| false,
        }
    }
}

/// Startup needs the original OS error. A runtime caller needs its path
/// and the number of repositories and folders affected (R-FMJAG).
#[derive(Default)]
struct SweepReport {
    result: CheckoutCacheClearResult,
    first_failure: Option<io::Error>,
}

impl SweepReport {
    /// Count each failed repository or unlistable folder once, even if
    /// several independent operations failed in it.
    fn count_failure(&mut self, (path, error): (PathBuf, io::Error)) {
        self.result.failures += 1;
        if self.first_failure.is_none() {
            self.result.first_error = Some(format!("{}: {error}", path.display()));
            self.result.cap_first_error();
            self.first_failure = Some(error);
        }
    }
}

/// Use the same durability barriers and removal rules for every policy.
fn run_sweep(state_dir: &Path, policy: SweepPolicy<'_>) -> SweepReport {
    sweep_with_effects(
        state_dir,
        policy,
        &|owner| fs::read_dir(owner),
        &mut |owner| fs::File::open(owner)?.sync_all(),
        &mut remove_if_present,
    )
}

/// An unreadable folder makes the whole result incomplete. Inject opening
/// owner directories because root can read a chmod 000 fixture.
fn sweep_with_effects(
    state_dir: &Path,
    policy: SweepPolicy<'_>,
    list_owner: &impl Fn(&Path) -> io::Result<fs::ReadDir>,
    sync_owner: &mut impl FnMut(&Path) -> io::Result<()>,
    remove: &mut impl FnMut(&Path) -> io::Result<bool>,
) -> SweepReport {
    let mut report = SweepReport::default();
    let mut root_failed = false;
    let root = state_dir.join("repo-cache");
    let owners = match fs::read_dir(&root) {
        Ok(owners) => owners,
        Err(e) if e.kind() == ErrorKind::NotFound => return report,
        Err(e) => {
            report.count_failure(record_sweep_failure(&root, e));
            return report;
        }
    };
    let now = SystemTime::now();
    for owner in owners {
        match owner {
            Ok(owner) => {
                let path = owner.path();
                let result = owner.file_type().and_then(|kind| {
                    if kind.is_dir() {
                        sweep_owner(
                            &path,
                            list_owner(&path)?,
                            &policy,
                            now,
                            sync_owner,
                            remove,
                            &mut report,
                        )?;
                    }
                    Ok(())
                });
                if let Err(error) = result {
                    report.count_failure(record_sweep_failure(&path, error));
                }
            }
            Err(error) => {
                let failure = record_sweep_failure(&root, error);
                if !root_failed {
                    report.count_failure(failure);
                    root_failed = true;
                }
            }
        }
    }
    report
}

/// A complete owner listing associates debris with known repository locks.
/// An enumeration failure leaves the owner alone so other owners can proceed.
fn sweep_owner(
    owner: &Path,
    entries: fs::ReadDir,
    policy: &SweepPolicy<'_>,
    now: SystemTime,
    sync_owner: &mut impl FnMut(&Path) -> io::Result<()>,
    remove: &mut impl FnMut(&Path) -> io::Result<bool>,
    report: &mut SweepReport,
) -> io::Result<()> {
    let mut locks = Vec::new();
    let mut debris = HashMap::<String, Vec<PathBuf>>::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "lock")
        {
            locks.push(path);
        } else if let Some(cache_name) = entry.file_name().to_str().and_then(debris_cache_name) {
            debris.entry(cache_name.to_owned()).or_default().push(path);
        }
    }

    // Visit a single owner's locks in a stable order so tests can place a failure before a sibling repo.
    locks.sort_unstable();
    let retention = Duration::from_secs(30 * 24 * 60 * 60);
    for lock_path in locks {
        let cache = lock_path.with_extension("git");
        let mut outcome = RepoOutcome::default();
        // Keep this repo's prerequisites fallible without leaving the owner loop.
        let result = (|| {
            let lock = PreparationLock::open(&lock_path)?;
            let repo_text = format!(
                "{}/{}",
                owner.file_name().unwrap_or_default().to_string_lossy(),
                lock_path.file_stem().unwrap_or_default().to_string_lossy()
            );
            if !lock.try_acquire()?
                || (policy.mode == SweepMode::Age30Days && (policy.pending)(&repo_text))
            {
                report.result.skipped_busy += 1;
                return Ok(());
            }
            let evict = policy.mode != SweepMode::Age30Days
                || now
                    .duration_since(lock.modified()?)
                    .is_ok_and(|age| age > retention);
            // Permanent locks also locate a spare record after its cache is
            // already gone. Invalid foreign names never become checkout paths.
            if let Ok(repo) = farhelm_proto::github_checkout::parse_github_repo(&repo_text)
                && let Err(error) = crate::spare_checkouts::sweep(
                    &cache,
                    &repo,
                    policy.live,
                    evict,
                    &mut outcome.removed,
                )
            {
                outcome.failure = Some(record_sweep_failure(
                    &cache.with_extension("spare.json"),
                    io::Error::other(error),
                ));
            }
            if policy.mode == SweepMode::DiscardReadyOnly {
                return Ok(());
            }
            let paths = cache
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| debris.remove(name))
                .unwrap_or_default();
            sweep_generations(
                &cache,
                &lock,
                paths,
                evict,
                sync_owner,
                remove,
                &mut outcome,
            )
        })();
        if let Err(error) = result {
            outcome
                .failure
                .get_or_insert(record_sweep_failure(&cache, error));
        }
        report.result.cleared_repos += u32::from(outcome.removed);
        if let Some(failure) = outcome.failure {
            report.count_failure(failure);
        }
    }
    Ok(())
}

/// A spare can be removed while cache eviction fails, or vice versa.
/// Keep both facts until all eligible paths have been attempted.
#[derive(Default)]
struct RepoOutcome {
    removed: bool,
    failure: Option<(PathBuf, io::Error)>,
}

/// Always log, even when a prior error already accounts for this repository.
fn record_sweep_failure(path: &Path, error: io::Error) -> (PathBuf, io::Error) {
    let detail = error.to_string();
    tracing::warn!(?path, error = ?&detail[..detail.floor_char_boundary(4096)], "repository cache sweep step failed");
    (path.to_owned(), error)
}

/// Recover both unpublished generations and selector temps left by a crash.
/// The latter follow `files::temp_path_for` with the selector as destination.
fn debris_cache_name(name: &str) -> Option<&str> {
    let (cache, id) = name
        .rsplit_once(GENERATION_PREFIX)
        .or_else(|| name.strip_prefix('.')?.rsplit_once(":current.tmp-"))?;
    (cache.ends_with(".git") && !cache.contains(':') && is_canonical_uuid(id)).then_some(cache)
}

/// Reclaim a repo's unselected paths. Sync the owner directory before deleting
/// any generation because a previous selector write may have failed after its
/// rename. Eviction first detaches both ways of selecting a cache by
/// moving the legacy path and clearing the selector.
/// A barrier failure stops this repository. Once paths are known to be
/// detached, a failed removal leaves the other paths eligible.
fn sweep_generations(
    cache: &Path,
    held: &PreparationLock,
    mut paths: Vec<PathBuf>,
    evict: bool,
    sync_owner: &mut impl FnMut(&Path) -> io::Result<()>,
    remove: &mut impl FnMut(&Path) -> io::Result<bool>,
    outcome: &mut RepoOutcome,
) -> io::Result<()> {
    // The selector is authoritative only after we take the repo lock.
    let selected = current(cache, held)?;
    let owner = cache.parent().expect("cache in owner directory");
    let trash = cache.with_extension("git.trash");
    let mut trash_clear = true;
    if entry_exists(&trash)? {
        sync_owner(owner)?;
        match remove(&trash) {
            Ok(removed) => outcome.removed |= removed,
            Err(error) => {
                outcome
                    .failure
                    .get_or_insert(record_sweep_failure(&trash, error));
                trash_clear = false;
            }
        }
    }
    let legacy_present = evict && entry_exists(cache)?;
    if evict && (trash_clear || !legacy_present) {
        if legacy_present {
            if selected.is_some() {
                // A migration could have renamed its selector and failed the
                // directory sync. Stabilize the selection before moving legacy data.
                sync_owner(owner)?;
            }
            match fs::rename(cache, &trash) {
                Ok(()) => paths.push(trash),
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        if let Some(selected) = selected {
            fs::remove_file(private_path(cache, SELECTOR_SUFFIX))?;
            // A clone can publish after the owner listing but before we
            // acquire the lock. Include its selection exactly once.
            if !paths.contains(&selected) {
                paths.push(selected);
            }
        }
    } else if let Some(selected) = selected {
        paths.retain(|path| *path != selected);
        // If an expired legacy cache needs the occupied trash slot, keep its
        // selector too. A recent cache can still finish migration.
        if !evict && entry_exists(cache)? {
            paths.push(cache.to_owned());
        }
    }

    if !paths.is_empty() {
        sync_owner(owner)?;
        for path in paths {
            match remove(&path) {
                Ok(removed) => outcome.removed |= removed,
                Err(error) => {
                    outcome
                        .failure
                        .get_or_insert(record_sweep_failure(&path, error));
                }
            }
        }
    }
    Ok(())
}

/// A dangling link occupies a cache slot. Only a missing entry permits the
/// sweep to proceed as if that slot were empty.
fn entry_exists(path: &Path) -> io::Result<bool> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Remove obsolete cache entries without following a symlink in the directory
/// slot. Interrupted cleanup can also leave a plain file under a cache name.
/// Absence counts as success but contributes nothing to a clear's count.
fn remove_if_present(path: &Path) -> io::Result<bool> {
    let removed = match path.symlink_metadata() {
        Ok(metadata) if metadata.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
        Err(error) => Err(error),
    };
    match removed {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        result => result.map(|()| true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Create observable cached content and backdate the lock's last-use time.
    /// Tests inspect these premises before sweeping rather than relying on age
    /// inferred from how long fixture setup took.
    fn fixture(age_days: u64) -> (tempfile::TempDir, PathBuf, PathBuf) {
        let state = tempfile::tempdir().unwrap();
        let (cache, lock_path) = seed_cache(state.path(), "repo", age_days);
        (state, cache, lock_path)
    }

    /// Add another repo to the same owner listing so tests can arrange
    /// which repo fails before the sweep reaches its siblings.
    fn seed_cache(state: &Path, name: &str, age_days: u64) -> (PathBuf, PathBuf) {
        let repo = farhelm_proto::github_checkout::GithubRepo {
            owner: "example".into(),
            name: name.into(),
        };
        let cache = path(state, &repo);
        let lock = acquire(&cache).unwrap();
        std::fs::create_dir(&cache).unwrap();
        std::fs::write(cache.join("objects"), "cached objects").unwrap();
        let modified = SystemTime::now() - Duration::from_secs(age_days * 24 * 60 * 60);
        std::fs::File::open(cache.with_extension("lock"))
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(modified))
            .unwrap();
        assert_eq!(lock.modified().unwrap(), modified);
        drop(lock);
        let lock_path = cache.with_extension("lock");
        (cache, lock_path)
    }

    /// Publish a selected generation through the real writer alongside
    /// debris that would be eligible once the next sweep reads the selector.
    fn selected_and_debris(cache: &Path) -> (PathBuf, PathBuf) {
        let lock = acquire(cache).unwrap();
        let selected = refresh(cache, &lock, |_| Ok::<_, ()>(())).unwrap();
        let debris = private_path(cache, &format!("{GENERATION_PREFIX}{}", Uuid::new_v4()));
        fs::create_dir(&debris).unwrap();
        assert_eq!(current(cache, &lock).unwrap().as_ref(), Some(&selected));
        assert!(selected.is_dir() && debris.is_dir());
        (selected, debris)
    }

    /// Turning off ready checkouts must skip even unselected generations.
    /// A subsequent clear removes both generations and leaves only the lock.
    #[farhelm_testtrace::test]
    fn runtime_sweep_preserves_cache_generations_on_discard() {
        let (state, cache, lock) = fixture(31);
        let (selected, debris) = selected_and_debris(&cache);
        let selector = private_path(&cache, SELECTOR_SUFFIX);
        let discard = sweep_runtime(state.path(), SweepMode::DiscardReadyOnly, |_| false);
        assert_eq!(discard, CheckoutCacheClearResult::default());
        assert!(selected.is_dir() && debris.is_dir() && selector.is_file());

        let clear = sweep_runtime(state.path(), SweepMode::ClearAll, |_| false);
        assert_eq!(
            clear,
            CheckoutCacheClearResult {
                cleared_repos: 1,
                ..Default::default()
            }
        );
        assert!(!selected.exists() && !debris.exists() && !selector.exists());
        assert!(lock.is_file());
        assert_eq!(
            sweep_runtime(state.path(), SweepMode::ClearAll, |_| false),
            CheckoutCacheClearResult::default()
        );
    }

    /// Several failures in one repository count once. A successful removal
    /// there still counts, and the next repository gets its own attempt.
    #[farhelm_testtrace::test]
    fn runtime_sweep_counts_partial_failures_once_per_repo() {
        let (state, cache, _) = fixture(1);
        let (selected, debris) = selected_and_debris(&cache);
        let (later, _) = seed_cache(state.path(), "z-later", 1);
        let trash = cache.with_extension("git.trash");
        fs::create_dir(&trash).unwrap();
        assert!(trash.is_dir() && later.is_dir());
        let live = LiveClaims {
            uncertain: true,
            ..Default::default()
        };
        let report = sweep_with_effects(
            state.path(),
            SweepPolicy {
                mode: SweepMode::ClearAll,
                live: &live,
                pending: &|_| false,
            },
            &|owner| fs::read_dir(owner),
            &mut |owner| fs::File::open(owner)?.sync_all(),
            &mut |path| {
                if path == trash || path == debris {
                    Err(io::Error::other("fixture removal failure"))
                } else {
                    remove_if_present(path)
                }
            },
        )
        .result;
        assert_eq!(report.cleared_repos, 2);
        assert_eq!(report.failures, 1);
        assert_eq!(
            report.first_error,
            Some(format!("{}: fixture removal failure", trash.display()))
        );
        assert!(trash.is_dir() && debris.is_dir());
        assert!(!selected.exists() && !later.exists());
    }

    /// A host must not report a complete clear if it couldn't list an owner
    /// or the whole cache. Other owners remain independently reclaimable.
    #[farhelm_testtrace::test]
    fn runtime_sweep_counts_unreadable_folders() {
        let (state, cache, _) = fixture(1);
        let root = state.path().join("repo-cache");
        let blocked = root.join("blocked");
        fs::create_dir(&blocked).unwrap();
        assert!(blocked.is_dir() && cache.is_dir());
        let live = LiveClaims {
            uncertain: true,
            ..Default::default()
        };
        let report = sweep_with_effects(
            state.path(),
            SweepPolicy {
                mode: SweepMode::ClearAll,
                live: &live,
                pending: &|_| false,
            },
            &|owner| {
                if owner == blocked {
                    Err(io::Error::from(ErrorKind::PermissionDenied))
                } else {
                    fs::read_dir(owner)
                }
            },
            &mut |owner| fs::File::open(owner)?.sync_all(),
            &mut remove_if_present,
        )
        .result;
        assert_eq!(report.failures, 1);
        assert!(report.first_error.unwrap().contains("blocked"));
        assert_eq!(report.cleared_repos, 1);
        assert!(!cache.exists());

        fs::rename(&root, state.path().join("saved-cache")).unwrap();
        fs::write(&root, "unlistable").unwrap();
        assert!(fs::read_dir(&root).is_err());
        let report = sweep_runtime(state.path(), SweepMode::ClearAll, |_| false);
        assert_eq!(report.failures, 1);
        assert!(report.first_error.unwrap().contains("repo-cache"));
        assert_eq!(report.cleared_repos, 0);
    }

    /// A repo without a usable lock has no cleanup authority. Its failure
    /// must leave a later expired cache eligible.
    #[farhelm_testtrace::test]
    fn sweep_skips_a_repo_with_an_unusable_lock() {
        let (state, cache, lock_path) = fixture(31);
        let (later, _) = seed_cache(state.path(), "z-later", 31);
        fs::remove_file(&lock_path).unwrap();
        fs::create_dir(&lock_path).unwrap();
        let lock_error = PreparationLock::open(&lock_path)
            .err()
            .expect("a directory cannot serve as a writable lock file");
        assert!(cache.is_dir() && later.is_dir());

        let failure = sweep(state.path(), &Default::default()).unwrap_err();

        assert_eq!(failure.raw_os_error(), lock_error.raw_os_error());
        assert!(cache.join("objects").is_file());
        assert!(!later.exists());
    }

    /// The durable selector can still refer to either layout after a failed
    /// owner sync. Keep both generations in this repo and clean the next.
    #[farhelm_testtrace::test]
    fn sweep_keeps_repo_generations_when_owner_sync_fails() {
        let (state, cache, _) = fixture(1);
        let (selected, debris) = selected_and_debris(&cache);
        let (later, _) = seed_cache(state.path(), "z-later", 31);
        assert!(later.is_dir());
        let mut first_sync = true;
        let error = sweep_with_effects(
            state.path(),
            SweepPolicy::startup(&Default::default()),
            &|owner| fs::read_dir(owner),
            &mut |owner| {
                if std::mem::take(&mut first_sync) {
                    return Err(io::Error::other("fixture owner sync failure"));
                }
                fs::File::open(owner)?.sync_all()
            },
            &mut remove_if_present,
        )
        .first_failure
        .unwrap();

        assert_eq!(error.to_string(), "fixture owner sync failure");
        assert!(selected.is_dir() && debris.is_dir());
        let lock = acquire(&cache).unwrap();
        assert_eq!(current(&cache, &lock).unwrap().as_ref(), Some(&selected));
        assert!(!later.exists());
    }

    /// A damaged selector supplies no authority to delete that repo's
    /// generations. The next repo can still expire independently.
    #[farhelm_testtrace::test]
    fn sweep_keeps_repo_generations_when_its_selector_is_malformed() {
        let (state, cache, _) = fixture(1);
        let (selected, debris) = selected_and_debris(&cache);
        let (later, _) = seed_cache(state.path(), "z-later", 31);
        let selector = private_path(&cache, SELECTOR_SUFFIX);
        fs::write(&selector, "invalid selection").unwrap();
        assert!(later.is_dir());

        let error = sweep(state.path(), &Default::default()).unwrap_err();

        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert!(selected.is_dir() && debris.is_dir());
        assert_eq!(fs::read_to_string(selector).unwrap(), "invalid selection");
        assert!(!later.exists());
    }

    /// A failed first deletion does not strand a sibling whose absence the
    /// same selector already allows, and the current generation is kept.
    #[farhelm_testtrace::test]
    fn sweep_continues_after_a_debris_removal_fails() {
        let (state, cache, _) = fixture(1);
        let (selected, first_debris) = selected_and_debris(&cache);
        let second_debris = private_path(&cache, &format!("{GENERATION_PREFIX}{}", Uuid::new_v4()));
        fs::create_dir(&second_debris).unwrap();
        let (later, _) = seed_cache(state.path(), "z-later", 31);
        assert!(later.is_dir() && second_debris.is_dir());
        let mut retained = None;
        let error = sweep_with_effects(
            state.path(),
            SweepPolicy::startup(&Default::default()),
            &|owner| fs::read_dir(owner),
            &mut |owner| fs::File::open(owner)?.sync_all(),
            &mut |path| {
                if retained.is_none() {
                    assert!(path == first_debris || path == second_debris);
                    retained = Some(path.to_owned());
                    return Err(io::Error::other("fixture debris removal failure"));
                }
                remove_if_present(path)
            },
        )
        .first_failure
        .unwrap();

        assert_eq!(error.to_string(), "fixture debris removal failure");
        let retained = retained.unwrap();
        for debris in [first_debris, second_debris] {
            assert_eq!(debris.exists(), debris == retained);
        }
        assert!(selected.is_dir());
        assert!(!later.exists());
    }

    /// A leftover trash slot can still contain interrupted work. If a legacy
    /// cache needs that slot, keep the selector and both layouts. Otherwise
    /// the selected generation can expire alongside ordinary debris.
    #[farhelm_testtrace::test]
    fn sweep_defers_eviction_only_when_legacy_cache_needs_the_trash_slot() {
        for legacy_present in [false, true] {
            let (state, cache, _) = fixture(31);
            let (selected, debris) = selected_and_debris(&cache);
            if legacy_present {
                fs::create_dir(&cache).unwrap();
                fs::write(cache.join("objects"), "legacy objects").unwrap();
            }
            let trash = cache.with_extension("git.trash");
            fs::create_dir(&trash).unwrap();
            fs::write(trash.join("objects"), "older trash").unwrap();
            let (later, _) = seed_cache(state.path(), "z-later", 31);
            assert!(later.is_dir() && trash.is_dir());
            assert_eq!(cache.is_dir(), legacy_present);

            let error = sweep_with_effects(
                state.path(),
                SweepPolicy::startup(&Default::default()),
                &|owner| fs::read_dir(owner),
                &mut |owner| fs::File::open(owner)?.sync_all(),
                &mut |path| {
                    if path == trash {
                        Err(io::Error::other("fixture trash removal failure"))
                    } else {
                        remove_if_present(path)
                    }
                },
            )
            .first_failure
            .unwrap();

            assert_eq!(error.to_string(), "fixture trash removal failure");
            assert_eq!(
                fs::read_to_string(trash.join("objects")).unwrap(),
                "older trash"
            );
            assert_eq!(cache.is_dir(), legacy_present);
            assert_eq!(selected.is_dir(), legacy_present);
            let lock = acquire(&cache).unwrap();
            assert_eq!(
                current(&cache, &lock).unwrap().as_ref(),
                legacy_present.then_some(&selected)
            );
            assert!(!debris.exists() && !later.exists());
        }
    }

    /// Eviction removes stale cached contents while retaining the lock inode
    /// that waiting and future shims use for mutual exclusion.
    #[farhelm_testtrace::test]
    fn stale_cache_is_removed_but_lock_survives() {
        let (state, cache, lock_path) = fixture(31);
        assert!(cache.join("objects").exists());
        sweep(state.path(), &Default::default()).unwrap();
        assert!(!cache.exists());
        assert!(lock_path.exists());
        assert!(!cache.with_extension("git.trash").exists());
    }

    /// A malformed cache can be a plain file. Once it is due for eviction, the sweep removes it without leaving
    /// a trash file that would fail every later sweep. The permanent lock still guards future checkouts.
    #[farhelm_testtrace::test]
    fn stale_plain_file_cache_is_removed_but_lock_survives() {
        let (state, cache, lock_path) = fixture(31);
        std::fs::remove_dir_all(&cache).unwrap();
        std::fs::write(&cache, "interrupted cache fixture").unwrap();
        assert!(cache.is_file(), "premise: the stale cache is a plain file");

        sweep(state.path(), &Default::default()).unwrap();

        assert!(!cache.exists());
        assert!(!cache.with_extension("git.trash").exists());
        assert!(lock_path.exists());
    }

    /// Interrupted eviction can leave a symlink in its trash slot. The sweep unlinks it and preserves both
    /// the directory it pointed to and the live cache that was opened afterward.
    #[farhelm_testtrace::test]
    fn leftover_trash_symlink_is_unlinked_without_visiting_its_target() {
        let (state, cache, _) = fixture(1);
        let target = state.path().join("retained");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("sentinel"), "keep").unwrap();
        let trash = cache.with_extension("git.trash");
        std::os::unix::fs::symlink(&target, &trash).unwrap();
        assert_eq!(
            std::fs::read_link(&trash).unwrap(),
            target,
            "premise: the trash link points at the retained directory"
        );

        sweep(state.path(), &Default::default()).unwrap();

        assert_eq!(
            trash.symlink_metadata().unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
        assert_eq!(
            std::fs::read_to_string(target.join("sentinel")).unwrap(),
            "keep"
        );
        assert!(cache.join("objects").exists());
    }

    /// Recent use retains the cache, independent of the repository's contents.
    #[farhelm_testtrace::test]
    fn fresh_cache_is_retained() {
        let (state, cache, _) = fixture(1);
        sweep(state.path(), &Default::default()).unwrap();
        assert_eq!(
            std::fs::read_to_string(cache.join("objects")).unwrap(),
            "cached objects"
        );
    }

    /// A surviving shim can still borrow an old cache across supervisor restart;
    /// the sweep must skip it until the shim's independently opened flock ends.
    #[farhelm_testtrace::test]
    fn locked_cache_is_retained_until_guard_ends() {
        let (state, cache, lock_path) = fixture(31);
        let lock = acquire(&cache).unwrap();
        let contender = PreparationLock::open(&lock_path).unwrap();
        assert!(
            !contender.try_acquire().unwrap(),
            "premise: the shim owns the lock"
        );
        sweep(state.path(), &Default::default()).unwrap();
        assert!(cache.join("objects").exists());
        drop(lock);
        sweep(state.path(), &Default::default()).unwrap();
        assert!(!cache.exists());
        assert!(lock_path.exists());
    }

    /// An eviction interrupted after rename leaves trash that the next startup
    /// removes even when a new live cache has subsequently been used.
    #[farhelm_testtrace::test]
    fn leftover_trash_is_removed_without_evicting_recent_cache() {
        let (state, cache, lock_path) = fixture(1);
        let trash = cache.with_extension("git.trash");
        std::fs::create_dir(&trash).unwrap();
        std::fs::write(trash.join("objects"), "interrupted eviction").unwrap();
        assert!(trash.join("objects").exists());
        sweep(state.path(), &Default::default()).unwrap();
        assert!(!trash.exists());
        assert!(cache.join("objects").exists());
        assert!(lock_path.exists());
    }

    /// An upgrade builds in a new path. An unavailable remote can leave the
    /// old cache in place, and only a published replacement retires it.
    #[farhelm_testtrace::test]
    fn legacy_cache_is_retained_until_migration_succeeds() {
        let (_state, cache, _) = fixture(1);
        let lock = acquire(&cache).unwrap();
        assert!(current(&cache, &lock).unwrap().is_none());
        let mut failed_path = None;
        let error = refresh(&cache, &lock, |fresh| {
            assert_ne!(fresh, cache);
            assert!(cache.join("objects").exists());
            assert!(fresh.is_dir());
            assert!(failed_path.replace(fresh.to_owned()).is_none());
            fs::write(fresh.join("partial"), "fetched objects").unwrap();
            Err("unavailable remote")
        });
        let failed_path = failed_path.unwrap();
        assert!(matches!(
            error.unwrap_err(),
            RefreshFailure::Prepare { path, first: None, last: "unavailable remote" }
                if path == failed_path
        ));
        assert!(!failed_path.exists());
        assert!(current(&cache, &lock).unwrap().is_none());

        let selected = refresh(&cache, &lock, |fresh| {
            assert_ne!(fresh, cache);
            assert_ne!(fresh, failed_path);
            assert!(cache.join("objects").exists());
            fs::write(fresh.join("objects"), "migrated objects").unwrap();
            Ok::<_, ()>(())
        })
        .unwrap();
        assert_eq!(current(&cache, &lock).unwrap().as_ref(), Some(&selected));
        assert_eq!(
            fs::read_to_string(selected.join("objects")).unwrap(),
            "migrated objects"
        );
        assert!(!cache.exists());
    }

    /// An interrupted refresh can leave unpublished paths. The sweep keeps
    /// their selected sibling, skips the whole repo while its flock is held,
    /// and only reclaims names it can attribute to a permanent lock.
    #[farhelm_testtrace::test]
    fn sweep_reclaims_only_unselected_owned_paths() {
        let (state, cache, lock_path) = fixture(1);
        let lock = acquire(&cache).unwrap();
        let selected = refresh(&cache, &lock, |_| Ok::<_, ()>(())).unwrap();
        assert!(selected.is_dir());

        let debris_dir = private_path(&cache, &format!("{GENERATION_PREFIX}{}", Uuid::new_v4()));
        fs::create_dir(&debris_dir).unwrap();
        let debris_file = private_path(&cache, &format!("{GENERATION_PREFIX}{}", Uuid::new_v4()));
        fs::write(&debris_file, "malformed generation").unwrap();
        let staged = cache.with_file_name(format!(".repo.git:current.tmp-{}", Uuid::new_v4()));
        fs::write(&staged, "partial selector").unwrap();
        fs::create_dir(&cache).unwrap();
        fs::write(
            cache.join("objects"),
            "migration interrupted after publication",
        )
        .unwrap();
        let legacy_trash = cache.with_extension("git.trash");
        fs::write(&legacy_trash, "pre-upgrade debris").unwrap();
        let invalid = private_path(&cache, ":gen-not-a-uuid");
        let other = cache.with_file_name("repo.git.trash-other.git");
        let lockless = private_path(&other, &format!("{GENERATION_PREFIX}{}", Uuid::new_v4()));
        for retained in [&invalid, &other, &lockless] {
            fs::create_dir(retained).unwrap();
        }
        let debris = [&debris_dir, &debris_file, &staged, &legacy_trash, &cache];
        let contender = open_lock(&cache).unwrap();
        assert!(!contender.try_acquire().unwrap());
        assert!(debris.iter().all(|path| path.exists()));

        sweep(state.path(), &Default::default()).unwrap();
        assert!(debris.iter().all(|path| path.exists()));
        drop(lock);
        sweep(state.path(), &Default::default()).unwrap();
        assert!(debris.iter().all(|path| !path.exists()));
        assert!(selected.is_dir());
        assert!(invalid.is_dir() && other.is_dir() && lockless.is_dir());

        // The same generation becomes reclaimable when the checkout-use lock ages out.
        // A legacy file in the old slot cannot become current again during eviction.
        fs::write(&cache, "legacy entry beside expired selection").unwrap();
        let expired = SystemTime::now() - Duration::from_secs(31 * 24 * 60 * 60);
        fs::File::open(&lock_path)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(expired))
            .unwrap();
        assert_eq!(contender.modified().unwrap(), expired);
        sweep(state.path(), &Default::default()).unwrap();
        assert!(!selected.exists());
        assert!(!cache.exists());
        assert!(!legacy_trash.exists());
        assert!(!private_path(&cache, SELECTOR_SUFFIX).exists());
        assert!(lock_path.exists());
    }
}
