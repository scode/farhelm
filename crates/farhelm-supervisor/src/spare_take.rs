//! Consume a complete spare inside the shim's existing clone stage.
//!
//! Before the first moved entry, structural uncertainty means ordinary clone,
//! and so do files in the spare that the update would overwrite (R-9ZF76).
//! A failed fetch still fails preparation. In either case the shim can hand
//! the unused claim to the supervisor by renaming it to private trash. Once
//! a move may have succeeded, an error fails preparation with no rollback
//! or ordinary clone. Any remaining claim stays for startup. Only the
//! supervisor ever removes a tree (R-R11AS).

use super::{
    CheckoutFailure, CheckoutPreparation, LaunchSpec, NO_AUTO_GIT_CLEANUP, git_preparation_command,
    parse_launch_file_name, run_preparation_child_process,
};
use crate::bounded_command::{Ended, GroupChild, OutputCaps};
use crate::checkout_trash::{entry_metadata, open_child_dir};
use crate::spare_checkouts::trash_name;
use crate::working_copies::{SPARE_DIR_NAME, rename_at_noreplace};
use anyhow::{Context, bail};
use std::ffi::{CStr, CString};
use std::fs::{self, File};
use std::io::Write as _;
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::Duration;

/// Local inspection is an optimization, unlike visible credential-bearing
/// fetch/merge. Refuse slow or verbose wrappers using discovery's existing
/// one-second/4 KiB boundary; never accept truncated metadata. The ancestry
/// check shares it although it walks the fetched history: a very large fetch
/// can then time out and decline to ordinary clone, which is slower, not wrong.
/// Only the check for files in the way gets longer (`OVERWRITE_CHECK_DEADLINE`).
const QUERY_CAPS: OutputCaps = OutputCaps {
    stdout: 4096,
    stderr: None,
};
const QUERY_DEADLINE: Duration = Duration::from_secs(1);
/// The check for files in the way reads the whole file list on every take, also
/// when nothing is to be updated. Within one second a large repository on a
/// busy machine would never use its spare (R-JZFWY). It still has a limit, and
/// running into it costs an ordinary clone.
const OVERWRITE_CHECK_DEADLINE: Duration = Duration::from_secs(10);
/// A normal tree can have many top-level entries, but inspection must not
/// retain an unbounded directory listing before committing to any move.
const ENTRY_CAP: usize = 100_000;

/// The folder may contain someone else's files. Say only what Farhelm
/// placed there, even if the check failed after a successful fetch.
fn folder_failure(reason: impl std::fmt::Display) -> CheckoutFailure {
    CheckoutFailure::clone(
        format!(
            "Farhelm could not use the ready checkout. It placed no files in the checkout folder. The folder check failed: {reason:#}"
        ),
        false,
    )
}

/// Try a take without acquiring the cache lock or reading ownership records.
/// False leaves ordinary clone safe; Err forbids another credential request.
pub(super) fn take(
    spec: &LaunchSpec,
    preparation: &CheckoutPreparation,
    status: &Path,
) -> Result<bool, CheckoutFailure> {
    if !preparation.keep_spare {
        return Ok(false);
    }
    let run = || {
        take_with_rename(
            spec,
            preparation,
            status,
            &mut rename_at_noreplace,
            trash_name,
        )
    };
    // The real shim has no runtime, but async callers/tests may reach this
    // synchronous boundary. Enter the private query reactor on another thread
    // only in that case, rather than nesting Tokio and panicking.
    if tokio::runtime::Handle::try_current().is_ok() {
        return std::thread::scope(|scope| {
            scope
                .spawn(run)
                .join()
                .map_err(|_| "checking the ready checkout stopped unexpectedly.".to_string())?
        });
    }
    run()
}

