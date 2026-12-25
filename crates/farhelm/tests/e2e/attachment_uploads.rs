//! Attachment uploads driven at the raw protocol level, including the
//! malformed shapes no well-behaved client would produce but the wire
//! format must still handle.

use crate::harness::*;

// ---------------------------------------------------------------------
// Attachment uploads (PLAN_M4.md item 4)
//
// Driven at the raw protocol level: the helm's streaming relay is a later
// step, so there is no client API to go through yet — and several of these
// scenarios are shapes no well-behaved client would ever produce anyway
// (an oversized chunk, a commit for a channel carrying no upload, a stream
// that simply stops mid-transfer), which is exactly what has to be pinned.
// ---------------------------------------------------------------------

/// A filesystem that takes its time at one named stage.
///
/// The only way to reach the supervisor's own time bounds and
/// cancellation windows from a test: a real disk answers in
/// microseconds, and what needs exercising is what happens when one does
/// not — a write that outlives its bound, a publication that holds the
/// session's lifecycle claim, an ack that must not be sent before its
/// bytes are safely written.
struct SlowFs {
    stage: &'static str,
    delay: Duration,
}

impl SlowFs {
    /// Delay one filesystem stage so disk deadlines and cancellation meet a real blocked operation.
    fn seam(
        stage: &'static str,
        delay: Duration,
    ) -> Arc<dyn farhelm_supervisor::files::FaultSeam + Send + Sync> {
        Arc::new(SlowFs { stage, delay })
    }

    /// Block only the selected disk operation; this is fault stimulus, not a readiness wait.
    fn pause(&self, stage: &'static str) {
        if self.stage == stage {
            // A blocking sleep on purpose: these run inside
            // `spawn_blocking`, which is exactly where a real filesystem
            // would block.
            // sleep-ok: simulate a disk operation that consumes the injected duration inside spawn_blocking.
            std::thread::sleep(self.delay);
        }
    }
}

impl farhelm_supervisor::files::FaultSeam for SlowFs {
    fn write(&self, file: &mut std::fs::File, bytes: &[u8]) -> io::Result<()> {
        self.pause("write");
        farhelm_supervisor::files::RealFs.write(file, bytes)
    }
    fn fsync_file(&self, file: &std::fs::File) -> io::Result<()> {
        self.pause("fsync_file");
        farhelm_supervisor::files::RealFs.fsync_file(file)
    }
    fn link(&self, from: &std::path::Path, to: &std::path::Path) -> io::Result<()> {
        self.pause("link");
        farhelm_supervisor::files::RealFs.link(from, to)
    }
    fn remove_temp(&self, path: &std::path::Path) -> io::Result<()> {
        self.pause("remove_temp");
        farhelm_supervisor::files::RealFs.remove_temp(path)
    }
}

/// Hold the first publication at `link`, after fsync but before any final
/// name exists. Later links run normally so a retry exercises no-clobber.
/// Dropping the release sender also unblocks the worker on test failure.
struct GatedPublicationFs {
    entered: tokio::sync::Notify,
    cleaned: tokio::sync::Notify,
    release: std::sync::Mutex<Option<tokio::sync::oneshot::Receiver<()>>>,
}

impl GatedPublicationFs {
    fn new() -> (Arc<Self>, tokio::sync::oneshot::Sender<()>) {
        let (release, receiver) = tokio::sync::oneshot::channel();
        (
            Arc::new(Self {
                entered: tokio::sync::Notify::new(),
                cleaned: tokio::sync::Notify::new(),
                release: std::sync::Mutex::new(Some(receiver)),
            }),
            release,
        )
    }

    /// A named operation boundary, not a delay that guesses when the
    /// blocking worker was scheduled. Notifications retain their permit.
    async fn wait_at(&self, boundary: &tokio::sync::Notify, name: &str) {
        tokio::time::timeout(Duration::from_secs(20), boundary.notified())
            .await
            .unwrap_or_else(|_| {
                panic!(
                    "publication never reached {name}; link entered: {}",
                    self.release.lock().expect("publication gate").is_none()
                )
            });
    }
}

impl farhelm_supervisor::files::FaultSeam for GatedPublicationFs {
    fn link(&self, from: &std::path::Path, to: &std::path::Path) -> io::Result<()> {
        let release = self.release.lock().expect("publication gate").take();
        if let Some(release) = release {
            self.entered.notify_one();
            release
                .blocking_recv()
                .map_err(|_| io::Error::other("publication gate owner dropped"))?;
        }
        farhelm_supervisor::files::RealFs.link(from, to)
    }

    fn remove_temp(&self, path: &std::path::Path) -> io::Result<()> {
        let result = farhelm_supervisor::files::RealFs.remove_temp(path);
        self.cleaned.notify_one();
        result
    }
}

/// Error prose is open-ended, but its meaning must admit a stored file.
/// Check uncertainty and reject a definite absence claim, not exact prose.
fn assert_publication_unknown(message: &str) {
    assert!(
        message.contains("unknown") || message.contains("may"),
        "the client must be told publication is uncertain: {message}"
    );
    assert!(
        !message.contains("nothing was"),
        "an interrupted publication must not promise an absent file: {message}"
    );
}

/// A filesystem that fails one named stage outright.
struct FailingFs {
    stage: &'static str,
    /// How many calls to that stage succeed before the failures start —
    /// 0 fails immediately, 1 lets the first one through (the shape a
    /// disk filling up mid-transfer takes).
    after: usize,
    seen: std::sync::atomic::AtomicUsize,
}

