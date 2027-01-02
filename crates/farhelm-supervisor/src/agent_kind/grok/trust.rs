//! Takes back, when a managed checkout goes, the folder trust Grok Build saved for it.
//!
//! Farhelm never grants this trust itself: it starts Grok with `--trust`, and Grok saves the folder in
//! `trusted_folders.toml` in its home (R-NGR7Y). That entry outlives the checkout, and a later checkout can get the same
//! path. Without the removal here (R-7WKQ4), Grok would trust a different repository there without asking.
//!
//! Grok has no command that removes an entry for a folder that is gone, so this edits Grok's file under the lock Grok
//! itself takes. The format and the lock are what Grok Build 2.0.31 was seen to use, not a documented interface. A file
//! that looks different is left alone.

use anyhow::{Context, ensure};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Where Grok saves the trust for one managed checkout. Stored before Grok starts, so that a crash in between can't
/// leave an entry nobody knows to remove. It doesn't prove that Grok wrote one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustRecord {
    /// `trusted_folders.toml` in the Grok home that the launch's login shell selected.
    pub trust_path: PathBuf,
    /// The checkout's canonical path, which is Grok's key for it: Grok saves the root of the git repository it starts in.
    pub folder: String,
}

/// Name the entry Grok will write for a checkout at `checkout`, using the home the launch's own environment gives Grok.
pub(crate) fn expected(checkout: &Path) -> anyhow::Result<TrustRecord> {
    expected_in(
        std::env::var_os("GROK_HOME"),
        std::env::var_os("HOME"),
        checkout,
    )
}

/// [`expected`] with the environment passed in, so that tests don't change the process's own.
///
/// A relative home is refused. The removal runs in the supervisor, where the same words would name another folder.
fn expected_in(
    grok_home: Option<OsString>,
    home: Option<OsString>,
    checkout: &Path,
) -> anyhow::Result<TrustRecord> {
    let root = match grok_home.filter(|value| !value.is_empty()) {
        Some(root) => PathBuf::from(root),
        None => PathBuf::from(home.context("HOME is unset")?).join(".grok"),
    };
    ensure!(root.is_absolute(), "GROK_HOME or HOME is empty or relative");
    let folder = fs::canonicalize(checkout).context("could not resolve the checkout")?;
    Ok(TrustRecord {
        trust_path: root.join("trusted_folders.toml"),
        folder: folder
            .to_str()
            .context("the checkout's path is not UTF-8")?
            .to_string(),
    })
}

/// Remove the recorded folder from Grok's file, keeping everything else in it, comments included.
///
/// Having nothing to remove is success: Grok may never have started, or the user may have cleared the entry. An entry
/// that says `trusted = false` stays. That is the user's own answer from `/hooks-untrust`, and it lets nothing run.
///
/// `budget` limits only the wait for Grok's lock. Zero still tries once, as startup does.
pub(crate) fn remove(record: &TrustRecord, budget: Duration) -> anyhow::Result<()> {
    // Look before locking, so that a Grok home the user deleted isn't given a new lock file, or an error on every start.
    let path = match fs::canonicalize(&record.trust_path) {
        Ok(path) => path,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error).context("finding Grok's trusted folders"),
    };
    let _lock = lock(&record.trust_path, budget)?;
    let (text, metadata) = read(&path)?;
    let mut document: toml_edit::DocumentMut = text
        .parse()
        .context("Grok's trusted folders are not TOML")?;
    let Some(folders) = document.get_mut("folders") else {
        return Ok(());
    };
    let folders = folders
        .as_table_like_mut()
        .context("Grok's trusted folders are not a table")?;
    let trusted = folders
        .get(&record.folder)
        .and_then(|entry| entry.get("trusted"))
        .and_then(toml_edit::Item::as_bool);
    if trusted != Some(true) {
        return Ok(());
    }
    folders.remove(&record.folder);
    replace(&path, &metadata, document.to_string().as_bytes())
}

