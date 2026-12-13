//! Where a supervisor listens in its state directory, and the dial to it.
//!
//! The supervisor binds this socket (`farhelm_supervisor::service`); two
//! other places dial it without being the supervisor: `farhelm internal
//! stdio`, the pipe a remote helm reaches a host's supervisor through, and the
//! helm's own dial of the machine it runs on. The helm may not link the
//! supervisor outside tests (R-8F135), so the name and the dial live here,
//! where both sides build on them.

use std::path::{Path, PathBuf};

use tokio::net::UnixStream;

/// The supervisor's unix socket path within a state dir.
///
/// The socket must stay a direct child of the state directory: an agent's
/// hook finds the state directory as this path's parent (`SessionEnv::hook_log`
/// in the `farhelm` crate, pinned by a test there) to locate the log file
/// delete later removes.
pub fn path(state_dir: &Path) -> PathBuf {
    state_dir.join("supervisor.sock")
}

/// Connect to a running supervisor's socket (used by `internal stdio` and by
/// the helm's dial of its own machine). Fails if no supervisor is
/// listening; this deliberately does not start one, because discovery-first
/// (R-TVFTQ) means an absent supervisor is the caller's decision to make,
/// not a side effect of dialing. When nothing listens, the error says so
/// and names the socket, and leaves what to do about it to the caller:
/// `internal stdio` adds how to start one by hand, while the helm's dial of
/// its own machine adds nothing, since the desktop app starts that machine's
/// supervisor when it opens (or a unit `farhelm helm setup` wrote does).
pub async fn connect(state_dir: &Path) -> anyhow::Result<UnixStream> {
    let path = path(state_dir);
    UnixStream::connect(&path).await.map_err(|e| {
        // `ConnectionRefused` (nothing is listening on the socket file)
        // and `NotFound` (no socket file at all) are the shapes a plain
        // "no supervisor here" takes at this layer. Naming that directly
        // is what turns a raw "Connection refused (os error 111)" into
        // something an operator can act on without knowing this is a
        // unix-domain-socket dial at all.
        //
        // Linux also answers `ConnectionRefused` for a path that EXISTS
        // but is not a socket, so a stale regular file squatting the name
        // lands in this branch too — and a started supervisor still fixes
        // it, because `Supervisor::serve` unlinks whatever it finds at the
        // socket path before binding. (A DIRECTORY there refuses
        // connections the same way and is not fixed by starting one; it is
        // a strange enough state that the bind error is the clearer place
        // to learn about it.) Other kinds — permission denied, a
        // non-directory component in the path — keep the generic context:
        // they need the raw error, not a claim that would not apply.
        let context = if matches!(
            e.kind(),
            std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
        ) {
            format!(
                "supervisor does not appear to be running (socket {} is not accepting \
                 connections)",
                path.display(),
            )
        } else {
            format!("connecting to supervisor socket {}", path.display())
        };
        anyhow::Error::new(e).context(context)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::net::UnixListener;

    /// Observe the connection error after the fixture has dropped its listener.
    ///
    /// A concurrent fork can briefly retain a copy of the listening
    /// descriptor until exec closes it. Keep successful probe streams
    /// short-lived and wait for the actual error; the caller separately
    /// checks its kind, so this helper must not accept a particular errno
    /// on the caller's behalf.
    async fn wait_for_connection_error(state_dir: &Path) -> anyhow::Error {
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            match connect(state_dir).await {
                Err(error) => return error,
                Ok(stream) => {
                    drop(stream);
                    assert!(
                        std::time::Instant::now() < deadline,
                        "a socket whose listener is gone kept accepting connections"
                    );
                    // sleep-ok: a forked child can retain the listener until exec; retry the actual connection failure inside the original bound.
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            }
        }
    }

    /// "No supervisor is running here" is the single most common way this
    /// dial fails, and the raw kernel text for it ("No such file or
    /// directory", "Connection refused (os error 111)") tells an operator
    /// nothing about unix sockets or this socket. Both shapes are pinned
    /// because they arise from genuinely different states — a host where a
    /// supervisor was never started, and one where it died and left its
    /// socket file behind — reaching this code as different `ErrorKind`s
    /// that a narrowed match could easily drop.
    ///
    /// The dial names no remedy: the helm's dial of its own machine must not
    /// tell a desktop user to start a supervisor by hand (the app starts it
    /// when it opens), and `internal stdio` adds the hand-start command for
    /// remote hosts itself (`crates/farhelm/tests/stdio_exit.rs` pins that).
    /// The io error must survive in the chain as well — the friendly
    /// context is an addition, not a replacement for the errno a bug report
    /// needs.
    #[farhelm_testtrace::test]
    async fn connect_names_the_socket_and_no_remedy_when_nothing_listens() {
        let dir = tempfile::tempdir().expect("state dir");
        let socket = path(dir.path());

        // Never started: no socket file at all (`NotFound`).
        let missing = connect(dir.path()).await.unwrap_err();
        // Died and left the file behind: `ConnectionRefused`. Neither std
        // nor tokio unlinks a bound unix socket on drop, which is what
        // makes this reproduce the stale-socket state exactly.
        let listener = UnixListener::bind(&socket).expect("bind");
        drop(listener);
        assert!(socket.exists(), "the stale socket file must remain");
        // Retried, briefly, because of a real race: a `fork` anywhere in
        // this process that lands between the `bind` above and its `drop`
        // gives the child a duplicate of the listening descriptor.
        // Close-on-exec closes it the instant that child execs, but until
        // then the socket still has a listener and `connect` legitimately
        // SUCCEEDS. The window is open in this crate's test binary too:
        // `files.rs` tests spawn processes (a `sh` that re-execs the test
        // binary, and the test binary itself), and under plain `cargo
        // test` they share this process with this test. The retry came
        // with the test from the supervisor's test binary, whose other
        // tests spawn processes constantly and where asserting on the
        // first answer failed the suite about one run in three, and it is
        // just as load-bearing here.
        // Bounded, so a genuine regression fails loudly instead of hanging.
        let refused = wait_for_connection_error(dir.path()).await;

        for (err, expected_kind) in [
            (missing, std::io::ErrorKind::NotFound),
            (refused, std::io::ErrorKind::ConnectionRefused),
        ] {
            let rendered = format!("{err:#}");
            assert!(
                rendered.contains(&socket.display().to_string()),
                "must name the socket it could not reach: {rendered}"
            );
            assert!(
                rendered.contains("supervisor does not appear to be running"),
                "must say no supervisor answers, not only name the path: {rendered}"
            );
            assert!(
                !rendered.contains("farhelm supervisor run"),
                "the dial names no remedy; its callers choose one: {rendered}"
            );
            let io = err
                .chain()
                .find_map(|cause| cause.downcast_ref::<std::io::Error>())
                .expect("the underlying io error must stay in the chain");
            assert_eq!(io.kind(), expected_kind);
        }
    }

    /// A failure that is NOT "nothing is listening" must keep the generic
    /// context and the raw error, because the "no supervisor" claim would be
    /// a wrong answer: no started supervisor fixes a path whose parent is a
    /// regular file, and saying none is running would send the operator down
    /// the wrong trail.
    ///
    /// A non-directory component is used rather than the more obvious
    /// "point at a directory" — Linux answers `ConnectionRefused` for ANY
    /// existing non-socket path, so a directory takes the "no supervisor"
    /// branch (deliberately, see `connect`) and would not exercise this one.
    #[farhelm_testtrace::test]
    async fn connect_keeps_the_generic_context_for_other_failures() {
        let dir = tempfile::tempdir().expect("state dir");
        let not_a_dir = dir.path().join("regular-file");
        std::fs::write(&not_a_dir, b"not a state dir").expect("write");

        let err = connect(&not_a_dir).await.unwrap_err();
        let rendered = format!("{err:#}");
        assert!(
            !rendered.contains("does not appear to be running"),
            "an unrelated dial failure must not claim no supervisor runs: {rendered}"
        );
        assert!(
            rendered.contains("connecting to supervisor socket")
                && rendered.contains(&not_a_dir.display().to_string()),
            "the generic context must still name the path: {rendered}"
        );
        let io = err
            .chain()
            .find_map(|cause| cause.downcast_ref::<std::io::Error>())
            .expect("the underlying io error must stay in the chain");
        assert_ne!(io.kind(), std::io::ErrorKind::ConnectionRefused);
    }
}