impl FailingFs {
    fn seam(
        stage: &'static str,
        after: usize,
    ) -> Arc<dyn farhelm_supervisor::files::FaultSeam + Send + Sync> {
        Arc::new(FailingFs {
            stage,
            after,
            seen: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    fn should_fail(&self, stage: &'static str) -> bool {
        self.stage == stage && self.seen.fetch_add(1, Ordering::SeqCst) >= self.after
    }
}

impl farhelm_supervisor::files::FaultSeam for FailingFs {
    fn write(&self, file: &mut std::fs::File, bytes: &[u8]) -> io::Result<()> {
        if self.should_fail("write") {
            return Err(io::Error::other("no space left on device (injected)"));
        }
        farhelm_supervisor::files::RealFs.write(file, bytes)
    }
    fn fsync_file(&self, file: &std::fs::File) -> io::Result<()> {
        if self.should_fail("fsync_file") {
            return Err(io::Error::other("the disk gave up at fsync (injected)"));
        }
        farhelm_supervisor::files::RealFs.fsync_file(file)
    }
    fn link(&self, from: &std::path::Path, to: &std::path::Path) -> io::Result<()> {
        if self.should_fail("link") {
            return Err(io::Error::other("the disk gave up at publish (injected)"));
        }
        farhelm_supervisor::files::RealFs.link(from, to)
    }
}

/// A harness whose supervisor uses `seam` for every upload's file
/// operations, with the upload timeouts shortened to what a test can
/// afford to wait out.
async fn upload_harness(
    seam: Arc<dyn farhelm_supervisor::files::FaultSeam + Send + Sync>,
    timeouts: SupervisorTimeouts,
) -> Harness {
    harness_with_seams(
        timeouts,
        SupervisorSeams {
            upload_fs: seam,
            ..scopeless_seams()
        },
    )
    .await
}

/// The upload-specific half of [`RawPeer`]: the transport half lives in
/// the shared harness.
impl RawPeer {
    /// Send one upload chunk as a data frame on `channel`.
    async fn chunk(&mut self, channel: u32, bytes: Vec<u8>) {
        self.data(channel, bytes).await;
    }

    /// The next control message that is not an `UploadAck`.
    ///
    /// Acks are progress events, not outcomes: they arrive per chunk and
    /// interleave with everything else, so a test asserting on a
    /// transfer's OUTCOME has to look past them. Their own contract
    /// (monotonic, never past the declared size) is checked where it is
    /// the subject, not everywhere they appear.
    async fn next_outcome(&mut self, secs: u64) -> ControlMsg {
        loop {
            match self.next_control(secs).await {
                ControlMsg::UploadAck { .. } => continue,
                other => return other,
            }
        }
    }

    /// Send a `BeginUpload` and return whatever answers it.
    async fn begin(
        &mut self,
        req_id: u64,
        session_id: &str,
        channel: u32,
        filename: &str,
        size: u64,
    ) -> ControlMsg {
        self.control(&ControlMsg::BeginUpload {
            req_id,
            session_id: session_id.to_string(),
            channel,
            filename: filename.to_string(),
            size,
        })
        .await;
        self.next_outcome(20).await
    }

    /// Start a successor transfer once the prior owner has released its channel.
    ///
    /// Only the correlated channel-in-use refusal is transient here. Storage
    /// and protocol failures must stay visible instead of becoming retries.
    /// One deadline bounds writes, replies and polling together.
    async fn begin_when_channel_reusable(
        &mut self,
        req_id: u64,
        session_id: &str,
        channel: u32,
        filename: &str,
        size: u64,
    ) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        tokio::time::timeout_at(deadline, async {
            loop {
                match self
                    .begin(req_id, session_id, channel, filename, size)
                    .await
                {
                    ControlMsg::UploadStarted { req_id: reply, .. } if reply == req_id => return,
                    ControlMsg::Error {
                        req_id: reply,
                        kind: ErrorKind::InvalidRequest,
                        message,
                        ..
                    } if reply == req_id
                        && message == format!("attachment channel {channel} is already in use") => {
                    }
                    other => panic!("channel {channel} reuse failed: {other:?}"),
                }
                // sleep-ok: the completed transfer releases its channel asynchronously; retry only its explicit in-use refusal.
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("channel {channel} did not become reusable within 10s"));
    }

    /// Send a finite paced stream whose cadence is part of the progress-timeout stimulus.
    ///
    /// Empty and nonempty chunks exercise opposite sides of the same rule:
    /// traffic alone is not progress. This helper deliberately does not wait
    /// for acknowledgements, which would change the offered traffic pattern.
    async fn send_paced_chunks(
        &mut self,
        channel: u32,
        bytes: &[u8],
        count: usize,
        cadence: Duration,
    ) {
        for _ in 0..count {
            self.chunk(channel, bytes.to_vec()).await;
            // sleep-ok: pace the specified finite traffic stimulus relative to the injected upload-progress deadline.
            tokio::time::sleep(cadence).await;
        }
    }

    /// The whole happy-path sequence — begin, chunks, commit — returning
    /// the transfer's final outcome (`UploadCommitted`, or whatever
    /// refused it).
    async fn upload(
        &mut self,
        session_id: &str,
        channel: u32,
        filename: &str,
        content: &[u8],
    ) -> ControlMsg {
        let started = self
            .begin(1, session_id, channel, filename, content.len() as u64)
            .await;
        assert!(
            matches!(started, ControlMsg::UploadStarted { .. }),
            "begin must be accepted, got: {started:?}"
        );
        for piece in content.chunks(UPLOAD_CHUNK_BYTES) {
            self.chunk(channel, piece.to_vec()).await;
        }
        self.control(&ControlMsg::CommitUpload { req_id: 2, channel })
            .await;
        self.next_outcome(20).await
    }
}

/// The sorted contents of one directory, or an empty vector when the
/// directory does not exist.
///
/// Only `NotFound` is treated as empty. Any OTHER read failure — a
/// permission error, a path that is unexpectedly a file — is a bug in the
/// test or in what it is testing, and silently reporting it as "nothing
/// here" would turn an assertion about cleanup into one that passes
/// because it could not look.
fn dir_names(dir: &std::path::Path) -> Vec<String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => panic!("reading {}: {e}", dir.display()),
    };
    let mut names: Vec<String> = entries
        .map(|entry| {
            entry
                .expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        // The reserved staging directory is not an attachment; it is
        // where in-flight ones live (see `staging_names`).
        .filter(|name| name != ".staging")
        .collect();
    names.sort();
    names
}

/// The PUBLISHED attachments of a session, sorted.
fn attachment_names(state: &std::path::Path, session_id: &str) -> Vec<String> {
    dir_names(&farhelm_supervisor::attachments::session_dir(
        state, session_id,
    ))
}

/// What is currently staged (in flight, or left behind) for a session.
fn staging_names(state: &std::path::Path, session_id: &str) -> Vec<String> {
    dir_names(&farhelm_supervisor::attachments::staging_dir(
        state, session_id,
    ))
}

/// Poll until a session's published attachments are exactly `expected`
/// AND nothing is left staged, failing the test if it never happens.
///
/// Both halves matter: prepublication aborts leave neither a published
/// file nor staging debris, while a completed publication keeps its final
/// name even if the client stopped waiting. Polled because cleanup happens
/// in the transfer's own task, so a single read would race it.
async fn wait_for_attachments(
    state: &std::path::Path,
    session_id: &str,
    expected: &[&str],
    secs: u64,
) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        let published = attachment_names(state, session_id);
        let staged = staging_names(state, session_id);
        if published == expected && staged.is_empty() {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "attachments never settled to {expected:?} with nothing staged; last saw \
             published {published:?}, staged {staged:?}"
        );
        // sleep-ok: publication and staging cleanup finish asynchronously; observe both directory states before returning.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// The happy path end to end: bytes streamed over the protocol land under
/// the session's own attachments directory, with the exact content, and
/// the commit reports the real host-side path.
///
/// The path is the PRODUCT here — the client inserts it into a terminal —
/// so this pins the reply's path against the file that actually exists
/// rather than against a formatting rule, and pins the location against
/// R-3N6VC's "Attachment files land in a per-session directory under the
/// supervisor's own data area, never in the working directory".
#[farhelm_testtrace::test]
async fn an_upload_lands_in_the_sessions_attachments_directory_at_the_reported_path() {
    use std::os::unix::fs::PermissionsExt;

    let h = harness().await;
    let (session, work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let content = b"\x89PNG\r\n\x1a\n not really a png, but bytes are bytes".to_vec();
    let outcome = peer
        .upload(&session.id, 1, "screenshot.png", &content)
        .await;

    let ControlMsg::UploadCommitted { path, req_id } = outcome else {
        panic!("upload must commit, got: {outcome:?}");
    };
    assert_eq!(req_id, 2, "the commit's reply must correlate to the commit");
    assert_eq!(
        std::path::Path::new(&path),
        farhelm_supervisor::attachments::session_dir(h.state.path(), &session.id)
            .join("screenshot.png"),
        "the published path must be the session's own attachments directory"
    );
    assert_eq!(std::fs::read(&path).expect("published file"), content);
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(
        mode, 0o600,
        "a published attachment must be 0600, got {mode:o}"
    );
    assert_eq!(
        std::fs::read_dir(work.path()).unwrap().count(),
        0,
        "nothing may be written into the session's working directory"
    );
}

/// A transfer that sends FEWER bytes than it declared publishes nothing,
/// and says so as a correlated error at its commit.
///
/// The declaration is the only integrity check this path has: the bytes
/// ride a stream with no length framing of their own, so a truncated
/// transfer that published anyway would hand the agent a silently
/// half-written file.
#[farhelm_testtrace::test]
async fn an_upload_shorter_than_it_declared_publishes_nothing() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer.begin(1, &session.id, 1, "notes.txt", 64).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; 8]).await;
    peer.control(&ControlMsg::CommitUpload {
        req_id: 2,
        channel: 1,
    })
    .await;

    let outcome = peer.next_outcome(20).await;
    let ControlMsg::Error {
        req_id,
        message,
        kind,
        ..
    } = outcome
    else {
        panic!("a short upload must be refused, got: {outcome:?}");
    };
    assert_eq!(req_id, 2);
    assert_eq!(
        kind,
        ErrorKind::InvalidRequest,
        "a size mismatch is the caller's error, not a server fault"
    );
    assert!(
        message.contains("64") && message.contains('8'),
        "the refusal must name both counts, got: {message}"
    );
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// A sender that goes PAST its declaration is stopped at the chunk that
/// would exceed it — before those bytes are written — rather than at the
/// commit.
///
/// Two things ride on rejecting early rather than late. The acks stay
/// truthful: `received` is what was actually written, so it can never be
/// a capped number that claims less than the file on disk holds. And the
/// disk stays bounded: a sender that keeps going past its declaration
/// would otherwise grow a staging file that the commit's exact size check
/// guarantees can never publish — unbounded bytes for a file with no
/// possible future.
///
/// Specified: a transfer that declared 8 bytes has them acked, then sends 56
/// more. The next answer is the abort, naming the declaration, and not an
/// ack of more than 8. The disk refuses every write after the first, so a
/// chunk that is written and only then refused shows as well: the abort
/// would name the failed write instead.
#[farhelm_testtrace::test]
async fn an_upload_past_its_declared_size_is_aborted_before_the_bytes_land() {
    let h = upload_harness(FailingFs::seam("write", 1), SupervisorTimeouts::default()).await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer.begin(1, &session.id, 1, "notes.txt", 8).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; 8]).await;
    // Waited for, because chunks that arrive together are written as one.
    let acked = peer.next_control(20).await;
    assert!(
        matches!(
            acked,
            ControlMsg::UploadAck {
                channel: 1,
                received: 8
            }
        ),
        "premise: everything declared is written, got: {acked:?}"
    );
    peer.chunk(1, vec![b'x'; 56]).await;

    let outcome = peer.next_control(20).await;
    let ControlMsg::UploadAborted { channel, reason } = outcome else {
        panic!("an over-long sender must be aborted, not acked, got: {outcome:?}");
    };
    assert_eq!(channel, 1);
    assert!(
        reason.contains("declared 8 bytes"),
        "the reason must name the declaration that was exceeded, got: {reason}"
    );
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// Two uploads of the same filename both publish, under distinct paths —
/// including two in flight at the same instant, which is the case a
/// check-then-create implementation loses.
///
/// R-PGWZB never promises a name, only that the file lands and its path
/// comes back; what it cannot tolerate is one upload silently replacing
/// another's file. The concurrent half is the real test: both transfers
/// stage their temp files before either commits, so both resolve the same
/// free name and the publication itself is what has to keep them apart.
#[farhelm_testtrace::test]
async fn two_uploads_of_one_name_both_publish_under_distinct_paths() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    let mut first = RawPeer::connect(&h.sup).await;
    let mut second = RawPeer::connect(&h.sup).await;
    for (peer, size) in [(&mut first, 5u64), (&mut second, 6)] {
        let started = peer.begin(1, &session.id, 1, "shot.png", size).await;
        assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    }
    first.chunk(1, b"first".to_vec()).await;
    second.chunk(1, b"second".to_vec()).await;

    // Both commits in flight together: neither transfer knows the other
    // exists, and both proposed the same name.
    let (first_outcome, second_outcome) = tokio::join!(
        async {
            first
                .control(&ControlMsg::CommitUpload {
                    req_id: 2,
                    channel: 1,
                })
                .await;
            first.next_outcome(20).await
        },
        async {
            second
                .control(&ControlMsg::CommitUpload {
                    req_id: 2,
                    channel: 1,
                })
                .await;
            second.next_outcome(20).await
        }
    );

    let mut paths = Vec::new();
    for outcome in [first_outcome, second_outcome] {
        let ControlMsg::UploadCommitted { path, .. } = outcome else {
            panic!("both concurrent uploads must publish, got: {outcome:?}");
        };
        paths.push(path);
    }
    assert_ne!(
        paths[0], paths[1],
        "two concurrent uploads published under the SAME path — one silently replaced the other"
    );
    let contents: Vec<Vec<u8>> = paths
        .iter()
        .map(|path| std::fs::read(path).expect("published file"))
        .collect();
    assert!(
        contents.contains(&b"first".to_vec()) && contents.contains(&b"second".to_vec()),
        "each upload's own bytes must survive, got: {contents:?}"
    );
    assert_eq!(
        attachment_names(h.state.path(), &session.id),
        ["shot-1.png", "shot.png"],
        "the collision must resolve with a numeric suffix on the stem"
    );
    assert!(
        staging_names(h.state.path(), &session.id).is_empty(),
        "both publications must leave their staging directory empty"
    );
}

/// A shell-hostile filename publishes under a sanitized name, and a
/// proposal with no usable name at all publishes under a generated one —
/// never a refusal.
///
/// Both halves are contract, not convenience. The path is inserted as
/// terminal input, so a name a shell would split or expand breaks exactly
/// the flow attachments exist for; and R-9A5T9 rejects only directories,
/// never a file for what it is called, so "no usable name" must still
/// produce a file.
#[farhelm_testtrace::test]
async fn hostile_and_empty_filenames_publish_under_safe_generated_names() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let outcome = peer
        .upload(
            &session.id,
            1,
            "../../my shot; rm -rf $HOME.png",
            b"hostile",
        )
        .await;
    let ControlMsg::UploadCommitted { path, .. } = outcome else {
        panic!("a hostile filename must still publish, got: {outcome:?}");
    };
    let name = std::path::Path::new(&path)
        .file_name()
        .expect("a published path has a filename")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        name, "my_shot__rm_-rf__HOME.png",
        "the published name must be shell-safe and carry no path structure"
    );
    assert_eq!(std::fs::read(&path).expect("published file"), b"hostile");

    let mut peer = RawPeer::connect(&h.sup).await;
    let outcome = peer.upload(&session.id, 1, "", b"nameless").await;
    let ControlMsg::UploadCommitted { path, .. } = outcome else {
        panic!("an empty filename must not be refused, got: {outcome:?}");
    };
    assert!(
        std::path::Path::new(&path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("attachment-"),
        "a nameless upload must publish under a generated name, got: {path}"
    );
    assert_eq!(std::fs::read(&path).expect("published file"), b"nameless");
}