/// Hold the lock Grok holds while it changes the file: an exclusive `flock` on `trusted_folders.toml.lock` beside it.
/// Grok leaves that file in place, and so does this. Dropping the returned file releases the lock.
///
/// The name comes from the path Grok uses, not from where a symlink leads.
fn lock(trust_path: &Path, budget: Duration) -> anyhow::Result<File> {
    let mut path = trust_path.as_os_str().to_owned();
    path.push(".lock");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .custom_flags(libc::O_NONBLOCK)
        .open(&path)
        .context("opening Grok's trust lock")?;
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) if started.elapsed() < budget => {
                std::thread::sleep(
                    Duration::from_millis(25).min(budget.saturating_sub(started.elapsed())),
                );
            }
            Err(error) => return Err(error).context("taking Grok's trust lock"),
        }
    }
}

/// Read a bounded regular file without following a symlink that replaced it or blocking on a FIFO. The metadata lets
/// [`replace`] notice a writer that doesn't take the lock.
fn read(path: &Path) -> anyhow::Result<(String, fs::Metadata)> {
    const CAP: u64 = 16 * 1024 * 1024;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let metadata = file.metadata()?;
    ensure!(
        metadata.is_file(),
        "Grok's trusted folders are not a regular file"
    );
    let mut text = String::new();
    file.take(CAP + 1).read_to_string(&mut text)?;
    ensure!(
        text.len() as u64 <= CAP,
        "Grok's trusted folders are too large"
    );
    Ok((text, metadata))
}