/// Only claiming and moving entries go through `rename`. A test can force a
/// collision on the trash name without changing how those moves behave.
pub(super) fn take_with_rename(
    spec: &LaunchSpec,
    preparation: &CheckoutPreparation,
    status: &Path,
    rename: &mut impl FnMut(RawFd, &CStr, RawFd, &CStr) -> std::io::Result<()>,
    make_trash_name: impl FnOnce(&str) -> CString,
) -> Result<bool, CheckoutFailure> {
    if !preparation.keep_spare {
        return Ok(false);
    }
    let Some(query) = Queries::new(spec) else {
        return Ok(false);
    };
    let Some(version) = query.line(None, &["--version"]) else {
        return Ok(false);
    };
    if !supports_take(&version) {
        return Ok(false);
    }
    let Some(candidate) = Candidate::claim(spec, preparation, status, rename)? else {
        return Ok(false);
    };
    let prepared = prepare_move(&candidate, &query, preparation);
    let Ok(Some((tracking, entries))) = prepared else {
        candidate.discard(make_trash_name);
        return prepared.map(|_| false);
    };

    for (index, name) in entries.iter().enumerate() {
        if let Err(error) = rename(
            candidate.directory.as_raw_fd(),
            name,
            candidate.destination.as_raw_fd(),
            name,
        ) {
            if index == 0 {
                // A failed rename on a remote filesystem can have an
                // ambiguous outcome. Clone is safe only if cwd stayed empty.
                candidate.verify_destination(preparation).map_err(|e| {
                    CheckoutFailure::clone(
                        format!("Farhelm could not move the ready checkout. Files may already be in the checkout folder. The move failed: {error}. The folder check also failed: {e:#}"),
                        false,
                    )
                })?;
                candidate.discard(make_trash_name);
                return Ok(false);
            }
            return Err(CheckoutFailure::clone(
                format!(
                    "Farhelm could not finish moving the ready checkout. Some files are already in the checkout folder. The move failed: {error}"
                ),
                false,
            ));
        }
    }
    rustix::fs::unlinkat(
        &candidate.owner,
        candidate.name.as_c_str(),
        rustix::fs::AtFlags::REMOVEDIR,
    )
    .map_err(|e| CheckoutFailure::clone(
        format!("The ready checkout files are in place, but Farhelm could not remove the leftover folder: {e}"),
        false,
    ))?;
    let mut merge = git_preparation_command(spec);
    merge
        .current_dir(&preparation.cwd)
        .args(NO_AUTO_GIT_CLEANUP)
        // This step completes a clone, and an ordinary clone doesn't apply the
        // user's `merge.verifySignatures`. Applying it here would fail the
        // launch on an unsigned commit after the content has moved (R-N5ZT0).
        .args(["merge", "--ff-only", "--no-verify-signatures"]);
    if spec.protocol_stdio {
        merge.arg("--quiet");
    }
    merge.arg(&tracking);
    run_preparation_child_process(&mut merge, "Git fast-forward").map_err(|error| {
        // The move precedes the merge. Only a child that ran could have partially applied it.
        let detail = if error.ran() {
            format!("Farhelm could not update the ready checkout. Git may already have changed some files in the checkout folder. {error}")
        } else {
            format!("Farhelm moved the ready checkout into the checkout folder but could not start the update. {error}")
        };
        CheckoutFailure::clone(detail, error.ran())
    })?;
    Ok(true)
}

