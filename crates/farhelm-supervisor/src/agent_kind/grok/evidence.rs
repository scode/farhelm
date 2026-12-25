//! Grok Build 2.x stores the resumable conversation separately from the transcript
//! its hook names. In 2.0.15 the messages have no session ID. Only the two UUID
//! components of that exact path let us relate it to the session records.
//!
//! SQLite can write sidecars even on a read-only open. Give it only a private
//! copy of the database and WAL, so it can recover the committed state without
//! touching Grok's files. The main file can still lack the entire conversation
//! after a full turn.

use super::super::{RECORD_PREFIX_BYTES, records};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, ErrorCode, OpenFlags, config::DbConfig};
use serde::Deserialize;
use std::fs::{File, Metadata, Permissions};
use std::io::{self, Read};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};

/// Limit the disk and I/O cost of verifying one conversation. The database
/// holds the history, so it needs more room than the 64 KiB metadata documents.
const MAX_SNAPSHOT_BYTES: u64 = 256 * 1024 * 1024;

/// Locate the companions only in the store that contains this transcript.
/// The caller validates the selected UUID even for reports without a path.
/// Compare the actual segments before joining anything. Path normalization
/// would hide a dot segment or a trailing slash in an unsupported layout.
pub(super) fn session_dir(path: &Path, id: &str) -> Result<PathBuf> {
    let absolute = path
        .to_str()
        .and_then(|p| p.strip_prefix('/'))
        .context("Grok Build requires an absolute transcript path")?;
    let parts: Vec<_> = absolute.split('/').collect();
    let [
        ..,
        "agent-host",
        "projects",
        _,
        "agent-transcripts",
        folder,
        file,
    ] = parts.as_slice()
    else {
        anyhow::bail!("unrecognized Grok Build transcript path");
    };
    ensure!(
        parts.iter().all(|part| !matches!(*part, "" | "." | ".."))
            && *folder == id
            && file.strip_suffix(".jsonl") == Some(id),
        "Grok Build transcript path does not match the selected session"
    );
    let store = path
        .ancestors()
        .nth(5)
        .context("missing Grok Build store")?;
    Ok(store.join("sessions").join(id))
}

/// Only a change we observed during the read warrants a second snapshot.
/// Keep it inside an I/O error so Restart still refuses with its retry
/// message, leaving the offer intact.
#[derive(Debug, thiserror::Error)]
#[error("Grok Build records changed during verification")]
struct ConcurrentChange;

/// Stop can be the last report we get. If it raced Grok saving the turn,
/// take one more snapshot of the same selection under the same claim.
/// Restart uses the single-check path directly.
///
/// An error is passed on as it is. A failed read is not a verdict on the
/// records, and only the caller knows whether an earlier report already
/// proved the same ones (R-WAVPT).
pub(super) async fn at_admission<Fut>(mut check: impl FnMut() -> Fut) -> Result<bool>
where
    Fut: Future<Output = Result<bool>>,
{
    let first = check().await;
    if let Err(error) = &first
        && error
            .downcast_ref::<io::Error>()
            .and_then(io::Error::get_ref)
            .is_some_and(|cause| cause.is::<ConcurrentChange>())
    {
        return check().await;
    }
    first
}

/// Return false only for absent required files. Restart notifies on that
/// verdict, keeps the offer on I/O errors and withdraws it silently for a
/// malformed record or a different identity. Admission needs a positive proof,
/// from this check or an earlier one (R-WAVPT).
pub(super) async fn verify(path: &Path, id: &str) -> Result<bool> {
    let dir = session_dir(path, id)?;
    if !under_store(path, 4).await? {
        return Ok(false);
    }
    let Some(file) = records::open_regular_file(path).await? else {
        return Ok(false);
    };
    let transcript = read_transcript(path, file).await?;
    let metadata = dir.join("meta.json");
    if !under_store(&metadata, 2).await? {
        return Ok(false);
    }
    let db = dir.join("session.sqlite");
    let wal = dir.join("session.sqlite-wal");
    let paths: [&Path; 3] = [&metadata, &db, &wal];
    let before = Stamps::read(paths).await?;
    let verdict = verify_session(&metadata, &db, &wal, id).await;
    // Even a negative result can be an artifact of copying during a checkpoint.
    // Decide whether we observed stable files before interpreting the result.
    before.check(paths).await?;
    transcript.check_transcript(path).await?;
    verdict
}