/// An abandoned transfer BEFORE commit leaves nothing behind — whether
/// the client says so or simply disappears.
///
/// The two paths are one mechanism on purpose (dropping the channel's
/// route is what ends the transfer either way), and the failure they
/// prevent is a state directory that accumulates a half-written temp file
/// for every cancelled drop and every client that went away mid-paste.
#[farhelm_testtrace::test]
async fn an_abandoned_transfer_leaves_no_temp_file_behind() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;

    // Half 1: the client aborts explicitly.
    let mut peer = RawPeer::connect(&h.sup).await;
    let started = peer.begin(1, &session.id, 1, "shot.png", 4096).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; 128]).await;
    peer.control(&ControlMsg::AbortUpload { channel: 1 }).await;
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;

    // Half 2: the connection simply dies mid-transfer.
    let mut peer = RawPeer::connect(&h.sup).await;
    let started = peer.begin(1, &session.id, 1, "shot.png", 4096).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; 128]).await;
    drop(peer);
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// A transfer that stops making progress is given up on, with the reason
/// clients render verbatim, and its temp file cleaned.
///
/// This is the forever-pending upload R-H9Y9G's health-check requirement
/// exists to prevent: the connection is perfectly healthy, so nothing
/// else in the system would ever notice. Without it the paste never
/// resolves, the temp file never goes away, and the user is told nothing
/// at all.
#[farhelm_testtrace::test]
async fn a_transfer_that_stops_progressing_is_aborted_as_stalled() {
    let h = harness_with_timeouts(SupervisorTimeouts {
        upload_progress: Duration::from_millis(300),
        ..SupervisorTimeouts::default()
    })
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer.begin(1, &session.id, 1, "shot.png", 1 << 20).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; 64]).await;
    // ...and then nothing, with the connection still wide open.

    let outcome = peer.next_outcome(20).await;
    let ControlMsg::UploadAborted { channel, reason } = outcome else {
        panic!("a stalled transfer must be aborted, got: {outcome:?}");
    };
    assert_eq!(channel, 1, "the abort correlates by channel, not by req_id");
    assert_eq!(
        reason, UPLOAD_ABORT_REASON_STALLED,
        "the reason must be the shared constant both emitters and their tests match on"
    );
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// An oversized chunk is rejected the channel-correlated way, and takes
/// the whole transfer with it.
///
/// A data frame has no `req_id` to hang an `Error` on, so an uncorrelated
/// one could be claimed by any of a client's concurrent transfers — which
/// is why `UPLOAD_CHUNK_BYTES`'s own contract names `UploadAborted` as the
/// answer. Failing the transfer rather than dropping the chunk is the
/// other half: a file missing the middle of itself must never publish.
#[farhelm_testtrace::test]
async fn an_oversized_chunk_aborts_the_transfer() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer
        .begin(
            1,
            &session.id,
            1,
            "shot.png",
            (UPLOAD_CHUNK_BYTES + 1) as u64,
        )
        .await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; UPLOAD_CHUNK_BYTES + 1]).await;

    let outcome = peer.next_outcome(20).await;
    let ControlMsg::UploadAborted { channel, reason } = outcome else {
        panic!("an oversized chunk must abort the transfer, got: {outcome:?}");
    };
    assert_eq!(channel, 1);
    assert!(
        reason.contains(&UPLOAD_CHUNK_BYTES.to_string()),
        "the reason must name the limit that was exceeded, got: {reason}"
    );
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// A storage failure mid-stream aborts the transfer visibly and publishes
/// nothing — R-254X4's no-cap policy from the other side: a full disk
/// is a FAILED upload, never a truncated file at the published path.
///
/// Injected through the write seam because a genuine ENOSPC around a temp
/// directory is neither portable nor deterministic, and because what needs
/// exercising is the supervisor's reaction rather than the kernel's.
///
/// The chunks are full-sized because the supervisor may join shorter ones
/// into one write, and this test needs a second write to fail.
#[farhelm_testtrace::test]
async fn a_storage_failure_mid_stream_aborts_the_transfer_and_publishes_nothing() {
    use farhelm_supervisor::files::{FaultSeam, RealFs};

    /// A filesystem whose second write fails, leaving the first one's
    /// bytes really on disk — the shape a disk filling up mid-transfer
    /// takes.
    struct FailSecondWrite {
        writes: std::sync::atomic::AtomicUsize,
    }

    impl FaultSeam for FailSecondWrite {
        fn write(&self, file: &mut std::fs::File, bytes: &[u8]) -> io::Result<()> {
            if self.writes.fetch_add(1, Ordering::SeqCst) >= 1 {
                return Err(io::Error::other("no space left on device (injected)"));
            }
            RealFs.write(file, bytes)
        }
    }

    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            upload_fs: Arc::new(FailSecondWrite {
                writes: std::sync::atomic::AtomicUsize::new(0),
            }),
            ..scopeless_seams()
        },
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer
        .begin(1, &session.id, 1, "big.bin", 2 * UPLOAD_CHUNK_BYTES as u64)
        .await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; UPLOAD_CHUNK_BYTES]).await;
    peer.chunk(1, vec![b'x'; UPLOAD_CHUNK_BYTES]).await;

    let outcome = peer.next_outcome(20).await;
    let ControlMsg::UploadAborted { channel, reason } = outcome else {
        panic!("a storage failure must abort the transfer, got: {outcome:?}");
    };
    assert_eq!(channel, 1);
    assert!(
        reason.contains("no space left on device"),
        "the reason must carry what actually went wrong, got: {reason}"
    );
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// Deleting a session removes its attachments directory outright —
/// R-A24HN's "attachment files are removed when their session is
/// deleted", including the directory itself.
#[farhelm_testtrace::test]
async fn deleting_a_session_removes_its_attachments_directory() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let outcome = peer.upload(&session.id, 1, "shot.png", b"bytes").await;
    assert!(matches!(outcome, ControlMsg::UploadCommitted { .. }));
    let dir = farhelm_supervisor::attachments::session_dir(h.state.path(), &session.id);
    assert!(dir.exists(), "the upload must have created the directory");

    h.client
        .delete_session(&session.id)
        .await
        .expect("delete a session with attachments");
    assert!(
        !dir.exists(),
        "delete must remove the attachments directory, not just its contents"
    );
}

/// A successful Delete still cancels the upload after its read-only
/// preflights and before removing the session's attachment directory.
#[farhelm_testtrace::test]
async fn a_successful_delete_cancels_an_in_flight_upload_before_removal() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;
    let started = peer.begin(1, &session.id, 1, "discarded.txt", 4).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, b"hold".to_vec()).await;
    loop {
        match peer.next_control(20).await {
            ControlMsg::UploadAck {
                channel: 1,
                received,
            } if received >= 4 => break,
            ControlMsg::UploadAck { .. } => {}
            other => panic!("the in-flight upload must acknowledge its chunk: {other:?}"),
        }
    }

    h.client
        .delete_session(&session.id)
        .await
        .expect("Delete must cancel the live upload and remove the session");
    assert!(
        matches!(
            peer.next_outcome(20).await,
            ControlMsg::UploadAborted { channel: 1, .. }
        ),
        "a successful Delete must report cancellation on the upload channel"
    );
    assert!(
        h.client
            .list_sessions()
            .await
            .expect("list after deletion")
            .sessions
            .is_empty(),
        "Delete must remove the session after cancelling its upload"
    );
    assert!(
        !farhelm_supervisor::attachments::session_dir(h.state.path(), &session.id).exists(),
        "Delete must remove the upload directory after cancellation"
    );
}

/// A Delete refused by the live-agent guard must leave the in-flight upload
/// usable. Aborting before the guard would strand the sender even though the
/// session and its attachment directory are still present.
#[farhelm_testtrace::test]
async fn a_refused_delete_preserves_an_in_flight_upload() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;
    assert!(matches!(
        peer.begin(1, &session.id, 1, "kept.txt", 4).await,
        ControlMsg::UploadStarted { channel: 1, .. }
    ));
    peer.chunk(1, b"ke".to_vec()).await;
    assert!(matches!(
        peer.next_control(20).await,
        ControlMsg::UploadAck {
            channel: 1,
            received: 2,
        }
    ));

    let refusal = h
        .client
        .delete_session_with(&session.id, farhelm_proto::DeleteGuard::AgentEnded)
        .await
        .expect_err("the live agent must refuse guarded Delete");
    let refusal = refusal.downcast_ref::<SupervisorError>().unwrap();
    assert_eq!(refusal.kind(), ErrorKind::Conflict);
    assert!(
        refusal.message().contains("agent is still running"),
        "{refusal:#}"
    );
    assert!(
        h.client
            .list_sessions()
            .await
            .unwrap()
            .sessions
            .iter()
            .any(|row| row.id == session.id)
    );

    peer.chunk(1, b"pt".to_vec()).await;
    peer.control(&ControlMsg::CommitUpload {
        req_id: 2,
        channel: 1,
    })
    .await;
    assert!(matches!(
        peer.next_outcome(20).await,
        ControlMsg::UploadCommitted { req_id: 2, .. }
    ));
    let dir = farhelm_supervisor::attachments::session_dir(h.state.path(), &session.id);
    assert_eq!(std::fs::read(dir.join("kept.txt")).unwrap(), b"kept");
}

/// A priority upload ack can pass queued terminal history on the same
/// connection, but cannot preempt a frame already in flight. Seed real host
/// history, then hold a raw viewer's small pipe during catch-up. Pausing
/// before sending the upload chunk freezes the queued prefix, so later
/// replay cannot make an ack at the end of the queue look early.
#[farhelm_testtrace::test]
async fn an_ack_arrives_ahead_of_a_backlog_of_terminal_output() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let (channel, mut seen, mut stream) = h.client.attach_live(&session.id, 80, 24).await.unwrap();
    wait_for_after(&mut stream, &mut seen, "FAKE-AGENT READY", ">", 20).await;
    h.client.send_keys(channel, b"spam 10000\r".to_vec()).await;
    wait_for_after(&mut stream, &mut seen, "spam-line-10000", ">", 30).await;

    let mut peer = RawPeer::connect_with_buffer(&h.sup, 1024).await;
    assert!(matches!(
        peer.begin(1, &session.id, 2, "credit.txt", 4).await,
        ControlMsg::UploadStarted { channel: 2, .. }
    ));
    peer.control(&ControlMsg::Attach {
        req_id: 2,
        session_id: session.id.clone(),
        channel: 1,
        cols: 80,
        rows: 24,
        terminal: TerminalSelector::Agent,
        lease: String::new(),
        if_unowned: false,
        stream: farhelm_proto::StreamKind::Grid,
    })
    .await;
    assert!(matches!(
        peer.next_control(20).await,
        ControlMsg::Attached {
            req_id: 2,
            channel: 1,
            ..
        }
    ));

    // sleep-ok: hold the pipe unread while the grid writer builds a backlog; the wire-byte floor below checks the frozen prefix.
    tokio::time::sleep(Duration::from_secs(2)).await;
    peer.control(&ControlMsg::PauseOutput { channel: 1 }).await;
    // This connection handles PauseOutput before it reads the chunk. One
    // frame past the pause check can still join the prefix.
    peer.chunk(2, b"data".to_vec()).await;
    // sleep-ok: let the upload complete its disk write before draining the measured queue; observing an ack in-band would already drain it.
    tokio::time::sleep(Duration::from_secs(2)).await;

    let mut replay_bytes = 0;
    let mut ack_at = None;
    tokio::time::timeout(Duration::from_secs(30), async {
        while let Ok(frame) =
            tokio::time::timeout(Duration::from_secs(1), peer.reader.read_frame()).await
        {
            let frame = frame.unwrap().expect("peer stays open");
            if frame.kind == FrameKind::Data {
                if frame.channel == 1 {
                    replay_bytes += frame.body.len();
                }
                continue;
            }
            match parse_control(&frame).unwrap() {
                ControlMsg::UploadAck {
                    channel: 2,
                    received: 4,
                } => ack_at = Some(replay_bytes),
                ControlMsg::Error { .. }
                | ControlMsg::Detached { .. }
                | ControlMsg::UploadAborted { .. } => {
                    panic!("the transfer and replay must both remain live: {frame:?}");
                }
                _ => {}
            }
        }
    })
    .await
    .unwrap_or_else(|_| {
        panic!("paused replay did not drain: {replay_bytes} bytes, ack at {ack_at:?}")
    });
    let ack_at = ack_at.expect("the upload must be acknowledged while replay stays paused");
    assert!(
        replay_bytes >= 128 * 1024,
        "too little replay to measure priority: {replay_bytes} bytes"
    );
    assert!(
        ack_at * 4 <= replay_bytes,
        "ack arrived after {ack_at} of {replay_bytes} queued replay bytes"
    );
}

