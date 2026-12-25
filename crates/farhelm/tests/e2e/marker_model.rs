//! Positive marker selection: an inner supervisor's own agents must be
//! reaped by its session's stop even when nested inside another tab.

use crate::harness::*;

use crate::terminal_tabs::{listed_tabs, wait_for_shell};

// ---------------------------------------------------------------------------
// The marker model (PLAN_M4.md item 2, positive selection)
// ---------------------------------------------------------------------------

/// A process of the agent that also carries some other tab's marker must
/// still be reaped by its own session's stop — and a genuine tab of that same
/// session must close through its own reap.
///
/// This is the dogfooding hole positive marking exists to close. A
/// supervisor started inside a tab inherits that tab's `FARHELM_TAB_ID` and
/// can hand it on to what it starts. Under the exclusion-based design that
/// came first, everything with a tab marker looked like a tab's process and
/// escaped stop entirely.
///
/// The decoy is what shows it. `launch_env` offers the agent an outer tab's
/// marker the way a supervisor inside a tab would, but the launch step
/// removes that marker (R-17VA6), so the agent and its daemon never carry
/// it and any selection would find them. Stop must not depend on that
/// removal. The decoy carries both markers, outside the agent's tree, where
/// only the selection by marker can reach it.
#[farhelm_testtrace::test]
async fn an_agent_wearing_an_ambient_tab_marker_and_its_own_tab_are_stopped() {
    // A plausible outer-tab id: minted-shaped, so it is the value a real
    // ambient marker would carry rather than something the parse would
    // reject for its shape alone.
    let ambient_tab = "0e5d9a11-0000-4000-8000-00000000abcd".to_string();
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_env: vec![("FARHELM_TAB_ID".to_string(), ambient_tab.clone())],
            ..scopeless_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().unwrap();
    let session = h
        .client
        .create_session(
            &work.path().to_string_lossy(),
            &fixture_cmd("fake-agent --script spawner-reparent"),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());

    let (_agent_chan, mut agent_seen, mut agent_rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    wait_for(&mut agent_rx, &mut agent_seen, "FAKE-AGENT READY", 20).await;
    let agent_pid = extract_pid(&agent_seen, "SELF-PID:");
    let agent_daemon = wait_for_pid_file(&work.path().join("reparented.pid"), 10).await;

    let tab = h.client.open_tab(&session.id).await.expect("open a tab");
    let (tab_chan, mut tab_seen, mut tab_rx) = h
        .client
        .attach_terminal_live(
            &session.id,
            80,
            24,
            TerminalSelector::Tab { id: tab.id.clone() },
            "tab-lease",
        )
        .await
        .expect("attach the tab");
    wait_for_shell(&h.client, tab_chan, &mut tab_rx, &mut tab_seen, "READY").await;

    assert_ne!(
        tab.id, ambient_tab,
        "test setup: the marker must be foreign"
    );
    let decoy = MarkedDecoy::spawn_agent_with_foreign_tab(&session.id, &ambient_tab);
    decoy
        .wait_until_marked(&[
            format!("FARHELM_SESSION_ID={}", session.id),
            format!("FARHELM_AGENT_ID={}", session.id),
            format!("FARHELM_TAB_ID={ambient_tab}"),
        ])
        .await;

    h.client.stop_session(&session.id).await.expect("stop");

    wait_until_pid_gone(decoy.pid(), 15).await;
    wait_until_pid_gone(agent_pid, 15).await;
    wait_until_pid_gone(agent_daemon, 15).await;
    assert!(listed_tabs(&h.client, &session.id).await.is_empty());
    assert_eq!(
        expect_detached(&mut tab_rx, 10).await.code,
        farhelm_proto::DetachCode::TabClosed,
    );
}

/// A daemon left behind by a session launched BEFORE either kind marker
/// existed — session-marked and nothing else — must still be reaped by
/// an unscoped Stop.
///
/// The legacy bucket is the third root set `SweepTarget::AgentOnly`
/// claims, and it exists because a purely agent-marker-keyed stop would
/// silently stop reaching such processes on every host that upgraded.
/// `MarkedDecoy` is exactly that shape: the session marker, no kind
/// marker, and outside every cgroup this session owns. Disable scopes
/// explicitly: a scoped Stop deliberately trusts its containment and
/// would leave this marker-only process alone.
#[farhelm_testtrace::test]
async fn a_session_marked_process_with_no_kind_marker_is_still_reaped_by_stop() {
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
            ..scopeless_seams()
        },
    )
    .await;
    let (session, _work) = basic_session(&h).await;
    let _cleanup = MarkerCleanupGuard::new(session.id.clone());
    assert_eq!(
        crate::session_lifecycle::launch_scope_of(&h, &session.id).await,
        None,
        "the legacy marker case must exercise the unscoped portable sweep"
    );

    let (_chan, mut seen, mut rx) = h
        .client
        .attach_live(&session.id, 80, 24)
        .await
        .expect("attach");
    wait_for(&mut rx, &mut seen, "FAKE-AGENT READY", 20).await;

    let legacy = MarkedDecoy::spawn(&session.id);
    let legacy_pid = legacy.pid();
    legacy
        .wait_until_marked(&[format!("FARHELM_SESSION_ID={}", session.id)])
        .await;
    h.client.stop_session(&session.id).await.expect("stop");
    wait_until_pid_gone(legacy_pid, 15).await;
}

/// The decoy must scrub inherited kind markers, and that scrub must be
/// provable on a marker-clean host.
///
/// The bug this pins: a test runner that itself lives inside a Farhelm
/// session carries `FARHELM_AGENT_ID` (or, from a tab, `FARHELM_TAB_ID`),
/// and a decoy inheriting either stops being the legacy shape the test
/// above depends on — the sweep reads the marker as "already claimed" and
/// correctly refuses the decoy, so the legacy cleanup assertion fails. That
/// failure only manifests on such a host, so a live-child check would pass
/// on clean CI even with the scrub deleted. Asserting the CONFIGURED
/// operations on the builder (`Command::get_envs`, where an `env_remove`
/// appears as a `None` value) makes a dropped scrub visible everywhere.
#[farhelm_testtrace::test]
fn the_marked_decoy_scrubs_inherited_kind_markers_from_its_child() {
    let command = MarkedDecoy::command("some-session");
    let envs: Vec<(std::ffi::OsString, Option<std::ffi::OsString>)> = command
        .get_envs()
        .map(|(key, value)| (key.to_os_string(), value.map(|v| v.to_os_string())))
        .collect();
    let entry = |key: &str, value: Option<&str>| {
        (
            std::ffi::OsString::from(key),
            value.map(std::ffi::OsString::from),
        )
    };
    assert!(
        envs.contains(&entry("FARHELM_SESSION_ID", Some("some-session"))),
        "the decoy must still carry the session marker it exists to wear"
    );
    assert!(
        envs.contains(&entry("FARHELM_AGENT_ID", None)),
        "the decoy must scrub an inherited agent kind marker"
    );
    assert!(
        envs.contains(&entry("FARHELM_TAB_ID", None)),
        "the decoy must scrub an inherited tab kind marker"
    );
}