/// A link inside agent-host could pair a transcript in one store with
/// records in another. Check the known directories from the store down,
/// leaving the user's choice of where to put agent-host alone. As with
/// the file stamps, this assumes a cooperative writer.
async fn under_store(path: &Path, depth: usize) -> io::Result<bool> {
    for parent in path
        .ancestors()
        .skip(1)
        .take(depth)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        match tokio::fs::symlink_metadata(parent).await {
            Ok(m) if m.is_symlink() => return Err(io::Error::other("link in Grok Build store")),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
        }
    }
    Ok(true)
}

/// A complete first message establishes the observed JSONL shape. Retain
/// raw bytes because lossy UTF-8 could turn a broken record into valid JSON.
/// Return the descriptor's stamp to check again after reading the database.
async fn read_transcript(path: &Path, file: tokio::fs::File) -> Result<Stamp> {
    let stamp = Stamp::from(file.metadata().await?);
    let mut line = Vec::new();
    BufReader::new(file.take(RECORD_PREFIX_BYTES as u64 + 1))
        .read_until(b'\n', &mut line)
        .await?;
    // Even a partial first line could be the result of a concurrent write.
    // Only a stable parse failure can withdraw an existing Restart offer.
    stamp.check_transcript(path).await?;
    ensure!(
        line.len() <= RECORD_PREFIX_BYTES,
        "oversized Grok Build transcript record"
    );
    let first: serde_json::Value = serde_json::from_slice(&line)?;
    ensure!(
        first["role"].as_str().is_some_and(|role| !role.is_empty()) && first["message"].is_object(),
        "unrecognized Grok Build transcript record"
    );
    Ok(stamp)
}

/// The two documents have their own versions but identify the same saved
/// state. Decode named fields so duplicate keys cannot silently win.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedSession {
    schema_version: Option<u32>,
    manifest_version: Option<u32>,
    session_id: String,
    latest_root_blob_id_hex: String,
}

impl SavedSession {
    /// Require the entire object. Serde would also accept an array of the
    /// fields in declaration order, which is not a Grok metadata document.
    fn parse(text: &str, id: &str) -> Result<Self> {
        ensure!(
            text.trim_start().starts_with('{'),
            "expected Grok Build metadata object"
        );
        let saved: Self = serde_json::from_str(text)?;
        let root = &saved.latest_root_blob_id_hex;
        ensure!(
            saved.session_id == id
                && root.len() == 64
                && root.bytes().all(|b| b.is_ascii_hexdigit()),
            "Grok Build session ID or saved root is invalid"
        );
        Ok(saved)
    }
}

/// Only the reported session's own records can prove the binding. A closed
/// database may have no WAL. A present WAL has the same read requirements
/// as the main file and can never be skipped on error.
async fn verify_session(meta: &Path, db: &Path, wal: &Path, id: &str) -> Result<bool> {
    let Some(text) = records::read_complete(meta).await? else {
        return Ok(false);
    };
    let saved = SavedSession::parse(&text, id)?;
    ensure!(
        saved.schema_version == Some(1),
        "unsupported Grok Build metadata version"
    );
    let Some(db) = records::open_regular_file(db).await? else {
        return Ok(false);
    };
    let db = db.into_std().await;
    let wal = match records::open_regular_file(wal).await? {
        Some(file) => Some(file.into_std().await),
        None => None,
    };
    tokio::task::spawn_blocking(move || verify_snapshot(db, wal, &saved))
        .await
        .map_err(io::Error::other)??;
    Ok(true)
}

/// A write, replacement or change of WAL presence during the read makes
/// the result inconclusive. Ignore atime, which our own reads can change.
/// No lock coordinates with Grok. This detects ordinary concurrent changes,
/// not a writer deliberately hiding them or one writing after our check.
#[derive(PartialEq)]
struct Stamps([Option<Stamp>; 3]);