/// A delete racing an in-flight upload leaves no file and no directory —
/// whether it lands while the transfer is streaming or exactly at its
/// commit.
///
/// This is the ordering PLAN_M4.md item 4 calls delete serialization, and
/// the two ways to get it wrong are opposite: abort the transfers too
/// late and one is still writing while the directory is removed, or let a
/// commit publish into a directory a delete has already emptied — which
/// would leave a file (and a recreated directory) behind for a session
/// that no longer exists, with the client told its paste succeeded.
///
/// Both winners are acceptable outcomes; what is not is a survivor on
/// disk or a commit that claims success without one.
#[farhelm_testtrace::test]
async fn a_delete_racing_an_upload_leaves_no_file_and_no_directory() {
    for commit_first in [false, true] {
        let h = harness().await;
        let (session, _work) = basic_session(&h).await;
        let mut peer = RawPeer::connect(&h.sup).await;

        let started = peer.begin(1, &session.id, 1, "shot.png", 5).await;
        assert!(matches!(started, ControlMsg::UploadStarted { .. }));
        peer.chunk(1, b"bytes".to_vec()).await;
        if commit_first {
            peer.control(&ControlMsg::CommitUpload {
                req_id: 2,
                channel: 1,
            })
            .await;
        }

        h.client
            .delete_session(&session.id)
            .await
            .expect("a delete must not be defeated by an upload in flight");

        if !commit_first {
            // Streaming when the delete landed: the transfer is torn down
            // on its channel first, and only then does the client commit.
            let aborted = peer.next_outcome(20).await;
            assert!(
                matches!(aborted, ControlMsg::UploadAborted { channel: 1, .. }),
                "a delete must abort the transfers it is erasing, got: {aborted:?}"
            );
            peer.control(&ControlMsg::CommitUpload {
                req_id: 2,
                channel: 1,
            })
            .await;
        }
        // The commit's own answer, which may arrive after an
        // `UploadAborted` for the same channel (a delete that catches a
        // commit already queued tells the client both: the channel is
        // dead, and this request failed).
        let mut answered = false;
        for _ in 0..3 {
            match peer.next_outcome(20).await {
                // The commit won the race outright: its file was
                // published and then removed with the session, which is
                // the honest outcome for a delete that arrived second.
                ControlMsg::UploadCommitted { path, .. } => {
                    assert!(
                        commit_first,
                        "a transfer aborted by a delete must never publish, got: {path}"
                    );
                    answered = true;
                    break;
                }
                ControlMsg::Error {
                    req_id: 2, message, ..
                } => {
                    assert!(
                        message.contains("deleted")
                            || message.contains("no upload")
                            || message.contains("aborted"),
                        "a commit that lost to a delete must say so, got: {message}"
                    );
                    answered = true;
                    break;
                }
                ControlMsg::UploadAborted { channel: 1, .. } => continue,
                other => panic!("unexpected outcome: {other:?}"),
            }
        }
        assert!(
            answered,
            "commit_first={commit_first}: the client's commit was never answered"
        );
        assert!(
            !farhelm_supervisor::attachments::session_dir(h.state.path(), &session.id).exists(),
            "commit_first={commit_first}: nothing may recreate a deleted session's attachments \
             directory"
        );
        // The quarantine is where a delete parks a session's attachments
        // between detaching them and removing them; a delete that ran to
        // completion leaves it empty. Anything here would be a file the
        // user's deleted session still owns on disk.
        let quarantine =
            farhelm_supervisor::attachments::attachments_root(h.state.path()).join(".quarantine");
        assert!(
            dir_names(&quarantine).is_empty(),
            "commit_first={commit_first}: a completed delete must leave nothing quarantined, \
             found {:?}",
            dir_names(&quarantine)
        );
    }
}
/// Every `BeginUpload` refusal, and the property they share: nothing is
/// created and the connection carries on.
///
/// Channel 0 is the control channel, a channel already carrying an upload
/// (or an attachment) cannot also carry another, and the receiver's
/// admission bound is what keeps a client from opening transfers without
/// end — each one costing a staged temp file, a task, and a credit
/// window's worth of queue.
#[farhelm_testtrace::test]
async fn begin_upload_refuses_a_bad_channel_and_an_over_full_connection() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let refused = peer.begin(1, &session.id, 0, "shot.png", 4).await;
    assert!(
        matches!(
            refused,
            ControlMsg::Error {
                req_id: 1,
                kind: ErrorKind::InvalidRequest,
                ..
            }
        ),
        "channel 0 is reserved, got: {refused:?}"
    );

    let unknown = peer.begin(2, "no-such-session", 1, "shot.png", 4).await;
    assert!(
        matches!(
            unknown,
            ControlMsg::Error {
                req_id: 2,
                kind: ErrorKind::NotFound,
                ..
            }
        ),
        "an unknown session is a not-found, got: {unknown:?}"
    );

    // One live transfer, then the same channel again.
    let started = peer.begin(3, &session.id, 1, "shot.png", 4096).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    let reused = peer.begin(4, &session.id, 1, "shot.png", 4).await;
    assert!(
        matches!(
            reused,
            ControlMsg::Error {
                req_id: 4,
                kind: ErrorKind::InvalidRequest,
                ..
            }
        ),
        "a channel already carrying an upload must be refused, got: {reused:?}"
    );

    // Fill the connection's admission bound (one transfer is already
    // open), then ask for one more.
    for channel in 2..=8 {
        let started = peer
            .begin(
                10 + u64::from(channel),
                &session.id,
                channel,
                "shot.png",
                4096,
            )
            .await;
        assert!(
            matches!(started, ControlMsg::UploadStarted { .. }),
            "transfer {channel} must be admitted, got: {started:?}"
        );
    }
    let over_cap = peer.begin(99, &session.id, 9, "shot.png", 4).await;
    let ControlMsg::Error {
        req_id: 99,
        message,
        kind,
        ..
    } = over_cap
    else {
        panic!("the ninth concurrent transfer must be refused, got: {over_cap:?}");
    };
    assert_eq!(kind, ErrorKind::InvalidRequest);
    assert!(
        message.contains("in flight"),
        "the refusal must say what the limit is about, got: {message}"
    );

    // The connection is still usable for ordinary work afterwards.
    peer.control(&ControlMsg::ListSessions { req_id: 100 })
        .await;
    assert!(matches!(
        peer.next_outcome(20).await,
        ControlMsg::SessionList { req_id: 100, .. }
    ));
}

/// A live upload owns its channel, but its retained completion receipt does not.
/// Reuse must establish a real terminal stream on the same connection, not merely
/// pass validation and fail later while looking up an unrelated session.
#[farhelm_testtrace::test]
async fn a_finished_upload_channel_can_be_attached_as_a_terminal() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;
    let started = peer
        .begin(1, &session.id, 1, "before-terminal.txt", 4)
        .await;
    assert!(
        matches!(
            started,
            ControlMsg::UploadStarted {
                req_id: 1,
                channel: 1,
                ..
            }
        ),
        "the fixture upload must own channel 1: {started:?}"
    );
    let attach = ControlMsg::Attach {
        req_id: 3,
        session_id: session.id.clone(),
        channel: 1,
        cols: 80,
        rows: 24,
        terminal: TerminalSelector::default(),
        lease: "after-upload".to_string(),
        if_unowned: false,
        stream: farhelm_proto::StreamKind::Grid,
    };
    peer.control(&attach).await;
    let refused = peer.next_outcome(20).await;
    assert!(
        matches!(
            refused,
            ControlMsg::Error {
                req_id: 3,
                kind: ErrorKind::InvalidRequest,
                ..
            }
        ),
        "an unfinished upload must still exclude terminal attachment: {refused:?}"
    );
    peer.chunk(1, b"file".to_vec()).await;
    peer.control(&ControlMsg::CommitUpload {
        req_id: 2,
        channel: 1,
    })
    .await;
    let committed = peer.next_outcome(20).await;
    let ControlMsg::UploadCommitted { path, .. } = committed else {
        panic!("the fixture upload must complete: {committed:?}");
    };
    assert_eq!(
        std::fs::read(path).expect("published fixture upload"),
        b"file"
    );

    // Completion is enqueued before the transfer releases its channel. Poll only
    // that explicit refusal, retaining this connection and its completion receipt.
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            peer.control(&attach).await;
            match peer.next_outcome(20).await {
                ControlMsg::Attached {
                    req_id: 3,
                    channel: 1,
                    ..
                } => break,
                ControlMsg::Error {
                    req_id: 3,
                    kind: ErrorKind::InvalidRequest,
                    message,
                    ..
                } if message == "attachment channel 1 is already in use" => {}
                other => panic!("terminal reuse after upload completion failed: {other:?}"),
            }
            // sleep-ok: upload completion releases the channel asynchronously; the correlated in-use reply is the retry oracle.
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        loop {
            match peer.next_control(20).await {
                ControlMsg::ReplayComplete { channel: 1 } => break,
                other @ (ControlMsg::Error { .. } | ControlMsg::Detached { .. }) => {
                    panic!("the reused terminal channel did not establish replay: {other:?}")
                }
                _ => {}
            }
        }
    })
    .await
    .expect("the completed upload must yield its channel to a working terminal stream");
}