/// No entry moves here, so both a decline (`None`) and an error give up the
/// whole claim for cleanup. Only a decline allows an ordinary clone.
fn prepare_move(
    candidate: &Candidate,
    query: &Queries<'_>,
    preparation: &CheckoutPreparation,
) -> Result<Option<(String, Vec<CString>)>, CheckoutFailure> {
    let Some((remote, tracking)) = candidate.git_facts(query, &preparation.clone_url) else {
        return Ok(None);
    };

    println!("Farhelm: updating a checkout prepared earlier from GitHub.");
    let mut fetch = git_preparation_command(query.spec);
    // Both update commands run while the user waits. Cache consolidation is
    // the later background attempt's job; taking a spare must not start it.
    fetch
        .current_dir(&candidate.path)
        .args(NO_AUTO_GIT_CLEANUP)
        .args([
            "-c",
            &format!("remote.{remote}.followRemoteHEAD=always"),
            "fetch",
        ]);
    // Keep the progress line and any failure, without a list of every ref.
    if query.spec.protocol_stdio {
        fetch.arg("--quiet");
    }
    fetch.args([
        // An ordinary clone gets a tag where upstream has it now. Without
        // this, Git fails the fetch when upstream moved a tag since the
        // spare was built (R-E3XBD), and a failed fetch ends the launch
        // (R-9ZF76).
        "--force",
        "--prune",
        "--prune-tags",
        &remote,
    ]);
    run_preparation_child_process(&mut fetch, "Git fetch").map_err(|error| {
        CheckoutFailure::clone(
            format!("Farhelm could not fetch updates for the ready checkout. It placed no files in the checkout folder. {error}"),
            error.ran(),
        )
    })?;

    // A pruned source branch is caught even when old Git leaves HEAD dangling.
    // Use the saved full tracking ref, never the multi-ref FETCH_HEAD file.
    if query
        .line(
            Some(&candidate.path),
            &["rev-parse", "--verify", &format!("{tracking}^{{commit}}")],
        )
        .is_none()
        || query
            .line(
                Some(&candidate.path),
                &[
                    "symbolic-ref",
                    "--quiet",
                    &format!("refs/remotes/{remote}/HEAD"),
                ],
            )
            .as_deref()
            != Some(tracking.as_str())
    {
        return Ok(None);
    }
    // A rewound or rewritten upstream branch leaves the spare's commit off the
    // fetched history. The fast-forward after the move would then keep the
    // removed commits (rewind) or fail on a moved tree (divergence), so decline
    // while the destination is still empty. Any answer other than a clean
    // "is an ancestor", a timeout included, declines the same way.
    if !query
        .run(
            Some(&candidate.path),
            &["merge-base", "--is-ancestor", "HEAD", &tracking],
            QUERY_DEADLINE,
        )
        .is_some_and(|output| output.status.success())
    {
        return Ok(None);
    }
    // A Git hook may have changed or added files after the spare was cloned.
    // Where the update touches one of them, the fast-forward refuses, and it
    // runs only after the move, when no ordinary clone is possible any more.
    // So Git answers here, through a dry run of the fast-forward's two-tree
    // update (R-WM8AM). Changes the update doesn't touch pass and stay.
    //
    // The empty `core.fsmonitor` keeps a program the user set there from
    // starting. The index is not refreshed first: that would write to it, only
    // to spare a clone for a file whose timestamps changed but not its content.
    if !query
        .run(
            Some(&candidate.path),
            &[
                "-c",
                "core.fsmonitor=",
                "read-tree",
                "-n",
                "-m",
                "-u",
                "HEAD",
                &tracking,
            ],
            OVERWRITE_CHECK_DEADLINE,
        )
        .is_some_and(|output| output.status.success())
    {
        return Ok(None);
    }
    candidate
        .verify_destination(preparation)
        .map_err(folder_failure)?;
    let Ok(mut entries) = entries(&candidate.directory) else {
        return Ok(None);
    };
    let Some(git_index) = entries.iter().position(|name| name.as_c_str() == c".git") else {
        return Ok(None);
    };
    entries.swap(0, git_index);
    if candidate.preflight(&entries).is_err() {
        return Ok(None);
    }
    Ok(Some((tracking, entries)))
}

/// The flag floor is not a product Git minimum. Unknown/vendor output that
/// cannot prove --prune-tags support keeps the pre-existing clone behavior.
fn supports_take(version: &str) -> bool {
    let Some(version) = version.strip_prefix("git version ") else {
        return false;
    };
    let mut components = version.split('.');
    let Some(major) = components.next().and_then(|n| n.parse::<u64>().ok()) else {
        return false;
    };
    let Some(minor) = components.next().and_then(|n| n.parse::<u64>().ok()) else {
        return false;
    };
    (major, minor) >= (2, 17)
}