/// The inode catches replacements even when size and timestamps agree.
#[derive(PartialEq)]
struct Stamp {
    device: u64,
    inode: u64,
    size: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl From<Metadata> for Stamp {
    fn from(m: Metadata) -> Self {
        Self {
            device: m.dev(),
            inode: m.ino(),
            size: m.len(),
            modified: (m.mtime(), m.mtime_nsec()),
            changed: (m.ctime(), m.ctime_nsec()),
        }
    }
}

impl Stamp {
    /// Compare the reported path to the open transcript. Rechecking only
    /// the descriptor would miss a file replaced by rename.
    async fn check_transcript(&self, path: &Path) -> io::Result<()> {
        if *self != Stamp::from(tokio::fs::symlink_metadata(path).await?) {
            return Err(io::Error::other(ConcurrentChange));
        }
        Ok(())
    }
}

impl Stamps {
    /// Record absence too, especially when Grok has closed the WAL.
    async fn read(paths: [&Path; 3]) -> io::Result<Self> {
        let mut stamps = [None, None, None];
        for (slot, path) in stamps.iter_mut().zip(paths) {
            match tokio::fs::symlink_metadata(path).await {
                Ok(metadata) => *slot = Some(metadata.into()),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        Ok(Self(stamps))
    }

    /// A concurrent write invalidates either verdict, so let Restart retry.
    async fn check(self, paths: [&Path; 3]) -> io::Result<()> {
        if self != Self::read(paths).await? {
            return Err(io::Error::other(ConcurrentChange));
        }
        Ok(())
    }
}

/// SQLite rebuilds its own WAL index in a private directory. The vendor's
/// shared memory file belongs to its live connections and stays untouched.
fn verify_snapshot(db: File, wal: Option<File>, saved: &SavedSession) -> Result<()> {
    let dir = tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o700))
        .tempdir()?;
    let path = dir.path().join("session.sqlite");
    let used = copy_bounded(db, &path, MAX_SNAPSHOT_BYTES)?;
    if let Some(wal) = wal {
        copy_bounded(
            wal,
            &dir.path().join("session.sqlite-wal"),
            MAX_SNAPSHOT_BYTES - used,
        )?;
    }
    let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(sqlite_error)?;
    connection
        .set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_VIEW, false)
        .map_err(sqlite_error)?;
    // Measure bytes, not characters. An oversized value comes back as NULL,
    // which fails String decoding. query_one also refuses duplicate rows.
    let manifest: String = connection
        .query_one(
            "SELECT CASE WHEN length(CAST(value AS BLOB)) <= ?1 THEN value END
             FROM ItemTable WHERE key = 'agentHost:sessionManifest'",
            [RECORD_PREFIX_BYTES as i64],
            |row| row.get(0),
        )
        .map_err(sqlite_error)?;
    let manifest = SavedSession::parse(&manifest, &saved.session_id)?;
    ensure!(
        manifest.manifest_version == Some(1)
            && manifest.latest_root_blob_id_hex == saved.latest_root_blob_id_hex,
        "Grok Build manifest does not match the saved session"
    );
    let root = format!("agentKv:blob:{}", saved.latest_root_blob_id_hex);
    let present: bool = connection
        .query_one(
            "SELECT typeof(value) IN ('blob','text') AND length(value) > 0
             FROM cursorDiskKV WHERE key = ?1",
            [root],
            |row| row.get(0),
        )
        .map_err(sqlite_error)?;
    ensure!(present, "empty Grok Build session root");
    Ok(())
}

/// Bound the copy itself, even when a file grows after the size check.
fn copy_bounded(file: File, path: &Path, budget: u64) -> Result<u64> {
    let size = file.metadata()?.len();
    ensure!(size <= budget, "Grok Build database exceeds snapshot limit");
    let mut out = File::options()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)?;
    let copied = io::copy(&mut file.take(size + 1), &mut out)?;
    if copied != size {
        return Err(io::Error::other(ConcurrentChange).into());
    }
    Ok(copied)
}