/// Startup reconciliation removes a crashed transfer's staging file and
/// keeps every published attachment — including one whose NAME looks
/// exactly like staging debris, and one whose session the database does
/// not list.
///
/// In-process cleanup covers every path a live supervisor can take, so
/// this is specifically about the one it cannot: a `kill -9` between
/// staging and finishing. The two published files are the other half of
/// the test, and the `report.tmp-backup` decoy is the one that matters:
/// under a sweep that recognized debris by NAME rather than by LOCATION,
/// a user's perfectly ordinary filename would be deleted on every
/// restart. That is data loss, and no other test in this suite would see
/// it. The unlisted session's file is what the start after restoring an
/// older `supervisor.db` finds, which used to delete it (R-FGZ0Q).
#[farhelm_testtrace::test]
async fn startup_reconciliation_sweeps_staging_and_keeps_published_attachments() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let state = farhelm_teststate::tempdir().expect("tempdir");
    let sup = supervisor_on(state.path()).await.expect("supervisor");

    // A session the supervisor's database does not list, as after an older
    // one was restored: its folder is all that is left of those uploads.
    let unlisted = farhelm_supervisor::attachments::session_dir(state.path(), "unlisted-session")
        .join("shot.png");
    std::fs::create_dir_all(unlisted.parent().expect("attachments dir")).expect("attachments dir");
    std::fs::write(&unlisted, b"the only copy").expect("plant the unlisted session's file");

    // ...and a session that does exist, with debris of its own.
    let (session, _work) = {
        let client = connect_client(&sup).await;
        let work = farhelm_teststate::tempdir().expect("workdir");
        let session = client
            .create_session(
                &work.path().to_string_lossy(),
                &fixture_cmd("fake-agent --script basic"),
                None,
                80,
                24,
            )
            .await
            .expect("create");
        (session, work)
    };
    farhelm_supervisor::attachments::ensure_session_dirs(state.path(), &session.id)
        .await
        .expect("attachment dirs");
    let dir = farhelm_supervisor::attachments::session_dir(state.path(), &session.id);
    let staged = farhelm_supervisor::attachments::staging_dir(state.path(), &session.id)
        .join(".shot.png.tmp-0123456789");
    let published = dir.join("shot.png");
    let decoy = dir.join("report.tmp-backup");
    std::fs::write(&staged, b"half an upload").expect("plant staging debris");
    std::fs::write(&published, b"a real attachment").expect("plant published");
    std::fs::write(&decoy, b"also a real attachment").expect("plant decoy");

    let serving = Arc::clone(&sup);
    tokio::spawn(async move {
        let _ = serving.serve().await;
    });
    // Readiness is proved by a REQUEST completing, not by the socket
    // file: `serve` binds before it reconciles, so a connect (or a mere
    // `exists`) can succeed while the sweep has not run. Only the accept
    // loop — which starts after reconciliation — can answer this.
    wait_for_supervisor_ready(state.path()).await;
    let stream = farhelm_supervisor::service::connect(state.path())
        .await
        .expect("connect to the serving supervisor");
    let (r, w) = tokio::io::split(stream);
    let client = SupervisorClient::start(r, w).await.expect("handshake");
    client.list_sessions().await.expect("a served request");

    assert!(
        !staged.exists(),
        "startup must sweep an interrupted transfer's staging file"
    );
    assert_eq!(
        std::fs::read(&unlisted).expect("the unlisted session's file"),
        b"the only copy",
        "startup must keep the attachments of a session the database does not list"
    );
    assert_eq!(
        std::fs::read(&published).expect("published file"),
        b"a real attachment",
        "startup must never touch a published attachment"
    );
    assert_eq!(
        std::fs::read(&decoy).expect("decoy file"),
        b"also a real attachment",
        "a published file whose NAME resembles staging debris must survive a restart"
    );
}

/// `UploadStarted` echoes the request it answers and the channel it
/// accepted — both taken from the request rather than defaulted.
///
/// A reply that hard-coded either would work perfectly for a client that
/// uses channel 1 and one request at a time, and would misroute every
/// concurrent paste for one that does not. Non-default values on both is
/// the only way to tell the two apart.
#[farhelm_testtrace::test]
async fn upload_started_echoes_the_request_id_and_channel_it_was_given() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer.begin(41, &session.id, 9, "shot.png", 4).await;
    assert!(
        matches!(
            started,
            ControlMsg::UploadStarted {
                req_id: 41,
                channel: 9
            }
        ),
        "got: {started:?}"
    );
}

/// An empty upload publishes an empty file — it does not become a
/// refusal, a no-op, or a file with content.
///
/// Zero is a legal declared size and empty files are legal attachments
/// (a user dropping one is not an error), so every count in this path
/// has to be right at the boundary: the commit's exact size check must
/// accept 0 == 0, and publication must happen for a stream nothing was
/// ever written to.
#[farhelm_testtrace::test]
async fn a_zero_byte_upload_publishes_an_empty_file() {
    use std::os::unix::fs::PermissionsExt;

    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let outcome = peer.upload(&session.id, 1, "empty.txt", b"").await;
    let ControlMsg::UploadCommitted { path, .. } = outcome else {
        panic!("an empty upload must publish, got: {outcome:?}");
    };
    let published = std::fs::metadata(&path).expect("published file");
    assert_eq!(published.len(), 0);
    assert_eq!(published.permissions().mode() & 0o777, 0o600);
    assert!(
        std::path::Path::new(&path).is_absolute(),
        "the reported path must be absolute, got: {path}"
    );
}

/// The reported path is ABSOLUTE even when the supervisor was started
/// with a relative state directory.
///
/// `UploadCommitted::path` promises the raw absolute host-side path, and
/// the client's whole use for it is to paste it into a terminal whose
/// working directory is the SESSION's — not the supervisor's. A relative
/// path would resolve against the wrong directory, or nothing at all.
#[farhelm_testtrace::test]
async fn a_relative_state_directory_still_reports_an_absolute_path() {
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let state = farhelm_teststate::tempdir().expect("tempdir");
    // A relative path to the same directory, which is what
    // `--state-dir ./state` produces.
    let relative = pathdiff_to_current(state.path());
    let sup = supervisor_on(&relative)
        .await
        .expect("supervisor on a relative state dir");
    let client = connect_client(&sup).await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script basic"),
            None,
            80,
            24,
        )
        .await
        .expect("create");

    let mut peer = RawPeer::connect(&sup).await;
    let outcome = peer.upload(&session.id, 1, "shot.png", b"bytes").await;
    let ControlMsg::UploadCommitted { path, .. } = outcome else {
        panic!("upload must commit, got: {outcome:?}");
    };
    assert!(
        std::path::Path::new(&path).is_absolute(),
        "a relative state dir must not leak a relative published path, got: {path}"
    );
    assert_eq!(std::fs::read(&path).expect("published file"), b"bytes");
}

/// A path to `dir` relative to the current working directory, for the
/// test above. Falls back to the absolute path when the two share no
/// prefix, which only makes that test weaker, never wrong.
fn pathdiff_to_current(dir: &std::path::Path) -> std::path::PathBuf {
    let cwd = std::env::current_dir().expect("cwd");
    match dir.strip_prefix(&cwd) {
        Ok(rest) => std::path::PathBuf::from("./").join(rest),
        Err(_) => {
            // `/tmp/...` against a checkout elsewhere: walk up to the
            // root and back down, which is still a relative path.
            let ups = cwd.components().count();
            let mut relative = std::path::PathBuf::new();
            for _ in 0..ups.saturating_sub(1) {
                relative.push("..");
            }
            relative.join(dir.strip_prefix("/").unwrap_or(dir))
        }
    }
}

/// Acks are cumulative, monotonic, never past what was sent or declared,
/// and never arrive before the bytes they claim are safely written.
///
/// The last property is the one that needs a slow filesystem to see: an
/// implementation that acked on receipt rather than after the write would
/// satisfy every other assertion here while telling the sender its bytes
/// were safe before they were — and the sender's credit, its progress
/// timeout, and its own idea of what has to be resent all rest on that
/// claim.
#[farhelm_testtrace::test]
async fn acks_are_cumulative_and_never_precede_the_write_they_claim() {
    let h = upload_harness(
        SlowFs::seam("write", Duration::from_millis(250)),
        SupervisorTimeouts::default(),
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer.begin(1, &session.id, 1, "notes.txt", 30).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));

    let mut acked = Vec::new();
    let mut sent_total = 0u64;
    for chunk in [10usize, 10, 10] {
        let before = tokio::time::Instant::now();
        peer.chunk(1, vec![b'x'; chunk]).await;
        sent_total += chunk as u64;
        let ControlMsg::UploadAck { channel, received } = peer.next_control(20).await else {
            panic!("each chunk must be acked");
        };
        assert_eq!(channel, 1);
        assert!(
            before.elapsed() >= Duration::from_millis(200),
            "an ack arrived in {:?}, before its write could have completed",
            before.elapsed()
        );
        assert!(
            received <= sent_total && received <= 30,
            "ack {received} claims more than the {sent_total} sent (or the 30 declared)"
        );
        acked.push(received);
    }
    assert_eq!(
        acked,
        [10, 20, 30],
        "acks must be CUMULATIVE and monotonic, not per-chunk counts"
    );
}

/// A write that outlives its bound fails the transfer rather than
/// hanging it, and publishes nothing.
///
/// The progress timeout cannot see this case: it runs BETWEEN commands,
/// so a filesystem that never answers leaves the transfer neither
/// progressing nor timing out — and, at commit time, holding the
/// session's lifecycle claim while it does. The disk-stage bound is what
/// turns "wedged forever" into "failed visibly".
#[farhelm_testtrace::test]
async fn a_write_that_outlives_its_bound_fails_the_transfer() {
    let h = upload_harness(
        SlowFs::seam("write", Duration::from_secs(5)),
        SupervisorTimeouts {
            upload_disk_stage: Duration::from_millis(200),
            ..SupervisorTimeouts::default()
        },
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer.begin(1, &session.id, 1, "shot.png", 8).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; 8]).await;

    let outcome = peer.next_outcome(20).await;
    let ControlMsg::UploadAborted { channel, reason } = outcome else {
        panic!("a wedged write must abort the transfer, got: {outcome:?}");
    };
    assert_eq!(channel, 1);
    assert!(
        reason.contains("did not answer"),
        "the reason must say the filesystem stopped answering, got: {reason}"
    );
    // The abandoned write finishes on its own later; its stream's `Drop`
    // is what removes the staging file, so this is a wait rather than an
    // instantaneous check.
    wait_for_attachments(h.state.path(), &session.id, &[], 30).await;
}

