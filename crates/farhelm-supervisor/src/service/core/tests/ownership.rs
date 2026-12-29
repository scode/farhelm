//! Another process can hold the directory lock, or a supervisor in this
//! process can own the right to serve. Both must give the same advice.

use super::*;

/// The CLI must report an answering incumbent before opening its
/// database, even when there is no database a reader could open.
/// A second Supervisor in this process would share the first one's
/// claim, so hold the lock separately and answer the probe ourselves.
#[farhelm_testtrace::test]
async fn startup_refuses_an_answering_supervisor_before_opening_the_store() {
    // The refusal must stay on one line even when the path spans two.
    let dir = tempfile::Builder::new()
        .prefix("s\n")
        .tempdir()
        .expect("state dir");
    let _incumbent = hold_state_dir_lock(dir.path());
    let (accepted, holder) = stand_in_holder(dir.path(), |stream| {
        answer_claim_probe(stream, farhelm_proto::PROTOCOL_VERSION)
    });
    let startup = SupervisorStartup {
        agent_hooks: crate::agent_kind::AgentHooks::default(),
        agent_instructions: crate::agent_kind::AgentInstructions::default(),
        boot_id_file: None,
        session_start_path: None,
        without_scopes: false,
    };
    let claim = ClaimSlot::new();
    let result = Supervisor::new_for_startup_claiming(dir.path(), startup, Some(&claim)).await;
    end_stand_in_holder(holder).await;
    assert_eq!(accepted.load(std::sync::atomic::Ordering::SeqCst), 1);
    let Err(err) = result else {
        panic!("startup must refuse the second supervisor");
    };
    assert_already_running(&err, dir.path());
    assert!(err.to_string().contains("s\\n"), "{err}");
    assert!(
        !dir.path()
            .join("supervisor.db")
            .try_exists()
            .expect("check for a database")
    );
}

/// Both ways of losing the right to serve should give one actionable
/// line, without pointing the operator at a developer document.
fn assert_already_running(err: &anyhow::Error, state: &Path) {
    let message = err.to_string();
    assert!(message.contains("already running"), "{message}");
    assert!(message.contains("Farhelm app"), "{message}");
    assert!(!message.contains('\n'), "{message}");
    // Startup resolves symlinks, including any in the temporary directory.
    // The path itself can contain the word we exclude from the advice.
    let path = state
        .canonicalize()
        .expect("resolve the state directory")
        .to_string_lossy()
        .replace('\r', "\\r")
        .replace('\n', "\\n");
    assert!(message.contains(&path), "{message}");
    assert!(
        !message.replacen(&path, "", 1).contains("SPEC"),
        "{message}"
    );
}

/// Two supervisors in one process share the directory claim, so the
/// file lock alone cannot distinguish them. Once the first takes the
/// serving flag, the second must refuse to serve (R-S2AWK) and give
/// the same advice as a refused CLI start.
#[farhelm_testtrace::test]
async fn a_second_serve_on_the_same_state_dir_is_refused() {
    let state = StateDir::new();
    let first = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let second = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    assert!(
        first
            .ownership
            .as_ref()
            .expect("the first construction claims the dir")
            .begin_serving(),
        "nothing is serving yet"
    );
    let err = second
        .serve()
        .await
        .expect_err("a second serve must be refused");
    assert_already_running(&err, state.path());
}