/// The Restart caller recognizes retryable failures by their I/O cause.
/// Resource failures reading the private copy say nothing about the saved
/// conversation. A corrupt database, missing schema or absent row does.
fn sqlite_error(error: rusqlite::Error) -> anyhow::Error {
    match error.sqlite_error_code() {
        Some(
            ErrorCode::SystemIoFailure
            | ErrorCode::CannotOpen
            | ErrorCode::PermissionDenied
            | ErrorCode::DatabaseBusy
            | ErrorCode::DatabaseLocked
            | ErrorCode::DiskFull
            | ErrorCode::OutOfMemory
            | ErrorCode::ReadOnly,
        ) => io::Error::other(error).into(),
        _ => error.into(),
    }
}

#[cfg(any(test, feature = "test-seams"))]
pub use fixture::test_helper;

#[cfg(any(test, feature = "test-seams"))]
mod fixture {
    use super::*;

    pub(super) const ROOT: &str =
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    /// Make synthetic Grok Build 2.0.15 records under a test-owned home and
    /// return the path its hook would report. Use a fresh UUID per call.
    /// The supervisor's tests and the fake agent exercise the same layout.
    pub fn test_helper(home: &Path, id: &str) -> PathBuf {
        assert!(uuid::Uuid::parse_str(id).is_ok());
        let store = home.join("agent-host");
        let transcript = store
            .join("projects/project/agent-transcripts")
            .join(id)
            .join(format!("{id}.jsonl"));
        std::fs::create_dir_all(transcript.parent().unwrap()).unwrap();
        std::fs::write(&transcript, "{\"role\":\"user\",\"message\":{}}\n").unwrap();
        let session = store.join("sessions").join(id);
        std::fs::create_dir_all(&session).unwrap();
        std::fs::write(session.join("meta.json"), metadata(id, ROOT)).unwrap();
        let db = Connection::open(session.join("session.sqlite")).unwrap();
        db.execute_batch(
            "CREATE TABLE ItemTable (key TEXT PRIMARY KEY, value TEXT);
             CREATE TABLE cursorDiskKV (key TEXT PRIMARY KEY, value BLOB);",
        )
        .unwrap();
        db.execute(
            "INSERT INTO ItemTable VALUES ('agentHost:sessionManifest', ?1)",
            [manifest(id, ROOT)],
        )
        .unwrap();
        db.execute(
            "INSERT INTO cursorDiskKV VALUES (?1, X'01')",
            [format!("agentKv:blob:{ROOT}")],
        )
        .unwrap();
        transcript
    }

    /// Only the format version, selected session and root participate in verification.
    pub(super) fn metadata(id: &str, root: &str) -> String {
        serde_json::json!({"schemaVersion":1,"sessionId":id,"latestRootBlobIdHex":root}).to_string()
    }