/// A publication timeout reports unknown completion and releases the
/// lifecycle claim before the blocking operation returns. Stop must finish
/// while `link` is gated; the late complete attachment then has ordinary
/// retention rather than rollback. No `UploadAborted` may come before or
/// after the error: the helm would tell the user that nothing was stored
/// (R-69QAJ), and here the file lands.
#[farhelm_testtrace::test]
async fn a_publication_that_outlives_its_bound_frees_the_session() {
    let (seam, release) = GatedPublicationFs::new();
    let h = upload_harness(
        seam.clone(),
        SupervisorTimeouts {
            upload_disk_stage: Duration::from_secs(2),
            ..SupervisorTimeouts::default()
        },
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer.begin(1, &session.id, 1, "shot.png", 5).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, b"bytes".to_vec()).await;
    peer.control(&ControlMsg::CommitUpload {
        req_id: 2,
        channel: 1,
    })
    .await;
    seam.wait_at(&seam.entered, "link").await;
    assert!(attachment_names(h.state.path(), &session.id).is_empty());
    assert_eq!(staging_names(h.state.path(), &session.id).len(), 1);

    let outcome = peer.next_outcome(20).await;
    let ControlMsg::Error {
        req_id,
        kind,
        message,
        ..
    } = outcome
    else {
        panic!("an unconfirmed publication must not acknowledge a path: {outcome:?}");
    };
    assert_eq!(req_id, 2);
    assert_eq!(kind, ErrorKind::Internal);
    assert_publication_unknown(&message);

    tokio::time::timeout(Duration::from_secs(20), h.client.stop_session(&session.id))
        .await
        .expect("stop must not wait for the gated publication")
        .expect("stop");
    release.send(()).expect("publication is still gated");
    seam.wait_at(&seam.cleaned, "staging cleanup").await;
    assert!(staging_names(h.state.path(), &session.id).is_empty());
    let path =
        farhelm_supervisor::attachments::session_dir(h.state.path(), &session.id).join("shot.png");
    assert_eq!(
        std::fs::read(&path).expect("late complete attachment"),
        b"bytes"
    );
    let extra = tokio::time::timeout(Duration::from_millis(500), peer.reader.read_frame()).await;
    assert!(
        extra.is_err(),
        "nothing may follow the unknown outcome: {extra:?}"
    );
    h.client.delete_session(&session.id).await.expect("delete");
    assert!(
        !path.exists(),
        "deletion removes the unacknowledged attachment"
    );
}

/// Cancellation while `link` is gated reports an unknown outcome. Complete
/// bytes may land after the error, and a retry keeps both copies.
#[farhelm_testtrace::test]
async fn a_cancelled_publication_can_leave_an_attachment_and_a_retry_copy() {
    let (seam, release) = GatedPublicationFs::new();
    let h = upload_harness(seam.clone(), SupervisorTimeouts::default()).await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;
    let started = peer.begin(1, &session.id, 1, "shot.png", 5).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, b"bytes".to_vec()).await;
    peer.control(&ControlMsg::CommitUpload {
        req_id: 2,
        channel: 1,
    })
    .await;
    seam.wait_at(&seam.entered, "link").await;
    assert!(attachment_names(h.state.path(), &session.id).is_empty());
    assert_eq!(staging_names(h.state.path(), &session.id).len(), 1);

    peer.control(&ControlMsg::AbortUpload { channel: 1 }).await;
    let outcome = peer.next_outcome(20).await;
    let ControlMsg::Error {
        req_id,
        kind,
        message,
        ..
    } = outcome
    else {
        panic!("cancelled publication must not acknowledge a path: {outcome:?}");
    };
    assert_eq!(req_id, 2);
    assert_eq!(kind, ErrorKind::Internal);
    assert_publication_unknown(&message);

    release.send(()).expect("publication is still gated");
    seam.wait_at(&seam.cleaned, "staging cleanup").await;
    assert!(staging_names(h.state.path(), &session.id).is_empty());
    let first =
        farhelm_supervisor::attachments::session_dir(h.state.path(), &session.id).join("shot.png");
    assert_eq!(
        std::fs::read(&first).expect("late complete attachment"),
        b"bytes"
    );

    let retry = peer.upload(&session.id, 2, "shot.png", b"bytes").await;
    let ControlMsg::UploadCommitted { path, .. } = retry else {
        panic!("retry must publish a separate attachment: {retry:?}");
    };
    assert_ne!(std::path::Path::new(&path), first);
    assert_eq!(std::fs::read(&path).expect("retry attachment"), b"bytes");
    assert_eq!(
        std::fs::read(&first).expect("retained first attachment"),
        b"bytes"
    );
    h.client.delete_session(&session.id).await.expect("delete");
    assert!(!first.exists());
    assert!(!std::path::Path::new(&path).exists());
}