/// A private current-thread reactor reuses the existing bounded subprocess
/// implementation. Query failures have no terminal output or partial answers.
struct Queries<'a> {
    runtime: tokio::runtime::Runtime,
    spec: &'a LaunchSpec,
}

impl<'a> Queries<'a> {
    /// Creating the optimization's local reactor may fail without disabling
    /// ordinary clones; no runtime is retained into agent exec.
    fn new(spec: &'a LaunchSpec) -> Option<Self> {
        Some(Self {
            runtime: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .ok()?,
            spec,
        })
    }

    /// Bound capture and child lifetime, including descendants holding a pipe.
    /// Stderr is discarded because these are silent local inspections. `limit`
    /// is the longest the query may run; one that runs into it gives no answer.
    fn run(&self, cwd: Option<&Path>, args: &[&str], limit: Duration) -> Option<Output> {
        let mut command = git_preparation_command(self.spec);
        command.args(args);
        if let Some(cwd) = cwd {
            command.current_dir(cwd);
        }
        let mut command = tokio::process::Command::from(command);
        self.runtime.block_on(async {
            let mut child = GroupChild::spawn(&mut command, QUERY_CAPS).ok()?;
            let ended = child
                .finish(tokio::time::Instant::now() + limit, QUERY_CAPS)
                .await;
            if !child.is_reaped() {
                child.kill_and_reap().await.ok()?;
            }
            match ended.ok()? {
                Ended::Exited(output) => Some(output),
                Ended::TimedOut | Ended::OutputOverCap => None,
            }
        })
    }

    /// Accept exactly one nonempty output line. Ambiguous wrapper chatter
    /// cannot become a remote, ref or pathname later used by Git.
    fn line(&self, cwd: Option<&Path>, args: &[&str]) -> Option<String> {
        let output = self.run(cwd, args, QUERY_DEADLINE)?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8(output.stdout).ok()?;
        let line = text.strip_suffix('\n').unwrap_or(&text);
        (!line.is_empty() && !line.contains(['\n', '\r', '\0'])).then(|| line.to_owned())
    }

    /// Clone-owned values must be singular and local. Includes/global config
    /// remain active for actual Git operations and credentials, not these facts.
    fn config(&self, cwd: &Path, key: &str) -> Option<String> {
        self.line(
            Some(cwd),
            &["config", "--local", "--no-includes", "--get-all", key],
        )
    }
}

/// Open handles retain the selected namespace and allocated destination across
/// a possibly slow fetch. This object confers no recursive-delete authority.
struct Candidate {
    repo: String,
    owner: File,
    directory: File,
    destination: File,
    name: CString,
    path: PathBuf,
}