/// Publish the new contents atomically with the old file's mode, as Grok does, so that no reader sees half a file.
fn replace(path: &Path, metadata: &fs::Metadata, bytes: &[u8]) -> anyhow::Result<()> {
    let parent = path
        .parent()
        .context("Grok's trusted folders have no parent")?;
    let temporary = parent.join(format!(".farhelm-grok-{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| -> anyhow::Result<()> {
        let mut staged = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary)?;
        staged.set_permissions(fs::Permissions::from_mode(metadata.mode() & 0o7777))?;
        staged.write_all(bytes)?;
        staged.sync_all()?;
        let current = fs::symlink_metadata(path)?;
        ensure!(
            (current.dev(), current.ino()) == (metadata.dev(), metadata.ino()),
            "Grok's trusted folders were replaced while editing"
        );
        fs::rename(&temporary, path)?;
        File::open(parent)?.sync_all()?;
        Ok(())
    })();
    let _ = fs::remove_file(&temporary);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Grok home with two trusted folders and one the user took back, in the shape Grok Build 2.0.31 writes, plus a
    /// comment of the user's own.
    fn home(folder: &str) -> (tempfile::TempDir, TrustRecord) {
        let dir = tempfile::tempdir().unwrap();
        let trust_path = dir.path().join("trusted_folders.toml");
        fs::write(
            &trust_path,
            "# mine\n[folders.\"/keep\"]\ntrusted = true\ndecided_at = 1790021688\n\n\
             [folders.\"/work/repo\"]\ntrusted = true\ndecided_at = 1798893832\n\n\
             [folders.\"/refused\"]\ntrusted = false\ndecided_at = 1798893833\n",
        )
        .unwrap();
        fs::set_permissions(&trust_path, fs::Permissions::from_mode(0o640)).unwrap();
        let record = TrustRecord {
            trust_path,
            folder: folder.to_string(),
        };
        (dir, record)
    }

    /// Specified: only the recorded folder's entry goes. Every other byte stays, as do the file's mode and a symlink that
    /// leads to it, and no temporary file is left.
    ///
    /// Why: the file is Grok's and holds the user's own choices.
    #[farhelm_testtrace::test]
    fn removal_takes_only_the_recorded_folder() {
        let (dir, mut record) = home("/work/repo");
        let target = dir.path().join("elsewhere.toml");
        fs::rename(&record.trust_path, &target).unwrap();
        let alias = dir.path().join("trusted_folders.toml");
        std::os::unix::fs::symlink(&target, &alias).unwrap();
        record.trust_path = alias.clone();
        remove(&record, Duration::ZERO).unwrap();
        assert_eq!(
            fs::read_to_string(&target).unwrap(),
            "# mine\n[folders.\"/keep\"]\ntrusted = true\ndecided_at = 1790021688\n\n\
             [folders.\"/refused\"]\ntrusted = false\ndecided_at = 1798893833\n",
        );
        assert_eq!(fs::metadata(&target).unwrap().mode() & 0o777, 0o640);
        assert!(fs::symlink_metadata(&alias).unwrap().is_symlink());
        let mut names: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "elsewhere.toml",
                "trusted_folders.toml",
                "trusted_folders.toml.lock"
            ]
        );
    }

    /// Specified: a folder that isn't listed, or that the user marked as not trusted, leaves the file untouched and is no
    /// error. A missing Grok home is no error either, and isn't created.
    ///
    /// Why: an error keeps the removal record and makes every later start try again.
    #[farhelm_testtrace::test]
    fn nothing_to_remove_is_success() {
        for folder in ["/refused", "/work", "/work/repo/below"] {
            let (_dir, record) = home(folder);
            let before = fs::read(&record.trust_path).unwrap();
            let inode = fs::metadata(&record.trust_path).unwrap().ino();
            remove(&record, Duration::ZERO).unwrap();
            assert_eq!(fs::read(&record.trust_path).unwrap(), before, "{folder}");
            assert_eq!(fs::metadata(&record.trust_path).unwrap().ino(), inode);
        }
        let dir = tempfile::tempdir().unwrap();
        let gone = dir.path().join("gone");
        let record = TrustRecord {
            trust_path: gone.join("trusted_folders.toml"),
            folder: "/work/repo".into(),
        };
        remove(&record, Duration::ZERO).unwrap();
        assert!(!gone.exists());
    }

    /// Specified: while another process holds Grok's lock, or when the file isn't what Grok writes, removal fails and
    /// changes nothing.
    ///
    /// Why: Grok rewrites the whole file under that lock. An edit beside it could lose an answer the user just gave.
    #[farhelm_testtrace::test]
    fn a_held_lock_or_an_unknown_format_changes_nothing() {
        let (dir, record) = home("/work/repo");
        let before = fs::read(&record.trust_path).unwrap();
        let held = File::create(dir.path().join("trusted_folders.toml.lock")).unwrap();
        held.lock().unwrap();
        assert!(remove(&record, Duration::ZERO).is_err());
        assert_eq!(fs::read(&record.trust_path).unwrap(), before);
        drop(held);
        remove(&record, Duration::ZERO).unwrap();
        for other in ["folders = 3\n", "not toml"] {
            fs::write(&record.trust_path, other).unwrap();
            assert!(remove(&record, Duration::ZERO).is_err(), "{other}");
            assert_eq!(fs::read_to_string(&record.trust_path).unwrap(), other);
        }
    }

    /// Specified: `GROK_HOME` wins unless it is empty, then `~/.grok`. A relative home is refused, and the folder is the
    /// checkout's canonical path.
    #[farhelm_testtrace::test]
    fn the_record_names_the_file_and_folder_grok_will_use() {
        let dir = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        let alias = root.join("alias");
        let checkout = root.join("checkout");
        fs::create_dir(&checkout).unwrap();
        std::os::unix::fs::symlink(&checkout, &alias).unwrap();
        for (grok_home, home, file) in [
            (Some("/g"), Some("/h"), Some("/g/trusted_folders.toml")),
            (Some(""), Some("/h"), Some("/h/.grok/trusted_folders.toml")),
            (None, Some("/h"), Some("/h/.grok/trusted_folders.toml")),
            (Some("g"), Some("/h"), None),
            (None, Some(""), None),
            (None, None, None),
        ] {
            let record = expected_in(grok_home.map(Into::into), home.map(Into::into), &alias);
            assert_eq!(
                record.ok(),
                file.map(|file| TrustRecord {
                    trust_path: file.into(),
                    folder: checkout.to_str().unwrap().into(),
                }),
                "{grok_home:?} {home:?}"
            );
        }
    }
}