/// A publication that failed is a correlated error with no debris, and the
/// supervisor says beforehand that nothing was stored.
///
/// Both messages are needed (R-69QAJ). The commit has a `req_id` waiting on
/// it, so it must get its `Error`. But that `Error` has the same kind as the
/// one for a publication nobody could confirm, and the helm may not read the
/// difference out of its words, so without `UploadAborted` the user would be
/// told that a full disk may have stored the file. Specified: `UploadAborted`
/// for the channel first, then the commit's `Error` with the same text (the
/// helm may show either), then nothing more, and no file in the staging area
/// or the attachments directory.
#[farhelm_testtrace::test]
async fn a_commit_time_filesystem_fault_is_a_correlated_error_with_no_debris() {
    let h = upload_harness(
        FailingFs::seam("fsync_file", 0),
        SupervisorTimeouts::default(),
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let aborted = peer.upload(&session.id, 1, "shot.png", b"bytes").await;
    let ControlMsg::UploadAborted { channel: 1, reason } = aborted else {
        panic!("the abort must come before the commit's answer, got: {aborted:?}");
    };
    let outcome = peer.next_outcome(20).await;
    let ControlMsg::Error {
        req_id,
        message,
        kind,
        ..
    } = outcome
    else {
        panic!("a failing publish must fail the commit, got: {outcome:?}");
    };
    assert_eq!(message, reason);
    assert_eq!(req_id, 2, "the failure must answer the commit");
    assert_eq!(kind, ErrorKind::Internal);
    assert!(
        message.contains("nothing")
            && (message.contains("stored") || message.contains("published")),
        "a definite fsync refusal must not be presented as unknown completion: {message}"
    );

    let extra = tokio::time::timeout(Duration::from_millis(500), peer.reader.read_frame()).await;
    assert!(
        extra.is_err(),
        "the failure must be reported once each way: {extra:?}"
    );
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// A commit already queued behind a chunk that fails is still answered.
///
/// A client that sends its bytes and its commit back to back has a
/// `req_id` outstanding when the write fails. Answering only the channel
/// (with `UploadAborted`) would leave that request pending forever, so
/// the paste would hang rather than fail — the one outcome R-EDBS2's
/// "upload failures must be visible" rules out.
///
/// The chunks are full-sized because the supervisor may join shorter ones
/// into one write, and it is the second write that fails here.
#[farhelm_testtrace::test]
async fn a_commit_queued_behind_a_failing_chunk_is_still_answered() {
    let h = upload_harness(FailingFs::seam("write", 1), SupervisorTimeouts::default()).await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer
        .begin(1, &session.id, 1, "shot.png", 2 * UPLOAD_CHUNK_BYTES as u64)
        .await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; UPLOAD_CHUNK_BYTES]).await;
    peer.chunk(1, vec![b'x'; UPLOAD_CHUNK_BYTES]).await;
    peer.control(&ControlMsg::CommitUpload {
        req_id: 2,
        channel: 1,
    })
    .await;

    let mut aborted = false;
    let mut answered = false;
    for _ in 0..4 {
        match peer.next_control(20).await {
            ControlMsg::UploadAborted { channel: 1, .. } => aborted = true,
            ControlMsg::Error { req_id: 2, .. } => {
                answered = true;
                break;
            }
            ControlMsg::UploadAck { .. } => continue,
            other => panic!("unexpected message: {other:?}"),
        }
    }
    assert!(aborted, "the channel must be told its transfer died");
    assert!(answered, "the queued commit must still be answered");
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// An abort stops a transfer that still has chunks queued, rather than
/// letting it write them all first.
///
/// The queue can legitimately hold a credit window of data, so a
/// cancellation delivered THROUGH it would be served only after every
/// buffered byte had been written to a file nobody will publish — on a
/// slow disk, seconds of pointless writes after the user cancelled, and
/// on a session delete, writes into a directory that is being taken
/// away. Measured by counting the acks that keep arriving after the
/// abort: each one is a chunk that was written anyway. That count needs
/// full-sized chunks, since the supervisor may join shorter ones into one
/// write with one ack.
#[farhelm_testtrace::test]
async fn an_abort_stops_a_transfer_with_chunks_still_queued() {
    let h = upload_harness(
        SlowFs::seam("write", Duration::from_millis(200)),
        SupervisorTimeouts::default(),
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let chunks = 12usize;
    let started = peer
        .begin(
            1,
            &session.id,
            1,
            "shot.png",
            (chunks * UPLOAD_CHUNK_BYTES) as u64,
        )
        .await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    for _ in 0..chunks {
        peer.chunk(1, vec![b'x'; UPLOAD_CHUNK_BYTES]).await;
    }
    peer.control(&ControlMsg::AbortUpload { channel: 1 }).await;

    // Whatever was mid-write when the abort landed may still be acked;
    // everything queued behind it must not be.
    let mut acks_after_abort = 0;
    let deadline = tokio::time::Instant::now() + Duration::from_millis(1500);
    while tokio::time::Instant::now() < deadline {
        match tokio::time::timeout(Duration::from_millis(300), peer.reader.read_frame()).await {
            Ok(Ok(Some(frame))) if frame.kind == FrameKind::Control => {
                if matches!(
                    parse_control(&frame).expect("parse control"),
                    ControlMsg::UploadAck { .. }
                ) {
                    acks_after_abort += 1;
                }
            }
            Ok(_) => break,
            Err(_) => continue,
        }
    }
    assert!(
        acks_after_abort <= 3,
        "{acks_after_abort} chunks were written after the abort — the cancellation is queued \
         behind the data instead of overtaking it"
    );
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// A channel and its admission slot belong to a transfer until that
/// transfer has genuinely finished — a commit does not free either one
/// early.
///
/// Both halves are how a client could otherwise be misled. A slot freed
/// at commit lets a pipelining client hold unbounded transfers open
/// (each still writing, each still holding a staging file) while the
/// admission bound reads as satisfied. And a channel freed at commit lets
/// the NEXT transfer be started on a number the previous one is still
/// enqueueing events for, so an ack or an abort for a finished upload
/// lands on a live one.
///
/// Specified: the connection's eight uploads are open and the first one's
/// save is held at the gate after its commit. A ninth upload is refused over
/// the limit, the first channel is refused as in use, and a second commit is
/// refused. Once the save finishes, an upload on the first channel is
/// admitted; seven others are still open, so its admission also shows that
/// the slot came back.
#[farhelm_testtrace::test]
async fn a_commit_frees_neither_the_channel_nor_the_slot_until_the_transfer_ends() {
    let (seam, release) = GatedPublicationFs::new();
    let h = upload_harness(seam.clone(), SupervisorTimeouts::default()).await;
    let (session, _work) = basic_session(&h).await;
    let (other_session, _other_work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    for channel in 1..=8u32 {
        let started = peer
            .begin(
                100 + u64::from(channel),
                &session.id,
                channel,
                "shot.png",
                4,
            )
            .await;
        assert!(
            matches!(started, ControlMsg::UploadStarted { .. }),
            "premise: transfer {channel} of eight is admitted, got: {started:?}"
        );
    }
    peer.chunk(1, b"abcd".to_vec()).await;
    peer.control(&ControlMsg::CommitUpload {
        req_id: 2,
        channel: 1,
    })
    .await;
    seam.wait_at(&seam.entered, "link").await;

    // The publication is still running: its slot is not free. The ninth goes
    // to another session, because the held save has this one's lifecycle
    // claim: an upload wrongly admitted here would wait for it in silence
    // instead of starting...
    let ninth = peer.begin(6, &other_session.id, 9, "ninth.png", 4).await;
    assert!(
        matches!(&ninth, ControlMsg::Error { req_id: 6, message, .. }
            if message.contains("uploads in flight")),
        "an upload whose save is still running must keep its slot, got: {ninth:?}"
    );
    // ...its channel is not reusable...
    let reused = peer.begin(3, &session.id, 1, "other.png", 4).await;
    assert!(
        matches!(&reused, ControlMsg::Error { req_id: 3, message, .. }
            if message.contains("already in use")),
        "a channel whose transfer is still publishing must not be reusable, got: {reused:?}"
    );
    // ...and a second commit is refused rather than queued behind the
    // first, which is what stops a pipelined flood from looking like
    // progress.
    peer.control(&ControlMsg::CommitUpload {
        req_id: 4,
        channel: 1,
    })
    .await;
    let refused = peer.next_outcome(20).await;
    assert!(
        matches!(&refused, ControlMsg::Error { req_id: 4, message, .. }
            if message.contains("already been committed")),
        "a second commit must say so, got: {refused:?}"
    );

    release.send(()).expect("the save is still held");
    let committed = peer.next_outcome(20).await;
    assert!(
        matches!(committed, ControlMsg::UploadCommitted { req_id: 2, .. }),
        "the first commit is answered once its save finishes, got: {committed:?}"
    );

    // Once the transfer has ended, its channel and its slot are free again —
    // and the new transfer receives only its OWN events. Its size differs from
    // the old one's, so that a late ack of the old transfer cannot pass.
    peer.begin_when_channel_reusable(5, &session.id, 1, "again.png", 6)
        .await;
    peer.chunk(1, b"efghij".to_vec()).await;
    let ControlMsg::UploadAck {
        channel: 1,
        received,
    } = peer.next_control(20).await
    else {
        panic!("the new transfer must be the one acked");
    };
    assert_eq!(
        received, 6,
        "the ack must count the NEW transfer's bytes, not the old one's"
    );
}

/// The admission bound is per CONNECTION: one client filling its own
/// does not touch another's.
///
/// A supervisor-wide bound would let one busy client stop every other
/// client's pastes, which is a denial of service by accident. Pinned
/// with two connections against one supervisor, which is exactly the
/// shape two helm-side clients take.
#[farhelm_testtrace::test]
async fn the_upload_admission_bound_is_per_connection() {
    let h = upload_harness(
        SlowFs::seam("write", Duration::from_millis(400)),
        SupervisorTimeouts::default(),
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut busy = RawPeer::connect(&h.sup).await;
    let mut other = RawPeer::connect(&h.sup).await;

    for channel in 1..=8u32 {
        let started = busy
            .begin(u64::from(channel), &session.id, channel, "shot.png", 4096)
            .await;
        assert!(
            matches!(started, ControlMsg::UploadStarted { .. }),
            "transfer {channel} must be admitted, got: {started:?}"
        );
    }
    let over = busy.begin(99, &session.id, 9, "shot.png", 4).await;
    assert!(
        matches!(over, ControlMsg::Error { req_id: 99, .. }),
        "the ninth transfer on one connection must be refused, got: {over:?}"
    );

    let elsewhere = other.begin(1, &session.id, 1, "shot.png", 4).await;
    assert!(
        matches!(elsewhere, ControlMsg::UploadStarted { .. }),
        "another connection must be unaffected by the first's bound, got: {elsewhere:?}"
    );
}

/// A flood of EMPTY chunks does not keep a stalled transfer alive.
///
/// Empty frames are not progress, and a select that served whatever
/// command was ready before checking an expired deadline would serve them
/// forever — a transfer that never advances, never times out, and holds
/// its staging file indefinitely, which is precisely the forever-pending
/// upload the timeout exists to prevent.
/// The abort must arrive while chunks are still being supplied; an abort
/// after the finite stimulus ends would also accept counting empties as progress.
#[farhelm_testtrace::test]
async fn an_empty_chunk_flood_does_not_defeat_the_stall_timeout() {
    let h = harness_with_timeouts(SupervisorTimeouts {
        upload_progress: Duration::from_millis(300),
        ..SupervisorTimeouts::default()
    })
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer.begin(1, &session.id, 1, "shot.png", 1 << 20).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));

    // Both halves advance together. Dropping these futures on either outcome
    // also ends the stimulus; no detached sender survives an assertion failure.
    let RawPeer {
        mut reader,
        mut writer,
    } = peer;
    let flooding = async {
        for _ in 0..60 {
            writer
                .write_frame(&farhelm_proto::Frame::data(1, Vec::new()))
                .await
                .expect("send an empty chunk");
            // sleep-ok: supply empty traffic faster than the progress window while observing abort concurrently.
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    let observing = async {
        loop {
            let frame = reader
                .read_frame()
                .await
                .expect("read upload event")
                .expect("the supervisor must keep the connection open");
            if frame.kind == farhelm_proto::FrameKind::Control {
                let message =
                    farhelm_proto::io::parse_control(&frame).expect("decode upload event");
                if !matches!(message, ControlMsg::UploadAck { .. }) {
                    return message;
                }
            }
        }
    };
    let outcome = tokio::select! {
        biased;
        _ = flooding => panic!("empty traffic ended before the stall abort arrived"),
        outcome = observing => outcome,
    };
    let ControlMsg::UploadAborted { reason, .. } = outcome else {
        panic!("an empty-chunk flood must not keep a transfer alive, got: {outcome:?}");
    };
    assert_eq!(reason, UPLOAD_ABORT_REASON_STALLED);
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// A transfer that keeps making progress is never stalled, however long
/// it takes in total.
///
/// The complement of the test above, and the reason the timeout is
/// written as a PROGRESS bound rather than a duration cap: a large
/// attachment on a slow link legitimately outlives any total-duration
/// bound, and "no size cap" would be a lie if it did not.
#[farhelm_testtrace::test]
async fn a_transfer_that_keeps_progressing_is_never_stalled() {
    let h = harness_with_timeouts(SupervisorTimeouts {
        upload_progress: Duration::from_millis(300),
        ..SupervisorTimeouts::default()
    })
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let chunks = 10usize;
    let started = peer
        .begin(1, &session.id, 1, "slow.bin", (chunks * 4) as u64)
        .await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    // Well past the progress window in total (~1.5s against 300ms), but
    // never a gap that reaches it.
    peer.send_paced_chunks(1, b"abcd", chunks, Duration::from_millis(150))
        .await;
    peer.control(&ControlMsg::CommitUpload {
        req_id: 2,
        channel: 1,
    })
    .await;

    let outcome = peer.next_outcome(20).await;
    assert!(
        matches!(outcome, ControlMsg::UploadCommitted { req_id: 2, .. }),
        "a steadily progressing transfer must not be stalled, got: {outcome:?}"
    );
}

/// A delete cancels EVERY upload of its session and waits for all of
/// them before finishing.
///
/// One transfer is the easy case; the failure this pins is a delete that
/// signals the first and moves on, leaving the second writing into a
/// directory the delete is removing. Both are blocked on a slow
/// filesystem so they are genuinely mid-write when the delete lands.
///
/// This shows that both are cancelled and that the directory is gone. It
/// can't show the waiting, because both aborts would arrive all the same;
/// `a_sessions_uploads_are_all_cancelled_and_all_waited_for`, in the
/// supervisor's `uploads.rs`, proves that. What is waited for is the end of
/// each transfer, not its last disk write, which may finish later.
#[farhelm_testtrace::test]
async fn a_delete_cancels_and_waits_for_every_upload_of_its_session() {
    let h = upload_harness(
        SlowFs::seam("write", Duration::from_millis(300)),
        SupervisorTimeouts::default(),
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    for channel in 1..=2u32 {
        let started = peer
            .begin(u64::from(channel), &session.id, channel, "shot.png", 4096)
            .await;
        assert!(matches!(started, ControlMsg::UploadStarted { .. }));
        peer.chunk(channel, vec![b'x'; 512]).await;
    }

    h.client
        .delete_session(&session.id)
        .await
        .expect("a delete must not be defeated by uploads in flight");

    let mut aborted = std::collections::HashSet::new();
    while aborted.len() < 2 {
        match peer.next_control(20).await {
            ControlMsg::UploadAborted { channel, reason } => {
                assert!(
                    reason.contains("deleted"),
                    "the abort must say why, got: {reason}"
                );
                aborted.insert(channel);
            }
            ControlMsg::UploadAck { .. } => continue,
            other => panic!("unexpected message: {other:?}"),
        }
    }
    assert_eq!(aborted, std::collections::HashSet::from([1, 2]));
    assert!(
        !farhelm_supervisor::attachments::session_dir(h.state.path(), &session.id).exists(),
        "the delete must have removed the directory both transfers were writing into"
    );
}

/// `AbortUpload` is idempotent and harmless for a channel that never had
/// an upload — `Detach`'s contract, applied to transfers.
///
/// A client tearing down (a cancelled drop, a closed view, a reconnect)
/// must never have to reason about who won a race, so neither a repeat
/// nor a stray abort may produce an error, and neither may disturb the
/// connection.
#[farhelm_testtrace::test]
async fn duplicate_and_unknown_upload_aborts_are_harmless() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    peer.control(&ControlMsg::AbortUpload { channel: 7 }).await;

    let started = peer.begin(1, &session.id, 1, "shot.png", 4096).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; 8]).await;
    peer.control(&ControlMsg::AbortUpload { channel: 1 }).await;
    peer.control(&ControlMsg::AbortUpload { channel: 1 }).await;
    peer.control(&ControlMsg::AbortUpload { channel: 1 }).await;

    // The connection is still perfectly usable, and nothing was
    // published or left staged.
    peer.control(&ControlMsg::ListSessions { req_id: 9 }).await;
    let mut listed = false;
    for _ in 0..4 {
        match peer.next_control(20).await {
            ControlMsg::SessionList { req_id: 9, .. } => {
                listed = true;
                break;
            }
            ControlMsg::UploadAck { .. } => continue,
            other => panic!("an abort must produce no reply of its own, got: {other:?}"),
        }
    }
    assert!(listed, "the connection must survive repeated aborts");
    wait_for_attachments(h.state.path(), &session.id, &[], 10).await;
}

/// A begin that cannot stage refuses correlatedly, and its channel is
/// usable again as soon as the storage problem is fixed.
///
/// The refusal has to be about the storage, not about the channel: a
/// begin that failed before creating anything must not leave the channel
/// looking permanently in use, or a client hitting one transient failure
/// would lose that channel number for the life of its connection.
#[farhelm_testtrace::test]
async fn a_begin_that_cannot_stage_refuses_and_leaves_its_channel_usable() {
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    // A regular file where the session's attachments directory belongs:
    // creating the directory cannot succeed.
    let dir = farhelm_supervisor::attachments::session_dir(h.state.path(), &session.id);
    std::fs::create_dir_all(dir.parent().expect("attachments root")).expect("attachments root");
    std::fs::write(&dir, b"not a directory").expect("plant the blocker");

    let refused = peer.begin(1, &session.id, 1, "shot.png", 4).await;
    let ControlMsg::Error {
        req_id: 1,
        message,
        kind,
        ..
    } = refused
    else {
        panic!("an unusable attachments directory must refuse the begin, got: {refused:?}");
    };
    assert_eq!(
        kind,
        ErrorKind::Internal,
        "storage failure is not the caller's fault"
    );
    assert!(
        !message.contains("already in use"),
        "the refusal must be about the storage, not the channel: {message}"
    );

    std::fs::remove_file(&dir).expect("remove the blocker");
    peer.begin_when_channel_reusable(2, &session.id, 1, "shot.png", 4)
        .await;
}

/// A delete whose attachments cannot be detached FAILS, with the session
/// row retained for a retry.
///
/// This is the fail-closed half of the delete contract: the alternative
/// is reporting a delete that left the user's files on disk with nothing
/// left to find them by. The row surviving is what makes a retry
/// meaningful.
#[farhelm_testtrace::test]
async fn a_delete_fails_closed_when_attachments_cannot_be_detached() {
    use std::os::unix::fs::PermissionsExt;

    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;
    let outcome = peer.upload(&session.id, 1, "shot.png", b"bytes").await;
    assert!(matches!(outcome, ControlMsg::UploadCommitted { .. }));

    // A read-only attachments root: the rename that detaches this
    // session's directory cannot succeed.
    let root = farhelm_supervisor::attachments::attachments_root(h.state.path());
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o500))
        .expect("make the attachments root read-only");

    let failed = h
        .client
        .delete_session(&session.id)
        .await
        .expect_err("a delete that cannot detach attachments must fail");
    assert!(
        failed.to_string().contains("attachments"),
        "the failure must name what could not be removed, got: {failed:#}"
    );
    let listed = h.client.list_sessions().await.expect("list");
    assert!(
        listed.sessions.iter().any(|s| s.id == session.id),
        "a failed delete must retain the session row for a retry"
    );

    // Restored so the retry — and the harness teardown — can succeed.
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o700))
        .expect("restore the attachments root");
    h.client
        .delete_session(&session.id)
        .await
        .expect("the retry must succeed once the storage problem is fixed");
}