impl Candidate {
    /// Claim one existing ready slot in the canonical direct-parent root.
    /// Known unsafe destinations are required errors; unavailable spare
    /// structure declines. Only an opened directory qualifies for runtime
    /// cleanup. In particular, if the rename succeeds on a plain file the
    /// claim stays for startup (R-N9JB5).
    fn claim(
        spec: &LaunchSpec,
        preparation: &CheckoutPreparation,
        status: &Path,
        rename: &mut impl FnMut(RawFd, &CStr, RawFd, &CStr) -> std::io::Result<()>,
    ) -> Result<Option<Self>, CheckoutFailure> {
        // A positively observed unsafe destination must not be turned into an
        // optional-path decline: plain clone would target that same replacement.
        let cwd = Path::new(&preparation.cwd);
        let current = fs::symlink_metadata(cwd).map_err(folder_failure)?;
        if !current.is_dir()
            || (current.dev(), current.ino())
                != (preparation.directory_device, preparation.directory_inode)
        {
            return Err(folder_failure("the allocated checkout folder was replaced"));
        }
        let Some(root_path) = cwd.parent() else {
            return Ok(None);
        };
        let opened = (|| -> anyhow::Result<_> {
            if !cwd.is_absolute() || cwd.canonicalize()? != cwd {
                bail!("checkout path is not canonical");
            }
            let root = fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
                .open(root_path)?;
            let destination = open_child_dir(
                &root,
                &CString::new(
                    cwd.file_name()
                        .context("checkout child")?
                        .as_encoded_bytes(),
                )?,
                true,
            )?;
            Ok((root, destination))
        })();
        let Ok((root, destination)) = opened else {
            return Ok(None);
        };
        verify_empty(&destination, preparation).map_err(folder_failure)?;
        let candidate = (|| -> anyhow::Result<_> {
            let (session, generation) = parse_launch_file_name(
                status
                    .file_name()
                    .and_then(|n| n.to_str())
                    .context("launch name")?,
            )
            .context("launch generation")?;
            let generation = match generation {
                crate::launch::LaunchFileOf::Launch(generation) => generation,
                crate::launch::LaunchFileOf::Tab(_) => bail!("a tab has no launch status"),
            };
            if session != spec.session_id {
                bail!("claim session differs from launch");
            }
            let pair = preparation
                .clone_url
                .strip_prefix("https://github.com/")
                .and_then(|url| url.strip_suffix(".git"))
                .context("clone URL")?;
            let repo = farhelm_proto::github_checkout::parse_github_repo(pair)?;
            let name = crate::spare_checkouts::claim_name(&repo.name, session, generation)
                .context("claim identity")?;
            let reserved = open_child_dir(&root, &CString::new(SPARE_DIR_NAME)?, true)?;
            let owner = open_child_dir(&reserved, &CString::new(repo.owner.as_str())?, true)?;
            rename(
                owner.as_raw_fd(),
                &CString::new(repo.name.as_str())?,
                owner.as_raw_fd(),
                &name,
            )?;
            let directory = open_child_dir(&owner, &name, true)?;
            let path = root_path
                .join(SPARE_DIR_NAME)
                .join(&repo.owner)
                .join(std::ffi::OsStr::from_bytes(name.to_bytes()));
            Ok(Self {
                repo: repo.name,
                owner,
                directory,
                destination,
                name,
                path,
            })
        })();
        Ok(candidate.ok())
    }

    /// Runtime cleanup protects every claim (R-2RM31). Changing just its name
    /// lets the worker remove this one without a liveness check. A failed
    /// handoff must leave the launch's own outcome intact.
    fn discard(&self, make_trash_name: impl FnOnce(&str) -> CString) {
        let owner = self.owner.as_raw_fd();
        if rename_at_noreplace(owner, &self.name, owner, &make_trash_name(&self.repo)).is_err() {
            // The launch shim has no tracing subscriber. A closed stderr
            // mustn't turn a cleanup warning into a launch failure.
            let _ = std::io::stderr()
                .write_all(b"Farhelm could not set the unused ready checkout aside for cleanup.\n");
        }
    }