    /// The manifest in ItemTable has a different version field from meta.json.
    pub(super) fn manifest(id: &str, root: &str) -> String {
        serde_json::json!({"manifestVersion":1,"sessionId":id,"latestRootBlobIdHex":root})
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fixture::{ROOT, manifest, metadata};
    use std::fs;
    use std::os::unix::fs::symlink;

    const ID: &str = "afa2af14-6684-4381-9800-1b06efe04d30";
    const OTHER: &str = "5983557e-2989-4d2b-9ee9-b8aa83959755";

    /// Do not let a test pass by accidentally deleting a required file or
    /// provoking a retryable I/O error. Neither is an inconsistent binding.
    async fn assert_mismatch(transcript: &Path) {
        let error = verify(transcript, ID).await.unwrap_err();
        assert!(error.downcast_ref::<io::Error>().is_none(), "{error:#}");
    }

    /// A filename alone cannot authorize opening the database. Both UUID
    /// components and the store-relative layout have to match first.
    #[farhelm_testtrace::test]
    fn transcript_path_binds_both_ids_and_the_store() {
        let store = "/data/agent-host";
        let base = format!("{store}/projects/work/agent-transcripts");
        let good = format!("{base}/{ID}/{ID}.jsonl");
        assert_eq!(
            session_dir(Path::new(&good), ID).unwrap(),
            Path::new(store).join("sessions").join(ID)
        );
        for bad in [
            good[1..].to_string(),
            format!("{base}/{OTHER}/{ID}.jsonl"),
            format!("{base}/{ID}/{OTHER}.jsonl"),
            format!("{good}/"),
            good.replace("/work/", "/../"),
            good.replace("/work/", "/a/b/"),
            good.replace("agent-host", "another-store"),
            good.replace(".jsonl", ".json"),
        ] {
            assert!(session_dir(Path::new(&bad), ID).is_err(), "{bad}");
        }
    }

    /// A well-placed empty file or unrelated JSON cannot stand in for a
    /// transcript. The check ends at the first complete record even while
    /// Grok is appending the next one.
    #[farhelm_testtrace::test]
    async fn transcript_requires_a_whole_bounded_message() {
        let home = farhelm_teststate::tempdir().unwrap();
        let transcript = test_helper(home.path(), ID);
        let message = fs::read_to_string(&transcript).unwrap();
        fs::write(&transcript, format!("{message}{{")).unwrap();
        assert!(verify(&transcript, ID).await.unwrap());
        for malformed in [
            b"".as_slice(),
            b"{}",
            br#"{"role":"user","message":null}"#,
            b"{\"role\":\"us\xffer\",\"message\":{}}",
        ] {
            fs::write(&transcript, malformed).unwrap();
            assert_mismatch(&transcript).await;
        }
        let padded = format!(
            "{}{}garbage\n",
            message.trim_end(),
            " ".repeat(RECORD_PREFIX_BYTES)
        );
        fs::write(&transcript, padded).unwrap();
        assert_mismatch(&transcript).await;
    }

    /// A truncated line in a superseded file says nothing about the current
    /// transcript. Replace it after opening to force the race deterministically.
    #[farhelm_testtrace::test]
    async fn replaced_partial_transcript_is_retryable() {
        let home = farhelm_teststate::tempdir().unwrap();
        let transcript = test_helper(home.path(), ID);
        let complete = home.path().join("complete");
        fs::rename(&transcript, &complete).unwrap();
        fs::write(&transcript, b"{").unwrap();
        assert_mismatch(&transcript).await;
        let file = records::open_regular_file(&transcript)
            .await
            .unwrap()
            .unwrap();
        fs::rename(&complete, &transcript).unwrap();
        let Err(error) = read_transcript(&transcript, file).await else {
            panic!("the replaced transcript was accepted");
        };
        assert!(error.downcast_ref::<io::Error>().is_some(), "{error:#}");

        // The same error during admission gives this report one chance to
        // verify the current file. The complete replacement can prove it.
        let mut first = Some(error);
        assert!(
            at_admission(|| {
                let error = first.take();
                let path = &transcript;
                async move {
                    match error {
                        Some(error) => Err(error),
                        None => verify(path, ID).await,
                    }
                }
            })
            .await
            .expect("the second check reads the complete replacement")
        );
    }

    /// Bound work under the capture claim even if Grok keeps writing. A
    /// missing file, invalid record or ordinary I/O error gets no retry here.
    /// The last check's own answer comes back, so that the caller can tell a
    /// failed read from records that are missing or invalid.
    #[farhelm_testtrace::test]
    async fn admission_retries_only_one_concurrent_change() {
        let changed = || Err(io::Error::other(ConcurrentChange).into());
        let changed_text = ConcurrentChange.to_string();
        for (attempts, answer) in [
            (vec![changed(), changed()], Err(changed_text.as_str())),
            (vec![changed(), Ok(false)], Ok(false)),
            (
                vec![changed(), Err(anyhow::anyhow!("mismatch"))],
                Err("mismatch"),
            ),
            (vec![Ok(false)], Ok(false)),
            (vec![Err(anyhow::anyhow!("mismatch"))], Err("mismatch")),
            (
                vec![Err(io::Error::other("unreadable").into())],
                Err("unreadable"),
            ),
        ] {
            let mut attempts = attempts.into_iter();
            let admitted = at_admission(|| {
                std::future::ready(attempts.next().expect("unexpected extra check"))
            })
            .await
            .map_err(|error| error.to_string());
            assert_eq!(admitted, answer.map_err(str::to_string));
            assert_eq!(attempts.len(), 0);
        }
    }

    /// Neither document proves anything on its own. A different UUID, a
    /// stale root or a missing blob must defeat an otherwise valid binding.
    #[farhelm_testtrace::test]
    async fn unified_records_must_agree_on_id_and_root() {
        let home = farhelm_teststate::tempdir().unwrap();
        let transcript = test_helper(home.path(), ID);
        let session = session_dir(&transcript, ID).unwrap();
        let meta = session.join("meta.json");
        let db = Connection::open(session.join("session.sqlite")).unwrap();
        assert!(verify(&transcript, ID).await.unwrap());
        let other_root = "f".repeat(64);
        for wrong in [
            metadata(OTHER, ROOT),
            metadata(ID, &other_root),
            metadata(ID, ROOT).replace("\"schemaVersion\":1", "\"schemaVersion\":2"),
            metadata(ID, ROOT).replace('{', "{\"sessionId\":\"another\","),
            format!("{}{{}}", metadata(ID, ROOT)),
            format!("{}{}", metadata(ID, ROOT), " ".repeat(RECORD_PREFIX_BYTES)),
        ] {
            fs::write(&meta, wrong).unwrap();
            assert_mismatch(&transcript).await;
        }
        fs::write(&meta, metadata(ID, ROOT)).unwrap();
        for wrong in [
            manifest(OTHER, ROOT),
            manifest(ID, &other_root),
            manifest(ID, ROOT).replace("\"manifestVersion\":1", "\"manifestVersion\":2"),
            manifest(ID, ROOT).replace('{', "{\"sessionId\":\"another\","),
            format!("{}{{}}", manifest(ID, ROOT)),
            format!("{}{}", manifest(ID, ROOT), " ".repeat(RECORD_PREFIX_BYTES)),
        ] {
            assert_eq!(
                db.execute("UPDATE ItemTable SET value=?1", [wrong])
                    .unwrap(),
                1
            );
            assert_mismatch(&transcript).await;
        }
        db.execute("UPDATE ItemTable SET value=?1", [manifest(ID, ROOT)])
            .unwrap();
        assert!(verify(&transcript, ID).await.unwrap());
        assert_eq!(
            db.execute("UPDATE cursorDiskKV SET value=X''", []).unwrap(),
            1
        );
        assert_mismatch(&transcript).await;
        assert_eq!(db.execute("DELETE FROM cursorDiskKV", []).unwrap(), 1);
        assert_mismatch(&transcript).await;
    }

    /// Exercise both sides of a live WAL. Ignoring it would accept a stale
    /// manifest and then refuse the current one. Include the shared memory
    /// file in the comparison because a SQLite reader can write there.
    #[farhelm_testtrace::test]
    async fn committed_wal_updates_count_without_vendor_writes() {
        let home = farhelm_teststate::tempdir().unwrap();
        let transcript = test_helper(home.path(), ID);
        let session = session_dir(&transcript, ID).unwrap();
        let path = session.join("session.sqlite");
        let wal = session.join("session.sqlite-wal");
        let shm = session.join("session.sqlite-shm");
        let db = Connection::open(&path).unwrap();
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0;")
            .unwrap();
        let main_before = fs::read(&path).unwrap();
        let root = "b".repeat(64);
        db.execute("UPDATE ItemTable SET value=?1", [manifest(ID, &root)])
            .unwrap();
        db.execute(
            "INSERT INTO cursorDiskKV VALUES (?1, X'02')",
            [format!("agentKv:blob:{root}")],
        )
        .unwrap();
        assert_eq!(main_before, fs::read(&path).unwrap());
        let sidecars = || [fs::read(&wal).unwrap(), fs::read(&shm).unwrap()];
        let before = sidecars();
        assert!(!before[0].is_empty());
        assert_mismatch(&transcript).await;
        fs::write(session.join("meta.json"), metadata(ID, &root)).unwrap();
        assert!(verify(&transcript, ID).await.unwrap());
        assert_eq!(sidecars(), before);
        assert_eq!(fs::read(&path).unwrap(), main_before);

        db.close().unwrap();
        assert!(!wal.exists() && !shm.exists());
        assert!(verify(&transcript, ID).await.unwrap());
        assert!(!wal.exists() && !shm.exists());
    }

    /// A disappearing WAL or a same-sized replacement during the copy says
    /// nothing about the conversation. Exercise the interval directly so
    /// the test needs no scheduling race with a writer.
    #[farhelm_testtrace::test]
    async fn changed_snapshot_is_retryable() {
        let home = farhelm_teststate::tempdir().unwrap();
        let transcript = test_helper(home.path(), ID);
        let dir = session_dir(&transcript, ID).unwrap();
        let meta = dir.join("meta.json");
        let db = dir.join("session.sqlite");
        let wal = dir.join("session.sqlite-wal");
        let paths: [&Path; 3] = [&meta, &db, &wal];
        let before = Stamps::read(paths).await.unwrap();
        fs::write(&wal, b"").unwrap();
        assert!(before.check(paths).await.is_err());
        let before = Stamps::read(paths).await.unwrap();
        fs::remove_file(&wal).unwrap();
        assert!(before.check(paths).await.is_err());
        for path in [&meta, &db] {
            let before = Stamps::read(paths).await.unwrap();
            let copy = dir.join("copy");
            fs::copy(path, &copy).unwrap();
            fs::rename(copy, path).unwrap();
            assert!(before.check(paths).await.is_err());
        }
    }

    /// Only an absent required record deserves the missing-evidence notice.
    /// Even an optional WAL must not be followed through a link or ignored.
    #[farhelm_testtrace::test]
    async fn missing_and_symlinked_files_are_distinct() {
        let home = farhelm_teststate::tempdir().unwrap();
        let transcript = test_helper(home.path(), ID);
        let dir = session_dir(&transcript, ID).unwrap();
        let backup = dir.join("backup");
        for required in [
            &transcript,
            &dir.join("meta.json"),
            &dir.join("session.sqlite"),
        ] {
            assert!(verify(&transcript, ID).await.unwrap());
            fs::rename(required, &backup).unwrap();
            assert!(!verify(&transcript, ID).await.unwrap());
            symlink(&backup, required).unwrap();
            assert!(verify(&transcript, ID).await.is_err());
            fs::rename(&backup, required).unwrap();
        }
        symlink(&backup, dir.join("session.sqlite-wal")).unwrap();
        assert!(verify(&transcript, ID).await.is_err());
    }

    /// The final files can all be regular files even when an intermediate
    /// directory redirects one half of the evidence to a different store.
    #[farhelm_testtrace::test]
    async fn symlinked_directories_cannot_mix_stores() {
        let home = farhelm_teststate::tempdir().unwrap();
        let transcript = test_helper(home.path(), ID);
        for entry in ["projects", "sessions"] {
            let path = home.path().join("agent-host").join(entry);
            let backup = home.path().join("elsewhere");
            assert!(verify(&transcript, ID).await.unwrap());
            fs::rename(&path, &backup).unwrap();
            symlink(&backup, &path).unwrap();
            assert!(verify(&transcript, ID).await.is_err());
            fs::remove_file(&path).unwrap();
            fs::rename(&backup, &path).unwrap();
        }
    }

    /// A sparse file makes it cheap to prove that neither half of a snapshot
    /// can consume the other half's allowance. Junk SQLite bytes are an
    /// inconsistent record, separate from a failure to read the database.
    #[farhelm_testtrace::test]
    async fn snapshot_has_one_byte_budget_and_rejects_invalid_databases() {
        let home = farhelm_teststate::tempdir().unwrap();
        let transcript = test_helper(home.path(), ID);
        let dir = session_dir(&transcript, ID).unwrap();
        let db = dir.join("session.sqlite");
        let wal = dir.join("session.sqlite-wal");
        File::create(&wal)
            .unwrap()
            .set_len(MAX_SNAPSHOT_BYTES)
            .unwrap();
        assert!(
            verify(&transcript, ID)
                .await
                .unwrap_err()
                .to_string()
                .contains("snapshot limit")
        );
        fs::remove_file(&wal).unwrap();
        File::create(&db)
            .unwrap()
            .set_len(MAX_SNAPSHOT_BYTES + 1)
            .unwrap();
        assert!(
            verify(&transcript, ID)
                .await
                .unwrap_err()
                .to_string()
                .contains("snapshot limit")
        );
        fs::write(&db, b"malformed").unwrap();
        assert_mismatch(&transcript).await;
    }
}