/// The staging file is gone BEFORE the client is told its transfer
/// failed.
///
/// The ordering is what makes a client's obvious reaction — retry the
/// paste — safe: a retry that started while the previous attempt's
/// staging file was still around would be racing this transfer's own
/// debris. Observed by making the removal itself slow: if the notice
/// were sent first, it would arrive well before the removal finished.
#[farhelm_testtrace::test]
async fn the_staging_file_is_gone_before_the_abort_is_announced() {
    let h = upload_harness(
        SlowFs::seam("remove_temp", Duration::from_millis(700)),
        SupervisorTimeouts {
            upload_progress: Duration::from_millis(200),
            ..SupervisorTimeouts::default()
        },
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let started = peer.begin(1, &session.id, 1, "shot.png", 1 << 20).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(1, vec![b'x'; 64]).await;

    let outcome = peer.next_outcome(20).await;
    assert!(
        matches!(outcome, ControlMsg::UploadAborted { .. }),
        "the stalled transfer must be aborted, got: {outcome:?}"
    );
    assert!(
        staging_names(h.state.path(), &session.id).is_empty(),
        "the staging file must be gone by the time the client hears about the abort, found {:?}",
        staging_names(h.state.path(), &session.id)
    );
}

/// The transfer trail R-X0VQ2's attachment-transfer logs require: begin,
/// publish, failed-commit and abort events carrying the session, the
/// transfer id, the channel, and byte counts — and never the content.
///
/// Diagnostics are the only way an operator can follow a paste that went
/// wrong across the two hops it takes, so the FIELDS are the contract,
/// not the prose. The test-owned tracing capture follows the supervisor
/// work on this runtime, rather than relying on a process-global subscriber,
/// because a field silently dropped in a refactor is exactly the kind of
/// regression nobody notices until they need the log.
///
/// Spec: three transfers end in three different ways. One is published, one is committed short of its declared size,
/// and one is aborted by a chunk that passes its declared size. Each outcome's event carries the fields above, the two
/// failures also their reason, and no event captured during the test, whatever it is about, holds any of the
/// transferred bytes. The other endings (a transfer that could not be staged, a cancellation, a lost connection) are
/// not covered here.
#[farhelm_testtrace::test]
async fn the_transfer_trail_carries_identifiers_and_byte_counts() {
    let capture = farhelm_testtrace::current_capture()
        .expect("test log assertions require #[farhelm_testtrace::test]");
    let h = harness().await;
    let (session, _work) = basic_session(&h).await;
    let mut peer = RawPeer::connect(&h.sup).await;

    let secret = b"a screenshot's bytes, which must never be logged".to_vec();
    let outcome = peer.upload(&session.id, 3, "trail.png", &secret).await;
    assert!(matches!(outcome, ControlMsg::UploadCommitted { .. }));

    // A transfer whose commit is refused: fewer bytes arrived than it
    // declared.
    let short = b"the short transfer's bytes".to_vec();
    let started = peer.begin(7, &session.id, 4, "short.png", 4096).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(4, short.clone()).await;
    peer.control(&ControlMsg::CommitUpload {
        req_id: 8,
        channel: 4,
    })
    .await;
    let mismatch = peer.next_outcome(20).await;
    assert!(matches!(mismatch, ControlMsg::Error { req_id: 8, .. }));

    // A transfer the supervisor aborts by itself: its only chunk passes the
    // declared size, so none of it is written.
    let excess = b"the excess transfer's bytes".to_vec();
    let started = peer.begin(9, &session.id, 5, "excess.png", 4).await;
    assert!(matches!(started, ControlMsg::UploadStarted { .. }));
    peer.chunk(5, excess.clone()).await;
    let aborted = peer.next_outcome(20).await;
    assert!(
        matches!(aborted, ControlMsg::UploadAborted { channel: 5, .. }),
        "a chunk past the declared size must abort the transfer, got: {aborted:?}"
    );

    let snapshot = capture
        .snapshot()
        .expect("test trace evidence must be complete before assertions");
    let mine: Vec<_> = snapshot
        .events()
        .iter()
        .filter(|event| {
            event
                .fields
                .get("session")
                .is_some_and(|value| value == &session.id)
        })
        .collect();

    let started_event = mine
        .iter()
        .find(|event| {
            event.fields.get("message").map(String::as_str) == Some("attachment upload started")
        })
        .expect("a begin must be recorded");
    assert!(started_event.fields.contains_key("transfer"));
    assert!(started_event.fields.contains_key("channel"));
    assert_eq!(
        started_event
            .fields
            .get("declared_bytes")
            .map(String::as_str),
        Some(secret.len().to_string()).as_deref()
    );

    let published = mine
        .iter()
        .find(|event| {
            event.fields.get("message").map(String::as_str) == Some("attachment upload published")
        })
        .expect("a publish must be recorded");
    assert_eq!(
        published.fields.get("bytes").map(String::as_str),
        Some(secret.len().to_string()).as_deref()
    );
    assert!(published.fields.contains_key("path"));
    assert!(published.fields.contains_key("transfer"));
    assert_eq!(
        published.fields.get("channel").map(String::as_str),
        Some("3")
    );

    let failed = mine
        .iter()
        .find(|event| {
            event.fields.get("message").map(String::as_str)
                == Some("attachment upload failed at commit")
        })
        .expect("a commit failure must be recorded");
    assert_eq!(
        failed.fields.get("received_bytes").map(String::as_str),
        Some(short.len().to_string()).as_deref()
    );
    assert!(failed.fields.contains_key("reason"));
    assert!(failed.fields.contains_key("transfer"));
    assert_eq!(failed.fields.get("channel").map(String::as_str), Some("4"));

    let aborted = mine
        .iter()
        .find(|event| {
            event.fields.get("message").map(String::as_str) == Some("attachment upload aborted")
        })
        .expect("an abort must be recorded");
    assert!(aborted.fields.contains_key("transfer"));
    assert!(aborted.fields.contains_key("reason"));
    for (field, expected) in [
        ("channel", "5"),
        ("received_bytes", "0"),
        ("declared_bytes", "4"),
    ] {
        assert_eq!(
            aborted.fields.get(field).map(String::as_str),
            Some(expected),
            "the abort's {field}"
        );
    }

    // Never contents: the bytes themselves must appear in no field of any
    // event, neither as text nor as the numbers a `?bytes` field prints.
    for content in [&secret, &short, &excess] {
        let text = String::from_utf8_lossy(content).into_owned();
        let numbers = format!("{content:?}");
        for event in snapshot.events() {
            for (field, value) in event.fields.iter().chain(&event.span_fields) {
                assert!(
                    !value.contains(&text) && !value.contains(&numbers),
                    "event {:?} leaked upload content in field {field}",
                    event.fields.get("message")
                );
            }
        }
    }
}

/// A state directory whose path is not valid UTF-8 is refused before a
/// supervisor starts on it, so no attachment can ever be asked to report a
/// path this protocol cannot represent.
///
/// `UploadCommitted::path` is the product of the whole upload path, and
/// the protocol has no representation for a non-UTF-8 one; reporting a
/// lossily-converted path would be worse than failing, because the client
/// would insert a path that merely RESEMBLES the real file. This pins
/// where that is actually decided: supervisor startup refuses such a state
/// directory (R-039HR; the launch spec,
/// the sockets and the uploads all live under it), so no session on it can
/// exist to upload into. The upload path keeps its own check as defence in
/// depth — see `stage_upload` — and this test is what records that the
/// check is unreachable through a real supervisor rather than merely
/// untested.
#[farhelm_testtrace::test]
async fn a_non_utf8_state_directory_is_refused_before_a_supervisor_starts() {
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::DirBuilderExt;

    let parent = farhelm_teststate::tempdir().expect("tempdir");
    // One invalid byte is enough, and keeps the rest of the path ordinary.
    let mut raw = parent.path().as_os_str().to_os_string().into_vec();
    raw.extend_from_slice(b"/state-\xff");
    let state = std::path::PathBuf::from(std::ffi::OsString::from_vec(raw));
    // Keep the same private-directory premise as TestDir: the unusual bytes
    // are the subject, not a missing or shared directory.
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&state)
        .expect("non-UTF-8 state dir");

    let refused = match supervisor_on(&state).await {
        Err(error) => format!("{error:#}"),
        Ok(_) => panic!("a non-UTF-8 state dir must refuse to start a supervisor"),
    };
    assert!(
        refused.contains("not valid UTF-8") && refused.contains("state directory"),
        "the refusal must say what is wrong, got: {refused}"
    );
    assert!(
        attachment_names(&state, "any-session").is_empty(),
        "nothing may have been created for a supervisor that never started"
    );
}