    /// Accept only a self-contained ordinary clone. Absolute worktree config,
    /// gitfiles/common dirs and alternates do not retain their meaning on move.
    fn git_facts(&self, query: &Queries<'_>, clone_url: &str) -> Option<(String, String)> {
        let _git = open_child_dir(&self.directory, c".git", true).ok()?;
        let git_path = self.path.join(".git").canonicalize().ok()?;
        if query
            .line(Some(&self.path), &["rev-parse", "--is-bare-repository"])
            .as_deref()
            != Some("false")
        {
            return None;
        }
        for argument in ["--git-dir", "--git-common-dir"] {
            let path = query.line(Some(&self.path), &["rev-parse", argument])?;
            if self.path.join(path).canonicalize().ok()? != git_path {
                return None;
            }
        }
        if Path::new(&query.line(Some(&self.path), &["rev-parse", "--show-toplevel"])?)
            .canonicalize()
            .ok()?
            != self.path
        {
            return None;
        }
        let worktree = query.run(
            Some(&self.path),
            &["config", "--get-all", "core.worktree"],
            QUERY_DEADLINE,
        )?;
        if worktree.status.code() != Some(1) || !worktree.stdout.is_empty() {
            return None;
        }
        if self.path.join(".git/commondir").try_exists().ok()? {
            return None;
        }
        match fs::symlink_metadata(self.path.join(".git/objects/info/alternates")) {
            Ok(metadata) if metadata.is_file() && metadata.len() == 0 => {}
            Ok(_) => return None,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
        let branch = query.line(Some(&self.path), &["symbolic-ref", "--quiet", "HEAD"])?;
        let branch = branch.strip_prefix("refs/heads/")?;
        let remote = query.config(&self.path, &format!("branch.{branch}.remote"))?;
        if remote == "." || remote.starts_with('-') {
            return None;
        }
        let merge = query.config(&self.path, &format!("branch.{branch}.merge"))?;
        let branch = merge.strip_prefix("refs/heads/")?;
        if query
            .config(&self.path, &format!("remote.{remote}.url"))
            .as_deref()
            != Some(clone_url)
        {
            return None;
        }
        let tracking = query.line(
            Some(&self.path),
            &[
                "rev-parse",
                "--symbolic-full-name",
                "--verify",
                "@{upstream}",
            ],
        )?;
        (tracking == format!("refs/remotes/{remote}/{branch}")).then_some((remote, tracking))
    }

    /// Recheck the named cwd too: an open old handle alone cannot authorize
    /// Git later entering a replacement at the same pathname.
    fn verify_destination(&self, preparation: &CheckoutPreparation) -> anyhow::Result<()> {
        verify_empty(&self.destination, preparation)?;
        let current = fs::symlink_metadata(&preparation.cwd)?;
        if !current.is_dir()
            || (current.dev(), current.ino())
                != (preparation.directory_device, preparation.directory_inode)
        {
            bail!("allocated checkout was replaced");
        }
        Ok(())
    }

    /// Inspect all entries before moving .git first. The shared observation
    /// rejects file binds as well as directory mounts; ordinary symlinks move
    /// without following their target. No recursive traversal is needed.
    fn preflight(&self, names: &[CString]) -> anyhow::Result<()> {
        let parent = rustix::fs::fstat(&self.directory)?;
        for name in names {
            let metadata = entry_metadata(&self.directory, name)?;
            if metadata.st_dev != parent.st_dev {
                bail!("prepared entry crosses filesystems");
            }
            if rustix::fs::FileType::from_raw_mode(metadata.st_mode)
                == rustix::fs::FileType::Directory
            {
                open_child_dir(&self.directory, name, true)?;
            }
        }
        Ok(())
    }
}

/// Enumerate raw names once, with a bound including the call proving EOF.
/// The caller explicitly selects .git first; other names need no ordering.
fn entries(directory: &File) -> anyhow::Result<Vec<CString>> {
    let mut names = Vec::new();
    let mut iterator = rustix::fs::Dir::read_from(directory)?;
    for _ in 0..ENTRY_CAP {
        let Some(entry) = iterator.next() else {
            return Ok(names);
        };
        let entry = entry?;
        let name = entry.file_name();
        if name != c"." && name != c".." {
            names.push(name.to_owned());
        }
    }
    bail!("prepared checkout has too many top-level entries")
}

/// Allocation identity and emptiness remain mandatory after waiting for fetch.
fn verify_empty(directory: &File, preparation: &CheckoutPreparation) -> anyhow::Result<()> {
    let metadata = directory.metadata()?;
    if (metadata.dev(), metadata.ino())
        != (preparation.directory_device, preparation.directory_inode)
    {
        bail!("allocated checkout identity changed");
    }
    if !entries(directory)?.is_empty() {
        bail!("allocated checkout is not empty");
    }
    Ok(())
}
