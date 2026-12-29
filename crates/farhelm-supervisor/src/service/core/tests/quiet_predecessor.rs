//! A supervisor can stop answering before it releases its state directory.
//! Startup should wait for a quiet predecessor, with a way out if it never leaves.

use super::{Duration, StateDirOwnership, hold_state_dir_lock};

/// Reopening Farhelm right after quitting it must start, not refuse.
///
/// The quit supervisor has stopped answering but still holds the state
/// directory while it closes its output clients in order, and a
/// successor started in that window used to give up at once. Pinned:
/// a waiting claim that meets a held, unanswered lock keeps trying,
/// and takes the lock once the predecessor lets go. The predecessor releases only from inside `on_busy`, so the
/// test proves the claim really met contention instead of racing past
/// it, and needs no timing of its own.
#[farhelm_testtrace::test]
async fn a_waiting_claim_takes_the_state_dir_once_a_quiet_predecessor_lets_go() {
    let dir = tempfile::tempdir().expect("state dir");
    let predecessor = std::sync::Mutex::new(Some(hold_state_dir_lock(dir.path())));
    let busy = std::sync::atomic::AtomicUsize::new(0);
    let _claim =
        StateDirOwnership::claim_waiting_observed(dir.path(), Duration::from_secs(60), || {
            busy.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            predecessor.lock().unwrap().take();
        })
        .await
        .expect("the claim must not fail")
        .expect("the successor must own the directory once the predecessor released it");
    assert!(
        busy.load(std::sync::atomic::Ordering::SeqCst) >= 1,
        "the claim must have met the held lock before taking it"
    );
}

/// A predecessor that never releases the directory and never answers
/// must end the wait with a reason, not hang startup or start a
/// read-only supervisor that `serve` then refuses with a message
/// blaming a running supervisor that is not there. Pinned: the waiting
/// branch was taken (`on_busy` ran), and the error names the lock and
/// that a just-quit Farhelm may still be shutting down. The recovery
/// steps must fit in the desktop alert's stderr excerpt for a typical
/// path, including the warning against stopping the wrong process.
#[farhelm_testtrace::test]
async fn a_waiting_claim_gives_up_on_a_predecessor_that_never_lets_go() {
    let dir = tempfile::tempdir().expect("state dir");
    let _predecessor = hold_state_dir_lock(dir.path());
    let busy = std::sync::atomic::AtomicUsize::new(0);
    let error =
        StateDirOwnership::claim_waiting_observed(dir.path(), Duration::from_millis(200), || {
            busy.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        })
        .await
        .expect_err("a lock held past the wait must refuse startup");
    assert!(busy.load(std::sync::atomic::Ordering::SeqCst) >= 1);
    let message = format!("{error:#}");
    assert!(message.contains("supervisor.lock"), "{message}");
    assert!(message.contains("still shutting down"), "{message}");
    for step in [
        "farhelm uninstall",
        "ps -axww -o pid,command",
        "farhelm supervisor run",
        "don't stop anything",
        "stop the service",
        "“kill”",
        "after a minute",
        "kill -9",
        "Your sessions keep running.",
    ] {
        assert!(message.contains(step), "{message}");
    }
    assert!(
        message.contains(&format!("--state-dir {}", dir.path().display())),
        "{message}"
    );
    assert!(!message.contains("desktop-supervisor.json"), "{message}");
    // A long temporary directory on the test machine shouldn't change
    // what a user with an ordinary state directory would see.
    let typical = message.replace(
        dir.path().to_string_lossy().as_ref(),
        "/Users/example/.farhelm",
    );
    assert!(typical.len() < 1024, "{typical}");
}
