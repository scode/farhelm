//! A directly integrated agent's session in the supervisor: viewers
//! attached over the supervisor's own connection handling, the prompt
//! another agent delivers, and the status and `terminal_missing` a listing
//! reads, all with the session's runtime (`crate::direct_agent`) driving a
//! real agent host.
//!
//! Most tests run the small POSIX-sh ACP agent the runtime's own tests use
//! (`direct_agent::runtime::tests::SH_AGENT`), started through the test
//! host program, so these tests need no Antigravity and no `farhelm`
//! binary. The ordinary Linux Claude create test substitutes a shim that
//! records the adapter requests. The opt-in container test runs the
//! shipped shim and host with the pinned Claude SDK and CLI.

#[cfg(target_os = "linux")]
use super::failed_creates::ChildCheck;
use super::host_terminals::TakenOverFrom;
use super::*;
use crate::direct_agent::DirectAgentHandle;
use crate::direct_agent::runtime::tests::{
    Host, SH_AGENT, host, launch, resuming_agent, said, transcript_of, until,
};
use farhelm_proto::direct_agent::{DirectAgentInput, DirectAgentOutput, NoticeKind};
use farhelm_proto::io::parse_control;
use farhelm_proto::{DetachCode, FrameKind, TerminalSelector};

/// How long any wait in these tests may take before it fails. Generous,
/// because each step is a round trip through a forked host and a shell.
const WAIT: Duration = Duration::from_secs(30);

/// The helm sends the approved canonical spelling. Replacing that
/// folder with a link must not run login files at the new destination.
/// Once restored, an SDK refusal must leave only a failed intent. A
/// replay of that intent must not start the login shell again. A new
/// intent after installation must reach the host with the checked paths
/// and deliver the instructions once, when opening the query. Sending
/// them during readiness would disclose them even on a refused create.
#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
#[farhelm_testtrace::test]
async fn claude_create_refuses_before_recording_a_session() {
    let state = StateDir::new();
    let home = StateDir::new();
    let cwd = state.path().canonicalize().unwrap();
    let approved = cwd.join("approved");
    let moved = cwd.join("moved");
    std::fs::create_dir(&approved).unwrap();
    let shell = executable(
        &state,
        "login",
        r#"
        echo login >> calls
        unset BASH_ENV
        export PATH="$PWD"
        exec /bin/bash --noprofile --norc "$@"
    "#,
    );
    // The first output only proves Load arrived. Refuse Open after
    // recording it so the runtime's error wakes the test after both
    // files are complete. Leave the shim alive for Stop.
    let programs = RestartPrograms::running(
        &state,
        r#"
        IFS= read -r line || exit 1
        printf '%s\n' "$line" > "$0.load" || exit 1
        echo '{"v":4,"type":"loaded","version":"0.3.354"}'
        IFS= read -r line || exit 1
        printf '%s\n' "$line" > "$0.open" || exit 1
        echo '{"v":4,"type":"open_failed"}'
        /bin/cat > /dev/null
    "#,
    );
    let sup = Supervisor::new_with_seams(
        state.path(),
        programs.shim,
        SupervisorTimeouts::default(),
        SupervisorSeams {
            host_program: Some(programs.host),
            user_home: Some(home.path().into()),
            launch_shell: Some(shell.to_str().unwrap().into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let mut launch = direct_row("unused", 1).launch;
    let SessionLaunch::Agent {
        selection, start, ..
    } = &mut launch
    else {
        unreachable!()
    };
    selection.harness = farhelm_proto::LaunchHarness::ClaudeDirect;
    selection.workspace_trust = Some(true);
    *start = farhelm_proto::launch::claude_adapter_command(None).unwrap();
    launch.validate_new().unwrap();
    let inputs = || CreateInputs {
        setup_persistent_hooks: false,
        synthetic_prompt: false,
        prompt: Some("private prompt".into()),
        extra_instructions: Some("notify\nextra".into()),
        named_start: None,
        cwd: approved.to_str().unwrap(),
        github_checkout: None,
        launch: launch.clone(),
        title: None,
        cols: 80,
        rows: 24,
    };
    std::fs::rename(&approved, &moved).unwrap();
    std::os::unix::fs::symlink(&moved, &approved).unwrap();
    assert_eq!(approved.canonicalize().unwrap(), moved);
    let error = sup.create_session(inputs(), None).await.unwrap_err();
    assert!(error.to_string().contains("approved Claude"), "{error:#}");
    assert!(!moved.join("calls").try_exists().unwrap());
    std::fs::remove_file(&approved).unwrap();
    std::fs::rename(&moved, &approved).unwrap();
    assert_eq!(approved.canonicalize().unwrap(), approved);
    executable(
        &state,
        "approved/node",
        r#"
        test "$1" = -- && test -f "$2" || exit 1
        /bin/cat > request
        echo '{"v":4,"type":"unavailable","reason":"sdk"}'
    "#,
    );
    for _ in 0..2 {
        let error = sup
            .create_session(inputs(), Some(create_claim("sdk")))
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("Install Claude Agent SDK"),
            "{error:#}"
        );
        assert_eq!(
            std::fs::read_to_string(approved.join("calls")).unwrap(),
            "login\n"
        );
        let record = sup.store.reservation("sdk").await.unwrap().unwrap();
        assert!(matches!(
            record.outcome,
            crate::store::ReservationOutcome::Failed { .. }
        ));
        assert!(
            sup.store
                .session(&record.session_id)
                .await
                .unwrap()
                .is_none()
        );
        assert!(sup.sessions.lock().await.is_empty());
    }
    let probe: serde_json::Value =
        serde_json::from_slice(&std::fs::read(approved.join("request")).unwrap()).unwrap();
    assert_eq!(
        probe,
        serde_json::json!({"v":4,"op":"probe","cwd":approved,"home":home.path()})
    );

    executable(
        &state,
        "approved/node",
        r#"
        test "$1" = -- && test -f "$2" || exit 1
        /bin/cat > /dev/null
        echo '{"v":4,"type":"ready","node":"20.0.0","root":"/checked-sdk","cli":"/cli","cliVersion":"2.1.354","version":"0.3.354"}'
    "#,
    );
    let created = sup
        .create_session(inputs(), Some(create_claim("installed")))
        .await
        .unwrap();
    let runtime = published_runtime(&sup, &created.id).await;
    until(&runtime, "the shim's refusal after Open", |status| {
        matches!(status.session_status(), SessionStatus::Error { .. })
    })
    .await;
    let spec = std::fs::read(crate::launch::spec_path_for_launch(
        state.path(),
        &created.id,
        0,
    ));
    runtime.close();
    sup.end_agent_host(runtime.socket(), &created.id)
        .await
        .unwrap();
    let load: serde_json::Value =
        serde_json::from_slice(&std::fs::read(state.path().join("fake-farhelm.load")).unwrap())
            .unwrap();
    assert_eq!(
        load,
        serde_json::json!({"v":4,"op":"load","cwd":approved,"root":"/checked-sdk"})
    );
    let open: serde_json::Value =
        serde_json::from_slice(&std::fs::read(state.path().join("fake-farhelm.open")).unwrap())
            .unwrap();
    assert_eq!(open["v"], 4);
    assert_eq!(open["op"], "open");
    assert_eq!(
        open["append"],
        format!(
            "{}\n\nnotify\nextra",
            crate::agent_kind::INSTRUCTIONS_POINTER
        )
    );
    let spec: crate::launch::LaunchSpec = serde_json::from_slice(&spec.unwrap()).unwrap();
    let asset = cwd.join("integrations/claude/claude-v4.mjs");
    assert_eq!(spec.argv, ["node", "--", asset.to_str().unwrap()]);

    // Check the literal stored JSON. The host-specific path must never
    // replace the placeholder, even if a reader could normalize it.
    let saved: String = rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .query_row(
            "SELECT session_launch FROM sessions WHERE id = ?1",
            [&created.id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&saved).unwrap(),
        serde_json::to_value(launch).unwrap()
    );
}

/// A checkout has no usable path until allocation. Check that even a
/// recovered create runs the wrapper in the folder it actually acquired,
/// exactly once across replay. Keep all probe output outside that folder
/// so the fixture doesn't itself make the clone destination nonempty.
#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
#[farhelm_testtrace::test]
async fn claude_checkout_checks_the_allocated_folder_before_preparation() {
    use crate::service::status::entry_info;
    use farhelm_proto::DeleteGuard;

    for (boundary, replaced, ready) in [
        (None, false, true),
        (Some(CreateStage::AfterRecord), false, true),
        (Some(CreateStage::AfterCheckoutAllocation), false, true),
        (Some(CreateStage::AfterCheckoutAllocation), false, false),
        (Some(CreateStage::AfterCheckoutAllocation), true, false),
    ] {
        let state = StateDir::new();
        let root = state.path().join("checkouts");
        std::fs::create_dir(&root).unwrap();
        let checkout = checkout_fixture(&root);
        let folder = PathBuf::from(&checkout.preview.cwd);
        let calls = state.path().join("calls");
        let login = executable(
            &state,
            "login",
            r#"
            unset FLAG BASH_ENV
            export PATH="${0%/*}"
            printf '%s\n' "$PWD" >> "$PATH/calls"
            exec /bin/bash --noprofile --norc "$@"
        "#,
        );
        executable(&state, "bash", r#"exec /bin/bash --noprofile --norc "$@""#);
        executable(
            &state,
            "node",
            r#"
            test "$FLAG" = checked && test "$1" = -- && test -f "$2" || exit 1
            /bin/cat > "${0%/*}/request"
            if test -f "${0%/*}/installed"; then
                echo '{"v":4,"type":"ready","node":"20.0.0","root":"/global","cli":"/cli","cliVersion":"2.1.354","version":"0.3.354"}'
            else
                echo '{"v":4,"type":"unavailable","reason":"sdk"}'
            fi
        "#,
        );
        if ready {
            std::fs::write(state.path().join("installed"), "").unwrap();
        }
        let programs = RestartPrograms::running(
            &state,
            r#"
            IFS= read -r line || exit 1
            printf '%s\n' "$line" > "$0.load"
            echo '{"v":4,"type":"loaded","version":"0.3.354"}'
            IFS= read -r line || exit 1
            echo '{"v":4,"type":"open_failed"}'
            /bin/cat > /dev/null
        "#,
        );
        let fired = std::sync::atomic::AtomicBool::new(false);
        let sup = Supervisor::new_with_seams(
            state.path(),
            programs.shim,
            SupervisorTimeouts::default(),
            SupervisorSeams {
                host_program: Some(programs.host),
                user_home: Some(state.path().into()),
                launch_shell: Some(login.to_str().unwrap().into()),
                faults: FaultHooks {
                    create_crash: Some(Arc::new(move |stage| {
                        if Some(stage) == boundary
                            && !fired.swap(true, std::sync::atomic::Ordering::SeqCst)
                        {
                            anyhow::bail!("interrupt before readiness");
                        }
                        Ok(())
                    })),
                    ..Default::default()
                },
                ..scopeless_seams()
            },
        )
        .await
        .unwrap();
        let mut launch = direct_row("unused", 1).launch;
        let SessionLaunch::Agent {
            selection, start, ..
        } = &mut launch
        else {
            unreachable!()
        };
        selection.harness = farhelm_proto::LaunchHarness::ClaudeDirect;
        selection.workspace_trust = Some(true);
        selection.wrapper_prefix = Some(vec!["FLAG=checked".into()]);
        *start = farhelm_proto::launch::claude_adapter_command(selection.wrapper_prefix.as_deref())
            .unwrap();
        launch.validate_new().unwrap();
        let key = "checkout-sdk";
        let claim = IntentClaim {
            intent_key: key.into(),
            fingerprint: create_fingerprint(Some(&checkout), "", &launch, None, None),
            dedup_scope: DedupScope::SessionLifetime,
        };
        assert!(!folder.try_exists().unwrap());
        let first = sup
            .create_session(
                CreateInputs {
                    extra_instructions: None,
                    setup_persistent_hooks: false,
                    synthetic_prompt: false,
                    prompt: None,
                    named_start: None,
                    cwd: "",
                    github_checkout: Some(checkout.clone()),
                    launch,
                    title: None,
                    cols: 80,
                    rows: 24,
                },
                Some(claim),
            )
            .await;
        let record = sup.store.reservation(key).await.unwrap().unwrap();
        let id = &record.session_id;
        let retry =
            || sup.reconcile_github_checkout(key.into(), &checkout.client_identity, 80, 24, false);
        // Stop on either side of mkdir. A retry must recheck ownership
        // even if the saved canonical spelling still matches.
        let result = if let Some(stage) = boundary {
            let error = first.unwrap_err();
            assert!(error.is::<SimulatedCrash>(), "{error:#}");
            assert_eq!(record.outcome, ReservationOutcome::Pending);
            assert_eq!(
                folder.is_dir(),
                stage == CreateStage::AfterCheckoutAllocation
            );
            assert!(!calls.try_exists().unwrap());
            if replaced {
                std::fs::rename(&folder, root.join("saved")).unwrap();
                std::fs::create_dir(&folder).unwrap();
            }
            retry().await.map(Option::unwrap)
        } else {
            first
        };
        if ready {
            let info = result.unwrap();
            assert_eq!(&info.id, id);
            let replay = retry().await.unwrap().unwrap();
            assert_eq!(replay.id, info.id);
            // Either reply can reach the helm after a later Restart.
            // Both must name the launch even before a mode report.
            let generation = sup.store.session(id).await.unwrap().unwrap().generation;
            for reply in [&info, &replay] {
                assert_eq!(
                    reply.launch_order,
                    farhelm_proto::LaunchOrder::Known(generation)
                );
                assert_eq!(
                    reply.permission_summary.unwrap().listed_generation,
                    Some(generation)
                );
            }
            let runtime = published_runtime(&sup, id).await;
            until(&runtime, "Open refusal after Load", |status| {
                matches!(status.session_status(), SessionStatus::Error { .. })
            })
            .await;
            runtime.close();
            sup.end_agent_host(runtime.socket(), id).await.unwrap();
            let row = sup.store.session(id).await.unwrap().unwrap();
            let spec: crate::launch::LaunchSpec = serde_json::from_slice(
                &std::fs::read(crate::launch::spec_path_for_launch(
                    state.path(),
                    id,
                    row.generation,
                ))
                .unwrap(),
            )
            .unwrap();
            assert_eq!(spec.preparation.unwrap().cwd, checkout.preview.cwd);
            let asset = state
                .path()
                .canonicalize()
                .unwrap()
                .join("integrations/claude/claude-v4.mjs");
            assert_eq!(
                spec.argv,
                [
                    "bash",
                    "-c",
                    &format!(
                        "FLAG=checked 'node' '--' {}",
                        farhelm_proto::text::shell_quote(asset.to_str().unwrap())
                    )
                ]
            );
            let load: serde_json::Value = serde_json::from_slice(
                &std::fs::read(state.path().join("fake-farhelm.load")).unwrap(),
            )
            .unwrap();
            assert_eq!(
                load,
                serde_json::json!({"v":4,"op":"load","cwd":folder,"root":"/global"})
            );
        } else {
            let error = result.unwrap_err();
            assert!(retry().await.is_err());
            assert!(sup.store.origin_working_copy(id).await.unwrap().is_some());
            let shown = entry_info(&sup.sessions.lock().await[id]);
            assert!(matches!(shown.status, SessionStatus::Error { .. }));
            assert!(folder.read_dir().unwrap().next().is_none());
            if replaced {
                assert!(!calls.try_exists().unwrap(), "{error:#}");
                continue;
            }
            assert!(
                format!("{error:#}").contains("Install Claude Agent SDK"),
                "{error:#}"
            );
            // An SDK refusal must leave a usable deletion handle, even
            // though the session never had an agent host.
            let reply = super::host_terminals::control_reply(
                &sup,
                ControlMsg::DeleteSession {
                    expected_agent_instance: None,
                    force_damaged_records: false,
                    req_id: 2,
                    session_id: id.clone(),
                    guard: DeleteGuard::for_session(&shown),
                    refuse_if_agent_request_in_flight: false,
                    bulk_replace: false,
                },
            )
            .await;
            assert!(
                matches!(reply, ControlMsg::SessionDeleted { .. }),
                "{reply:?}"
            );
            assert!(!folder.try_exists().unwrap());
        }
        assert_eq!(
            std::fs::read_to_string(calls).unwrap(),
            format!("{}\n", folder.display())
        );
        let probe: serde_json::Value =
            serde_json::from_slice(&std::fs::read(state.path().join("request")).unwrap()).unwrap();
        assert_eq!(
            probe,
            serde_json::json!({"v":4,"op":"probe","cwd":folder,"home":state.path()})
        );
    }
}

/// The wrapper must see exactly the adapter the session will run. Use
/// a private Node stand-in so a missing substitution, a changed prefix
/// or a collision on disk can't accidentally pass via an installed SDK.
/// The checked file and both protocol handshakes must agree on v4 even
/// when a surviving v1 session has already published its own adapter.
/// Login files can advertise a terminal again. The probe must clear that
/// setting before running the command, just as the launch shim does.
///
/// Run all of it in the user's home folder. The launcher falls back to
/// home, so refusing it there broke a first launch (found in v0.49.0-rc.7).
/// The adapter must be told which folder is home, since a wrapper can set
/// `HOME` to another one.
#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "macos", target_arch = "aarch64")
))]
#[farhelm_testtrace::test]
async fn claude_readiness_binds_the_wrapped_command() {
    use crate::direct_agent::checkpoint::tests::fixture_plan;
    use crate::direct_agent::driver::LaunchPlan;
    use tokio::time::Instant;

    let state = StateDir::new();
    let other = StateDir::new();
    let shell = executable(
        &state,
        "login",
        r#"
        echo login >> calls
        unset FLAG BASH_ENV
        export TERM=xterm COLORTERM=truecolor
        export PATH="$PWD"
        exec /bin/bash --noprofile --norc "$@"
    "#,
    );
    executable(&state, "bash", r#"exec /bin/bash --noprofile --norc "$@""#);
    executable(
        &state,
        "node",
        r#"
        # Bash can set an unexported TERM even when the child inherited none.
        /usr/bin/printenv TERM >/dev/null && exit 1
        /usr/bin/printenv COLORTERM >/dev/null && exit 1
        test "$#" = 2 && test "$1" = -- && test -f "$2" || exit 1
        printf '%s\n%s\n' "$FLAG" "$2" > seen
        /bin/cat > request
        echo '{"v":4,"type":"ready","node":"20.0.0","root":"/global","cli":"/cli","cliVersion":"2.1.354","version":"0.3.354"}'
    "#,
    );
    let sup = Supervisor::new_with_seams(
        state.path(),
        state.path().join("farhelm"),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            user_home: Some(state.path().into()),
            launch_shell: Some(shell.to_str().unwrap().into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let cwd = state.path().canonicalize().unwrap();
    let plan = LaunchPlan {
        cwd: cwd.to_str().unwrap().into(),
        conversation: None,
        ..fixture_plan()
    };
    let deadline = || Instant::now() + WAIT;
    let calls = cwd.join("calls");
    let prefix = ["FLAG='raw $value'".to_string()];
    let plain = ["node", "--", "{claude_adapter}"]
        .map(String::from)
        .to_vec();
    let wrapped = [prefix.to_vec(), plain.clone()].concat();
    let mut wrong = wrapped.clone();
    wrong[0] = "FLAG=other".into();
    let mut literal = wrapped.clone();
    literal[3] = "/other.mjs".into();
    let mut extra = wrapped.clone();
    extra.push("--extra".into());
    let authorized = Some(prefix.as_slice());
    let reserved = ["{claude_adapter}".to_string()];
    let ambiguous = [reserved.to_vec(), plain.clone()].concat();
    // The supervisor resolves its state folder, and /tmp is a link on macOS.
    let asset = cwd.join("integrations/claude/claude-v4.mjs");

    // Use a valid command throughout. Even an alias still pointing at
    // the project would give the shell a path that could be redirected.
    let alias = other.path().join("project");
    std::os::unix::fs::symlink(&cwd, &alias).unwrap();
    assert_eq!(alias.canonicalize().unwrap(), cwd);
    for (path, trust, reason) in [
        (cwd.as_path(), None, "couldn't verify folder trust"),
        (cwd.as_path(), Some(false), "requires folder trust"),
        (alias.as_path(), Some(true), "approved Claude"),
    ] {
        let mut refused = plan.clone();
        refused.cwd = path.to_str().unwrap().into();
        let error = sup
            .prepare_claude(&refused, trust, authorized, wrapped.clone(), deadline())
            .await
            .expect_err("folder must be refused before shell startup");
        assert!(error.contains(reason), "{error}");
        assert!(!asset.try_exists().unwrap());
        assert!(!path.join("calls").try_exists().unwrap());
    }
    for (wrapper, bad) in [
        (authorized, wrong),
        (authorized, literal),
        (authorized, extra),
        (authorized, plain.clone()),
        (None, wrapped.clone()),
        (Some(reserved.as_slice()), ambiguous),
    ] {
        assert!(
            sup.prepare_claude(&plan, Some(true), wrapper, bad, deadline())
                .await
                .is_err()
        );
        assert!(!asset.try_exists().unwrap());
        assert!(!calls.try_exists().unwrap());
    }
    let old = asset.with_file_name("claude-v1.mjs");
    crate::ensure_private_dir(old.parent().unwrap())
        .await
        .unwrap();
    std::fs::write(&old, b"previous adapter").unwrap();
    for (wrapper, argv, flag) in [
        (authorized, wrapped, "raw $value"),
        (None, plain.clone(), ""),
    ] {
        let (filled, found) = sup
            .prepare_claude(&plan, Some(true), wrapper, argv.clone(), deadline())
            .await
            .unwrap();
        let blob = crate::service::core::direct_agents::run_initial_checkpoint(
            AgentKind::ClaudeDirect,
            Some(found),
            plan.clone(),
            Vec::new(),
        )
        .expect("the probed Claude installation");
        crate::direct_agent::claude::tests::check_probed_start(&blob, "/global", "/cli");
        assert_eq!(filled[..filled.len() - 1], argv[..argv.len() - 1]);
        assert_eq!(filled.last().unwrap(), asset.to_str().unwrap());
        assert_eq!(
            std::fs::read(&asset).unwrap(),
            crate::pi_extension::CLAUDE_ADAPTER_V4.source
        );
        assert_eq!(
            std::fs::read_to_string(cwd.join("seen")).unwrap(),
            format!("{flag}\n{}\n", asset.display())
        );
        let request: serde_json::Value =
            serde_json::from_slice(&std::fs::read(cwd.join("request")).unwrap()).unwrap();
        assert_eq!(
            request,
            serde_json::json!({"v":4,"op":"probe","cwd":plan.cwd,"home":state.path()})
        );
    }
    // Unlike a missing optional reporter, an unusable adapter must
    // prevent even the login shell from starting.
    std::fs::write(&asset, "other").unwrap();
    assert!(
        sup.prepare_claude(&plan, Some(true), None, plain, deadline())
            .await
            .is_err()
    );
    assert_eq!(std::fs::read_to_string(calls).unwrap(), "login\nlogin\n");
    assert_eq!(std::fs::read_to_string(asset).unwrap(), "other");
    assert_eq!(std::fs::read(old).unwrap(), b"previous adapter");
}

/// A supervisor whose session `s1` is an Antigravity (Farhelm) session driven
/// by a runtime adopting a fresh agent host, idle after its initial prompt
/// (`hello`) was answered. The host and the runtime are returned so the
/// test keeps the host alive and can watch the runtime.
async fn direct_fixture() -> (StateDir, Arc<Supervisor>, DirectAgentHandle, Host) {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams::default(),
    )
    .await
    .expect("supervisor");
    let host = host(SH_AGENT, launch(Some("hello"))).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the initial prompt's answer", |status| {
        status.session_status() == SessionStatus::Idle
    })
    .await;
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.snapshot.kind = AgentKind::AntigravityAcp;
    entry.info.agent_kind = AgentKind::AntigravityAcp;
    entry.direct = Some(handle.clone());
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::new(entry));
    (state, sup, handle, host)
}

/// A viewer connected the way the helm is, over the supervisor's own
/// connection handler, decoding each direct-agent channel's messages.
pub(super) struct DirectPeer {
    reader: farhelm_proto::io::FrameReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>,
    writer: farhelm_proto::io::FrameWriter<tokio::io::WriteHalf<tokio::io::DuplexStream>>,
    server: tokio::task::JoinHandle<anyhow::Result<()>>,
    /// Every message each channel received, in order.
    received: HashMap<u32, Vec<DirectAgentOutput>>,
    /// How many messages each channel had received when its
    /// `ReplayComplete` arrived.
    replayed: HashMap<u32, usize>,
    detached: HashMap<u32, DetachCode>,
    // A closed stream and a Restart both send Other. Only the reason tells
    // the viewer which one took its attachment.
    detach_reasons: HashMap<u32, String>,
    replies: HashMap<u64, ControlMsg>,
}

impl Drop for DirectPeer {
    fn drop(&mut self) {
        self.server.abort();
    }
}

impl DirectPeer {
    /// Connect to `sup` and complete the handshake.
    async fn connect(sup: &Arc<Supervisor>) -> DirectPeer {
        let (client_side, server_side) = tokio::io::duplex(1 << 20);
        let server = tokio::spawn(crate::service::connection::handle_connection(
            Arc::clone(sup),
            server_side,
        ));
        let (read_half, write_half) = tokio::io::split(client_side);
        let mut peer = DirectPeer {
            reader: farhelm_proto::io::FrameReader::new(read_half),
            writer: farhelm_proto::io::FrameWriter::new(write_half),
            server,
            received: HashMap::new(),
            replayed: HashMap::new(),
            detached: HashMap::new(),
            detach_reasons: HashMap::new(),
            replies: HashMap::new(),
        };
        tokio::time::timeout(
            WAIT,
            farhelm_proto::io::handshake(&mut peer.reader, &mut peer.writer, "helm"),
        )
        .await
        .expect("the supervisor answers the handshake")
        .expect("handshake");
        peer
    }

    /// Attach `s1`'s agent as a direct-agent stream on `channel`, and
    /// return the reply.
    async fn attach(&mut self, req_id: u64, channel: u32) -> ControlMsg {
        self.attach_session(req_id, "s1", channel).await
    }

    /// Attach `session`'s agent as a direct-agent stream on `channel`, and
    /// return the reply.
    async fn attach_session(&mut self, req_id: u64, session: &str, channel: u32) -> ControlMsg {
        self.attach_leased(req_id, session, channel, "viewer").await
    }

    /// [`Self::attach_session`] under a lease the test names: another lease
    /// than the holder's takes the agent over.
    async fn attach_leased(
        &mut self,
        req_id: u64,
        session: &str,
        channel: u32,
        lease: &str,
    ) -> ControlMsg {
        self.writer
            .write_control(&ControlMsg::Attach {
                req_id,
                session_id: session.to_string(),
                channel,
                cols: 80,
                rows: 24,
                terminal: TerminalSelector::default(),
                lease: lease.to_string(),
                if_unowned: false,
                stream: farhelm_proto::StreamKind::DirectAgent,
            })
            .await
            .expect("write the attach");
        self.until("the attach's reply", |peer| {
            peer.replies.contains_key(&req_id)
        })
        .await;
        self.replies.remove(&req_id).expect("the reply")
    }

    /// A round trip on this connection. The connection routes data frames
    /// inline, in the order they arrive, so the reply to a request sent after
    /// one shows that it was delivered or dropped.
    async fn round_trip(&mut self, req_id: u64) {
        self.writer
            .write_control(&ControlMsg::ListSessions { req_id })
            .await
            .expect("write the round trip's request");
        self.until("the round trip's reply", |peer| {
            peer.replies.contains_key(&req_id)
        })
        .await;
        self.replies.remove(&req_id);
    }

    /// Send one input message, encoded as the composer encodes it.
    async fn input(&mut self, channel: u32, input: &DirectAgentInput) {
        let bytes = input.encode().expect("a valid input message");
        self.raw(channel, bytes).await;
    }

    /// Send one data frame as it is.
    async fn raw(&mut self, channel: u32, bytes: Vec<u8>) {
        self.writer
            .write_frame(&Frame::data(channel, bytes))
            .await
            .expect("write input");
    }

    /// Read and file one frame.
    async fn read_one(&mut self) {
        let frame = self
            .reader
            .read_frame()
            .await
            .expect("read a frame")
            .expect("the connection stays open");
        match frame.kind {
            FrameKind::Data => {
                let message =
                    DirectAgentOutput::decode(&frame.body).expect("a valid direct-agent message");
                self.received
                    .entry(frame.channel)
                    .or_default()
                    .push(message);
            }
            FrameKind::Control => match parse_control(&frame).expect("a control frame") {
                ControlMsg::ReplayComplete { channel } => {
                    let count = self.received.get(&channel).map_or(0, Vec::len);
                    self.replayed.insert(channel, count);
                }
                ControlMsg::Detached {
                    channel,
                    code,
                    reason,
                } => {
                    self.detach_reasons.insert(channel, reason);
                    self.detached.insert(channel, code);
                }
                ControlMsg::SessionsChanged => {}
                reply => {
                    let req_id = reply.reply_req_id().expect("a reply to a request");
                    self.replies.insert(req_id, reply);
                }
            },
        }
    }

    /// Read frames until `done` holds; fails after [`WAIT`].
    async fn until(&mut self, what: &str, done: impl Fn(&DirectPeer) -> bool) {
        let reached = tokio::time::timeout(WAIT, async {
            while !done(self) {
                self.read_one().await;
            }
        })
        .await;
        assert!(
            reached.is_ok(),
            "{what} did not happen; received {:?}, detached {:?}",
            self.received,
            self.detached
        );
    }

    /// Everything `channel` received.
    fn on(&self, channel: u32) -> &[DirectAgentOutput] {
        self.received.get(&channel).map_or(&[], Vec::as_slice)
    }
}

/// Why: this is the path every viewer of a direct agent takes: the attach
/// is served by the session's runtime rather than a terminal, and what the
/// viewer does reaches the agent through the attachment's input side.
///
/// An attach naming the direct-agent stream gets `Attached`, then a
/// snapshot with the launch prompt, its supervisor-assigned ID and the
/// reply (`echo 2`), then the prompt record and `ReplayComplete`. A
/// second prompt gets its own live save notice and reply. A
/// permission request arrives live, and answering it with one of its
/// options reaches the agent, whose reply names the option chosen.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_viewer_attaches_a_direct_agent_and_drives_it() {
    let (_state, sup, _handle, _host) = direct_fixture().await;
    let mut peer = DirectPeer::connect(&sup).await;

    let attached = peer.attach(1, 2).await;
    assert!(
        matches!(
            attached,
            ControlMsg::Attached {
                channel: 2,
                stream: farhelm_proto::StreamKind::DirectAgent,
                ..
            }
        ),
        "{attached:?}"
    );
    peer.until("the catch-up", |peer| peer.replayed.contains_key(&2))
        .await;
    assert_eq!(
        peer.replayed[&2], 2,
        "the snapshot and its prompt record precede ReplayComplete"
    );
    let transcript = transcript_of(&peer.on(2)[0]);
    assert!(transcript.iter().any(|event| matches!(
        event,
        DirectAgentOutput::UserPrompt { text, prompt_id: Some(id), .. }
            if text == "hello" && !id.is_empty()
    )));
    assert!(said(&transcript).contains("echo 2"));
    assert!(matches!(&peer.on(2)[1],
        DirectAgentOutput::Prompts { record, accepted: 1, last: true, .. }
        if record.len() == 1 && record[0].saved && record[0].read
            && transcript.iter().any(|event| matches!(event,
                DirectAgentOutput::UserPrompt { prompt_id: Some(id), .. }
                    if id == &record[0].prompt_id))));

    peer.input(
        2,
        &DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "again".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        },
    )
    .await;
    peer.until("the prompt's reply", |peer| {
        said(peer.on(2)).contains("echo 3")
            && peer.on(2).iter().any(|event| {
                matches!(event,
                DirectAgentOutput::PromptsSaved { prompt_ids, accepted: 2 }
                    if prompt_ids.as_slice() == ["prompt-1"])
            })
    })
    .await;
    assert!(peer.on(2).iter().any(|event| matches!(
        event,
        DirectAgentOutput::UserPrompt { text, prompt_id: Some(id), .. }
            if text == "again" && id == "prompt-1"
    )));

    peer.input(
        2,
        &DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "ask".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-2".to_string(),
        },
    )
    .await;
    peer.until("the permission request", |peer| {
        peer.on(2)
            .iter()
            .any(|event| matches!(event, DirectAgentOutput::PermissionRequested(_)))
    })
    .await;
    let (request_id, option_id) = peer
        .on(2)
        .iter()
        .find_map(|event| match event {
            DirectAgentOutput::PermissionRequested(request) => {
                Some((request.request_id.clone(), request.options[0].id.clone()))
            }
            _ => None,
        })
        .expect("the request");
    peer.input(
        2,
        &DirectAgentInput::RespondPermission {
            request_id,
            option_id,
        },
    )
    .await;
    peer.until("the answer's effect", |peer| {
        said(peer.on(2)).contains("chose yes")
    })
    .await;
    assert!(peer.detached.is_empty(), "{:?}", peer.detached);
}

/// A redial can leave the old connection delivering input while the new
/// one waits for room to reply. Both the send and the take-back must be
/// in the new snapshot. A later live update is too late for the viewer
/// deciding which messages to give back on reconnect (R-ZE9PQ).
/// If the runtime refuses the attach, the old viewer can still send.
#[farhelm_testtrace::test]
async fn a_reattach_sees_input_accepted_while_waiting_to_take_over() {
    let (_state, sup, _handle, _host) = direct_fixture().await;
    let mut old = attached_viewer(&sup, "s1").await;
    let request = || ControlMsg::Attach {
        req_id: 1,
        session_id: "s1".into(),
        channel: 3,
        cols: 80,
        rows: 24,
        terminal: TerminalSelector::default(),
        lease: "replacement".into(),
        if_unowned: false,
        stream: farhelm_proto::StreamKind::DirectAgent,
    };
    // Make the replacement find a runtime still connecting, without
    // actually breaking the old viewer's connection to its agent.
    let mut connecting = entry_with(None, LastOutcome::Running);
    connecting.snapshot.kind = AgentKind::AntigravityAcp;
    connecting.info.agent_kind = AgentKind::AntigravityAcp;
    connecting.direct = Some(DirectAgentHandle::reporting(link_only(
        crate::direct_agent::runtime::Link::Connecting,
    )));
    let original = sup
        .sessions
        .lock()
        .await
        .insert("s1".into(), Arc::new(connecting))
        .unwrap();
    assert!(matches!(
        super::host_terminals::control_reply(&sup, request()).await,
        ControlMsg::Error {
            kind: farhelm_proto::ErrorKind::Unavailable,
            lasting_refusal: false,
            ..
        }
    ));
    sup.sessions.lock().await.insert("s1".into(), original);
    let prompt = |text: &str| DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        synthetic: false,
        text: text.into(),
        prompt_id: text.into(),
        attachments: vec![],
        recordings: vec![],
    };
    old.input(2, &prompt("ask")).await;
    old.until("permission request to hold subsequent prompts", |p| {
        p.on(2)
            .iter()
            .any(|e| matches!(e, DirectAgentOutput::PermissionRequested(_)))
    })
    .await;
    old.input(2, &prompt("first")).await;
    let first = |p: &DirectPeer| {
        p.on(2).iter().find_map(|e| match e {
            DirectAgentOutput::QueueUpdated { prompts, .. }
                if prompts.len() == 1 && prompts[0].text == "first" =>
            {
                Some(prompts[0].prompt_id.clone())
            }
            _ => None,
        })
    };
    old.until("first prompt queued", |p| first(p).is_some())
        .await;
    let id = first(&old).unwrap();

    // Give the handler its slot but leave it unpolled. A pending
    // future alone wouldn't prove it got as far as the reservation.
    let (tx, mut rx) = mpsc::channel(1);
    let slot = tx.try_reserve().unwrap();
    let mut channels = ConnectionChannels::default();
    let mut tasks = tokio::task::JoinSet::new();
    let panics = mpsc::channel(1).0;
    let mut attach = std::pin::pin!(handle_control(
        &sup,
        request(),
        ConnectionCtx {
            panics: &panics,
            tx: &tx,
            priority: &tx,
            channels: &mut channels,
            tasks: &mut tasks,
        }
    ));
    tokio::select! {
        biased;
        _ = &mut attach => panic!("attached without a writer slot"),
        _ = std::future::ready(()) => {}
    }
    drop(slot);
    assert_eq!(tx.capacity(), 0, "the attach must be waiting for the slot");
    old.input(2, &prompt("second")).await;
    old.input(2, &crate::direct_agent::take_back(&id)).await;
    old.until("saved take-back leaving just the second prompt", |p| {
        p.on(2).iter().any(|e| {
            matches!(e, DirectAgentOutput::QueueUpdated { prompts, retracted: Some(taken) }
                if *taken == id && prompts.len() == 1 && prompts[0].text == "second")
        })
    })
    .await;

    tokio::time::timeout(WAIT, async {
        attach.await;
        assert!(matches!(
            parse_control(&rx.recv().await.unwrap()).unwrap(),
            ControlMsg::Attached { channel: 3, .. }
        ));
        let frame = rx.recv().await.unwrap();
        let DirectAgentOutput::Snapshot(snapshot) = DirectAgentOutput::decode(&frame.body).unwrap()
        else {
            panic!("expected snapshot");
        };
        assert_eq!(snapshot.queued_prompts.len(), 1);
        assert_eq!(snapshot.queued_prompts[0].prompt_id, "second");
    })
    .await
    .expect("replacement snapshot");
}

/// Why: a permission request outlives a change of viewer (R-2G0T3), so the
/// viewer that was taken over still knows the open request's ID. If its
/// answer got through, someone who no longer sees the session could approve
/// what the agent does next (R-HCKBW). The helm's own client stops sending
/// once it was told about the takeover, so this needs a raw peer.
///
/// Specified: for a loser on another connection and for one on the winner's
/// connection ([`TakenOverFrom`]): the winner prompts the agent until it asks
/// for permission; the loser answers that request with Yes on its old
/// channel, and a round trip on its connection shows the supervisor dealt
/// with that; the winner answers No, and the agent reports No and only No.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_answer_from_a_viewer_that_lost_a_takeover_never_reaches_the_agent() {
    for case in TakenOverFrom::BOTH {
        let (_state, sup, _handle, _host) = direct_fixture().await;
        let mut loser = DirectPeer::connect(&sup).await;
        assert!(matches!(
            loser.attach_leased(1, "s1", 1, "a").await,
            ControlMsg::Attached { .. }
        ));
        let mut other = match case {
            TakenOverFrom::AnotherConnection => Some(DirectPeer::connect(&sup).await),
            TakenOverFrom::TheSameConnection => None,
        };
        let channel = case.winner_channel();
        let winner = other.as_mut().unwrap_or(&mut loser);
        assert!(matches!(
            winner.attach_leased(2, "s1", channel, "b").await,
            ControlMsg::Attached { .. }
        ));
        loser
            .until("the takeover notice", |peer| peer.detached.contains_key(&1))
            .await;
        assert_eq!(
            loser.detached[&1],
            DetachCode::TakenOver,
            "{case:?}: premise: the loser lost channel 1 to a takeover"
        );

        let winner = other.as_mut().unwrap_or(&mut loser);
        winner
            .input(
                channel,
                &DirectAgentInput::SendPrompt {
                    intent: Default::default(),
                    steer_turn: None,
                    synthetic: false,
                    text: "ask".to_string(),
                    attachments: Vec::new(),
                    recordings: Vec::new(),
                    prompt_id: "prompt-1".to_string(),
                },
            )
            .await;
        let asked = |peer: &DirectPeer| {
            peer.on(channel).iter().find_map(|event| match event {
                DirectAgentOutput::PermissionRequested(request) => Some(request.clone()),
                _ => None,
            })
        };
        winner
            .until("the permission request", |peer| asked(peer).is_some())
            .await;
        let request = asked(winner).expect("the request");
        let answer = |label: &str| DirectAgentInput::RespondPermission {
            request_id: request.request_id.clone(),
            option_id: request
                .options
                .iter()
                .find(|option| option.label == label)
                .expect("the option")
                .id
                .clone(),
        };

        loser.input(1, &answer("Yes")).await;
        loser.round_trip(3).await;

        let winner = other.as_mut().unwrap_or(&mut loser);
        winner.input(channel, &answer("No")).await;
        winner
            .until("the answer's effect", |peer| {
                said(peer.on(channel)).contains("chose ")
            })
            .await;
        assert_eq!(
            said(winner.on(channel)),
            "chose no",
            "{case:?}: the agent must get the winner's answer and no other"
        );
        assert!(!winner.detached.contains_key(&channel), "{case:?}");
    }
}

/// An attachment that loses one refusal could leave the viewer waiting
/// for its prompt forever. Block the sender on the snapshot by leaving
/// Attached in the only writer slot. Exactly 16 refusals fit before a
/// routine detach forces a new snapshot (R-1RGP7).
#[farhelm_testtrace::test]
async fn a_full_refusal_backlog_detaches_for_a_new_snapshot() {
    let (_state, sup, handle, _host) = direct_fixture().await;
    let (tx, mut rx) = mpsc::channel(1);
    let mut channels = ConnectionChannels::default();
    let mut tasks = tokio::task::JoinSet::new();
    let panics = mpsc::channel(1).0;
    handle_control(
        &sup,
        ControlMsg::Attach {
            req_id: 1,
            session_id: "s1".into(),
            channel: 2,
            cols: 80,
            rows: 24,
            terminal: TerminalSelector::default(),
            lease: "viewer".into(),
            if_unowned: false,
            stream: farhelm_proto::StreamKind::DirectAgent,
        },
        ConnectionCtx {
            panics: &panics,
            tx: &tx,
            priority: &tx,
            channels: &mut channels,
            tasks: &mut tasks,
        },
    )
    .await;
    let route = channels.input(2).expect("the viewer is attached");
    assert_eq!(
        rx.len(),
        1,
        "Attached keeps the sender from reading refusals"
    );
    // Reusing the launch prompt ID is a valid frame but always refused
    // on this idle run. A malformed frame would detach on the first one.
    let (_, _, _, prompts) = handle.attach().unwrap();
    let DirectAgentOutput::Prompts { record, .. } = &prompts[0] else {
        panic!("missing record")
    };
    assert_eq!(record.len(), 1);
    let input = DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        prompt_id: record[0].prompt_id.clone(),
        synthetic: false,
        text: "duplicate".into(),
        attachments: vec![],
        recordings: vec![],
    }
    .encode()
    .unwrap();
    tokio::time::timeout(WAIT, async {
        for n in 1..=17 {
            let detached =
                crate::service::direct_stream::route_input(&sup, &tx, route, 2, &input).await;
            assert_eq!(detached, n == 17, "refusal {n}");
        }
        assert!(matches!(
            parse_control(&rx.recv().await.unwrap()).unwrap(),
            ControlMsg::Attached { channel: 2, .. }
        ));
        assert!(matches!(
            parse_control(&rx.recv().await.unwrap()).unwrap(),
            ControlMsg::Detached {
                channel: 2,
                code: DetachCode::Other,
                ..
            }
        ));
    })
    .await
    .expect("the sender can shut down even with a full writer");
    let peer = attached_viewer(&sup, "s1").await;
    assert!(
        matches!(&peer.on(2)[1], DirectAgentOutput::Prompts { record: restored, accepted: 1, last: true, .. } if record == restored)
    );
}

/// Why: a refusal from the runtime is about the session's state right
/// now (an answer that came too late, a reconnecting host), so the viewer
/// must see why its action did nothing and keep its attachment; a message
/// no viewer may send, on the other hand, must end the attachment rather
/// than be skipped, as a grid attachment's broken input does.
///
/// Specified: answering a permission request that is not waiting brings an
/// `InputRefused` notice on the same channel and no detach; a data frame that
/// is not a direct-agent input message detaches the channel with
/// `DetachCode::Other`.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_refused_input_is_shown_and_a_malformed_one_detaches() {
    let (_state, sup, _handle, _host) = direct_fixture().await;
    let mut peer = DirectPeer::connect(&sup).await;
    assert!(matches!(
        peer.attach(1, 2).await,
        ControlMsg::Attached { .. }
    ));
    peer.until("the catch-up", |peer| peer.replayed.contains_key(&2))
        .await;

    peer.input(
        2,
        &DirectAgentInput::RespondPermission {
            request_id: "p99".to_string(),
            option_id: "o0".to_string(),
        },
    )
    .await;
    peer.until("the refusal", |peer| {
        peer.on(2).iter().any(|event| {
            matches!(
                event,
                DirectAgentOutput::Notice { kind: NoticeKind::InputRefused, text }
                    if text.contains("no longer waiting")
            )
        })
    })
    .await;
    assert!(peer.detached.is_empty(), "{:?}", peer.detached);

    peer.raw(2, br#"{"t":"text","data":"typed"}"#.to_vec())
        .await;
    peer.until("the detach", |peer| peer.detached.contains_key(&2))
        .await;
    assert_eq!(peer.detached[&2], DetachCode::Other);
}

/// Why: a direct-agent session whose runtime is not running in this
/// supervisor has nothing to stream, and a refusal after the takeover would
/// cost the session's current viewer its attachment for nothing; and the
/// stream is the session kind's, never the viewer's choice. The refusal is
/// the same NotFound a terminal session with no host gets, worded for an
/// agent, so clients that offer Replace on a missing host offer it here
/// too.
///
/// Specified: for a direct session with no runtime (`s2`), an attach is refused
/// `NotFound` with a message naming the missing agent and offering Replace. An attach
/// asking for a grid stream of a direct agent is refused `InvalidRequest`.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_attach_without_a_runtime_or_with_the_wrong_stream_is_refused() {
    let (_state, sup, _handle, _host) = direct_fixture().await;
    let mut peer = DirectPeer::connect(&sup).await;
    peer.writer
        .write_control(&ControlMsg::Attach {
            req_id: 1,
            session_id: "s1".to_string(),
            channel: 2,
            cols: 80,
            rows: 24,
            terminal: TerminalSelector::default(),
            lease: "viewer".to_string(),
            if_unowned: false,
            stream: farhelm_proto::StreamKind::Grid,
        })
        .await
        .expect("write the attach");
    peer.until("the reply", |peer| peer.replies.contains_key(&1))
        .await;
    assert!(
        matches!(
            &peer.replies[&1],
            ControlMsg::Error {
                kind: ErrorKind::InvalidRequest,
                ..
            }
        ),
        "{:?}",
        peer.replies[&1]
    );

    let mut entry = entry_with(None, LastOutcome::Running);
    entry.info.id = "s2".to_string();
    entry.snapshot.kind = AgentKind::AntigravityAcp;
    entry.info.agent_kind = AgentKind::AntigravityAcp;
    sup.sessions
        .lock()
        .await
        .insert("s2".to_string(), Arc::new(entry));
    let refused = peer.attach_session(2, "s2", 3).await;
    assert!(
        matches!(
            &refused,
            ControlMsg::Error {
                kind: ErrorKind::NotFound,
                message,
                ..
            } if message.contains("agent is not available on this host") && message.contains("Use Replace")
        ),
        "{refused:?}"
    );
}

/// Why: another agent's prompt to a direct agent is delivered as a turn by
/// its runtime (`PromptDelivery::Direct`), with the same refusals typed
/// delivery makes, and the listing reads the session's status and
/// `terminal_missing` from that runtime, not from a terminal it never had.
///
/// Specified: an idle direct session lists as Idle and not missing;
/// `PromptSession` with `ask` is accepted and the session then lists as
/// Waiting; a second `PromptSession` while it waits is refused as a
/// conflict naming the question or approval, and the runtime's transcript
/// shows the first prompt as the user's, under an ID the supervisor made
/// for it, since no app sent one.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_prompt_is_delivered_to_a_direct_agent_and_its_status_is_listed() {
    let (_state, sup, handle, _host) = direct_fixture().await;
    let entry = sup.sessions.lock().await["s1"].clone();
    assert_eq!(
        crate::service::status::session_status_now(&entry).0,
        SessionStatus::Idle
    );
    assert!(!crate::service::status::entry_info(&entry).terminal_missing);

    sup.prompt_session("s1", None, "ask")
        .await
        .expect("delivered");
    until(&handle, "the permission request", |status| {
        status.session_status() == SessionStatus::Waiting
    })
    .await;
    assert_eq!(
        crate::service::status::session_status_now(&entry).0,
        SessionStatus::Waiting
    );
    let refused = sup
        .prompt_session("s1", None, "more")
        .await
        .expect_err("refused while waiting");
    let refused = refused
        .downcast_ref::<RequestError>()
        .expect("a request error");
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(refused.message.contains("waiting"), "{}", refused.message);
    assert!(handle.carried_run().transcript.iter().any(|event| matches!(
        event,
        DirectAgentOutput::UserPrompt { text, prompt_id: Some(_), .. } if text == "ask"
    )));
}

/// Why: a direct agent's Restart finishes its reply the way a terminal
/// agent's does (`Supervisor::restart_reply`). A sample of availability
/// that read only the entry's terminal, as one written for terminal agents
/// would, finds none on a direct entry, so every direct reply would hide a
/// running agent behind the "host missing" recovery card; one that took the
/// flag as given would hide a host that went away after the reply's
/// projection was read (R-NMG3V, R-KS6WW). And once a Restart has published
/// its new run, a failure to describe the session's checkout is not a
/// failed Restart: a caller told the Restart failed would try again and
/// stop the agent the first attempt started.
///
/// Specified: for a direct session whose runtime reads its live host,
/// `restart_reply` returns the listing's projection with `terminal_missing`
/// clear; given that same projection after the host has ended and the
/// runtime reads it gone, it sets `terminal_missing`; with the checkout
/// registry unreadable it fails with an error saying the restart succeeded
/// and that restarting again would kill the agent it started.
///
/// Called directly, not through a Restart: a unit-test supervisor cannot
/// start a new agent host, and a full direct Restart could not reach the
/// checkout failure anyway, since its preamble reads the same table. That
/// `restart_direct_session` finishes its reply through `restart_reply` is
/// checked by review, and its availability half by the e2e test
/// `direct_agents::a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart`.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_direct_restarts_reply_follows_its_agent_host_and_a_failed_checkout_read_says_it_succeeded()
 {
    let (state, sup, handle, _host) = direct_fixture().await;
    let entry = sup.sessions.lock().await["s1"].clone();
    assert!(
        !handle.status().host_missing(),
        "premise: the runtime reads its live agent host"
    );

    let reply = sup
        .restart_reply(crate::service::status::entry_info(&entry))
        .await
        .expect("the reply is built");
    assert!(!reply.terminal_missing, "{reply:?}");
    assert_eq!(reply.status, SessionStatus::Idle, "{reply:?}");

    // The host goes away after the reply's projection was read, as it can
    // while a Restart ends the old host or reads the checkout. Ending it
    // takes it over from the runtime, which then finds nothing serving.
    let stale = crate::service::status::entry_info(&entry);
    assert!(!stale.terminal_missing, "premise: projected while alive");
    let ended = crate::hosts::agent_client::AgentConnection::connect_with(
        handle.socket(),
        crate::hosts::client::ClientDeadlines::default(),
    )
    .await
    .expect("connect to the agent host")
    .0
    .shutdown()
    .await
    .expect("end the agent host");
    assert!(ended, "the host acknowledged its shutdown");
    until(&handle, "the runtime to read its host as gone", |s| {
        s.host_missing()
    })
    .await;
    let reply = sup.restart_reply(stale).await.expect("the reply is built");
    assert!(
        reply.terminal_missing,
        "a host lost after the projection reaches the reply: {reply:?}"
    );

    // The checkout registry is read only for the reply: hiding its table
    // fails that read and nothing else this call does.
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch("ALTER TABLE working_copies RENAME TO hidden_working_copies")
        .unwrap();
    let failed = sup
        .restart_reply(crate::service::status::entry_info(&entry))
        .await
        .map_err(|failure| format!("{failure:#}"))
        .expect_err("describing the checkout fails");
    assert!(
        failed.contains("SUCCEEDED") && failed.contains("restarting again would kill"),
        "{failed}"
    );
}

// ---- The launch record and status evidence ---------------------------------------

/// Why: a direct agent's launch record shares the terminal record's path
/// and differs only in its header, so the header is all that stops a
/// terminal-record reader from looking for an agent host's socket among the
/// terminal hosts, or Delete and the orphan reclaim from missing an agent
/// host's record.
///
/// Specified: a record round-trips through `encode` and `decode` and is
/// recognized by its header; a terminal host's record, a record with a
/// fourth line and one without a starter are refused.
#[farhelm_testtrace::test]
fn an_agent_launch_record_round_trips_and_refuses_other_formats() {
    use crate::service::core::direct_agents::AgentLaunchRecord;
    let record = AgentLaunchRecord {
        socket: crate::hosts::HostName::parse("abcd2345").expect("a valid name"),
        starter: crate::hosts::HostProcess {
            pid: 4242,
            start: 987_654,
        },
    };
    let text = record.encode();
    assert!(text.starts_with("farhelm launch agent-host 1\n"), "{text}");
    assert!(AgentLaunchRecord::is_agent_record(&text));
    assert_eq!(AgentLaunchRecord::decode(&text), Ok(record));

    let terminal = "farhelm launch host 1\nsocket abcd2345\nstarter 4242 987654\n";
    assert!(!AgentLaunchRecord::is_agent_record(terminal));
    assert!(AgentLaunchRecord::decode(terminal).is_err());
    assert!(AgentLaunchRecord::decode(&format!("{text}extra\n")).is_err());
    assert!(AgentLaunchRecord::decode("farhelm launch agent-host 1\nsocket abcd2345\n").is_err());
}

/// Why: every reader of a direct agent's launch record (a retried create's
/// evidence, Restart's settling of earlier launches, Delete, the startup
/// retry of a failed Restart's cleanup) fences the recorded first stage and
/// connects to the recorded socket right after this lookup, and the agent
/// host's client cannot tell who listens there. The lookup is where R-9K9QQ's
/// check before contact is made for all of them, so a socket another local
/// user could have planted is never contacted, and the refusal reaches each
/// caller as an error, never as an absent host.
///
/// Specified: with no agent socket directory the lookup gives the absolute
/// `<state>/agents/<name>` path (nothing can listen there, so the caller's
/// connection finds it gone); a 0700 directory gives the same path; at mode
/// 0755 and as a symlink to a 0700 directory it fails, naming the refused
/// directory. Only the folder needs fixing, so the socket name stays out
/// of the refusal.
#[farhelm_testtrace::test]
fn a_recorded_agent_socket_is_found_only_in_a_private_directory() {
    use std::os::unix::fs::PermissionsExt as _;

    use crate::service::core::direct_agents::AgentLaunchRecord;
    let record = AgentLaunchRecord {
        socket: crate::hosts::HostName::parse("abcd2345").expect("a valid name"),
        starter: crate::hosts::HostProcess { pid: 1, start: 1 },
    };
    let state = StateDir::new();
    let agents = crate::hosts::agents_dir(&std::path::absolute(state.path()).unwrap());
    let expected = agents.join("abcd2345");
    assert_eq!(record.socket_in(state.path()).unwrap(), expected);
    crate::hosts::ensure_agents_dir(state.path()).unwrap();
    assert_eq!(record.socket_in(state.path()).unwrap(), expected);

    std::fs::set_permissions(&agents, std::fs::Permissions::from_mode(0o755)).unwrap();
    let refused = format!("{:#}", record.socket_in(state.path()).unwrap_err());
    assert!(
        refused.contains("refusing to contact")
            && refused.contains("mode 0755")
            && refused.contains(&agents.display().to_string())
            && !refused.contains(&expected.display().to_string()),
        "{refused}"
    );

    std::fs::set_permissions(&agents, std::fs::Permissions::from_mode(0o700)).unwrap();
    let real = state.path().join("agents-real");
    std::fs::rename(&agents, &real).unwrap();
    std::os::unix::fs::symlink(&real, &agents).unwrap();
    let refused = format!("{:#}", record.socket_in(state.path()).unwrap_err());
    assert!(
        refused.contains("refusing to contact") && refused.contains("is not a directory"),
        "{refused}"
    );
}

/// Reload a failed start without involving a real scope manager.
async fn open_failed_start(state: &StateDir) -> Arc<Supervisor> {
    Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        scopeless_seams(),
    )
    .await
    .unwrap()
}

/// The shim can leave a durable Error after a host started, which is what
/// this row models. A test that wants a checkout retained with no host
/// clears the address and sets `failed_before_host`, as retaining a refused
/// create does.
fn failed_direct_row(socket: &Path) -> crate::store::StoredSession {
    let mut row = super::host_terminals::host_row("s1", socket);
    row.terminal_kind = crate::store::TerminalKind::AgentHost;
    row.launch = named_test_launch();
    let SessionLaunch::Agent {
        selection,
        start,
        resume,
        ..
    } = &mut row.launch
    else {
        unreachable!("an agent launch");
    };
    selection.harness = LaunchHarness::AntigravityAcp;
    *start = vec!["agy".into(), "acp".into()];
    *resume = None;
    row.generation = 1;
    row.outcome = LastOutcome::Error {
        detail: "host refused".into(),
    };
    row
}

/// Why: a create refused after checkout allocation leaves an Error with no
/// host. Its agent never ran, so the listing must say it ended, or Delete,
/// Replace and Uninstall keep treating it as an agent that may still run.
///
/// Specified: the row lists `Error` with `agent_ended` and no run to name,
/// across a reload too (proved by the stored row's mark, with neither
/// runtime nor terminal), so new consent takes the ended-agent guards; a
/// Delete that names any failed run is refused as unidentified, before the
/// last-session seal; and the Delete the listing draws removes the row.
#[farhelm_testtrace::test]
async fn a_retained_direct_start_failure_lists_its_agent_ended_and_deletes_as_ended() {
    use super::host_terminals::control_reply;
    use crate::service::status::entry_info;
    use farhelm_proto::{DeleteGuard, FailedRun};

    let state = StateDir::new();
    let sup = open_failed_start(&state).await;
    let mut row = failed_direct_row(&state.path().join("unused"));
    row.terminal_address.clear();
    row.failed_before_host = true;
    sup.store.insert_session(row.clone(), None).await.unwrap();
    sup.publish_retained_stored_session(&row, false, None).await;
    let shown = entry_info(&sup.sessions.lock().await["s1"]);
    assert!(
        matches!(
            shown.status,
            SessionStatus::Error {
                failed_run: None,
                agent_ended: true,
                ..
            }
        ),
        "{:?}",
        shown.status
    );
    assert_eq!(shown.failed_run_guard(), None);
    assert_eq!(DeleteGuard::for_session(&shown), DeleteGuard::NothingAlive);
    drop(sup);

    let sup = open_failed_start(&state).await;
    let entry = sup.sessions.lock().await["s1"].clone();
    assert!(entry.direct.is_none() && entry.terminal.is_none());
    assert_eq!(shown.status, entry_info(&entry).status);
    assert_refuses_seal(&sup, FailedRun::Id([9; 16]), false).await;
    let reply = control_reply(
        &sup,
        ControlMsg::DeleteSession {
            expected_agent_instance: None,
            force_damaged_records: false,
            req_id: 2,
            session_id: row.id,
            guard: DeleteGuard::for_session(&shown),
            refuse_if_agent_request_in_flight: false,
            bulk_replace: false,
        },
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{reply:?}"
    );
    assert!(sup.store.session("s1").await.unwrap().is_none());
}

/// Both refusals have to precede the count that could seal this
/// environment. Tell a missing identity apart from another attempt:
/// `identified` says whether session `s1` lists a run of its own, so that
/// `other` reads as a different run; a row with none refuses every run
/// as unidentified.
async fn assert_refuses_seal(
    sup: &Arc<Supervisor>,
    other: farhelm_proto::FailedRun,
    identified: bool,
) {
    use farhelm_proto::FailedRun;
    for run in [FailedRun::Unknown, other] {
        let reply = super::host_terminals::control_reply(
            sup,
            ControlMsg::DeleteSessionOrSeal {
                expected_agent_instance: None,
                req_id: 1,
                session_id: "s1".into(),
                failed_run: Some(run),
            },
        )
        .await;
        assert!(
            matches!(
                &reply,
                ControlMsg::Error {
                    kind: ErrorKind::Conflict,
                    message,
                    ..
                } if message.contains(if run == FailedRun::Unknown || !identified {
                    "can't identify"
                } else {
                    "different agent run"
                })
            ),
            "{reply:?}"
        );
        assert!(!sup.store.is_sealed().await.unwrap());
        assert!(sup.store.session("s1").await.unwrap().is_some());
    }
}

/// Why: a shim failure can outlive the host that ran it. Reload and a
/// failed Delete both reopen the socket with no adopted core, so there is
/// no run left to name; the listing must still let the user clear the
/// session.
///
/// Specified: once the runtime proves the host gone, the recorded Error
/// lists `agent_ended` with no run (the terminal missing), so new consent
/// takes the ended-agent guards; a Delete naming any failed run is refused
/// as unidentified before the seal; the ended-agent Stop the row draws goes
/// through and leaves the Error as it was; and after a Delete whose final
/// write fails (which reopens the runtime) a fresh ended-agent Delete
/// finishes the cleanup.
#[farhelm_testtrace::test]
async fn a_recorded_direct_launch_error_remains_deletable_after_its_host_is_gone() {
    use super::host_terminals::control_reply;
    use crate::service::status::entry_info;
    use farhelm_proto::{DeleteGuard, FailedRun};

    let state = StateDir::new();
    let sup = open_failed_start(&state).await;
    let name = crate::hosts::HostName::random().unwrap();
    // Reload resolves the state folder, and /tmp is a link on macOS.
    let root = state.path().canonicalize().unwrap();
    let socket = name.socket_in(&crate::hosts::agents_dir(&root));
    let row = failed_direct_row(&socket);
    sup.store.insert_session(row, None).await.unwrap();
    drop(sup);

    let sup = open_failed_start(&state).await;
    let entry = sup.sessions.lock().await["s1"].clone();
    let handle = entry.direct.as_ref().unwrap();
    assert_eq!(handle.socket(), socket);
    assert!(!socket.exists());
    until(handle, "the missing socket at reload", |s| s.host_missing()).await;
    assert!(handle.status().core.is_none());
    let shown = entry_info(&entry);
    assert!(shown.terminal_missing);
    assert!(
        matches!(
            shown.status,
            SessionStatus::Error {
                failed_run: None,
                agent_ended: true,
                ..
            }
        ),
        "{:?}",
        shown.status
    );
    assert_eq!(shown.failed_run_guard(), None);
    assert_refuses_seal(&sup, FailedRun::Id([9; 16]), false).await;

    let stopped = control_reply(
        &sup,
        ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            req_id: 2,
            session_id: "s1".into(),
            failed_run: shown.failed_run_guard(),
            refuse_if_tabs_open: true,
            refuse_if_agent_running: shown.agent_known_ended(),
            refuse_if_working: false,
        },
    )
    .await;
    assert!(
        matches!(stopped, ControlMsg::SessionStopped { .. }),
        "{stopped:?}"
    );
    assert_eq!(entry_info(&entry).status, shown.status);

    // Refuse the final write, after Delete has closed the runtime.
    let db = || rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
    db().execute_batch(
        "CREATE TRIGGER refuse_delete BEFORE DELETE ON sessions \
         BEGIN SELECT RAISE(ABORT, 'refused row removal'); END;",
    )
    .unwrap();
    let delete = |info| ControlMsg::DeleteSession {
        expected_agent_instance: None,
        force_damaged_records: false,
        req_id: 3,
        session_id: "s1".into(),
        guard: DeleteGuard::for_session(info),
        refuse_if_agent_request_in_flight: false,
        bulk_replace: false,
    };
    let refused = control_reply(&sup, delete(&shown)).await;
    assert!(
        matches!(&refused, ControlMsg::Error { message, .. }
        if message.contains("refused row removal")),
        "{refused:?}"
    );
    assert!(handle.is_closed());
    db().execute_batch("DROP TRIGGER refuse_delete").unwrap();
    let reopened = sup.sessions.lock().await["s1"].clone();
    let fresh = reopened.direct.as_ref().unwrap();
    assert_ne!(fresh, handle);
    assert!(
        fresh.known_run().user_ended,
        "failed Delete reopened the swept host"
    );
    until(fresh, "the missing socket after teardown", |s| {
        s.host_missing()
    })
    .await;
    let retry = entry_info(&reopened);
    assert_eq!(retry.status, shown.status);
    let deleted = control_reply(&sup, delete(&retry)).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert!(sup.store.session("s1").await.unwrap().is_none());
}

/// Why: the observers (the tick, a listing, reload) record exits and
/// decide `Unknown` from a session's terminal evidence. A direct agent's
/// runtime losing its connection or closing for Restart must never
/// make the observer infer an exit for an agent that may be running.
///
/// A witnessed exit and its code survive reconnects, and a verb may still
/// rely on that exit. After a permanent refusal or a close it is evidence of
/// nothing, and only the launch's hold wait still uses it. Without an
/// exit, only a connected core or a gone host settles liveness.
#[farhelm_testtrace::test]
fn a_direct_agent_s_evidence_follows_its_runtime_and_concludes_nothing_unread() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::checkpoint::ExitV1;
    use crate::direct_agent::driver::DriverPhase;
    use crate::direct_agent::runtime::{CoreStatus, Link, Stopped};
    use crate::service::core::direct_agents::direct_restart_may_stop;
    use crate::service::status::{OwnedTerminal, TerminalEvidence, direct_evidence};
    let core = |exit: Option<ExitV1>| CoreStatus {
        run_id: None,
        phase: DriverPhase::Ready,
        turn: None,
        compacting: false,
        waiting: false,
        exit,
        error: None,
        last_activity_ms: 0,
        conversation: None,
        yolo_latched: false,
        permission_summary: None,
        ended_before_opening: false,
        restart_settling: false,
        has_background_work: false,
        background_work_unknown: false,
    };
    let status = |link: Link, core: Option<CoreStatus>| DirectStatus {
        link,
        core,
        refused_before: false,
    };
    let exited = Some(core(Some(ExitV1 {
        code: Some(3),
        signal: None,
    })));
    let dead = TerminalEvidence::Owned(OwnedTerminal {
        dead: true,
        exit_code: Some(3),
    });
    assert_eq!(
        direct_evidence(&status(Link::Connected, exited.clone())),
        dead
    );
    let retrying = Link::Unavailable {
        retry_refusal: None,
        reason: "unreadable".into(),
        stopped: None,
        run_id: None,
    };
    let transient = status(retrying.clone(), exited.clone());
    assert_eq!(direct_evidence(&transient), dead);
    assert_eq!(transient.agent_running(), Some(false));

    let refused = status(
        Link::Unavailable {
            retry_refusal: None,
            reason: "it belongs to another session".into(),
            stopped: Some(Stopped::OtherSession),
            run_id: None,
        },
        exited.clone(),
    );
    assert_eq!(direct_evidence(&refused), TerminalEvidence::Unattributed);
    assert_eq!(refused.agent_running(), None);
    for refused in [false, true] {
        assert_eq!(
            direct_evidence(&status(Link::Closed { refused }, exited.clone())),
            TerminalEvidence::Unattributed,
            "closed, refused before: {refused}"
        );
    }
    let state = StateDir::new();
    let socket = socket_passing_the_check(&state);
    let error = direct_restart_may_stop(Some((&refused, &socket)))
        .expect_err("a foreign host refuses Restart");
    assert_eq!(error.kind, ErrorKind::Conflict);
    assert!(
        error.message.contains("left that process alone"),
        "{}",
        error.message
    );

    assert_eq!(
        direct_evidence(&status(Link::Gone, None)),
        TerminalEvidence::Absent
    );
    assert_eq!(
        direct_evidence(&status(Link::Connected, Some(core(None)))),
        TerminalEvidence::Owned(OwnedTerminal {
            dead: false,
            exit_code: None
        })
    );
    for link in [Link::Connecting, retrying, Link::Closed { refused: false }] {
        assert_eq!(
            direct_evidence(&status(link.clone(), Some(core(None)))),
            TerminalEvidence::Unattributed,
            "{link:?}"
        );
    }
    assert_eq!(
        direct_evidence(&status(Link::Connected, None)),
        TerminalEvidence::Unattributed
    );
}

/// Why: a direct agent has no footer for the screen sampler to read, so the
/// session list's YOLO marker would never show for one switched to an
/// unrestricted mode unless its runtime's latch stands in for the footer.
///
/// Specified (R-3CZP5): the status reports the latch once a restored core
/// carries it, and not before a core is restored.
#[farhelm_testtrace::test]
fn a_direct_agent_s_yolo_latch_is_the_listing_s_yolo_marker() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::driver::DriverPhase;
    use crate::direct_agent::runtime::{CoreStatus, Link};
    let core = |yolo_latched| CoreStatus {
        run_id: None,
        phase: DriverPhase::Ready,
        turn: None,
        compacting: false,
        waiting: false,
        exit: None,
        error: None,
        last_activity_ms: 0,
        conversation: None,
        yolo_latched,
        permission_summary: None,
        ended_before_opening: false,
        restart_settling: false,
        has_background_work: false,
        background_work_unknown: false,
    };
    let status = |core| DirectStatus {
        link: Link::Connected,
        core,
        refused_before: false,
    };
    assert!(status(Some(core(true))).yolo_latched());
    assert!(!status(Some(core(false))).yolo_latched());
    assert!(!status(None).yolo_latched());

    // A lost link must withdraw positive evidence even when the
    // process and its last reading are still in memory. Keep the
    // independent warning for an accepted unrestricted turn.
    use farhelm_proto::direct_agent::permissions::{
        PermissionEvidence, PermissionRisk, PermissionSummary,
    };
    let mut reading = core(false);
    reading.permission_summary = Some(PermissionSummary {
        source: PermissionEvidence::Reported,
        risk: PermissionRisk::Restricted,
        ..Default::default()
    });
    let mut live = status(Some(reading));
    assert!(live.permission_summary().unwrap().guarded(false));
    live.link = Link::Connecting;
    assert!(!live.permission_summary().unwrap().guarded(false));
    live.core
        .as_mut()
        .unwrap()
        .permission_summary
        .as_mut()
        .unwrap()
        .accepted_unrestricted = true;
    assert!(live.permission_summary().unwrap().accepted_unrestricted);
}

/// A direct launch can be listed before its host reports a mode. The
/// helm must still recognize a later warning from this same launch if
/// that listing overtakes the Restart reply.
#[farhelm_testtrace::test]
fn a_direct_launch_names_its_generation_before_the_first_reading() {
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.snapshot.kind = AgentKind::ClaudeDirect;
    entry.info.agent_kind = AgentKind::ClaudeDirect;
    entry.generation = 7;
    let listed = crate::service::status::entry_info_with_direct(&entry, None);
    assert_eq!(listed.launch_order, farhelm_proto::LaunchOrder::Known(7));
    let summary = listed.permission_summary.unwrap();
    assert_eq!(summary.listed_generation, Some(7));
    assert!(!summary.guarded(false));
}

/// Why: in the app's version layout a directly integrated agent's window
/// starts with the hold step too, and an orderly stop that did not wait
/// for it would let an install remove the version the starting agent's
/// shim still needs. Its runtime holds the host's only connection, so the
/// wait cannot match the mark against the child's pid as a terminal's does.
///
/// Specified (R-PZH2F): a tracked direct launch keeps the wait running
/// while it has no mark and its agent may be running; any mark at its
/// launch's path settles it, and so does a host that has gone, with no
/// mark at all.
#[farhelm_testtrace::test]
async fn the_hold_wait_waits_for_a_direct_agent_s_mark_or_its_end() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::Link;
    let state = StateDir::new();
    let program = state
        .path()
        .join("Farhelm.app/Contents/Versions/9.9.9/farhelm");
    let sup = Supervisor::new_with_exe(state.path(), program)
        .await
        .expect("supervisor");
    let spec = crate::launch::spec_path_for_launch(state.path(), "s", 0);
    let held = crate::session_hold::held_mark_path(&spec);
    std::fs::create_dir_all(spec.parent().unwrap()).expect("launch dir");
    let short = Duration::from_millis(300);
    let (status, receiver) = tokio::sync::watch::channel(DirectStatus {
        link: Link::Connecting,
        core: None,
        refused_before: false,
    });

    sup.track_pending_direct_hold("s", 0, &spec, receiver.clone(), Arc::default());
    assert!(
        !sup.wait_for_pending_holds(short).await,
        "no mark yet: the wait runs out"
    );
    std::fs::write(&held, "4242\n").expect("the hold step's mark");
    sup.track_pending_direct_hold("s", 0, &spec, receiver.clone(), Arc::default());
    assert!(
        sup.wait_for_pending_holds(WAIT).await,
        "the mark settles it"
    );

    std::fs::remove_file(&held).expect("clear the mark");
    status.send_replace(DirectStatus {
        link: Link::Gone,
        core: None,
        refused_before: false,
    });
    sup.track_pending_direct_hold("s", 0, &spec, receiver, Arc::default());
    assert!(
        sup.wait_for_pending_holds(WAIT).await,
        "a gone host needs no wait"
    );
}

/// Why: an agent that exited before its hold step left a mark will never
/// leave one. Its exit says so for that launch even after the runtime
/// refused the host for good or closed, although it no longer says how the
/// session stands (R-1PMHJ); a wait that lost it would hold every orderly
/// stop to the full bound (R-PZH2F).
///
/// Specified: with no mark, a tracked direct launch whose runtime witnessed
/// an exit settles the wait after a permanent refusal and after a close,
/// the stop's own close included; the same links without an exit leave the
/// wait running, as premises.
#[farhelm_testtrace::test]
async fn the_hold_wait_takes_a_witnessed_exit_whatever_became_of_the_runtime() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::checkpoint::ExitV1;
    use crate::direct_agent::driver::DriverPhase;
    use crate::direct_agent::runtime::{CoreStatus, Link, Stopped};
    let state = StateDir::new();
    let program = state
        .path()
        .join("Farhelm.app/Contents/Versions/9.9.9/farhelm");
    let sup = Supervisor::new_with_exe(state.path(), program)
        .await
        .expect("supervisor");
    let spec = crate::launch::spec_path_for_launch(state.path(), "s", 0);
    let core = |exit| CoreStatus {
        run_id: None,
        phase: DriverPhase::Ready,
        turn: None,
        compacting: false,
        waiting: false,
        exit,
        error: None,
        last_activity_ms: 0,
        conversation: None,
        yolo_latched: false,
        permission_summary: None,
        ended_before_opening: false,
        restart_settling: false,
        has_background_work: false,
        background_work_unknown: false,
    };
    let exit = ExitV1 {
        code: Some(0),
        signal: None,
    };
    let short = Duration::from_millis(300);
    for link in [
        Link::Unavailable {
            retry_refusal: None,
            reason: "the agent process cannot be used".into(),
            stopped: Some(Stopped::Unusable),
            run_id: None,
        },
        Link::Closed { refused: true },
        Link::Closed { refused: false },
    ] {
        let (status, receiver) = tokio::sync::watch::channel(DirectStatus {
            link: link.clone(),
            core: Some(core(None)),
            refused_before: false,
        });
        // Closed by the stop, so the close alone settles nothing.
        let by_stop = Arc::new(std::sync::atomic::AtomicBool::new(true));
        sup.track_pending_direct_hold("s", 0, &spec, receiver.clone(), Arc::clone(&by_stop));
        assert!(
            !sup.wait_for_pending_holds(short).await,
            "the premise: nothing but an exit settles {link:?}"
        );
        status.send_replace(DirectStatus {
            link: link.clone(),
            core: Some(core(Some(exit))),
            refused_before: false,
        });
        sup.track_pending_direct_hold("s", 0, &spec, receiver, by_stop);
        assert!(
            sup.wait_for_pending_holds(WAIT).await,
            "the witnessed exit settles {link:?}"
        );
    }
}

/// Why: during an orderly stop, a create or Restart that publishes its
/// runtime after the stop began has that runtime closed at once, leaving its
/// agent host and window running for the next supervisor
/// (`publishable_direct`). The hold wait used to take any closed runtime as
/// settled, so such a window stopped being waited for before it could hold
/// its version, and an install that removed that version next made the
/// session fail to start (R-PZH2F). A runtime closed because its launch
/// failed or its session was deleted still needs no wait.
///
/// Specified: a tracked direct launch whose runtime reads `Closed` with no
/// mark keeps the wait running until its bound when the stop closed it, and
/// settles it at once when anything else did; a mark settles the
/// stop-closed one too.
#[farhelm_testtrace::test]
async fn the_hold_wait_still_waits_for_a_runtime_the_stop_closed() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::Link;
    let state = StateDir::new();
    let program = state
        .path()
        .join("Farhelm.app/Contents/Versions/9.9.9/farhelm");
    let sup = Supervisor::new_with_exe(state.path(), program)
        .await
        .expect("supervisor");
    let spec = crate::launch::spec_path_for_launch(state.path(), "s", 0);
    let held = crate::session_hold::held_mark_path(&spec);
    std::fs::create_dir_all(spec.parent().unwrap()).expect("launch dir");
    let (_status, closed) = tokio::sync::watch::channel(DirectStatus {
        link: Link::Closed { refused: false },
        core: None,
        refused_before: false,
    });

    sup.track_pending_direct_hold("s", 0, &spec, closed.clone(), Arc::default());
    assert!(
        sup.wait_for_pending_holds(WAIT).await,
        "a runtime its launch or Delete closed needs no wait"
    );

    let by_stop = Arc::new(std::sync::atomic::AtomicBool::new(true));
    sup.track_pending_direct_hold("s", 0, &spec, closed.clone(), Arc::clone(&by_stop));
    let short = Duration::from_millis(300);
    assert!(
        !sup.wait_for_pending_holds(short).await,
        "a runtime the stop closed is still waited for"
    );
    std::fs::write(&held, "4242\n").expect("the hold step's mark");
    sup.track_pending_direct_hold("s", 0, &spec, closed, by_stop);
    assert!(
        sup.wait_for_pending_holds(WAIT).await,
        "its mark settles it"
    );
}

/// Why: the hold wait tells a runtime the stop closed from one its launch or
/// Delete closed only by the flag `close_for_stop` sets, so a publication
/// during the stop that closed its runtime with a plain `close` would bring
/// back the bug the test above pins: the stop would stop waiting for the
/// window it just left running (R-PZH2F).
///
/// Specified: a plain `close` leaves a runtime's stop flag unset; once the
/// supervisor is stopping, `publishable_direct` publishes nothing, closes the
/// runtime, and sets the flag the hold wait reads.
#[farhelm_testtrace::test]
async fn a_runtime_published_after_the_stop_began_is_closed_for_the_stop() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::Link;
    let reporting = || {
        DirectAgentHandle::reporting(DirectStatus {
            link: Link::Connected,
            core: None,
            refused_before: false,
        })
    };
    let plain = reporting();
    let plain_flag = plain.stop_closed_flag();
    plain.close();
    assert!(
        !plain_flag.load(std::sync::atomic::Ordering::SeqCst),
        "a plain close is not the stop's"
    );

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    sup.stopping
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let handle = reporting();
    let flag = handle.stop_closed_flag();
    let name = crate::hosts::HostName::parse("abcdefgh").expect("a socket name");
    let host = crate::service::core::direct_agents::DirectHost {
        handle: handle.clone(),
        socket: name.socket_in(&crate::hosts::agents_dir(state.path())),
        name,
    };
    assert!(
        sup.publishable_direct(Some(host)).is_none(),
        "nothing is published once the stop began"
    );
    assert!(handle.is_closed(), "the runtime is closed at publication");
    assert!(
        flag.load(std::sync::atomic::Ordering::SeqCst),
        "and marked as closed for the stop, which the hold wait reads"
    );
}

// ---- Tabs beside a direct agent ------------------------------------------------------

/// A supervisor whose session `s1` is a directly integrated agent whose only
/// agent evidence is `handle` (a `reporting` handle the test steers), with
/// opening a tab bounded to wait `connect_wait` for a connecting runtime.
async fn tab_open_fixture(
    connect_wait: Duration,
    handle: DirectAgentHandle,
) -> (StateDir, Arc<Supervisor>) {
    let state = StateDir::new();
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts {
            tab_open_connect_wait: connect_wait,
            ..SupervisorTimeouts::default()
        },
        SupervisorSeams::default(),
    )
    .await
    .expect("supervisor");
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.direct = Some(handle);
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::new(entry));
    (state, sup)
}

/// A `reporting` runtime status with `link` and no core.
fn link_only(link: crate::direct_agent::runtime::Link) -> crate::direct_agent::DirectStatus {
    crate::direct_agent::DirectStatus {
        link,
        core: None,
        refused_before: false,
    }
}

/// Why: a direct agent's runtime connects asynchronously after a create, a
/// reload or a reconnect, and while it does, nothing says whether its agent
/// host still runs. Opening a tab used to treat "connecting" as running, so a
/// tab could start beside a host that had ended (the restart gap) or could
/// not be read, which the tab gate refuses (R-HHQBD).
///
/// Only after the wait expires should the refusal say the connection
/// is pending. Don't suggest Restart or expose the session identifier.
#[farhelm_testtrace::test]
async fn opening_a_tab_on_a_runtime_that_never_connects_refuses_as_unreadable() {
    use crate::direct_agent::runtime::Link;
    let bound = Duration::from_millis(200);
    let (_state, sup) = tab_open_fixture(
        bound,
        DirectAgentHandle::reporting(link_only(Link::Connecting)),
    )
    .await;
    let started = tokio::time::Instant::now();
    let error = sup
        .open_tab("s1")
        .await
        .expect_err("a runtime still connecting takes no tab");
    assert!(
        started.elapsed() >= bound,
        "the open waited for the bound first"
    );
    assert_eq!(error.kind, ErrorKind::Conflict);
    assert_eq!(
        error.message,
        "Farhelm is still connecting to this agent. Try again shortly."
    );
}

/// A failed replay can leave a diagnostic alongside a displayable reason.
/// New terminal must explain why it can't open the tab without quoting the
/// diagnostic or reporting a failed Restart. Neither a lost connection
/// nor a damaged save is evidence that the host has gone away.
#[farhelm_testtrace::test]
async fn opening_a_tab_after_replay_fails_gives_the_chat_cause() {
    use crate::direct_agent::runtime::{Link, NotServing, Stopped};

    let lost = "The connection closed while Farhelm was reading the conversation history.";
    for (stopped, cause) in [
        (None, lost),
        (
            Some(Stopped::DamagedCheckpoint),
            "can't read this session's saved conversation",
        ),
        (
            Some(Stopped::NewerCheckpoint),
            "newer version of Farhelm saved",
        ),
    ] {
        let runtime = DirectAgentHandle::reporting(link_only(Link::Unavailable {
            reason: "private checkpoint diagnostic".into(),
            retry_refusal: stopped.is_none().then(|| NotServing {
                message: lost.into(),
                lasting_refusal: false,
                gone: false,
            }),
            stopped,
            run_id: None,
        }));
        let (_state, sup) = tab_open_fixture(WAIT, runtime).await;
        let error = sup.open_tab("s1").await.expect_err("no readable host");
        assert_eq!(error.kind, ErrorKind::Conflict);
        let message = error.message;
        assert!(message.contains(cause), "{message}");
        assert!(
            !message.contains("s1") && !message.contains("open a terminal tab"),
            "{message}"
        );
        assert_eq!(
            message.contains("Try again shortly."),
            stopped.is_none(),
            "{message}"
        );
        assert_eq!(
            message.contains("Update Farhelm"),
            stopped.is_some_and(Stopped::newer_version),
            "{message}"
        );
        for wrong in [
            "checkpoint",
            "private",
            "restart",
            "nothing was stopped",
            "delete",
        ] {
            assert!(!message.to_lowercase().contains(wrong), "{message}");
        }
    }
}

/// Why: the wait exists so that an open right after a session appears is
/// answered by what the runtime finds, not by the moment it was asked. A
/// runtime that finds its host gone must give the restart gap's answer, the
/// one an open on an ended host always gets (R-HHQBD), and the open must not
/// sit out the whole bound once the runtime has answered.
///
/// Specified: with a long bound, an open on a connecting runtime whose link
/// then turns `Gone` is refused with the restart-first conflict, well before
/// the bound.
#[farhelm_testtrace::test(flavor = "current_thread")]
async fn opening_a_tab_waits_for_a_connecting_runtime_and_takes_its_answer() {
    use crate::direct_agent::runtime::Link;
    let handle = DirectAgentHandle::reporting(link_only(Link::Connecting));
    let (_state, sup) = tab_open_fixture(WAIT, handle.clone()).await;
    let open = tokio::spawn({
        let sup = Arc::clone(&sup);
        async move { sup.open_tab("s1").await }
    });
    // On this single-threaded runtime one yield runs the open up to its
    // wait. An open that did not wait would already have refused the
    // connecting runtime, so an open still pending is the premise that it is
    // waiting for the answer.
    tokio::task::yield_now().await;
    assert!(
        !open.is_finished(),
        "premise: the open is waiting on the connecting runtime"
    );
    handle.report(link_only(Link::Gone));
    let error = tokio::time::timeout(WAIT / 2, open)
        .await
        .expect("the open ends once the runtime answers, not at the bound")
        .expect("the open task")
        .expect_err("an ended host takes no tab");
    assert_eq!(error.kind, ErrorKind::Conflict);
    assert_eq!(
        error.message,
        "This session can no longer open new terminal tabs. Use Restart if available, or choose Replace with… to start fresh."
    );
}

/// Why: a direct Restart picks the conversation to resume from the stored
/// capture, then from what the runtime reported, and used to take either as
/// it was. A stored value this build cannot use (a reserved locator token,
/// say, written by another build or by hand) or a report the runtime never
/// had admitted would then be handed to the agent to resume (R-V4QDG,
/// R-HN4DH). The offer gate in front of it refuses such a stored value now,
/// but the Restart reads both sources itself, so it checks them itself.
///
/// Specified: a direct session whose snapshot still offers Resume (a stale
/// offer), whose stored capture is a malformed locator and whose runtime
/// reports a malformed locator too, is refused by the direct Restart as a
/// conflict before anything is stopped. The bad IDs say nothing about
/// whether a usable report will ever arrive.
#[farhelm_testtrace::test]
async fn a_direct_restart_resumes_no_conversation_its_kind_refuses() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::driver::DriverPhase;
    use crate::direct_agent::runtime::{CoreStatus, Link};
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let runtime = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connected,
        core: Some(CoreStatus {
            run_id: None,
            phase: DriverPhase::Ready,
            turn: None,
            compacting: false,
            waiting: false,
            exit: None,
            error: None,
            last_activity_ms: 0,
            conversation: Some("pi:{".to_string()),
            yolo_latched: false,
            permission_summary: None,
            ended_before_opening: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
        }),
        refused_before: false,
    });
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.info.launch = direct_row("s1", 1).launch;
    entry.snapshot.kind = AgentKind::AntigravityAcp;
    entry.direct = Some(runtime.clone());
    let entry = Arc::new(entry);
    let snapshot = SessionSnapshot {
        kind: AgentKind::AntigravityAcp,
        is_shell: false,
        undeclared_command: false,
        launch_kind: LaunchKind::Agent,
        resume_template: None,
        captured_conversation: Some("omp:not json".to_string()),
        generation: 1,
        restart_offer: RestartOffer::Resume,
        tracking_skip: None,
        persistent_hook_setup: Default::default(),
        resume_argv: None,
        capture_ownership_version: 0,
        canonical_cwd: None,
    };

    let error = sup
        .restart_direct_session(false, None, &entry, &snapshot, true, None, None, None)
        .await
        .expect_err("no usable conversation, so no Restart");
    let error = error
        .downcast_ref::<RequestError>()
        .expect("a request error");
    assert_eq!(error.kind, ErrorKind::Conflict);
    assert!(
        error.message.contains("no conversation it can resume")
            && error.message.contains("In the app, use Restart with…")
            && error.message.contains("Replace in the app")
            && !error.message.contains("yet"),
        "{}",
        error.message
    );
    assert!(!runtime.is_closed(), "nothing was stopped");
}

/// The helm supplies the trust marker, but only the supervisor knows the
/// final directory. Exercise that split below the admission check while
/// the integration is still unavailable for new sessions.
pub(super) fn codex_direct_launch(trust: Option<bool>) -> SessionLaunch {
    let mut launch = direct_row("s1", 1).launch;
    let SessionLaunch::Agent {
        selection, start, ..
    } = &mut launch
    else {
        unreachable!()
    };
    selection.harness = farhelm_proto::LaunchHarness::CodexDirect;
    selection.workspace_trust = trust;
    *start = ["codex", "--no-daemon", "app-server", "--listen", "stdio://"]
        .map(String::from)
        .to_vec();
    if trust == Some(true) {
        start.extend([
            "-c".into(),
            crate::agent_kind::CODEX_TRUSTED_CWD_PLACEHOLDER.into(),
        ]);
    }
    launch
}

/// The app server takes the same project key as terminal Codex but none
/// of its profile or hook setup. Off leaves Codex's own trust policy in
/// effect, including any trust Codex saves when it opens the thread.
#[farhelm_testtrace::test]
async fn codex_direct_trust_uses_only_the_launch_directory() {
    use crate::agent_kind::LaunchPhase;
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let dir = state.path().join("a \"quoted\" directory");
    std::fs::create_dir(&dir).unwrap();
    let dir = dir.canonicalize().unwrap();
    let cwd = dir.to_str().unwrap();
    for (id, trust) in [("on", Some(true)), ("off", None)] {
        let launch = codex_direct_launch(trust);
        let prepared = sup
            .prepare_launch(
                id,
                "credential",
                0,
                launch.start_argv().unwrap(),
                ShellSource::of(&launch, LaunchPhase::Start),
                &IntegrationSnapshot::of(&launch),
                FarhelmArgsMode::of(&launch, LaunchPhase::Start),
                cwd,
                None,
                None,
                None,
                false,
                None,
                None,
            )
            .await
            .unwrap();
        let spec: crate::launch::LaunchSpec =
            serde_json::from_slice(&std::fs::read(prepared.artifacts.spec()).unwrap()).unwrap();
        assert_eq!(spec.profile, None);
        assert_eq!(
            spec.argv[..5],
            ["codex", "--no-daemon", "app-server", "--listen", "stdio://"]
        );
        if trust == Some(true) {
            assert_eq!(spec.argv.len(), 7);
            assert_eq!(spec.argv[5], "-c");
            let config: toml::Value = spec.argv[6].parse().unwrap();
            assert_eq!(
                config["projects"][cwd]["trust_level"].as_str(),
                Some("trusted")
            );
        } else {
            assert_eq!(spec.argv.len(), 5);
        }
    }
}

/// A credential sync can add an endpoint after the helm checked the
/// launch. Even a tokenless endpoint must refuse Restart while the old
/// runtime is still connected. Claude credentials alone are fine.
#[farhelm_testtrace::test]
async fn codex_direct_refuses_a_managed_endpoint_before_stopping() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::Link;
    use crate::recipe_credentials::{
        CODEX_ENDPOINT_TOKEN_ENV, CodexEndpoint, RecipeCredentials, host_file,
    };
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let runtime = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connected,
        core: Some(idle_core_status()),
        refused_before: false,
    });
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.info.launch = codex_direct_launch(None);
    entry.snapshot = IntegrationSnapshot::of(&entry.info.launch);
    entry.direct = Some(runtime.clone());
    let entry = Arc::new(entry);
    let snapshot = SessionSnapshot {
        kind: AgentKind::CodexDirect,
        is_shell: false,
        undeclared_command: false,
        launch_kind: LaunchKind::Agent,
        resume_template: None,
        captured_conversation: Some("s1".into()),
        generation: 1,
        restart_offer: RestartOffer::Resume,
        tracking_skip: None,
        persistent_hook_setup: Default::default(),
        resume_argv: None,
        capture_ownership_version: 0,
        canonical_cwd: None,
    };
    let path = host_file(state.path());
    let mut credentials = RecipeCredentials::default();
    credentials
        .env
        .insert("ANTHROPIC_AUTH_TOKEN".into(), "fixture".into());
    std::fs::write(&path, serde_json::to_vec(&credentials).unwrap()).unwrap();
    let checked = sup.direct_credentials(snapshot.kind).await.unwrap();
    assert_eq!(checked.env, credentials.env);
    // An inherited token is independent of the saved endpoint. Only the
    // direct Codex child must lose it. Keep credentials for other tools.
    let mut env = vec![
        (CODEX_ENDPOINT_TOKEN_ENV.into(), "inherited".into()),
        ("GH_TOKEN".into(), "github".into()),
    ];
    super::super::direct_agents::inject_direct_credentials(snapshot.kind, checked, &mut env);
    assert_eq!(env.len(), 2);
    assert!(env.contains(&("GH_TOKEN".into(), "github".into())));
    assert!(env.contains(&("ANTHROPIC_AUTH_TOKEN".into(), "fixture".into())));
    for has_token in [false, true] {
        credentials.codex_endpoint = Some(CodexEndpoint {
            base_url: "https://example.invalid/v1".into(),
            has_token,
        });
        if has_token {
            credentials
                .env
                .insert(CODEX_ENDPOINT_TOKEN_ENV.into(), "fixture".into());
        }
        std::fs::write(&path, serde_json::to_vec(&credentials).unwrap()).unwrap();
        let checked = sup
            .direct_credentials(AgentKind::AntigravityAcp)
            .await
            .unwrap();
        assert_eq!(checked.codex_endpoint.unwrap().has_token, has_token);
        // A create must fail before it writes a spec, even if the helm
        // admitted the launch before credential delivery reached the host.
        let launch = &entry.info.launch;
        let result = sup
            .start_direct_create(
                "new",
                "credential",
                0,
                None,
                launch.start_argv().unwrap(),
                ShellSource::of(launch, crate::agent_kind::LaunchPhase::Start),
                &entry.snapshot,
                FarhelmArgsMode::of(launch, crate::agent_kind::LaunchPhase::Start),
                state.path().to_str().unwrap(),
                None,
                None,
                DirectStart {
                    installation: None,
                    config_overrides: None,
                    conversation: None,
                    synthetic_prompt: false,
                    initial_prompt: None,
                    extra_instructions: None,
                    carried: Default::default(),
                    restart: false,
                },
            )
            .await
            .unwrap();
        let Err(FailedStart::Spec(error)) = result else {
            panic!("expected a pre-spawn refusal");
        };
        assert_eq!(
            error.downcast_ref::<RequestError>().unwrap().message,
            snapshot.kind.validate_codex_endpoint(true).unwrap_err()
        );
        assert!(!runtime.is_closed());
        let error = sup
            .restart_direct_session(false, None, &entry, &snapshot, true, None, None, None)
            .await
            .expect_err("Restart must refuse the configured Codex endpoint");
        let error = error.downcast_ref::<RequestError>().unwrap();
        assert_eq!(error.kind, ErrorKind::Conflict);
        assert_eq!(
            error.message,
            snapshot.kind.validate_codex_endpoint(true).unwrap_err()
        );
        assert!(!runtime.is_closed(), "nothing was stopped");
    }
}

// ---- Stored sessions -------------------------------------------------------------

/// A direct-agent session as a supervisor finds it at startup, for tests
/// that drive the lifecycle verbs through the store and the reload: the
/// supervisor, the session's id, its agent host's socket, and every scope
/// operation the supervisor has made (none, ever, where the fixture has no
/// scopes).
#[cfg(target_os = "linux")]
pub(super) struct StoredDirect {
    pub(super) sup: Arc<Supervisor>,
    pub(super) id: String,
    socket: std::path::PathBuf,
    pub(super) scope_ops: Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>>,
}

/// Session `id`'s row for an Antigravity (Farhelm) agent at launch
/// `generation`, as a create commits it before anything starts: an
/// `agent_host` row, still `Launching`, with no address (R-M8Q1Y). A test
/// that wants a confirmed launch fills in the address and outcome.
/// The Restart refusal test also uses the launch on macOS, where the
/// Linux scope fixtures above and below are unavailable.
pub(super) fn direct_row(id: &str, generation: i64) -> crate::store::StoredSession {
    crate::store::StoredSession {
        id: id.to_string(),
        title: id.to_string(),
        created_at: 1,
        last_activity_at: 1,
        last_work_started_at: 0,
        creation_seq: 0,
        cwd: "/tmp".to_string(),
        canonical_cwd: None,
        // As the helm composes an Antigravity (Farhelm) launch: no resume
        // command, since it resumes over its protocol.
        launch: SessionLaunch::Agent {
            selection: farhelm_proto::LaunchSelection {
                guarded_reviewer: None,
                harness: farhelm_proto::LaunchHarness::AntigravityAcp,
                custom_agent: None,
                model: None,
                effort: None,
                permissions: Some(farhelm_proto::LaunchPermission::Yolo),
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            },
            start: vec![
                "agy".to_string(),
                "acp".to_string(),
                "--dangerously-skip-permissions".to_string(),
            ],
            resume: None,
            custom_reporting: None,
        },
        terminal_address: String::new(),
        terminal_kind: crate::store::TerminalKind::AgentHost,
        outcome: LastOutcome::Launching,
        captured_conversation: None,
        generation,
        agent_instance: None,
        launch_scoped: true,
        launch_boot_ended: false,
        failed_before_host: false,
        launch_hooked: false,
        handoff_marker_expected: false,
        omp_launch_program: None,
        omp_reporter_asset: None,
        capture_ownership_version: 0,
        conversation_source: None,
        tracking_skip: None,
        persistent_hook_setup: Default::default(),
        setup_persistent_hooks_on_create: false,
    }
}

/// A rejected withdrawal must not change the offer. Once it succeeds,
/// even an entry built from a pre-withdrawal row and a second database
/// connection must agree that there is nothing to resume.
#[farhelm_testtrace::test]
async fn an_unconfirmed_root_withdraws_only_its_own_generations_capture() {
    use crate::service::DirectCapture;

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let mut row = direct_row("s1", 3);
    row.launch = codex_direct_launch(None);
    row.conversation_source = Some("hook".into());
    row.captured_conversation = Some("old-root".into());
    sup.store.insert_session(row, None).await.unwrap();
    let binding = |generation| {
        DirectCapture::new(
            "s1",
            generation,
            &sup.store,
            &sup.capture_locks,
            &sup.may_record,
        )
    };
    let old = || CaptureState::Reported {
        conversation: "old-root".into(),
        ownership_version: 0,
    };
    let runtime = binding(3);
    let mirror = runtime.mirror(old());
    let capture = || {
        mirror
            .lock()
            .unwrap()
            .committed_conversation()
            .map(str::to_owned)
    };
    assert!(sup.may_record());
    assert_eq!(capture().as_deref(), Some("old-root"));
    let db = rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
    let read = || -> (Option<String>, Option<String>, i64) {
        db.query_row(
            "SELECT captured_conversation, conversation_source, capture_ownership_version \
             FROM sessions WHERE id = 's1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap()
    };
    let before = (Some("old-root".to_owned()), Some("hook".to_owned()), 0);
    assert_eq!(read(), before);
    assert!(binding(2).withdraw(|| false).await.is_err());
    assert!(runtime.withdraw(|| true).await.is_err());
    assert_eq!(read(), before);
    db.execute_batch(
        "CREATE TRIGGER refuse_withdrawal BEFORE UPDATE OF captured_conversation ON sessions
         WHEN NEW.captured_conversation IS NULL
         BEGIN SELECT RAISE(ABORT, 'injected withdrawal failure'); END;",
    )
    .unwrap();
    let error = runtime.withdraw(|| false).await.unwrap_err();
    assert!(format!("{error:#}").contains("injected withdrawal failure"));
    assert_eq!(capture().as_deref(), Some("old-root"));
    assert_eq!(read(), before);
    db.execute_batch("DROP TRIGGER refuse_withdrawal").unwrap();
    runtime.withdraw(|| false).await.unwrap();
    assert_eq!(capture(), None);
    assert_eq!(read(), (None, None, 0));

    // A supervisor restarting after the host accepted its checkpoint
    // can finish the same write before the reload publishes its entry.
    let adopted = binding(3);
    adopted.withdraw(|| false).await.unwrap();
    assert!(
        adopted
            .mirror(old())
            .lock()
            .unwrap()
            .committed_conversation()
            .is_none()
    );
}

/// A supervisor can disappear after the host accepted the opening but
/// before it withdrew the previous capture. Hold the claim on both
/// sides of that interruption. Neither the live nor the adopting
/// runtime may show the new root before supervisor.db has forgotten
/// the old one.
#[farhelm_testtrace::test]
async fn a_codex_opening_waits_for_withdrawal_even_after_adoption() {
    use crate::direct_agent::runtime::{
        Link,
        tests::{codex::peer, finish_codex_opening},
    };

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let host = peer("adopt").await;
    let id = host.config.tag.session_id.as_str();
    let mut row = direct_row(id, 1);
    row.launch = codex_direct_launch(None);
    row.captured_conversation = Some("before".into());
    row.conversation_source = Some("hook".into());
    sup.store.insert_session(row, None).await.unwrap();
    let locks = &sup.capture_locks;
    let start =
        || sup.start_direct_runtime(id, 1, None, AgentKind::CodexDirect, &host.config.socket);
    let first = start();
    let holder = locks.claim(id).await;
    let before = locks.claims_for_test(id);
    finish_codex_opening(&host, &first).await;
    tokio::time::timeout(WAIT, locks.claims_reached_for_test(id, before + 1))
        .await
        .expect("the live runtime reached withdrawal");
    assert_eq!(first.status().link, Link::Connected);
    assert!(first.attach().is_err(), "no snapshot during withdrawal");
    first.close();
    drop(holder);
    until(&first, "the first runtime to release the host", |s| {
        matches!(s.link, Link::Closed { .. })
    })
    .await;
    // Shutdown raced withdrawal, not the host save. A lost acknowledgement
    // would leave the old capture eligible for a restart.
    assert!(first.known_run().recovery.run.unconfirmed);
    let row = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(row.captured_conversation.as_deref(), Some("before"));

    let holder = locks.claim(id).await;
    let before = locks.claims_for_test(id);
    let adopted = start();
    tokio::time::timeout(WAIT, locks.claims_reached_for_test(id, before + 1))
        .await
        .expect("adoption repeated withdrawal");
    assert!(
        adopted.attach().is_err(),
        "the host checkpoint alone cannot release the snapshot"
    );
    drop(holder);
    until(&adopted, "an idle adopted root", |s| {
        s.link == Link::Connected && s.session_status() == SessionStatus::Idle
    })
    .await;
    assert!(adopted.attach().is_ok());
    assert!(adopted.status().core.unwrap().conversation.is_none());
    assert!(adopted.restart_decision().unconfirmed);
    assert!(
        sup.store
            .session(id)
            .await
            .unwrap()
            .unwrap()
            .captured_conversation
            .is_none()
    );
    adopted.close();
    until(&adopted, "adopting runtime close", |s| {
        matches!(s.link, Link::Closed { .. })
    })
    .await;
}

/// A tick sampled a resumable root just before the switch. Put that
/// tick behind the withdrawal on the real claim and prove it cannot
/// write its stale sample back. A confirmed first turn can still use
/// the ordinary capture path to publish the new root.
#[farhelm_testtrace::test]
async fn a_withdrawal_serializes_with_conversation_reports() {
    use crate::direct_agent::{DirectStatus, runtime::Link};

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let mut row = direct_row("s1", 0);
    row.launch = codex_direct_launch(None);
    row.captured_conversation = Some("before".into());
    row.conversation_source = Some("hook".into());
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.info.launch = row.launch.clone();
    entry.snapshot = IntegrationSnapshot::of(&row.launch);
    entry.info.agent_kind = entry.snapshot.kind;
    sup.store.insert_session(row, None).await.unwrap();
    let capture = crate::service::DirectCapture::new(
        "s1",
        0,
        &sup.store,
        &sup.capture_locks,
        &sup.may_record,
    );
    entry.run.capture = capture.mirror(CaptureState::Reported {
        conversation: "before".into(),
        ownership_version: 0,
    });
    let status = |conversation: Option<&str>| {
        let mut core = idle_core_status();
        core.conversation = conversation.map(str::to_owned);
        DirectStatus {
            link: Link::Connected,
            core: Some(core),
            refused_before: false,
        }
    };
    let runtime = DirectAgentHandle::reporting(status(Some("pending")));
    entry.direct = Some(runtime.clone());
    let entry = Arc::new(entry);
    let locks = &sup.capture_locks;
    let before = locks.claims_for_test("s1");
    let holder = locks.claim("s1").await;
    let pending = capture.clone();
    let withdrawal = tokio::spawn(async move { pending.withdraw(|| false).await });
    tokio::time::timeout(WAIT, locks.claims_reached_for_test("s1", before + 2))
        .await
        .expect("withdrawal waiting on admission");
    let tick = tokio::spawn({
        let sup = Arc::clone(&sup);
        let entry = Arc::clone(&entry);
        async move { sup.commit_direct_conversation(&entry).await }
    });
    tokio::time::timeout(WAIT, locks.claims_reached_for_test("s1", before + 3))
        .await
        .expect("tick sampled pending root");
    runtime.report(status(None));
    drop(holder);
    withdrawal.await.unwrap().unwrap();
    tick.await.unwrap();
    assert_eq!(
        sup.store
            .session("s1")
            .await
            .unwrap()
            .unwrap()
            .captured_conversation,
        None
    );
    assert!(
        entry
            .run
            .capture
            .lock()
            .unwrap()
            .committed_conversation()
            .is_none()
    );
    runtime.report(status(Some("after")));
    sup.commit_direct_conversation(&entry).await;
    assert_eq!(
        sup.store
            .session("s1")
            .await
            .unwrap()
            .unwrap()
            .captured_conversation
            .as_deref(),
        Some("after")
    );
    assert_eq!(
        entry.run.capture.lock().unwrap().committed_conversation(),
        Some("after")
    );

    // A refused Clear reports the same ID on the same handle. Its
    // earlier successful write mustn't suppress the new admission.
    use crate::service::status::session_restart_offer;
    assert_eq!(session_restart_offer(&entry), RestartOffer::Resume);
    runtime.report(status(None));
    capture.withdraw(|| false).await.unwrap();
    assert_eq!(session_restart_offer(&entry), RestartOffer::NotCaptured);
    assert!(
        sup.store
            .session("s1")
            .await
            .unwrap()
            .unwrap()
            .captured_conversation
            .is_none()
    );
    runtime.report(status(Some("after")));
    sup.commit_direct_conversation(&entry).await;
    assert_eq!(session_restart_offer(&entry), RestartOffer::Resume);
    assert_eq!(
        sup.store
            .session("s1")
            .await
            .unwrap()
            .unwrap()
            .captured_conversation
            .as_deref(),
        Some("after")
    );
}

/// Plant session row `id` at launch generation 1 for an Antigravity (Farhelm)
/// agent whose host runs `SH_AGENT` from `checkpoint`, recorded at that
/// host's socket, with `captured` as its captured conversation, then start
/// a supervisor that reloads it. That supervisor owns the state directory,
/// so it adopts the host with a runtime of its own (R-1PMHJ), and its scope
/// manager records every operation and reports a signalled scope gone.
#[cfg(target_os = "linux")]
async fn stored_direct_session(
    state: &StateDir,
    checkpoint: Vec<u8>,
    captured: Option<&str>,
) -> StoredDirect {
    stored_direct_session_running(state, SH_AGENT, checkpoint, captured).await
}

/// [`stored_direct_session`] with the host's child running `sh -c script`
/// in place of `SH_AGENT`, for a test that needs a hold on the agent's
/// process (its pid written to a file, say).
#[cfg(target_os = "linux")]
async fn stored_direct_session_running(
    state: &StateDir,
    script: &str,
    checkpoint: Vec<u8>,
    captured: Option<&str>,
) -> StoredDirect {
    stored_direct_session_with(state, script, checkpoint, captured, FaultHooks::default()).await
}

/// [`stored_direct_session_running`] whose reloading supervisor carries
/// `faults`, for a test that fails a step on purpose (an agent host's
/// shutdown, say). Only the reloading supervisor gets them: the one that
/// plants the row does nothing they could affect.
#[cfg(target_os = "linux")]
async fn stored_direct_session_with(
    state: &StateDir,
    script: &str,
    checkpoint: Vec<u8>,
    captured: Option<&str>,
    faults: FaultHooks,
) -> StoredDirect {
    stored_direct_session_prepared(state, script, checkpoint, captured, faults, || {}).await
}

/// [`stored_direct_session_with`] that runs `before_reload` once the host
/// runs and its row is stored, before the reloading supervisor starts: for
/// a test that changes the state directory under the reload (the agent
/// socket directory's shape, say).
#[cfg(target_os = "linux")]
async fn stored_direct_session_prepared(
    state: &StateDir,
    script: &str,
    checkpoint: Vec<u8>,
    captured: Option<&str>,
    faults: FaultHooks,
    before_reload: impl FnOnce(),
) -> StoredDirect {
    stored_direct_session_shaped(
        state,
        script,
        checkpoint,
        captured,
        faults,
        true,
        None,
        before_reload,
    )
    .await
}

/// [`stored_direct_session_running`] for a launch made with no scope, on a
/// platform without scopes (`ScopeManager::disabled`): the shape of macOS,
/// where the process sweep is the whole of cleanup and reaches only a marked
/// process or the tree of a root it is given (R-VWAAM).
#[cfg(target_os = "linux")]
async fn stored_unscoped_direct_session(
    state: &StateDir,
    script: &str,
    captured: Option<&str>,
) -> StoredDirect {
    stored_direct_session_shaped(
        state,
        script,
        launch(None),
        captured,
        FaultHooks::default(),
        false,
        None,
        || {},
    )
    .await
}

/// What a supervisor starts a Restart's new agent host from.
pub(super) struct RestartPrograms {
    /// Runs as the launch shim, so it is the new host's child: the agent.
    shim: PathBuf,
    /// The host program.
    host: PathBuf,
}

impl RestartPrograms {
    /// Real agent hosts, started from this test binary, whose agent runs the
    /// sh script `agent`, whatever the shim's arguments say.
    pub(super) fn running(state: &StateDir, agent: &str) -> Self {
        Self {
            shim: executable(state, "fake-farhelm", agent),
            host: crate::hosts::test_program::unit_test_host_program(),
        }
    }
}

/// Write `script` as an executable sh program called `name` in `state`, and
/// return its path.
pub(super) fn executable(state: &StateDir, name: &str, script: &str) -> PathBuf {
    let path = state.path().join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{script}")).expect("write the program");
    std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("make the program executable");
    path
}

/// The fixture behind [`stored_direct_session_prepared`] and
/// [`stored_unscoped_direct_session`]: with `scoped`, the row records a
/// scoped launch and the reloading supervisor's fake scope manager reports
/// a signalled scope gone; without, the row records an unscoped launch and
/// the platform has no scopes. With `restart`, the reloading
/// supervisor can start new agent hosts, from the programs it names; without
/// it every new host start fails.
#[cfg(target_os = "linux")]
#[allow(clippy::too_many_arguments)] // One private fixture; its thin wrappers name the common shapes.
pub(super) async fn stored_direct_session_shaped(
    state: &StateDir,
    script: &str,
    checkpoint: Vec<u8>,
    captured: Option<&str>,
    faults: FaultHooks,
    scoped: bool,
    restart: Option<RestartPrograms>,
    before_reload: impl FnOnce(),
) -> StoredDirect {
    let mut row = direct_row(&uuid::Uuid::new_v4().to_string(), 1);
    row.captured_conversation = captured.map(str::to_string);
    row.outcome = LastOutcome::Running;
    stored_direct_session_from_row(
        state,
        script,
        checkpoint,
        row,
        faults,
        scoped,
        restart,
        before_reload,
    )
    .await
}

/// Like [`stored_direct_session_shaped`], with a row supplied by the test.
/// Restart checks the working directory that reload copied into the live entry,
/// so the test must set it before reload. The fixture fills in the address,
/// scope flag from this launch. The caller supplies the outcome seen on reload.
#[cfg(target_os = "linux")]
#[allow(clippy::too_many_arguments)]
async fn stored_direct_session_from_row(
    state: &StateDir,
    script: &str,
    checkpoint: Vec<u8>,
    mut row: crate::store::StoredSession,
    faults: FaultHooks,
    scoped: bool,
    restart: Option<RestartPrograms>,
    before_reload: impl FnOnce(),
) -> StoredDirect {
    use crate::direct_agent::runtime::tests::agent_host_in;
    let id = row.id.clone();
    let socket = agent_host_in(state.path(), &id, row.generation, script, checkpoint).await;
    let name = socket
        .file_name()
        .and_then(|name| name.to_str())
        .expect("a host name")
        .to_string();
    {
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .expect("supervisor");
        row.terminal_address = name;
        row.launch_scoped = scoped;
        sup.store
            .insert_session(row, None)
            .await
            .expect("insert the session's row");
    }
    before_reload();
    let scope_ops = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&scope_ops);
    let sink: crate::scope::ScopeOpSink = Arc::new(move |op| sink.lock().unwrap().push(op.clone()));
    let scopes = if scoped {
        crate::scope::ScopeManager::fake_vanishing_after_signal("SIGTERM", sink)
    } else {
        crate::scope::ScopeManager::disabled()
    };
    let (shim, host_program) = match restart {
        Some(RestartPrograms { shim, host }) => (shim, Some(host)),
        None => (dummy_exe(), None),
    };
    let sup = Supervisor::new_with_seams(
        state.path(),
        shim,
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(scopes),
            faults,
            host_program,
            ..SupervisorSeams::default()
        },
    )
    .await
    .expect("reopen the supervisor");
    assert!(sup.owns_state_dir(), "premise: the reload adopts the host");
    StoredDirect {
        sup,
        id,
        socket,
        scope_ops,
    }
}

/// The first process owns a real supervisor while the SDK waits for
/// approval. Its replacement gets only the state directory and session
/// ID. Replaying the prompt or starting a fresh host would lose the
/// original callback even if the user saw the same question again.
/// Compact on both sides of Clear so a stale session ID or summary
/// cannot stand in for the new conversation.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "only scripts/claude-host-proof, in isolated Podman or on a disposable Mac"]
async fn isolated_claude_driver() {
    use crate::direct_agent::runtime::tests::{
        agent_host_info, isolated_after_reload, isolated_clear, isolated_compact,
        isolated_first_write,
    };
    assert_eq!(std::env::var("FH_PROOF_ISOLATED").as_deref(), Ok("1"));
    let farhelm = PathBuf::from(std::env::var_os("FH_PROOF_FARHELM").unwrap());
    let programs = || SupervisorSeams {
        host_program: Some(farhelm.clone()),
        launch_shell: Some("/tmp/login".into()),
        user_home: Some(std::env::var_os("HOME").unwrap().into()),
        scopes: Arc::new(crate::scope::ScopeManager::disabled()),
        ..Default::default()
    };
    if let Some(path) = std::env::var_os("FH_PROOF_STATE") {
        let sup = Supervisor::new_with_seams(
            std::path::Path::new(&path),
            farhelm.clone(),
            SupervisorTimeouts::default(),
            programs(),
        )
        .await
        .unwrap();
        assert!(sup.owns_state_dir());
        // Give the supervisor exactly what a trusted Guarded selection
        // compiles to. No installation paths or checkpoint are injected.
        let mut launch = direct_row("unused", 1).launch;
        let SessionLaunch::Agent {
            selection, start, ..
        } = &mut launch
        else {
            unreachable!()
        };
        selection.harness = farhelm_proto::LaunchHarness::ClaudeDirect;
        selection.permissions = Some(farhelm_proto::LaunchPermission::Guarded);
        selection.workspace_trust = Some(true);
        selection.model = Some("sonnet".into());
        *start = farhelm_proto::launch::claude_adapter_command(None).unwrap();
        let created = sup
            .create_session(
                CreateInputs {
                    setup_persistent_hooks: false,
                    synthetic_prompt: true,
                    prompt: Some("proof-one".into()),
                    extra_instructions: None,
                    named_start: None,
                    // /tmp is itself a link on macOS. The helm sends the
                    // resolved spelling, which is the only one accepted.
                    cwd: Path::new("/tmp/project")
                        .canonicalize()
                        .unwrap()
                        .to_str()
                        .unwrap(),
                    github_checkout: None,
                    launch,
                    title: None,
                    cols: 80,
                    rows: 24,
                },
                Some(create_claim("isolated")),
            )
            .await
            .unwrap();
        let runtime = published_runtime(&sup, &created.id).await;
        std::fs::write("/tmp/session-id", &created.id).unwrap();
        isolated_first_write(runtime).await;
        return;
    }
    let state = StateDir::new();
    let status = tokio::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "service::core::tests::direct_agents::isolated_claude_driver",
            "--nocapture",
        ])
        .env("FH_PROOF_STATE", state.path())
        .kill_on_drop(true)
        .status()
        .await
        .unwrap();
    assert!(status.success());
    // Read Info only between owners. Connecting while a supervisor
    // holds the socket would itself force another adoption.
    let id = std::fs::read_to_string("/tmp/session-id").unwrap();
    let agents = crate::hosts::agents_dir(state.path());
    let sockets: Vec<_> = std::fs::read_dir(agents)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    let [socket] = sockets.as_slice() else {
        panic!("expected one host: {sockets:?}")
    };
    let before = agent_host_info(socket).await;
    assert_eq!(before.child_exit, None);
    let cli = isolated_cli(before.child_pid);
    let sup = Supervisor::new_with_seams(
        state.path(),
        farhelm.clone(),
        SupervisorTimeouts::default(),
        programs(),
    )
    .await
    .unwrap();
    assert!(sup.owns_state_dir());
    let runtime = published_runtime(&sup, &id).await;
    isolated_after_reload(runtime.clone()).await;
    let adapter = runtime.pinned_child_root().unwrap().unwrap();
    assert_eq!(adapter.pid, before.child_pid);
    assert_eq!(isolated_cli(adapter.pid), cli);

    // A missing helm snapshot must fail before touching the live Query.
    let conversation = runtime.reading().conversation.expect("confirmed Claude ID");
    let source = sup.sessions.lock().await[&id].info.launch.clone();
    let error = sup
        .restart_session(&id, true, None, None)
        .await
        .unwrap_err();
    assert!(
        error.to_string().contains("saved Claude (Farhelm) launch"),
        "{error:#}"
    );
    assert_eq!(isolated_cli(adapter.pid), cli);

    // Leave the runtime attached until Stop. Closing it first would
    // exercise recovery from a lost connection instead of normal Stop.
    let reply = super::host_terminals::control_reply(
        &sup,
        ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            req_id: 1,
            session_id: id.clone(),
            failed_run: None,
            refuse_if_tabs_open: false,
            refuse_if_agent_running: false,
            refuse_if_working: false,
        },
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionStopped { .. }),
        "{reply:?}"
    );
    assert_eq!(adapter.recheck(), Ok(None));
    assert_eq!(cli.recheck(), Ok(None));
    let after = agent_host_info(socket).await;
    assert!(after.child_exit.is_some());
    assert_eq!(before.child_pid, after.child_pid);
    assert_eq!(before.host_pid, after.host_pid);

    // No old process can answer this prompt. The provider also checks
    // that the new CLI recovered history rather than starting fresh.
    sup.restart_session(&id, false, None, Some(source.clone()))
        .await
        .unwrap();
    let resumed = published_runtime(&sup, &id).await;
    let adapter = resumed.pinned_child_root().unwrap().unwrap();
    crate::direct_agent::runtime::tests::isolated_cold_prompt(resumed.clone(), &conversation).await;
    isolated_compact(&resumed, &conversation, "before-clear").await;
    isolated_clear(resumed.clone()).await;

    // Neither ID from the reset proves that a turn was saved. Even
    // with permission to stop, Restart must refuse here.
    let snapshot = sup.session_snapshot(&id).await.unwrap().unwrap();
    assert!(snapshot.captured_conversation.is_none());
    assert_eq!(snapshot.restart_offer, RestartOffer::NotCaptured);
    sup.restart_session(&id, true, None, Some(source.clone()))
        .await
        .unwrap_err();
    let saved =
        crate::direct_agent::runtime::tests::isolated_after_clear(resumed.clone(), &conversation)
            .await;
    assert_eq!(
        resumed.pinned_child_root().unwrap().unwrap().pid,
        adapter.pid
    );
    eprintln!("explicit Clear opened a new session on the same adapter");
    isolated_compact(&resumed, &saved, "after-clear").await;
    let stop = async |req_id| {
        let reply = super::host_terminals::control_reply(
            &sup,
            ControlMsg::StopSession {
                expected_agent: farhelm_proto::AgentTarget::Exact(None),
                req_id,
                session_id: id.clone(),
                failed_run: None,
                refuse_if_tabs_open: false,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
        )
        .await;
        assert!(
            matches!(reply, ControlMsg::SessionStopped { .. }),
            "{reply:?}"
        );
    };
    stop(2).await;
    assert_eq!(adapter.recheck(), Ok(None));
    sup.restart_session(&id, false, None, Some(source))
        .await
        .unwrap();
    let last = published_runtime(&sup, &id).await;
    crate::direct_agent::runtime::tests::isolated_resume_after_clear(last, &saved).await;
    stop(3).await;
}

/// Pin the actual CLI across adoption and Stop. Nothing else
/// may run this CLI image during the proof, which a container ensures on
/// Linux. On a Mac the person running it has to close other sessions.
fn isolated_cli(adapter: u32) -> crate::hosts::terminal::ProcessRoot {
    let image = std::env::var_os("FH_PROOF_CLI").unwrap();
    let image = Path::new(&image).canonicalize().unwrap();
    let (table, _) = crate::procs::snapshot().unwrap();
    let mut children = table.into_iter().filter_map(|(pid, (parent, start))| {
        let running = crate::procs::process_image(pid).ok()?;
        if running.path != image {
            return None;
        }
        assert_eq!(parent, adapter);
        assert_eq!(
            crate::procs::ProcessIdentity::read(pid),
            Some(crate::procs::ProcessIdentity { pid, start })
        );
        Some(crate::hosts::terminal::ProcessRoot { pid, start })
    });
    let cli = children.next().expect("the adapter has a live Claude CLI");
    assert!(children.next().is_none(), "multiple Claude processes");
    cli
}

/// The runtime session `id`'s entry on `sup`'s session map holds.
pub(super) async fn published_runtime(sup: &Supervisor, id: &str) -> DirectAgentHandle {
    sup.sessions.lock().await[id]
        .direct
        .clone()
        .expect("the session has a runtime")
}

/// A socket path in `state` that the agent socket directory check passes:
/// `<state>/agents/host`, with no `agents` directory created. For refusal
/// tests whose wording must depend only on the runtime's status, since
/// Stop, Restart and Delete check a retrying runtime's directory live
/// (`direct_agents::retrying_host_refusal`).
fn socket_passing_the_check(state: &StateDir) -> PathBuf {
    crate::hosts::agents_dir(state.path()).join("host")
}

/// Why: Restart resumes the conversation in the store, and its
/// decision-time capture is what puts the runtime's latest report there.
/// A tick that has taken the report up but not yet written it must not let
/// that capture return early: after a conversation clear (R-BWGME) the
/// store still names the conversation the user left, and the Restart would
/// resume it (R-H4XZZ).
///
/// Specified: with the session's capture claim held, a tick's commit of
/// the runtime's `s1` over the captured `c-1` waits on the claim, and a
/// second commit (Restart's decision-time one) started after it waits too
/// rather than returning; once the claim is let go, the second commit
/// returns with `s1` in the store.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restarts_capture_waits_for_a_commit_in_flight() {
    let state = StateDir::new();
    let stored = stored_direct_session(&state, launch(None), Some("c-1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the agent to report its conversation", |status| {
        status
            .core
            .as_ref()
            .and_then(|core| core.conversation.as_deref())
            == Some("s1")
    })
    .await;
    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    let locks = Arc::clone(&stored.sup.capture_locks);
    let before = locks.claims_for_test(&stored.id);
    let holder = locks.claim(&stored.id).await;
    let commit = || {
        let sup = Arc::clone(&stored.sup);
        let entry = Arc::clone(&entry);
        tokio::spawn(async move { sup.commit_direct_conversation(&entry).await })
    };

    let tick = commit();
    tokio::time::timeout(WAIT, locks.claims_reached_for_test(&stored.id, before + 2))
        .await
        .expect("the tick's commit never reached the capture claim");
    let restart = commit();
    let waited =
        tokio::time::timeout(WAIT, locks.claims_reached_for_test(&stored.id, before + 3)).await;
    assert!(
        waited.is_ok() && !restart.is_finished(),
        "Restart's capture returned while the tick's commit was in flight"
    );

    drop(holder);
    restart.await.expect("Restart's commit");
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.captured_conversation.as_deref(), Some("s1"));
    tick.await.expect("the tick's commit");
    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the host");
}

/// Why: Restart resumes the conversation in the store and carries the
/// transcript the runtime holds; when the two are different conversations
/// (a clear that finished after the decision-time capture, or a
/// conversation the capture refused), the restarted agent would resume one
/// conversation under another's transcript, and after a clear that is the
/// conversation the user left (R-K32D7, R-BWGME). Refusing stops nothing.
///
/// Specified: a reloaded session captured as `c-1` whose agent reports a
/// conversation ID the capture refuses (not printable ASCII; one too long
/// to capture no longer opens at all, R-PS4ZX) is refused by a
/// consented Restart with a `Conflict` saying that conversation cannot be
/// recorded or resumed and naming `c-1`, the one recorded before it, as
/// the conversation to name; no scope is signalled, the row keeps `c-1` and its
/// generation, and the runtime is not replaced.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_never_carries_one_conversation_into_another() {
    // Short enough to open (the 128-byte opening bound is size only), but
    // the capture takes only printable ASCII.
    let refused_id = "conversation-\u{e9}";
    let script = SH_AGENT.replacen(
        "'{\"sessionId\":\"'\"$session\"'\"",
        &format!("'{{\"sessionId\":\"{refused_id}\""),
        1,
    );
    assert_ne!(script, SH_AGENT, "premise: the agent names the refused ID");
    let state = StateDir::new();
    let stored = stored_direct_session_running(&state, &script, launch(None), Some("c-1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the agent to report its conversation", |status| {
        status
            .core
            .as_ref()
            .and_then(|core| core.conversation.as_deref())
            == Some(refused_id)
    })
    .await;

    let error = stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect_err("the run's conversation is not the stored one");
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused.message.contains("cannot record")
            && refused.message.contains("cannot be resumed")
            && refused.message.contains("Restart with… and enter “c-1”."),
        "{}",
        refused.message
    );
    assert!(!any_kill(&stored.scope_ops), "nothing was stopped");
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.captured_conversation.as_deref(), Some("c-1"));
    assert_eq!(row.generation, 1);
    assert_eq!(
        published_runtime(&stored.sup, &stored.id).await,
        runtime,
        "the runtime was not replaced"
    );
    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the host");
}

/// Why: what a Restart carries must match what it resumes (R-BQ832), but
/// a refusal must never outlive what it waits for, and must name a way out
/// that works: a conversation the capture refuses can never be resumed, so
/// "try again" would refuse forever. (A runtime still catching up with its
/// host after a reconnect is never asked: it installs no core until it has,
/// R-K32D7.)
///
/// Specified: given no run, `restart_carry` carries nothing. An unnamed
/// Restart of a run in a different conversation from `c-1` is refused.
/// If the capture would record it, the refusal says "Try again shortly."
/// Otherwise it says it cannot be resumed and names `c-1`. A
/// named Restart, or a run in `c-1`, carries the run's transcript, ending
/// with the Restart separator.
#[farhelm_testtrace::test]
fn a_restarts_carried_transcript_matches_what_it_resumes() {
    use crate::direct_agent::runtime::CarriedRun;
    use crate::service::core::direct_agents::{RunSource, restart_carry};

    let transcript = vec![DirectAgentOutput::Notice {
        kind: NoticeKind::Info,
        text: "the run".to_string(),
    }];
    let separated = [transcript.clone(), vec![separator()]].concat();
    let run = |conversation: Option<&str>| CarriedRun {
        transcript: transcript.clone(),
        warnings: Vec::new(),
        conversation: conversation.map(str::to_string),
        ..Default::default()
    };
    let harness = farhelm_proto::LaunchHarness::AntigravityAcp;
    let carry = |run: Option<CarriedRun>, named: bool| {
        restart_carry(run, named, "c-1", harness, RunSource::Live).map(|run| run.transcript)
    };

    assert_eq!(carry(None, false).expect("no runtime"), Vec::new());

    // A decision can still hold the old capture when the new root
    // has no resumable name. Treating that like an ordinary nameless
    // run would attach the cleared transcript to the old ID.
    let mut unconfirmed = run(None);
    unconfirmed.unconfirmed = true;
    assert_eq!(
        carry(Some(unconfirmed.clone()), false).unwrap_err().kind,
        ErrorKind::Conflict
    );
    // Replace discards history. A missing confirmation mustn't direct
    // the user there when only the captured root can be resumed.
    let refusal = restart_carry(
        Some(unconfirmed),
        false,
        "c-1",
        LaunchHarness::ClaudeDirect,
        RunSource::Live,
    )
    .unwrap_err();
    assert_eq!(refusal.kind, ErrorKind::Conflict);
    assert!(
        refusal.message.contains("Start a new session") && !refusal.message.contains("Replace"),
        "{}",
        refusal.message
    );

    // Splitting off the warnings of a failed start can expose the
    // previous divider. There's nothing to divide a second time.
    let mut failed = run(None);
    failed.transcript = separated.clone();
    failed.warnings.push(DirectAgentOutput::Notice {
        kind: NoticeKind::Warning,
        text: "before the failure".into(),
    });
    assert_eq!(
        restart_carry(Some(failed.clone()), false, "c-1", harness, RunSource::Live).unwrap(),
        failed
    );

    let moved = carry(Some(run(Some("s2"))), false).expect_err("moved");
    // A lost Claude host cannot recover through the named-ID editor.
    for source in [RunSource::Gone, RunSource::EarlierLaunch] {
        let reason = restart_carry(
            Some(run(Some("s2"))),
            false,
            "c-1",
            LaunchHarness::ClaudeDirect,
            source,
        )
        .unwrap_err()
        .message;
        assert!(
            reason.contains("differs from the one saved for Restart")
                && reason.contains("Start a new session")
                && !reason.contains("s2")
                && !reason.contains("c-1"),
            "{reason}"
        );
    }
    assert_eq!(moved.kind, ErrorKind::Conflict);
    assert!(
        moved.message.contains("hasn't recorded yet")
            && moved.message.ends_with("Try again shortly."),
        "{}",
        moved.message
    );
    let refused = carry(Some(run(Some("bad id"))), false).expect_err("unrecordable");
    assert!(
        refused.message.contains("cannot be resumed")
            && refused.message.contains("Restart with… and enter “c-1”.")
            && !refused.message.to_ascii_lowercase().contains("try again"),
        "{}",
        refused.message
    );

    assert_eq!(
        carry(Some(run(Some("s2"))), true).expect("named"),
        separated
    );
    assert_eq!(
        carry(Some(run(Some("c-1"))), false).expect("the same"),
        separated
    );
}

/// The Restart separator a carried transcript ends its earlier run with (R-TK73X).
fn separator() -> DirectAgentOutput {
    DirectAgentOutput::Notice {
        kind: NoticeKind::Info,
        text: crate::service::core::direct_agents::RESTART_SEPARATOR.to_string(),
    }
}

/// Why: a Restart ends the process that ran the earlier run, so a tool
/// call it left open will never finish; carried verbatim, it draws as
/// running above the separator for as long as the transcript keeps it
/// (R-TK73X). The earlier run's metadata and plan updates draw nothing,
/// since the new run announces its own, yet each would still take a share
/// of the new run's bounded transcript (R-PS4ZX).
///
/// Specified: the carried transcript of a run with a finished call, two
/// open calls (one reported started twice), a metadata update, a plan
/// update and an exit keeps every other event in order, drops the metadata
/// and plan updates, and ends with one cancelled finish per open call, in
/// the order the calls started, and then the Restart separator. Only the
/// observed finish carries a timestamp. Dating the synthetic cancellations
/// would charge time up to Restart to tools that might have ended earlier.
#[farhelm_testtrace::test]
fn a_restart_closes_the_earlier_runs_open_tool_calls_and_drops_its_state_updates() {
    use crate::direct_agent::runtime::CarriedRun;
    use crate::service::core::direct_agents::{RunSource, restart_carry};
    use farhelm_proto::direct_agent::{SessionMeta, ToolKind, ToolOutcome};

    let started = |id: &str| DirectAgentOutput::ToolCallStarted {
        diff_totals: None,
        omitted_parts: 0,
        started_at_ms: Some(10),
        id: id.to_string(),
        kind: ToolKind::Execute,
        title: format!("call {id}"),
        locations: Vec::new(),
        body: Vec::new(),
    };
    let finished =
        |id: &str, outcome: ToolOutcome, finished_at_ms| DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms,
            id: id.to_string(),
            outcome,
            body: None,
        };
    let exited = DirectAgentOutput::Exited {
        code: Some(0),
        signal: None,
    };
    let run = CarriedRun {
        transcript: vec![
            started("open-1"),
            DirectAgentOutput::SessionMetaUpdated(SessionMeta::default()),
            started("done"),
            finished("done", ToolOutcome::Completed, Some(20)),
            DirectAgentOutput::PlanUpdated {
                entries: Vec::new(),
            },
            started("open-2"),
            started("open-1"),
            exited.clone(),
        ],
        warnings: Vec::new(),
        conversation: Some("c-1".to_string()),
        ..Default::default()
    };

    let carried = restart_carry(
        Some(run),
        false,
        "c-1",
        LaunchHarness::AntigravityAcp,
        RunSource::Live,
    )
    .expect("carried");
    assert_eq!(
        carried.transcript,
        vec![
            started("open-1"),
            started("done"),
            finished("done", ToolOutcome::Completed, Some(20)),
            started("open-2"),
            started("open-1"),
            exited,
            finished("open-1", ToolOutcome::Cancelled, None),
            finished("open-2", ToolOutcome::Cancelled, None),
            separator(),
        ]
    );
}

/// A Restart names what the closed run still held below the separator,
/// where a load in the new run will repeat it. Even a host holding
/// nothing else needs to survive a failed start.
#[farhelm_testtrace::test]
fn a_restart_names_each_prompt_its_run_still_held() {
    use crate::direct_agent::runtime::tests::recovery_with_prompt;
    use crate::service::core::direct_agents::{RunSource, restart_carry};
    let mut run = recovery_with_prompt("alone", "first").run;
    assert!(run.transcript.is_empty());
    assert_eq!(run.warnings.len(), 1);
    assert!(
        matches!(&run.warnings[0], DirectAgentOutput::Notice {kind: NoticeKind::Warning, text} if text.contains("first"))
    );
    let mut only_list = run.clone();
    only_list.warnings.clear();
    assert!(only_list.has_history());
    let (record, list) = only_list.prompts.as_mut().unwrap();
    list.0.clear();
    record.accept("new".into(), 1);
    assert!(only_list.has_history(), "an open prompt alone is enough");
    let empty = restart_carry(
        Some(run.clone()),
        false,
        "c-1",
        LaunchHarness::AntigravityAcp,
        RunSource::Live,
    )
    .unwrap();
    assert!(empty.transcript.is_empty(), "no stray separator");
    let before = DirectAgentOutput::Notice {
        kind: NoticeKind::Info,
        text: "earlier".into(),
    };
    run.transcript.push(before.clone());
    let carried = restart_carry(
        Some(run),
        false,
        "c-1",
        LaunchHarness::AntigravityAcp,
        RunSource::Live,
    )
    .unwrap();
    assert_eq!(carried.transcript, [before, separator()]);
    assert_eq!(carried.warnings, empty.warnings);
    assert_eq!(carried.prompts, empty.prompts);
}

/// A clear completed while the earlier launches were being settled.
/// The transcript and any interrupted load must still match the
/// chosen conversation. Keep the warning for the later prompt
/// whether it waited until the close
/// or an exit had already settled it in the discarded transcript.
#[farhelm_testtrace::test]
fn a_clear_racing_restart_changes_only_the_transcript_choice() {
    use crate::direct_agent::runtime::tests::{
        closed_after_exit, recovery_with_prompt, restart_across_model_reply, said,
    };
    use crate::service::core::direct_agents::{RunSource, carry_at_close, restart_carry};
    // Guarded was confirmed before Restart chose. Only the last
    // model reply, after that choice, put us in the new conversation.
    let (decision, closed) = restart_across_model_reply();
    assert_eq!(decision.conversation.as_deref(), Some("conv-1"));
    assert_eq!(closed.conversation.as_deref(), Some("conv-2"));
    assert!(said(&closed.transcript).is_empty());
    let decided = restart_carry(
        Some(decision),
        false,
        "conv-1",
        LaunchHarness::AntigravityAcp,
        RunSource::Live,
    )
    .unwrap();
    let carried = carry_at_close(closed.clone(), decided, false, "conv-1");
    assert_eq!(carried.conversation.as_deref(), Some("conv-1"));
    assert_eq!(said(&carried.transcript), "I fixed the build.");
    assert_eq!(carried.prompts, closed.prompts);

    // Exercise both ways a later prompt can end up undelivered.
    let mut first = recovery_with_prompt("old", "before").run;
    first.conversation = Some("one".into());
    first.interrupted_load = Some("one".into());
    first.transcript.push(DirectAgentOutput::Notice {
        kind: NoticeKind::Info,
        text: "first conversation".into(),
    });
    let decided = restart_carry(
        Some(first),
        false,
        "one",
        LaunchHarness::AntigravityAcp,
        RunSource::Live,
    )
    .unwrap();
    for mut closed in [
        recovery_with_prompt("new", "after").run,
        closed_after_exit("new", "after"),
    ] {
        closed.conversation = Some("two".into());
        let carried = carry_at_close(closed.clone(), decided.clone(), false, "one");
        assert_eq!(carried.transcript, decided.transcript);
        assert_eq!(carried.interrupted_load.as_deref(), Some("one"));
        let named = undelivered(&carried.warnings);
        assert!(
            matches!(named.as_slice(), [one] if one.contains("after")),
            "{named:?}"
        );
        assert_eq!(carried.prompts, closed.prompts);
    }
}

/// Whether `ops` signalled any scope: what a sweep that stops an agent
/// does, and what a refused Restart must not.
#[cfg(target_os = "linux")]
pub(super) fn any_kill(ops: &std::sync::Mutex<Vec<crate::scope::ScopeOp>>) -> bool {
    ops.lock()
        .unwrap()
        .iter()
        .any(|op| matches!(op, crate::scope::ScopeOp::Kill { .. }))
}

// ---- A host the runtime stopped retrying ------------------------------------------

/// A shim failure outlives the shim. If a new supervisor can't read the
/// checkpoint, the recorded Error still has to let the user delete that
/// host. A foreign host or a later launch at the recorded address must
/// never supply the missing identity. A later launch belonging to this
/// session can be ended with fresh unconditional consent. A foreign one
/// still refuses. With no save, even a matching tag supplies no run ID.
/// Stop and both Delete routes should still explain which problem the
/// user has. Only the ordinary Delete route can offer an override.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_recorded_error_allows_delete_only_for_the_verified_agent_with_an_unreadable_checkpoint()
{
    use super::host_terminals::control_reply;
    use crate::direct_agent::runtime::tests::{
        agent_host_answers, agent_host_ended, agent_host_in,
    };
    use crate::direct_agent::runtime::{Link, Stopped, run_digest};
    use crate::hosts::agent_client::AgentConnection;
    use crate::hosts::client::ClientDeadlines;
    use crate::service::core::direct_agents::AgentLaunchRecord;
    use crate::service::status::entry_info;
    use farhelm_proto::{DeleteGuard, FailedRun};

    for (owner, generation, cause, explanation) in [
        (
            "s1",
            1,
            Stopped::NewerCheckpoint,
            "newer version of Farhelm saved",
        ),
        ("s2", 1, Stopped::OtherSession, "belongs to another session"),
        ("s1", 2, Stopped::LaterLaunch, "later run"),
        (
            "s1",
            1,
            Stopped::MissingCheckpoint,
            "no saved conversation for this session here",
        ),
    ] {
        let state = StateDir::new();
        let sup = open_failed_start(&state).await;
        let socket = agent_host_in(
            state.path(),
            owner,
            generation,
            "exit 127",
            (cause != Stopped::MissingCheckpoint).then(|| b"FHDA\x00\x15from the future".to_vec()),
        )
        .await;
        let row = failed_direct_row(&socket);
        // Delete ends hosts through their launch records. Plant the
        // record too so a successful reply has to end the real host.
        let artifacts = LaunchArtifacts::for_launch(state.path(), &row.id, row.generation);
        std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
        std::fs::write(
            artifacts.host(),
            AgentLaunchRecord {
                socket: crate::hosts::HostName::parse(&row.terminal_address).unwrap(),
                // An already-ended starter, as on reload after launch.
                starter: crate::hosts::HostProcess {
                    pid: std::process::id(),
                    start: 0,
                },
            }
            .encode(),
        )
        .unwrap();
        sup.store.insert_session(row, None).await.unwrap();
        drop(sup);

        let sup = open_failed_start(&state).await;
        let entry = sup.sessions.lock().await["s1"].clone();
        let runtime = entry.direct.as_ref().unwrap();
        until(
            runtime,
            "the permanent refusal",
            |s| matches!(s.link, Link::Unavailable { stopped: Some(why), .. } if why == cause),
        )
        .await;
        assert!(runtime.status().core.is_none());
        let shown = entry_info(&entry);
        assert!(
            matches!(&shown.status, SessionStatus::Error { detail, .. } if detail == "host refused")
        );
        let (connection, info) = AgentConnection::connect_with(&socket, ClientDeadlines::default())
            .await
            .expect("the refused host answers");
        drop(connection);
        assert_eq!(
            info.checkpoint_seq == 0,
            cause == Stopped::MissingCheckpoint
        );
        let verified = cause == Stopped::NewerCheckpoint;
        if verified {
            let expected = run_digest(b"agent-host\0", &info.tag);
            assert_eq!(shown.failed_run_guard(), Some(expected));
            assert_refuses_seal(&sup, FailedRun::Id([0; 16]), true).await;
            // A stale row can lack an identity the supervisor now has.
            // Refreshing the row fixes that. No override is appropriate.
            let reply = super::host_terminals::delete_with_force(
                &sup,
                "s1",
                DeleteGuard::FailedRun {
                    run: FailedRun::Unknown,
                    refuse_if_tabs_open: true,
                },
                false,
            )
            .await;
            assert!(
                matches!(
                    reply,
                    ControlMsg::Error {
                        kind: ErrorKind::Conflict,
                        ..
                    }
                ),
                "{reply:?}"
            );
        } else {
            assert_eq!(shown.failed_run_guard(), Some(FailedRun::Unknown));
        }
        let stop = control_reply(
            &sup,
            ControlMsg::StopSession {
                expected_agent: farhelm_proto::AgentTarget::Exact(None),
                req_id: 2,
                session_id: shown.id.clone(),
                failed_run: shown.failed_run_guard(),
                refuse_if_tabs_open: true,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
        )
        .await;
        let ControlMsg::Error {
            kind: ErrorKind::Conflict,
            message,
            ..
        } = &stop
        else {
            panic!("expected Stop to refuse: {stop:?}");
        };
        assert!(
            message.contains(explanation) && message.contains("Nothing was stopped."),
            "{stop:?}"
        );
        assert_eq!(
            message.contains("update Farhelm on this host"),
            verified,
            "{message}"
        );
        let needs_warning = matches!(cause, Stopped::LaterLaunch | Stopped::MissingCheckpoint);
        super::host_terminals::assert_delete_advice(message, needs_warning);
        assert_eq!(
            message.contains("If the session shows Error"),
            needs_warning,
            "{message}"
        );
        assert!(!message.to_lowercase().contains("try again"), "{message}");
        assert!(agent_host_answers(&socket).await);
        let delete = control_reply(
            &sup,
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                force_damaged_records: false,
                req_id: 3,
                session_id: shown.id.clone(),
                guard: DeleteGuard::for_session(&shown),
                refuse_if_agent_request_in_flight: false,
                bulk_replace: false,
            },
        )
        .await;
        if verified {
            assert!(
                matches!(delete, ControlMsg::SessionDeleted { .. }),
                "{delete:?}"
            );
            assert!(sup.store.session("s1").await.unwrap().is_none());
            assert!(agent_host_ended(&socket).await);
        } else {
            let ControlMsg::Error { kind, message, .. } = &delete else {
                panic!("an unidentified run refuses guarded Delete: {delete:?}");
            };
            assert_eq!(
                *kind,
                if needs_warning {
                    ErrorKind::DeleteNeedsUnconditional
                } else {
                    ErrorKind::Conflict
                },
                "{message}"
            );
            assert!(
                message.contains(explanation)
                    && message.to_lowercase().contains("nothing was deleted"),
                "{message}"
            );
            assert_eq!(
                message.contains("can't identify"),
                needs_warning,
                "{message}"
            );
            super::host_terminals::assert_delete_advice(message, needs_warning);
            assert!(sup.store.session("s1").await.unwrap().is_some());
            assert!(agent_host_answers(&socket).await);
            if needs_warning {
                // Naming a run from an older listing can't identify the
                // current run either. The environment can't offer to force.
                let seal = control_reply(
                    &sup,
                    ControlMsg::DeleteSessionOrSeal {
                        expected_agent_instance: None,
                        req_id: 4,
                        session_id: shown.id.clone(),
                        failed_run: Some(FailedRun::Id([1; 16])),
                    },
                )
                .await;
                let ControlMsg::Error {
                    kind: ErrorKind::DeleteNeedsUnconditional,
                    message,
                    ..
                } = &seal
                else {
                    panic!("an unidentifiable run must block sealing: {seal:?}");
                };
                assert!(message.contains("can't identify"), "{message}");
                assert!(
                    message.contains(explanation)
                        && message.to_lowercase().contains("nothing was deleted"),
                    "{message}"
                );
                assert!(!message.contains("Farhelm history"), "{message}");
                super::host_terminals::assert_delete_advice(message, false);
                assert!(!sup.store.is_sealed().await.unwrap());
                let reply = super::host_terminals::delete_with_force(
                    &sup,
                    "s1",
                    DeleteGuard::Unconditional,
                    false,
                )
                .await;
                assert!(
                    matches!(reply, ControlMsg::SessionDeleted { .. }),
                    "{reply:?}"
                );
                assert!(agent_host_ended(&socket).await);
                assert!(sup.store.session("s1").await.unwrap().is_none());
                continue;
            }
            sup.end_agent_host(&socket, owner)
                .await
                .expect("end the test host");
        }
    }
}

/// Why: a runtime that stopped retrying its host will never say whether its
/// agent runs, and for a checkpoint this build cannot read R-HADPJ promises
/// the host is left running and untouched: a newer Farhelm's agent may
/// still be working there. Sweeping it, with consent or without, would stop
/// that agent and drop a transcript this build cannot carry; refusing with
/// "try again shortly" or "restart Farhelm" would name a way out that does
/// not work (R-0GZCQ). So Restart refuses, naming only what the user can
/// do (R-BQ832).
///
/// Specified: a reloaded session whose host holds a checkpoint in a newer
/// format is refused by Restart with a `Conflict`, consent or not, saying a
/// newer Farhelm wrote it and naming updating Farhelm and deleting the
/// session, and neither "restart Farhelm" nor "try again"; no scope is
/// signalled, the host still answers with its original checkpoint, the row
/// keeps its generation, and the runtime is not replaced. A host of this
/// session unusable for another reason (no checkpoint) is refused naming
/// only deleting the session, qualified for a recorded Error that lacks
/// an identified run. The other causes' wording is
/// `a_refusal_offers_delete_exactly_where_delete_ends_the_host`'s.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn restart_refuses_a_host_the_runtime_stopped_retrying() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::{Link, Stopped};
    use crate::hosts::agent_client::AgentConnection;
    use crate::hosts::client::ClientDeadlines;
    use crate::service::core::direct_agents::direct_restart_may_stop;

    let state = StateDir::new();
    let stored =
        stored_direct_session(&state, b"FHDA\x00\x15from the future".to_vec(), Some("s1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the runtime to stop retrying", |status| {
        matches!(
            status.link,
            Link::Unavailable {
                stopped: Some(Stopped::NewerCheckpoint),
                ..
            }
        )
    })
    .await;

    for consent in [false, true] {
        let error = stored
            .sup
            .restart_session(&stored.id, consent, None, None)
            .await
            .expect_err("a host this build cannot read is not restarted");
        let refused = error
            .downcast_ref::<RequestError>()
            .unwrap_or_else(|| panic!("a request error: {error:#}"));
        assert_eq!(refused.kind, ErrorKind::Conflict, "consent {consent}");
        let message = &refused.message;
        assert!(
            message.contains("newer version of Farhelm saved"),
            "{message}"
        );
        assert!(
            message.contains("update Farhelm on this host") && message.contains("try deleting it"),
            "{message}"
        );
        assert!(!message.contains("restart Farhelm"), "{message}");
        assert!(!message.contains("try again"), "{message}");
    }
    assert!(!any_kill(&stored.scope_ops), "nothing was swept");
    let (_connection, info) =
        AgentConnection::connect_with(&stored.socket, ClientDeadlines::default())
            .await
            .expect("the host still answers");
    assert_eq!(info.checkpoint_seq, 1, "its checkpoint was not replaced");
    drop(_connection);
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 1, "no launch generation was claimed");
    assert_eq!(
        published_runtime(&stored.sup, &stored.id).await,
        runtime,
        "the runtime was not replaced"
    );

    let unusable = DirectStatus {
        link: Link::Unavailable {
            retry_refusal: None,
            reason: "it holds no checkpoint".into(),
            stopped: Some(Stopped::MissingCheckpoint),
            run_id: None,
        },
        core: None,
        refused_before: false,
    };
    let socket = socket_passing_the_check(&state);
    let refused = direct_restart_may_stop(Some((&unusable, &socket))).expect_err("refused");
    assert_eq!(unusable.run_id(), None);
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused
            .message
            .contains("no saved conversation for this session here")
            && refused.message.contains("Delete removes the session"),
        "{}",
        refused.message
    );
    assert!(
        !refused.message.contains("update Farhelm")
            && refused.message.contains("If the session shows Error")
            && refused.message.contains("on its own in the Farhelm app")
            && refused.message.contains("from Hosts"),
        "{}",
        refused.message
    );

    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the host");
}

/// Why: a restarted supervisor finds a direct agent's host by the address
/// its row recorded, never through a scan, and the agent host's client
/// cannot tell who listens at that socket. With a symlink in place of the
/// agent socket directory, the row's socket path can lead anywhere, and
/// connecting would send the user's prompts to whatever answers and trust
/// its permission questions, so the runtime checks before every connection
/// (R-9K9QQ). The refusal must also not read as a gone host (R-9K9QQ,
/// R-NNGTQ, R-KS6WW), which would show the session as exited while its
/// agent may still run, and must last only while the directory is refused.
/// Stop, Restart and a Delete that needs the agent ended cannot tell
/// whether it runs, and since waiting will not fix the directory, their
/// refusals must name it rather than say "try again shortly" (R-0GZCQ,
/// R-BQ832).
///
/// Specified: with `<state>/agents` replaced by a symlink to the directory
/// that holds the session's live host, the reloading supervisor starts; the
/// session's runtime reports unavailable, still retrying, because its socket
/// directory is refused, and never adopts the host, although the host
/// answers through the symlink; the session lists as unknown and not
/// missing, and its row stays running; ending its host (as Delete and
/// Restart do) is refused naming the directory; Stop, Restart (consent or
/// not) and a Delete guarded on the agent having ended are refused with a
/// `Conflict` that names the unsafe socket folder and the check's finding,
/// not "try again shortly", and the session stays. Attach reports a lasting
/// refusal despite the automatic checks. Once the real directory is back
/// at its name, the same runtime adopts the host and serves the viewer.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_reload_leaves_a_direct_agent_unavailable_while_its_socket_directory_is_refused() {
    use super::host_terminals::control_reply;
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::agent_host_answers;
    use farhelm_proto::DeleteGuard;

    let state = StateDir::new();
    let agents = crate::hosts::agents_dir(state.path());
    let real = state.path().join("agents-real");
    let stored = stored_direct_session_prepared(
        &state,
        SH_AGENT,
        launch(None),
        // A recorded conversation, so a Restart gets as far as asking the
        // runtime whether the agent runs.
        Some("s1"),
        FaultHooks::default(),
        || {
            // The host keeps listening: its socket moves with the
            // directory, so the row's path still reaches it through the
            // symlink, and only the check stands between it and a connect.
            std::fs::rename(&agents, &real).expect("move the agent socket directory");
            std::os::unix::fs::symlink(&real, &agents).expect("link it back under its name");
        },
    )
    .await;
    // The premise: the host is reachable through the symlink, so only the
    // check keeps the runtime from adopting it. Connecting here takes
    // nothing from the runtime, which never connects while refused.
    assert!(
        agent_host_answers(&stored.socket).await,
        "the host answers through the symlinked directory"
    );
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    // Retrying because of the directory, by the runtime's own account: the
    // refusals below check the directory again themselves, so they cannot
    // show why the runtime is unavailable. Reading the reason is fine for
    // a test; production code never classifies by it.
    until(&runtime, "the runtime to refuse the directory", |status| {
        matches!(
            &status.link,
            Link::Unavailable { reason, stopped: None, .. }
                if reason.contains("socket directory is refused")
        )
    })
    .await;
    assert!(
        runtime.status().core.is_none(),
        "the host was never adopted: {:?}",
        runtime.status()
    );
    let mut viewer = DirectPeer::connect(&stored.sup).await;
    let reply = viewer.attach_session(1, &stored.id, 2).await;
    let ControlMsg::Error {
        kind: ErrorKind::Unavailable,
        lasting_refusal: true,
        message,
        ..
    } = reply
    else {
        panic!("expected a lasting refusal, got {reply:?}");
    };
    assert!(
        message.contains(&agents.display().to_string())
            && message.contains("symbolic link")
            && !message.contains("socket")
            && !message.to_lowercase().contains("delet")
            && !message.contains("update"),
        "{message}"
    );
    {
        let sessions = stored.sup.sessions.lock().await;
        let entry = &sessions[&stored.id];
        assert_eq!(
            crate::service::status::session_status_now(entry).0,
            SessionStatus::Unknown
        );
        assert!(
            !crate::service::status::entry_terminal_missing(entry),
            "a refused directory is not a missing host"
        );
    }
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.outcome, LastOutcome::Running, "nothing was recorded");
    let refused = stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect_err("a host behind a refused directory is not ended");
    assert!(
        refused.contains("left alone") && refused.contains("is not a directory"),
        "{refused}"
    );

    // Every refusal names the folder and what is wrong with it, and asks
    // for it to be made private: waiting would not help, so none may say
    // "try again shortly".
    let names_the_folder = |message: &str| {
        assert!(
            message.contains("socket folder is unsafe")
                && message.contains("is not a directory")
                && message.ends_with("make that folder private again and retry")
                && !message.contains("try again shortly"),
            "{message}"
        );
    };
    let stop = control_reply(
        &stored.sup,
        ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            req_id: 1,
            session_id: stored.id.clone(),
            failed_run: None,
            refuse_if_tabs_open: false,
            refuse_if_agent_running: false,
            refuse_if_working: false,
        },
    )
    .await;
    match &stop {
        ControlMsg::Error {
            kind: ErrorKind::Conflict,
            message,
            ..
        } => names_the_folder(message),
        other => panic!("Stop is refused: {other:?}"),
    }
    for consent in [false, true] {
        let error = stored
            .sup
            .restart_session(&stored.id, consent, None, None)
            .await
            .expect_err("a runtime behind a refused directory is not restarted");
        let refused = error
            .downcast_ref::<RequestError>()
            .unwrap_or_else(|| panic!("a request error: {error:#}"));
        assert_eq!(refused.kind, ErrorKind::Conflict, "consent {consent}");
        names_the_folder(&refused.message);
    }
    let delete = control_reply(
        &stored.sup,
        ControlMsg::DeleteSession {
            expected_agent_instance: None,
            force_damaged_records: false,
            req_id: 2,
            session_id: stored.id.clone(),
            guard: DeleteGuard::AgentEnded,
            refuse_if_agent_request_in_flight: false,
            bulk_replace: false,
        },
    )
    .await;
    match &delete {
        ControlMsg::Error {
            kind: ErrorKind::Conflict,
            message,
            ..
        } => names_the_folder(message),
        other => panic!("a Delete that needs the agent ended is refused: {other:?}"),
    }
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_some(),
        "the session stays"
    );

    std::fs::remove_file(&agents).expect("remove the symlink");
    std::fs::rename(&real, &agents).expect("put the directory back");
    until(
        &runtime,
        "adoption once the directory is private",
        |status| status.link == Link::Connected && status.core.is_some(),
    )
    .await;
    assert_eq!(
        published_runtime(&stored.sup, &stored.id).await,
        runtime,
        "the same runtime recovered"
    );
    assert!(matches!(
        viewer.attach_session(2, &stored.id, 2).await,
        ControlMsg::Attached { .. }
    ));
    viewer
        .until("the recovered conversation", |peer| {
            peer.replayed.contains_key(&2)
        })
        .await;
    drop(viewer);

    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the host");
}

/// Why: a bulk Replace deletes the original session once its replacement
/// exists, and its precheck is the last point where the original can be
/// left untouched. For a direct session whose runtime is held back by a
/// refused socket directory, a generic "couldn't verify, try again" would
/// send the user into retries that never pass, so the precheck must give
/// the same refusal Stop and Restart give, naming the directory (R-0GZCQ,
/// R-9K9QQ).
///
/// An unconditional Delete cannot end the host either, so it must keep the
/// session rather than take the refusal for a gone host, and say why,
/// before it tears anything down (the launch record is checked first,
/// R-QNMRT); and once the directory passes, the same Delete must go
/// through, so the session is undeletable only while the directory is
/// refused (R-1P2ZG).
///
/// Specified: with `<state>/agents` at mode 0755 when the supervisor
/// reloads a direct session whose host still answers, the session's runtime
/// keeps retrying because the directory is refused, and the bulk Replace
/// precheck is refused with a `Conflict`: a capitalized sentence about the
/// original session that names the unsafe socket folder and its mode and
/// asks for it to be made private again, not "try again shortly". With the
/// session's launch record in place, as every launch writes one, an
/// unconditional Delete is then refused with a conflict naming the
/// directory's mode and saying nothing was deleted; the session, its
/// launch record and its runtime stay, the runtime never closed. Back at
/// mode 0700, the same Delete succeeds: the session row and the launch
/// record are gone and the host has ended.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_direct_session_behind_a_refused_socket_directory_is_kept_until_the_directory_passes() {
    use super::host_terminals::control_reply;
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_ended};
    use crate::service::core::direct_agents::AgentLaunchRecord;
    use farhelm_proto::DeleteGuard;
    use std::os::unix::fs::PermissionsExt;

    let state = StateDir::new();
    let agents = crate::hosts::agents_dir(state.path());
    let mode = |mode: u32| {
        std::fs::set_permissions(&agents, std::fs::Permissions::from_mode(mode))
            .expect("set the agent socket directory's mode");
    };
    let stored = stored_direct_session_prepared(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        || mode(0o755),
    )
    .await;
    assert!(
        agent_host_answers(&stored.socket).await,
        "the premise: the host still runs"
    );
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the runtime to refuse the directory", |status| {
        matches!(
            &status.link,
            Link::Unavailable { reason, stopped: None, .. }
                if reason.contains("socket directory is refused")
        )
    })
    .await;

    {
        let _lifecycle = stored.sup.lifecycle_locks.claim(&stored.id).await;
        let entry = stored.sup.sessions.lock().await[&stored.id].clone();
        let refused = stored
            .sup
            .check_bulk_replace(&entry, None)
            .await
            .expect_err("the original cannot be checked");
        assert_eq!(refused.kind, ErrorKind::Conflict);
        let message = &refused.message;
        assert!(
            message.starts_with("The original session's agent process")
                && message.contains("socket folder is unsafe")
                && message.contains("has mode 0755")
                && message.ends_with("make that folder private again and retry.")
                && !message.contains("try again shortly"),
            "{message}"
        );
    }

    // Delete ends a direct agent's host through the session's launch
    // records, which the fixture does not write, so plant this launch's.
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    let artifacts = LaunchArtifacts::for_launch(state.path(), &row.id, row.generation);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
    std::fs::write(
        artifacts.host(),
        AgentLaunchRecord {
            socket: crate::hosts::HostName::parse(&row.terminal_address).unwrap(),
            // An already-ended starter, as on reload after launch.
            starter: crate::hosts::HostProcess {
                pid: std::process::id(),
                start: 0,
            },
        }
        .encode(),
    )
    .unwrap();
    let delete = |req_id| {
        control_reply(
            &stored.sup,
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                force_damaged_records: false,
                req_id,
                session_id: stored.id.clone(),
                guard: DeleteGuard::Unconditional,
                refuse_if_agent_request_in_flight: false,
                bulk_replace: false,
            },
        )
    };
    let refused = delete(1).await;
    assert!(
        matches!(&refused, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
            if message.contains("has mode 0755") && message.contains("nothing was deleted")),
        "{refused:?}"
    );
    assert_eq!(
        published_runtime(&stored.sup, &stored.id).await,
        runtime,
        "the refused Delete left the runtime in place"
    );
    assert!(!runtime.is_closed(), "the refused Delete never closed it");
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_some(),
        "the session stays"
    );
    assert!(artifacts.host().exists(), "its launch record stays");

    // The runtime the refused Delete left in place would connect once the
    // directory passes. Closing it before the directory is fixed keeps the
    // probe below from racing a reconnect.
    published_runtime(&stored.sup, &stored.id).await.close();
    mode(0o700);
    // The premise of the second half: the refused Delete left the host
    // running, so the Delete below is what ends it.
    assert!(
        agent_host_answers(&stored.socket).await,
        "the refused Delete left the host running"
    );
    let deleted = delete(2).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_none(),
        "the session is gone"
    );
    assert!(!artifacts.host().exists(), "its launch record is gone");
    assert!(
        agent_host_ended(&stored.socket).await,
        "the Delete ended the host"
    );
}

/// Why: the refusal a retrying direct runtime gets must tell the user what
/// will actually help. An unsafe socket directory needs the user to make it
/// private, but a directory that cannot be checked at all (permission
/// denied on the state directory, say) has not been shown unsafe, and
/// telling the user to "make it private" would send them after the wrong
/// problem (R-0GZCQ). A directory that passes leaves the ordinary transient
/// state, where waiting does help.
///
/// Specified: with the check passing, the refusal says the agent process cannot be
/// checked right now and to try again shortly; with an I/O error it says the
/// socket folder cannot be checked, quoting the error, and neither calls it
/// unsafe nor asks for it to be made private; with each refused shape (not a
/// directory, another owner, a mode other than 0700, a socket outside any
/// `agents` directory) it says the folder is unsafe, quotes the finding and
/// asks for it to be made private again. Each carries the caller's outcome.
#[farhelm_testtrace::test]
fn a_retrying_runtimes_refusal_follows_the_live_directory_check() {
    use crate::hosts::HostsDirError;
    use crate::service::core::direct_agents::retrying_host_refusal_for;

    let path = || PathBuf::from("state/agents");
    let passing = retrying_host_refusal_for(Ok(()), "this session's", "nothing was stopped");
    assert!(
        passing.contains("cannot be checked right now, so nothing was stopped")
            && passing.ends_with("try again shortly"),
        "{passing}"
    );
    let unreadable = retrying_host_refusal_for(
        Err(HostsDirError::Io {
            what: "agent process",
            path: path(),
            source: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
        }),
        "this session's",
        "nothing was stopped",
    );
    assert!(
        unreadable.contains("socket folder cannot be checked")
            && unreadable.contains("permission denied")
            && unreadable.contains("so nothing was stopped")
            && !unreadable.contains("unsafe")
            && !unreadable.contains("private"),
        "{unreadable}"
    );
    for (refused, finding) in [
        (
            HostsDirError::NotADirectory {
                what: "agent process",
                path: path(),
            },
            "is not a directory",
        ),
        (
            HostsDirError::WrongOwner {
                what: "agent process",
                path: path(),
                owner: 2,
                expected: 1,
            },
            "belongs to uid 2",
        ),
        (
            HostsDirError::WrongMode {
                what: "agent process",
                path: path(),
                mode: 0o755,
            },
            "has mode 0755",
        ),
        (
            HostsDirError::NotInSocketDir {
                what: "agent process",
                path: PathBuf::from("state/host"),
                dir: "agents",
            },
            "socket folder state is not the agents folder inside a Farhelm state folder",
        ),
    ] {
        let message =
            retrying_host_refusal_for(Err(refused), "this session's", "nothing was restarted");
        assert!(
            message.contains("socket folder is unsafe")
                && message.contains(finding)
                && message.contains("so nothing was restarted")
                && message.ends_with("make that folder private again and retry"),
            "{message}"
        );
    }
}

/// Why: the cases the Restart refusal above does not reach: a runtime that
/// can tell refuses nothing, and one still connecting or reconnecting will
/// tell soon, so it keeps the transient "try again shortly" rather than a
/// way out meant for good.
///
/// Specified: with no runtime, Restart may go ahead without consent, the
/// agent's status being unknown (its settle may still stop what an unheld
/// host of the row's launch runs); a connected runtime with a live core may
/// be stopped; a connecting or retrying runtime is refused with "try again
/// shortly".
#[farhelm_testtrace::test]
fn restart_refuses_a_runtime_that_cannot_tell_yet() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::driver::DriverPhase;
    use crate::direct_agent::runtime::{CoreStatus, Link};
    use crate::service::core::direct_agents::direct_restart_may_stop;
    let core = CoreStatus {
        run_id: None,
        phase: DriverPhase::Ready,
        turn: None,
        compacting: false,
        waiting: false,
        exit: None,
        error: None,
        last_activity_ms: 0,
        conversation: None,
        yolo_latched: false,
        permission_summary: None,
        ended_before_opening: false,
        restart_settling: false,
        has_background_work: false,
        background_work_unknown: false,
    };
    let status = |link: Link| DirectStatus {
        link,
        core: Some(core.clone()),
        refused_before: false,
    };
    let state = StateDir::new();
    let socket = socket_passing_the_check(&state);
    assert!(!direct_restart_may_stop(None).expect("no runtime, so no consent is needed"));
    assert!(
        direct_restart_may_stop(Some((&status(Link::Connected), &socket)))
            .expect("it reads running")
    );
    for link in [
        Link::Connecting,
        Link::Unavailable {
            retry_refusal: None,
            reason: "the connection was lost".into(),
            stopped: None,
            run_id: None,
        },
    ] {
        let refused = direct_restart_may_stop(Some((&status(link.clone()), &socket)))
            .expect_err("cannot tell yet");
        assert!(
            refused.message.contains("try again shortly"),
            "{link:?}: {}",
            refused.message
        );
    }
}

/// Why: once a runtime has stopped retrying its host, "try again shortly"
/// is a promise nothing keeps, and restarting Farhelm is no way out either:
/// the supervisor outlives the desktop app, a remote host's supervisor has
/// no restart control, and a restarted one reads the host the same way
/// (R-0GZCQ). The refusal must name only what the user can do about the
/// cause.
///
/// Specified: a checkpoint a newer Farhelm wrote is refused naming updating
/// Farhelm on this host and deleting the session; a tag a newer Farhelm
/// wrote, naming updating Farhelm only. An agent known to belong to another
/// session and one whose owner Farhelm can't verify both stay running.
/// A later run of this session allows deleting the session, with the
/// exception for an Error that lacks an identified run. None says
/// "restart Farhelm" or "try again". A connecting or retrying runtime is
/// refused with "try again shortly".
#[farhelm_testtrace::test]
fn stop_names_the_ways_out_for_a_host_the_runtime_stopped_retrying() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::{Link, Stopped};
    use crate::service::core::unreadable_direct_stop_refusal;
    let state = StateDir::new();
    let socket = socket_passing_the_check(&state);
    let status = |link: Link| DirectStatus {
        link,
        core: None,
        refused_before: false,
    };
    let refusal = |reason: &str, stopped: Stopped| {
        unreadable_direct_stop_refusal(
            &status(Link::Unavailable {
                retry_refusal: None,
                reason: reason.into(),
                stopped: Some(stopped),
                run_id: None,
            }),
            &socket,
        )
    };
    let newer = refusal(
        "the checkpoint is in format 21, which this build cannot read",
        Stopped::NewerCheckpoint,
    );
    assert!(
        newer.contains("newer version of Farhelm saved")
            && newer.contains("update Farhelm on this host")
            && newer.contains("Delete removes the session"),
        "{newer}"
    );
    let newer_tag = refusal("this build cannot read a newer tag", Stopped::NewerTag);
    assert!(
        newer_tag.contains("newer version of Farhelm started")
            && newer_tag.contains("update Farhelm on this host"),
        "{newer_tag}"
    );
    assert!(!newer_tag.contains("delete"), "{newer_tag}");
    let other = refusal("it belongs to another session", Stopped::OtherSession);
    let foreign = refusal("it has no Farhelm tag", Stopped::Foreign);
    assert!(other.contains("belongs to another session"), "{other}");
    assert!(
        foreign.contains("can't verify") && !foreign.contains("another session"),
        "{foreign}"
    );
    for message in [&other, &foreign] {
        assert!(message.contains("left that process alone"), "{message}");
        assert!(!message.contains("Delete removes the session"), "{message}");
    }
    let unusable = refusal(
        "it belongs to a later launch of this session",
        Stopped::LaterLaunch,
    );
    assert!(
        unusable.contains("later run") && unusable.contains("Delete removes the session"),
        "{unusable}"
    );
    super::host_terminals::assert_delete_advice(&unusable, true);
    for refusal in [&newer, &newer_tag, &foreign, &other, &unusable] {
        assert!(refusal.contains("Nothing was stopped."), "{refusal}");
        assert!(!refusal.contains("restart Farhelm"), "{refusal}");
        assert!(!refusal.contains("try again"), "{refusal}");
    }
    for link in [
        Link::Connecting,
        Link::Unavailable {
            retry_refusal: None,
            reason: "the connection was lost".into(),
            stopped: None,
            run_id: None,
        },
    ] {
        assert!(
            unreadable_direct_stop_refusal(&status(link.clone()), &socket)
                .contains("try again shortly"),
            "{link:?}"
        );
    }
}

/// Attach, Stop and Restart should offer Delete exactly when Delete
/// accepts the host's tag (R-0GZCQ, R-BQ832). Run the real tag and save
/// classifiers so version zero can't be mistaken for a newer format or
/// a later launch for another session. Each action must distinguish
/// the causes even when the remedy agrees and keep diagnostics private.
#[farhelm_testtrace::test]
fn a_refusal_offers_delete_exactly_where_delete_ends_the_host() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::checkpoint::Unreadable;
    use crate::direct_agent::runtime::{Link, Stopped, checkpoint_refusal, tag_refusal};
    use crate::hosts::tag::{HostRole, HostTag, TAG_MAGIC, TAG_VERSION};
    use crate::service::core::direct_agents::{agent_host_tag_refusal, direct_restart_may_stop};
    use crate::service::core::unreadable_direct_stop_refusal;

    let state = StateDir::new();
    let socket = socket_passing_the_check(&state);
    let session = "session-1";
    let tag = |session_id: &str, role: HostRole| {
        HostTag {
            session_id: session_id.to_string(),
            created_ns: 1,
            role,
        }
        .encode()
        .expect("a tag")
    };
    let agent = |generation| HostRole::Agent {
        generation,
        agent_instance: None,
    };
    let wanted = HostTag {
        session_id: session.to_string(),
        created_ns: 2,
        role: agent(2),
    };
    let ours = tag(session, agent(2));
    // This session's tag with its version field replaced.
    let versioned = |version: u16| {
        let mut bytes = TAG_MAGIC.to_vec();
        bytes.extend_from_slice(&version.to_be_bytes());
        bytes.extend_from_slice(&ours[TAG_MAGIC.len() + 2..]);
        bytes
    };
    assert!(tag_refusal(&ours, &wanted).is_none(), "its own tag adopts");
    assert!(
        tag_refusal(&tag(session, agent(1)), &wanted).is_none(),
        "an earlier launch's tag adopts"
    );

    // (what, the reason the runtime reports, its cause, the host's tag)
    let mut causes: Vec<(String, String, Stopped, Vec<u8>)> = Vec::new();
    for (what, bytes) in [
        ("another session's tag", tag("session-2", agent(2))),
        ("a tag that is not Farhelm's", b"test tag".to_vec()),
        ("a malformed tag", ours[..TAG_MAGIC.len() + 4].to_vec()),
        ("a version 0 tag", versioned(0)),
        ("a newer version's tag", versioned(TAG_VERSION + 1)),
        (
            "this session's tab",
            tag(
                session,
                HostRole::Tab {
                    number: None,
                    tab_id: "tab-1".to_string(),
                    scoped: false,
                },
            ),
        ),
        ("a later launch of this session", tag(session, agent(3))),
        (
            "another agent of this session",
            tag(
                session,
                HostRole::Agent {
                    generation: 2,
                    agent_instance: Some("replacement".into()),
                },
            ),
        ),
    ] {
        let (reason, stopped) =
            tag_refusal(&bytes, &wanted).unwrap_or_else(|| panic!("{what} is refused"));
        assert!(!reason.contains("the host"), "{what}: {reason}");
        if let Some(why) = agent_host_tag_refusal(&bytes, session) {
            assert!(!why.contains("the host"), "Delete, {what}: {why}");
        }
        causes.push((what.to_string(), reason, stopped, bytes));
    }
    // The checkpoint decides these; the host carries this session's tag. The
    // first must stay a newer format than this build writes.
    assert!(matches!(
        checkpoint_refusal(&Unreadable::Format(21)),
        Stopped::NewerCheckpoint
    ));
    for unreadable in [
        Unreadable::Format(21),
        Unreadable::Format(12),
        Unreadable::Format(0),
        Unreadable::Format(9),
        Unreadable::Short(3),
        Unreadable::Magic,
        Unreadable::Body("not json".into()),
        Unreadable::Bound("too many modes".into()),
    ] {
        causes.push((
            format!("{unreadable:?}"),
            unreadable.to_string(),
            checkpoint_refusal(&unreadable),
            ours.clone(),
        ));
    }
    // The runtime has verified the tag in all three cases. The viewer's
    // explanation differs, but Delete has the same ownership evidence.
    for (reason, cause) in [
        ("it holds no checkpoint", Stopped::MissingCheckpoint),
        (
            "restoring its checkpoint failed: a panic",
            Stopped::Unusable,
        ),
        (
            "Farhelm could not checkpoint the agent (a bug: too large)",
            Stopped::SaveFailed,
        ),
    ] {
        causes.push((reason.to_string(), reason.to_string(), cause, ours.clone()));
    }

    for (what, reason, stopped, bytes) in causes {
        let delete_ends = agent_host_tag_refusal(&bytes, session).is_none();
        assert_eq!(
            stopped.delete_ends_host(),
            delete_ends,
            "{what}: {stopped:?}"
        );
        let status = DirectStatus {
            link: Link::Unavailable {
                retry_refusal: None,
                reason,
                stopped: Some(stopped),
                run_id: None,
            },
            core: None,
            refused_before: false,
        };
        let stop = unreadable_direct_stop_refusal(&status, &socket);
        let restart = direct_restart_may_stop(Some((&status, &socket)))
            .expect_err("a stopped runtime refuses a restart")
            .message;
        // The chat card never suggests removing an entire sandbox.
        let attach = DirectAgentHandle::reporting(status)
            .attach()
            .expect_err("refused");
        assert!(attach.lasting_refusal && !attach.gone, "{what}: {attach:?}");
        let explanation = match stopped {
            Stopped::OtherSession => "belongs to another session",
            Stopped::Foreign => "can't verify that this agent belongs",
            Stopped::UnknownTag => "identity uses an unknown format",
            Stopped::DamagedTag => "identity is damaged",
            Stopped::NewerTag => "newer version of Farhelm started",
            Stopped::NewerCheckpoint => "newer version of Farhelm saved",
            Stopped::UnknownCheckpoint => "doesn't recognize the format",
            Stopped::DamagedCheckpoint => "can't read this session's saved conversation",
            Stopped::Tab => "terminal tab",
            Stopped::LaterLaunch => "later run",
            Stopped::OtherAgent { .. } => "another agent",
            Stopped::MissingCheckpoint => "no saved conversation for this session here",
            Stopped::SaveFailed => "couldn't save",
            Stopped::Unusable => "can't restore",
        };
        // With no run ID, check the environment caveat in the advice (R-1P2ZG).
        assert_eq!(
            attach
                .message
                .contains("runs in its own sandbox or container"),
            delete_ends,
            "{what}: {attach:?}"
        );
        for jargon in ["process", "checkpoint", "socket", "from Hosts"] {
            assert!(!attach.message.contains(jargon), "{what}: {attach:?}");
        }
        assert!(
            stop.contains("Nothing was stopped.") && !stop.contains("was restarted"),
            "{stop}"
        );
        assert!(
            restart.contains("Nothing was restarted.") && !restart.contains("was stopped"),
            "{restart}"
        );
        for refusal in [stop, restart, attach.message] {
            assert!(refusal.contains(explanation), "{what}: {refusal}");
            for diagnostic in [
                "checkpoint",
                "tag",
                "not json",
                "too many modes",
                "panic",
                "format 21",
            ] {
                assert!(!refusal.contains(diagnostic), "{what}: {refusal}");
            }
            assert_eq!(
                refusal.contains("update Farhelm on this host"),
                matches!(stopped, Stopped::NewerTag | Stopped::NewerCheckpoint),
                "{what}: {refusal}"
            );
            assert_eq!(
                refusal.contains("Delete removes the session and its Farhelm history."),
                delete_ends,
                "{what} ({stopped:?}): {refusal}"
            );
            assert_eq!(
                refusal.contains("try deleting the session")
                    || refusal.contains("delete this session on its own"),
                delete_ends,
                "{what}: {refusal}"
            );
            if delete_ends {
                let (before, _) = refusal
                    .split_once("on its own in the Farhelm app")
                    .unwrap_or_else(|| panic!("{what}: {refusal}"));
                assert!(before.contains("Delete removes"), "{what}: {refusal}");
            }
        }
    }
}

// ---- Failed and refused Restarts ---------------------------------------------------

/// Why: a Restart that fails after claiming a new launch generation puts
/// the previous run back, but the store keeps the claimed generation
/// (generations never go back). An entry republished under the previous
/// generation would fence every write against a generation the store has
/// passed, so its conversation commit and exit would land nowhere; and a
/// supervisor restarted later, reading the row's generation, would refuse
/// the previous host as another run's and leave the session unknown for
/// good (R-BQ832, as terminal rows' `earlier_at_address` rule).
///
/// Specified: after a claimed generation is aborted and the previous
/// runtime reopened, the entry carries the claimed generation, its runtime
/// adopts the previous host, and the conversation it reports is stored in
/// the row; a supervisor started afterwards adopts the same host, connected
/// and idle, rather than refusing it. A consent check must also see
/// the same run across both adoptions despite the newer row generation.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_restart_keeps_its_previous_host_adoptable_under_the_new_generation() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::launch;

    let state = StateDir::new();
    let stored = stored_direct_session(&state, launch(None), None).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status
            .core
            .as_ref()
            .is_some_and(|core| core.conversation.is_some())
    })
    .await;

    // What a Restart does up to a definitive spawn failure: claim the next
    // generation, close the runtime, fail, and put the previous run back.
    let run = runtime
        .status()
        .run_id()
        .expect("identified the first launch");
    let claim = match stored
        .sup
        .store
        .begin_relaunch_named(
            &stored.id,
            crate::store::OfferBasis {
                captured_conversation: None,
                capture_ownership_version: 0,
            },
            false,
            false,
            Some(crate::store::TerminalKind::AgentHost),
            None,
            None,
        )
        .await
        .expect("claim a generation")
    {
        crate::store::RelaunchDecision::Claimed(claim) => claim,
        _ => panic!("the relaunch is claimed"),
    };
    assert_eq!(claim.generation, 2);
    runtime.close();
    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    let restored = stored
        .sup
        .store
        .abort_relaunch(&stored.id, claim.generation, &claim.prior)
        .await
        .expect("the undo is saved");
    if restored {
        stored
            .sup
            .reopen_previous_runtime(&entry, Some((claim.generation, &claim.prior)))
            .await;
    }

    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    assert_eq!(
        entry.generation, 2,
        "the entry takes the generation the row has"
    );
    let reopened = entry.direct.clone().expect("a runtime is published again");
    assert_eq!(
        reopened.socket(),
        stored.socket,
        "it reads the previous host"
    );
    until(&reopened, "the previous host to be adopted", |status| {
        status.link == Link::Connected
            && status
                .core
                .as_ref()
                .is_some_and(|core| core.conversation.is_some())
    })
    .await;
    stored.sup.commit_direct_conversation(&entry).await;
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 2);
    assert_eq!(reopened.status().run_id(), Some(run));
    assert_eq!(
        row.captured_conversation.as_deref(),
        Some("s1"),
        "the reopened entry's fenced write landed"
    );

    reopened.close();
    let StoredDirect {
        sup, id, socket, ..
    } = stored;
    drop(entry);
    drop(sup);
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("restart the supervisor");
    assert!(sup.owns_state_dir());
    let adopted = published_runtime(&sup, &id).await;
    until(
        &adopted,
        "the earlier generation's host to be adopted",
        |status| status.link == Link::Connected && status.session_status() == SessionStatus::Idle,
    )
    .await;
    assert_eq!(adopted.status().run_id(), Some(run));
    adopted.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Make the agent offer a model switch. Its ordinary empty success
/// response acknowledges the requested choice.
#[cfg(target_os = "linux")]
fn agent_offering_models() -> String {
    with_models(SH_AGENT)
}

/// Offer the model beside the permission mode in both the opening
/// and the reply to Guarded. Each menu replaces the previous one.
#[cfg(target_os = "linux")]
pub(super) fn with_models(agent: &str) -> String {
    let script = agent.replace(
        r#"[{"id":"mode""#,
        r#"[{"id":"model","name":"Model","type":"select","category":"model","currentValue":"flash","options":[{"value":"flash","name":"Flash"},{"value":"pro","name":"Pro"}]},{"id":"mode""#,
    );
    assert_eq!(script.matches(r#""id":"model""#).count(), 2);
    script
}

/// Leave a switch accepted but still absent from SQLite. No ticker runs
/// in this fixture, so Restart has to commit it at decision time for a
/// definitive abort to be able to put it back.
#[cfg(target_os = "linux")]
async fn switch_before_restart(sup: &Supervisor, id: &str, runtime: &DirectAgentHandle) {
    select_pro(runtime).await;
    assert_eq!(sup.saved_direct_config_for_test(id), None);
}

/// Wait for this particular answer. The agent can already be reporting
/// "pro" when the user selects it again after a gap.
#[cfg(target_os = "linux")]
pub(super) async fn select_pro(runtime: &DirectAgentHandle) {
    let before = runtime.settled_config_overrides();
    let (_, mut events, _, _) = runtime.attach().unwrap();
    runtime
        .input(DirectAgentInput::SetConfigOption {
            option_id: "model".into(),
            value: "pro".into(),
        })
        .unwrap();
    tokio::time::timeout(WAIT, async {
        while runtime.settled_config_overrides() == before {
            events.recv().await.expect("the runtime stays attached");
        }
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "model switch did not settle: before {before:?}, now {:?}, status {:?}",
            runtime.settled_config_overrides(),
            runtime.status()
        )
    });
    let accepted = runtime.settled_config_overrides().unwrap();
    assert_eq!(accepted.model.as_deref(), Some("pro"));
    assert_eq!(accepted.effort, None);
    assert!(accepted.accepted_at > before.map_or(0, |pair| pair.accepted_at));
}

/// After a gap the runtime can still report "pro" although the ticker
/// saved a later switch to "flash" before reconnecting. Ignore the old
/// report, but let a new choice of "pro" through the ticker's cache.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_tick_distinguishes_a_stale_model_from_a_new_choice_of_the_same_model() {
    let state = StateDir::new();
    let stored =
        stored_direct_session_running(&state, &agent_offering_models(), launch(None), Some("s1"))
            .await;
    let sup = &stored.sup;
    let runtime = published_runtime(sup, &stored.id).await;
    until_caught_up(&runtime, "the first conversation").await;
    let entry = sup.sessions.lock().await[&stored.id].clone();
    switch_before_restart(sup, &stored.id, &runtime).await;
    let stale = runtime.settled_config_overrides().unwrap();

    // Put SQLite ahead of the runtime as a lost answer would. Only
    // ordering matters here. The next real answer spans more than one byte.
    let newer = crate::store::DirectConfigOverrides {
        model: Some("flash".into()),
        effort: None,
        accepted_at: stale.accepted_at + 1,
    };
    assert!(
        sup.store
            .record_direct_config_overrides(&stored.id, entry.generation, &newer)
            .await
            .unwrap()
    );
    assert_eq!(
        sup.saved_direct_config_for_test(&stored.id).as_ref(),
        Some(&newer)
    );
    assert!(runtime.committed_config_overrides().is_none());
    sup.commit_direct_config_overrides(&entry, None)
        .await
        .unwrap();
    assert_eq!(
        sup.saved_direct_config_for_test(&stored.id).as_ref(),
        Some(&newer)
    );
    assert_eq!(runtime.committed_config_overrides().as_ref(), Some(&stale));

    select_pro(&runtime).await;
    let fresh = runtime.settled_config_overrides().unwrap();
    assert!(fresh.accepted_at > newer.accepted_at);
    sup.commit_direct_config_overrides(&entry, None)
        .await
        .unwrap();
    assert_eq!(sup.saved_direct_config_for_test(&stored.id), Some(fresh));
    runtime.close();
    sup.end_agent_host(&stored.socket, &stored.id)
        .await
        .unwrap();
}

/// A tick that loses the lifecycle claim must leave Restart's decision
/// alone. A later tick that loses its write must retry. Neither the write
/// nor its retry changes anything listed, so neither should wake the helm.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_tick_skips_a_claimed_session_and_retries_a_failed_model_write() {
    let state = StateDir::new();
    // Start the runtime ourselves. A reloading supervisor would also
    // watch its status, racing the hint check with the adoption hint.
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let id = "s1";
    let host = host(&agent_offering_models(), launch(None)).await;
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.direct = Some(DirectAgentHandle::start(host.config.clone()));
    sup.store
        .insert_session(direct_row(id, entry.generation), None)
        .await
        .unwrap();
    let runtime = entry.direct.as_ref().unwrap();
    until_caught_up(runtime, "the first conversation").await;
    let lifecycle = sup.lifecycle_locks.claim(id).await;
    switch_before_restart(&sup, id, runtime).await;
    sup.commit_direct_config_overrides(&entry, None)
        .await
        .unwrap();
    assert_eq!(sup.saved_direct_config_for_test(id), None);
    drop(lifecycle);

    let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
    let execute = |sql: &str| {
        rusqlite::Connection::open(state.path().join("supervisor.db"))
            .unwrap()
            .execute_batch(sql)
            .unwrap();
    };
    execute(
        "CREATE TRIGGER refuse_switch BEFORE UPDATE OF direct_config_overrides ON sessions
             BEGIN SELECT RAISE(ABORT, 'injected'); END;",
    );
    sup.commit_direct_config_overrides(&entry, None)
        .await
        .unwrap_err();
    assert_eq!(sup.saved_direct_config_for_test(id), None);
    assert!(runtime.committed_config_overrides().is_none());
    execute("DROP TRIGGER refuse_switch;");
    sup.commit_direct_config_overrides(&entry, None)
        .await
        .unwrap();
    let saved = sup.saved_direct_config_for_test(id).unwrap();
    assert_eq!(saved.model.as_deref(), Some("pro"));
    assert_eq!(runtime.committed_config_overrides().as_ref(), Some(&saved));
    hints
        .expect_no_hint(Duration::from_secs(1), "saving a switch is silent")
        .await;
    runtime.close();
}

/// A failed claim leaves no undo to save the stop. The previous row
/// must already explain why the chat ended, and the error must still
/// identify the failed write.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_restart_that_cannot_claim_a_launch_records_the_stop() {
    let state = StateDir::new();
    let stored = stored_direct_session_running(&state, SH_AGENT, launch(None), Some("s1")).await;
    let (sup, id) = (&stored.sup, &stored.id);
    let runtime = published_runtime(sup, id).await;
    until_caught_up(&runtime, "the chat to open").await;
    assert!(runtime.pinned_child_root().unwrap().is_some());
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER refuse_claim BEFORE UPDATE OF generation ON sessions
             WHEN NEW.generation > OLD.generation
             BEGIN SELECT RAISE(ABORT, 'injected claim failure'); END;",
        )
        .unwrap();
    let error = sup.restart_session(id, true, None, None).await.unwrap_err();
    assert_eq!(error_kind(&error), ErrorKind::Internal, "{error:#}");
    let message = format!("{error:#}");
    assert!(message.contains("injected claim failure"), "{message}");
    assert!(message.contains("The old agent was stopped"), "{message}");
    let row = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(row.generation, 1);
    assert_stopped_chat(&row.outcome);
    let reopened = published_runtime(sup, id).await;
    until(&reopened, "the old chat's exit", |status| {
        status.core.as_ref().is_some_and(|core| core.exit.is_some())
    })
    .await;
    reopened.close();
    sup.end_agent_host(&stored.socket, id).await.unwrap();
}

/// Why: a Restart whose new host cannot start puts the previous run back
/// under the generation it claimed, and the previous agent is gone by then
/// (the Restart swept it before the claim), so the observer soon reads that
/// agent's exit under the claimed generation. If the failed launch's spec
/// were left behind, the observer would find an unconsumed spec of that
/// generation under a dead agent, the shape of a launch whose login shell
/// never reached the agent, and record "the agent was never started" for a
/// session whose agent ran; the spec also holds the session's spawn
/// credential. A terminal Restart's unwind removes its spec the same way.
///
/// Plain Restart and Restart with a different conversation restore even a switch the
/// ticker hadn't saved yet. A consenting Restart in a supervisor with
/// no host program fails while starting the new host (after its spec was
/// prepared); the claimed generation's spec (`<id>.2.json`) is gone; the
/// entry carries generation 2 and a runtime on the previous host's socket,
/// which adopts it. Both the failure and the restored row must say the
/// previous agent was stopped. Replaying its exit must supply the code
/// without erasing that annotation or inferring a launch error.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_definitive_failed_restart_removes_its_spec_and_records_the_previous_exit() {
    for replace_launch in [false, true] {
        check_definitive_abort(replace_launch, false).await;
    }
}

/// A clear with no queued prompts needn't finish before Restart. If
/// the write fails, the old runtime must remain available for retry.
/// The retry must save the switch even though setup is still pending.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn restart_retries_a_switch_accepted_just_before_a_clear() {
    check_definitive_abort(false, true).await;
}

/// Both paths must restore the switch with its original position.
/// The generation advances, but the previous host keeps its journal.
#[cfg(target_os = "linux")]
async fn check_definitive_abort(replace_launch: bool, clearing: bool) {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::launch;

    let state = StateDir::new();
    let agent = if clearing {
        with_models(&clear_gated_agent(&state.path().join("clear-gate")))
    } else {
        // Only the reopened host can supply the code. The old runtime
        // closes before the sweep sends TERM.
        format!("trap 'exit 42' TERM\n{}", agent_offering_models())
    };
    let stored = stored_direct_session_running(&state, &agent, launch(None), Some("s1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    let spec = LaunchArtifacts::for_launch(state.path(), &stored.id, 2)
        .spec()
        .to_path_buf();

    // A unit-test supervisor has no host program unless a test names one,
    // so the new host's start fails definitively, with nothing left running.
    switch_before_restart(&stored.sup, &stored.id, &runtime).await;
    let accepted = runtime.settled_config_overrides().unwrap();
    if clearing {
        runtime
            .input(DirectAgentInput::NewConversation)
            .expect("begin clear");
        crate::direct_agent::runtime::tests::assert_waiting_for_clear(&runtime);
        assert!(queued_texts(&runtime).is_empty());
        let db = rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
        db.execute_batch(
            "CREATE TRIGGER refuse_switch BEFORE UPDATE OF direct_config_overrides ON sessions
             BEGIN SELECT RAISE(ABORT, 'injected'); END;",
        )
        .unwrap();
        let error = stored
            .sup
            .restart_session(&stored.id, true, None, None)
            .await
            .unwrap_err();
        assert!(format!("{error:#}").contains("injected"), "{error:#}");
        assert!(
            !format!("{error:#}").contains("The old agent was stopped"),
            "{error:#}"
        );
        assert_eq!(
            stored
                .sup
                .store
                .session(&stored.id)
                .await
                .unwrap()
                .unwrap()
                .generation,
            1
        );
        assert!(runtime.committed_config_overrides().is_none());
        runtime
            .attach()
            .expect("the old runtime still serves viewers");
        db.execute_batch("DROP TRIGGER refuse_switch;").unwrap();
        crate::direct_agent::runtime::tests::assert_waiting_for_clear(&runtime);
    }
    assert!(runtime.pinned_child_root().unwrap().is_some());
    let error = if replace_launch {
        choose_conversation(&stored, "different").await
    } else {
        stored
            .sup
            .restart_session(&stored.id, true, None, None)
            .await
    }
    .expect_err("the new host cannot start");
    let chain = format!("{error:#}");
    assert!(
        chain.contains("starting the session's agent process"),
        "premise: the start failed after its spec was prepared: {chain}"
    );
    assert!(chain.contains("The old agent was stopped"), "{chain}");
    assert!(chain.contains("kept the chat"), "{chain}");
    assert_eq!(
        chain.contains("Try Restart again"),
        !replace_launch,
        "{chain}"
    );
    assert_eq!(chain.contains("Restart with…"), replace_launch, "{chain}");
    assert!(
        !spec.exists(),
        "the failed launch's unconsumed spec is removed"
    );
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 2, "the claimed generation stands");
    if replace_launch {
        assert_eq!(row.captured_conversation.as_deref(), Some("s1"));
    }
    assert_stopped_chat(&row.outcome);
    assert_eq!(
        stored.sup.saved_direct_config_for_test(&stored.id),
        Some(accepted),
        "the definitive abort restores the choice and its position before restarting"
    );
    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    assert_eq!(entry.generation, 2);
    let reopened = entry.direct.clone().expect("a runtime is published again");
    assert_eq!(reopened.socket(), stored.socket, "on the previous host");
    assert!(
        reopened.known_run().user_ended,
        "the previous run was swept"
    );
    until(&reopened, "the previous host to be adopted", |status| {
        status.link == Link::Connected
    })
    .await;

    // This test's scope manager signals no process, but the Restart's
    // sweep is rooted at the agent as the runtime pinned it (R-KQHJK), so
    // it has ended the previous agent for real; the reopened runtime reads
    // that exit from the host.
    until(&reopened, "the previous agent's exit", |status| {
        status.core.as_ref().is_some_and(|core| core.exit.is_some())
    })
    .await;
    let observed = crate::service::status::observe_entry(&stored.sup, &entry)
        .await
        .expect("observe");
    assert_eq!(observed.sentinel, None, "no launch failure is inferred");
    stored.sup.reconcile_for_test().await;
    if !clearing {
        let recorded = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
        assert_stopped_chat(&recorded.outcome);
        assert!(
            matches!(
                recorded.outcome,
                LastOutcome::Exited {
                    exit_code: Some(42),
                    ..
                }
            ),
            "{recorded:?}"
        );
    }
    let shown = crate::service::status::entry_info(&entry);
    assert!(
        matches!(shown.status, SessionStatus::Exited { .. }),
        "{shown:?}"
    );
    assert_eq!(
        shown.annotation.as_deref(),
        Some(farhelm_proto::STOP_ANNOTATION)
    );

    reopened.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the host");
}

/// Why: a switch the agent accepted is saved by a tick or by Restart's
/// decision-time commit, both of which read it from the session's runtime.
/// With the agent's host dead before either ran, the runtime had already
/// dropped the run and offered nothing, so the Restart succeeded but went
/// back to the launch's model without saying so (R-K32D7, R-A6JEC).
///
/// Specified: a reloaded direct session, on a supervisor that can start
/// agent hosts, whose agent accepts a switch to "pro" that nothing has
/// saved. Its host and agent are killed, and the runtime reads the host as
/// gone. A plain Restart then saves the choice and has the new agent set
/// its model to "pro".
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_plain_restart_uses_a_switch_whose_host_died_before_it_was_saved() {
    use crate::direct_agent::runtime::Link;

    let state = StateDir::new();
    let agent = agent_offering_models();
    // The new run's agent is the same one, started as the launch shim would
    // be. It also writes down what it is asked, which is what shows that the
    // choice reached it rather than only the database.
    let asked = state.path().join("asked");
    let read = "while IFS= read -r line; do";
    let recording = agent.replace(
        read,
        &format!("{read} printf '%s\\n' \"$line\" >> '{}';", asked.display()),
    );
    assert_ne!(recording, agent, "premise: the agent records its input");
    let stored = stored_direct_session_shaped(
        &state,
        &agent,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        true,
        Some(RestartPrograms::running(&state, &recording)),
        || {},
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the session to open").await;
    switch_before_restart(&stored.sup, &stored.id, &runtime).await;

    let pid = |pid: u32| libc::pid_t::try_from(pid).expect("a pid");
    kill_until_gone(
        pid(runtime.adopted_process().expect("an adopted host").pid),
        pid(runtime
            .known_run()
            .pinned_child
            .expect("a pinned agent")
            .pid),
    )
    .await;
    until(&runtime, "the runtime to read its host as gone", |status| {
        status.link == Link::Gone
    })
    .await;
    assert_eq!(
        stored.sup.saved_direct_config_for_test(&stored.id),
        None,
        "premise: nothing saved the switch before its host died"
    );

    stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect("a session whose host is gone restarts");
    let saved = stored.sup.saved_direct_config_for_test(&stored.id);
    assert_eq!(
        saved.as_ref().and_then(|pair| pair.model.as_deref()),
        Some("pro")
    );
    let restarted = published_runtime(&stored.sup, &stored.id).await;
    assert_ne!(restarted.socket(), stored.socket, "premise: a new host");
    until_caught_up(&restarted, "the restarted session to open").await;
    let asked = std::fs::read_to_string(&asked).expect("the new agent was asked something");
    let chosen: Vec<_> = asked
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|request| {
            request["method"] == "session/set_config_option"
                && request["params"]["configId"] == "model"
        })
        .map(|request| request["params"]["value"].clone())
        .collect();
    assert_eq!(chosen, ["pro"], "{asked}");

    restarted.close();
    stored
        .sup
        .end_agent_host(restarted.socket(), &stored.id)
        .await
        .expect("end the new host");
}

/// Observe the first child of a real agent host before the login shell
/// or shim can change the environment. Advertising colors here would
/// put terminal codes in startup output even if the shim cleared them.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn direct_restart_starts_without_terminal_capabilities() {
    let state = StateDir::new();
    let path = state.path().join("child-env");
    let script = format!(
        r#"printf '%s' "$TERM_PROGRAM:${{TERM+set}}:${{COLORTERM+set}}" > '{}'
{SH_AGENT}"#,
        path.display()
    );
    let stored = stored_direct_session_shaped(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        true,
        Some(RestartPrograms::running(&state, &script)),
        || {},
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the session to open").await;
    stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect("restart");
    let restarted = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&restarted, "the restarted session to open").await;
    let observed = std::fs::read_to_string(path);
    restarted.close();
    stored
        .sup
        .end_agent_host(restarted.socket(), &stored.id)
        .await
        .expect("end the new host");
    assert_eq!(observed.unwrap(), "farhelm::");
}

/// If the old process group can't be confirmed empty, starting another
/// agent risks two writers in the same conversation. Restart already closed
/// the chat to input. It must reopen that host so the user can still read it.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_restart_reopens_the_old_host_when_its_scope_wont_empty() {
    use crate::direct_agent::runtime::tests::agent_host_in;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(None)).await;
    let mut row = direct_row(&id, 1);
    row.terminal_address = socket.file_name().unwrap().to_str().unwrap().to_owned();
    row.captured_conversation = Some("s1".to_string());
    row.outcome = LastOutcome::Running;
    plant_row(&state, row, None).await;
    let ops = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&ops);
    let scopes = crate::scope::ScopeManager::fake_failing_kills(Arc::new(move |op| {
        sink.lock().unwrap().push(op.clone());
    }));
    let sup = restarted_supervisor_with(&state, scopes).await;
    let original = published_runtime(&sup, &id).await;
    until_caught_up(&original, "the original chat to open").await;
    assert!(!any_kill(&ops));
    let mut viewer = attached_viewer(&sup, &id).await;
    let error = sup
        .restart_session(&id, true, None, None)
        .await
        .expect_err("the scope stays busy");
    assert!(any_kill(&ops));
    assert!(
        format!("{error:#}").contains("still reports a group of processes"),
        "{error:#}"
    );
    let after = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(after.generation, 1);
    assert_eq!(after.captured_conversation.as_deref(), Some("s1"));
    viewer
        .until("the old chat to detach before the failed sweep", |peer| {
            peer.detached.contains_key(&2)
        })
        .await;
    assert_eq!(viewer.detach_reasons[&2], "session restarted");
    let reopened = published_runtime(&sup, &id).await;
    assert_eq!(reopened.socket(), socket);
    assert!(original.is_closed());
    assert!(!reopened.is_closed());
    // Publication precedes adoption. The sweep may have stopped the child,
    // so wait for the transcript to be available without requiring an idle agent.
    until(
        &reopened,
        "the previous chat host to be adopted",
        |status| {
            status.link == crate::direct_agent::runtime::Link::Connected && status.core.is_some()
        },
    )
    .await;
    let _viewer = attached_viewer(&sup, &id).await;
}

/// A chat's old host can outlive a successful Restart. Losing its launch record
/// would strand that host, and reporting failure could prompt the user to stop
/// the agent that just started (R-5S878, R-B1H60). Refuse the old host's
/// shutdown once. The viewer must learn why its connection closed and be
/// able to attach to the new chat. The next Restart must find the
/// surviving host by its record and remove that record once the host ends.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_restart_leaves_an_unconfirmed_old_host_for_the_next_restart() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_ended};
    use std::sync::atomic::{AtomicBool, Ordering};

    let state = StateDir::new();
    let refuse_once = Arc::new(AtomicBool::new(true));
    let armed = Arc::clone(&refuse_once);
    let stored = stored_direct_session_shaped(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks {
            agent_host_shutdown_fault: Some(Arc::new(move || {
                if armed.swap(false, Ordering::SeqCst) {
                    Err("injected shutdown failure".to_string())
                } else {
                    Ok(())
                }
            })),
            ..FaultHooks::default()
        },
        true,
        Some(RestartPrograms::running(&state, &resuming_agent())),
        || {},
    )
    .await;
    let record = write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
    let first = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&first, "the original chat to open").await;
    assert_eq!(
        first.socket(),
        stored.socket,
        "premise: launch 1 is current"
    );
    assert!(record.exists(), "premise: launch 1 has a record");
    let mut viewer = attached_viewer(&stored.sup, &stored.id).await;

    stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect("the old host's shutdown failure does not undo the Restart");
    viewer
        .until("the Restart notice", |peer| peer.detached.contains_key(&2))
        .await;
    assert_eq!(viewer.detach_reasons[&2], "session restarted");
    assert!(
        !refuse_once.load(Ordering::SeqCst),
        "shutdown was attempted"
    );
    let second = published_runtime(&stored.sup, &stored.id).await;
    assert_ne!(second.socket(), stored.socket);
    until_caught_up(&second, "the replacement chat to open").await;
    assert!(matches!(
        viewer.attach_session(2, &stored.id, 3).await,
        ControlMsg::Attached { .. }
    ));
    viewer
        .until("the replacement chat's replay", |peer| {
            peer.replayed.contains_key(&3)
        })
        .await;
    assert!(
        agent_host_answers(&stored.socket).await,
        "the old host survived"
    );
    assert!(record.exists(), "the next Restart needs the old record");

    stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect("the next Restart can settle the old host");
    assert!(agent_host_ended(&stored.socket).await, "launch 1 ended");
    assert!(!record.exists(), "its record went with it");
    let third = published_runtime(&stored.sup, &stored.id).await;
    assert_ne!(third.socket(), second.socket());
    until_caught_up(&third, "the third chat to open").await;
}

/// Why: a Restart whose new agent is running but whose row could not be
/// confirmed has not fully succeeded. The session lists as unknown until
/// the next observation, and a reply that said it succeeded would close the
/// app's dialog over a failure (R-0GZCQ). The direct Restart used to log the
/// store error and reply with the session as if it were confirmed, where a
/// terminal Restart replies with the error. Undoing the restart would be
/// worse: the new agent already runs on the conversation, so the old host is
/// still ended and the new run stays published.
///
/// Specified: a reloaded direct session with a captured conversation, on a
/// supervisor that can start agent hosts, whose store refuses to record a
/// running outcome. Restart fails with an error that names confirming the
/// relaunch in the database and says the agent is running. The session's
/// entry is published under the new generation as launching, on a runtime
/// whose agent host is not the previous one, and the previous agent host
/// has ended.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_direct_restart_whose_confirmation_fails_reports_it_and_keeps_the_new_run() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_ended, launch};

    let state = StateDir::new();
    // The new run's agent is the same scripted agent, started as the launch
    // shim would be; it ignores the shim's arguments.
    let stored = stored_direct_session_shaped(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        true,
        Some(RestartPrograms::running(&state, SH_AGENT)),
        || {},
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    // Only the confirmation writes a running outcome during a Restart, so
    // refusing that one value fails it and nothing before it.
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER refuse_confirm BEFORE UPDATE OF outcome_state ON sessions \
             WHEN NEW.outcome_state = 'running' \
             BEGIN SELECT RAISE(FAIL, 'injected confirmation failure'); END;",
        )
        .unwrap();

    let error = stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect_err("an unconfirmed Restart is not a success");
    let chain = format!("{error:#}");
    assert!(
        chain.contains("confirming the relaunch in the database")
            && chain.contains("the agent is running")
            && chain.contains("injected confirmation failure"),
        "the injected store failure, as the relaunch's confirmation: {chain}"
    );

    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    assert_eq!(entry.generation, 2, "the new run is published");
    assert_eq!(
        *entry.run.outcome.lock().unwrap(),
        LastOutcome::Launching,
        "published as launching"
    );
    let restarted = entry.direct.clone().expect("the new run has a runtime");
    assert_ne!(restarted.socket(), stored.socket, "on a new agent host");
    assert!(
        agent_host_answers(restarted.socket()).await,
        "the new run's agent host still runs"
    );
    assert!(
        agent_host_ended(&stored.socket).await,
        "the previous agent host is ended"
    );

    restarted.close();
    stored
        .sup
        .end_agent_host(restarted.socket(), &stored.id)
        .await
        .expect("end the new host");
}

/// Losing the row at confirmation must end the new agent host and return
/// a conflict. Ending it can take the scan lock exclusively. Keeping the
/// spawn's shared guard through teardown would hang Restart and could
/// leave even an unrelated chat waiting to start.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_direct_restart_that_loses_its_row_at_confirmation_ends_the_new_host() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_ended};

    let state = StateDir::new();
    // The replacement is never published and its record goes with it.
    // Observe both sockets while the verified host still awaits Shutdown.
    let sockets = Arc::new(std::sync::OnceLock::new());
    let faults = FaultHooks {
        agent_host_shutdown_fault: Some(Arc::new({
            let sockets = Arc::clone(&sockets);
            let dir = crate::hosts::agents_dir(state.path());
            move || {
                sockets.get_or_init(|| {
                    std::fs::read_dir(&dir)
                        .unwrap()
                        .map(|entry| entry.unwrap().path())
                        .collect::<Vec<_>>()
                });
                Ok(())
            }
        })),
        ..FaultHooks::default()
    };
    let (sup, _) =
        restarting_supervisor(&state, RestartPrograms::running(&state, SH_AGENT), faults).await;
    let create = || {
        sup.create_session(
            CreateInputs {
                setup_persistent_hooks: false,
                synthetic_prompt: false,
                prompt: None,
                extra_instructions: None,
                named_start: None,
                cwd: state.path().to_str().unwrap(),
                github_checkout: None,
                launch: direct_row("unused", 0).launch,
                title: None,
                cols: 80,
                rows: 24,
            },
            None,
        )
    };
    let id = create().await.unwrap().id;
    let first = published_runtime(&sup, &id).await;
    until_caught_up(&first, "the first chat to open").await;
    assert_confirmed_at(&sup, &id, first.socket()).await;
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 0);

    // Ordinary Delete waits for Restart. Remove the row at the claim so
    // the confirmation's initial SELECT finds it gone. A trigger on the
    // confirmation UPDATE itself would be too late.
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER lose_restart AFTER UPDATE OF generation ON sessions
             WHEN NEW.generation = 1
             BEGIN DELETE FROM sessions WHERE id = NEW.id; END;",
        )
        .unwrap();
    // A blocked scan and a disappearing fixture can otherwise look alike.
    // Don't wait for the lock as part of diagnosing a timeout.
    let timeout_state = || {
        let dir = crate::hosts::agents_dir(state.path());
        let current = std::fs::read_dir(dir).map(|entries| {
            entries
                .map(|entry| entry.map(|file| file.path()))
                .collect::<Vec<_>>()
        });
        format!(
            "original {:?}, sockets now {current:?}, scan writable {}",
            first.socket(),
            sup.host_scan.try_write().is_ok()
        )
    };
    let error = tokio::time::timeout(WAIT, sup.restart_session(&id, true, None, None))
        .await
        .unwrap_or_else(|_| {
            panic!(
                "Restart hung. Sockets at shutdown: {:?}, {}",
                sockets.get(),
                timeout_state()
            )
        })
        .expect_err("confirmation found the row gone");
    assert_eq!(error_kind(&error), ErrorKind::Conflict, "{error:#}");
    assert_eq!(
        format!("{error:#}"),
        "The old agent was stopped. Farhelm couldn't confirm the restart: \
         the session was deleted while it was being restarted"
    );
    assert!(sup.store.session(&id).await.unwrap().is_none());
    let sockets = sockets.get().expect("shutdown reached a verified host");
    assert_eq!(sockets.len(), 2, "{sockets:?}");
    assert!(sockets.iter().any(|socket| socket == first.socket()));
    let new = sockets
        .iter()
        .find(|socket| *socket != first.socket())
        .unwrap();
    assert!(agent_host_ended(new).await, "the replacement ended");
    assert!(
        agent_host_answers(first.socket()).await,
        "only the replacement ended"
    );

    let next = tokio::time::timeout(WAIT, create())
        .await
        .unwrap_or_else(|_| panic!("another chat failed to start in time. {}", timeout_state()))
        .unwrap();
    let live = published_runtime(&sup, &next.id).await;
    until_caught_up(&live, "a fresh chat to open after the conflict").await;
    live.close();
    sup.end_agent_host(live.socket(), &next.id).await.unwrap();
    sup.end_agent_host(first.socket(), &id).await.unwrap();
}

/// Why: only a definitive relaunch failure, with nothing outside the
/// database left running, may bring the previous run back (R-C0AHZ). The
/// direct Restart's unwind restored the previous run whenever no new host
/// remained, even when its sweep of the failed launch's processes could not
/// confirm them gone, so an agent the start had begun could run on under a
/// session that showed the previous run; and it only logged the sweep's
/// failure, replying as if the start had simply failed (R-0GZCQ). The
/// unwind also has an order to keep: the failed launch's unconsumed spec
/// goes once no new host can remain to consume it, before the sweep, so a
/// sweep that cannot finish still leaves no spawn credential behind.
///
/// Specified: a reloaded direct session with a captured conversation whose
/// Restart cannot start its new host (no host program), and whose sweep of
/// the failed launch fails. When the sweep runs the failed launch's spec is
/// already gone. Restart fails with an error that says the host could not
/// start and the failed launch's process tree could not be swept, naming
/// the sweep's cause. The row keeps the claimed generation as launching,
/// and the entry is published under that generation as launching with no
/// runtime (no new host remains to read), rather than the previous run.
/// Only Restart with clears the switch, even with the identical launch.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_restart_whose_sweep_fails_keeps_the_replacement_and_says_why() {
    for replace_launch in [false, true] {
        check_ambiguous_restart(replace_launch).await;
    }
}

/// An ambiguous failure keeps whatever the new generation claimed.
/// Plain Restart keeps the pair at position zero in the new host's
/// journal. Restart with clears it even with an identical launch.
#[cfg(target_os = "linux")]
async fn check_ambiguous_restart(replace_launch: bool) {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::launch;

    let state = StateDir::new();
    // The session's id, and so its spec's path, is known only once the
    // fixture made it; the hook reads the path from here when it runs.
    let spec_at_sweep: Arc<std::sync::Mutex<Option<PathBuf>>> = Arc::default();
    let spec_seen = Arc::new(std::sync::Mutex::new(None::<bool>));
    let (watched, seen) = (Arc::clone(&spec_at_sweep), Arc::clone(&spec_seen));
    let stored = stored_direct_session_with(
        &state,
        &agent_offering_models(),
        launch(None),
        Some("s1"),
        FaultHooks {
            failed_direct_restart_sweep_fault: Some(Arc::new(move || {
                let path = watched
                    .lock()
                    .unwrap()
                    .clone()
                    .expect("the spec path is set");
                *seen.lock().unwrap() = Some(path.exists());
                Err("injected: the failed launch's scope would not empty".to_string())
            })),
            ..FaultHooks::default()
        },
    )
    .await;
    *spec_at_sweep.lock().unwrap() = Some(
        LaunchArtifacts::for_launch(state.path(), &stored.id, 2)
            .spec()
            .to_path_buf(),
    );
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;

    // A unit-test supervisor has no host program unless a test names one,
    // so the new host's start fails with nothing of it left running.
    switch_before_restart(&stored.sup, &stored.id, &runtime).await;
    let launch = stored.sup.sessions.lock().await[&stored.id]
        .info
        .launch
        .clone();
    let error = stored
        .sup
        .restart_session(&stored.id, true, replace_launch.then_some(launch), None)
        .await
        .expect_err("the new host cannot start");
    let chain = format!("{error:#}");
    assert!(
        chain.contains("starting the session's agent process"),
        "premise: the start failed after its spec was prepared: {chain}"
    );
    assert!(
        chain.contains("process tree could not be swept")
            && chain.contains("injected: the failed launch's scope would not empty"),
        "the reply names the sweep's failure: {chain}"
    );
    // The start writes this spec before it runs the host program, so its
    // absence here is the unwind's removal, not a spec never written: with
    // the removal skipped, this assertion fails.
    assert_eq!(
        *spec_seen.lock().unwrap(),
        Some(false),
        "the unconsumed spec was gone before the sweep ran"
    );

    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 2, "the claimed generation stands");
    assert_eq!(
        runtime
            .committed_config_overrides()
            .as_ref()
            .unwrap()
            .model
            .as_deref(),
        Some("pro"),
        "the old generation recorded the switch before opening the new one"
    );
    assert_eq!(
        stored.sup.saved_direct_config_for_test(&stored.id),
        (!replace_launch).then(|| crate::store::DirectConfigOverrides {
            model: Some("pro".into()),
            effort: None,
            accepted_at: 0,
        })
    );
    assert_eq!(
        row.outcome,
        LastOutcome::Launching,
        "the replacement is kept"
    );
    assert!(
        row.terminal_address.is_empty(),
        "the previous run's address is not restored: {:?}",
        row.terminal_address
    );
    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    assert_eq!(entry.generation, 2);
    assert_eq!(*entry.run.outcome.lock().unwrap(), LastOutcome::Launching);
    assert!(
        entry.direct.is_none(),
        "no new host remains to read, and the previous run is not restored"
    );

    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the previous host");
}

/// The host's death says nothing about the agent that could have
/// survived it. Losing a host that reported a running agent before we
/// could pin it must warn and keep the replacement, even on an empty
/// sweep. An exit in that same reply already settles the child.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_restart_losing_its_host_during_the_child_check_is_unconfirmed() {
    check_restart_without_a_root(ChildCheck::Vanish).await;
    check_restart_without_a_root(ChildCheck::Reaped).await;
}

/// A host already gone on the first look never gave us a child to
/// check. A confirmed sweep must still restore the previous run.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_restart_restores_the_previous_run_when_its_host_was_already_gone() {
    check_restart_without_a_root(ChildCheck::Gone).await;
}

/// A hung host can still hold the new run. Restart leaves it alone,
/// publishes it and reports that it may still run, without adding a
/// second error about the sweep.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_restart_leaves_a_host_hung_during_the_child_check_running() {
    check_restart_without_a_root(ChildCheck::Freeze).await;
}

/// Check the undo itself, before the reopened host has a chance to
/// report an ordinary exit. Reload needs the reason in the database.
#[cfg(target_os = "linux")]
fn assert_stopped_chat(outcome: &LastOutcome) {
    assert!(
        matches!(outcome, LastOutcome::Exited { annotation: Some(reason), .. }
            if reason == farhelm_proto::STOP_ANNOTATION),
        "{outcome:?}"
    );
}

/// Fail the start of a replacement without ever pinning its agent.
/// With scopes disabled and no marked processes the sweep alone would
/// always succeed. Check both the durable decision and the published run.
#[cfg(target_os = "linux")]
async fn check_restart_without_a_root(mode: ChildCheck) {
    use super::failed_creates::{HelperMode, helper_ready, host_program, lost_helper};
    let state = StateDir::new();
    std::fs::write(state.path().join("lose-host-starts"), b"").unwrap();
    let stored = stored_direct_session_shaped(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        false,
        Some(RestartPrograms {
            shim: dummy_exe(),
            host: host_program(&state),
        }),
        || {},
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the previous run to open").await;
    let (failed, mut helper) = tokio::join!(
        stored.sup.restart_session(&stored.id, true, None, None),
        lost_helper(&state, &stored.sup, HelperMode::Check(mode))
    );
    // In particular, a reported exit and a host never seen have the
    // same outcome. Make sure the former actually got the child check.
    if mode != ChildCheck::Gone {
        helper_ready(&mut helper, b"pin\n").await;
    }
    let error = format!("{:#}", failed.expect_err("the first stage died"));
    // Rollback must have been told that a host may remain. A start that
    // was confirmed to have left nothing gives the same reason after "did
    // not start", and rollback would then not look for a host.
    assert!(
        error.contains("first stage was killed by signal 9") && !error.contains("did not start"),
        "{error}"
    );
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    assert_eq!(row.generation, 2, "{error}");
    assert_eq!(entry.generation, row.generation);
    assert_eq!(*entry.run.outcome.lock().unwrap(), row.outcome);
    assert_eq!(
        error.contains("couldn't tell whether the agent is still running"),
        matches!(mode, ChildCheck::Vanish | ChildCheck::Freeze),
        "{error}"
    );
    assert_eq!(
        error.contains("could not check whether the new program is still running"),
        mode == ChildCheck::Vanish,
        "{error}"
    );
    assert_eq!(
        error.contains("may still be starting or running"),
        mode == ChildCheck::Freeze,
        "{error}"
    );
    match mode {
        ChildCheck::Gone | ChildCheck::Reaped => {
            assert_stopped_chat(&row.outcome);
            let published = entry.direct.as_ref().unwrap();
            assert_eq!(published.socket(), stored.socket);
            // Let adoption finish before teardown connects to the old
            // socket, or the two connections can displace one another.
            until(published, "the old run to be read again", |status| {
                status.core.as_ref().is_some_and(|core| core.exit.is_some())
            })
            .await;
            published.close();
        }
        ChildCheck::Vanish => {
            assert_eq!(row.outcome, LastOutcome::Launching, "{error}");
            assert!(row.terminal_address.is_empty());
            assert!(entry.direct.is_none(), "the previous run was restored");
        }
        ChildCheck::Freeze => {
            assert_eq!(row.outcome, LastOutcome::Launching, "{error}");
            assert!(!error.contains("could not be swept"), "{error}");
            assert!(helper.try_wait().unwrap().is_none(), "{error}");
            let published = entry.direct.as_ref().unwrap();
            let socket = std::fs::read_to_string(state.path().join("lost-socket")).unwrap();
            assert_eq!(published.socket(), Path::new(&socket));
            published.close();
            helper.kill().await.unwrap();
        }
    }
    if mode != ChildCheck::Freeze {
        assert!(
            helper
                .try_wait()
                .unwrap()
                .is_some_and(|status| status.success()),
            "{error}"
        );
    }
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .unwrap();
}

/// How the new agent host of [`check_failed_start_with_a_running_agent`]
/// ends up when the unwind asks it to shut down.
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NewHost {
    /// It stops answering, so nothing says whether it ended.
    Hangs,
    /// It is gone, though the shutdown itself was not confirmed.
    Dies,
}

/// A failed create and a failed Restart can both leave an agent running.
/// Where rollback suggests Delete, explain what it costs before offering
/// it and keep the launch failure visible after the cleanup advice.
#[cfg(target_os = "linux")]
pub(super) fn assert_rollback_delete_advice(message: &str) {
    let (_, after_loss) = message
        .split_once("Delete removes the session and its Farhelm history.")
        .unwrap_or_else(|| panic!("missing Delete warning: {message}"));
    let (advice, original) = after_loss
        .split_once("Original error:")
        .unwrap_or_else(|| panic!("missing original error: {message}"));
    assert!(
        advice.contains("try deleting the session") && !original.trim().is_empty(),
        "{message}"
    );
}

/// Why: a Restart whose new host started and could not be confirmed ended
/// had already pinned that host's agent, and then forgot it with the failed
/// shutdown. On a launch with no scope the agent, having ignored the hangup,
/// ran on with nothing left to find it by: the sweep had no root, and the
/// session went on without one too (R-BQ832, R-KQHJK, R-SB991).
///
/// Specified: the new host stops answering as it is asked to shut down. Its
/// agent, unmarked and ignoring the hangup, and that agent's child have
/// ended when the Restart fails. The error offers another Restart or Delete
/// because the new host may still run. The session stays on the new launch, and
/// its runtime there, which never adopted the host, starts with that agent
/// as its pin and with nothing of the previous run: neither its host's
/// process nor its choice (R-RXD4A).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_restart_sweeps_the_agent_of_a_new_host_it_cannot_end() {
    check_failed_start_with_a_running_agent(NewHost::Hangs).await;
}

/// Why: as [`a_failed_restart_sweeps_the_agent_of_a_new_host_it_cannot_end`].
/// A new host that died just as it was asked to shut down also counted as
/// possibly running, which kept the session on a launch with nothing in it.
///
/// Specified: the new host is gone once its shutdown has failed. Its agent
/// and that agent's child have ended when the Restart fails, and the session
/// is back on its previous run.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_restart_whose_new_host_died_sweeps_its_agent_and_restores_the_previous_run() {
    check_failed_start_with_a_running_agent(NewHost::Dies).await;
}

/// Restart an unscoped session onto a host whose start is reported failed
/// while the host serves its socket with a running agent, and check what the
/// unwind makes of `outcome`.
///
/// The host program is a stand-in that waits for its socket to be bound and
/// then kills itself, as a first stage that died after its host reported
/// ready. A stand-in host in this process binds it, because a real one would
/// obey the shutdown the failed start sends and leave nothing to unwind. Its
/// agent is a real process tree this test starts.
#[cfg(target_os = "linux")]
async fn check_failed_start_with_a_running_agent(outcome: NewHost) {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::StandInAgentHost;
    use crate::hosts::HostTag;
    use std::sync::atomic::Ordering;

    let state = StateDir::new();
    let new_socket = state.path().join("new-socket");
    let host_program = executable(
        &state,
        "fake-host",
        &format!(
            "printf '%s' \"$4\" > '{path}.tmp' && /bin/mv '{path}.tmp' '{path}'\n\
             while [ ! -S \"$4\" ]; do /bin/sleep 0.01; done\n\
             kill -9 $$\n",
            path = new_socket.display()
        ),
    );
    // Set once the stand-in serves; the first shutdown takes it.
    let serving: Arc<std::sync::Mutex<Option<(StandInAgentHost, PathBuf)>>> = Arc::default();
    let faults = FaultHooks {
        agent_host_shutdown_fault: Some(Arc::new({
            let serving = Arc::clone(&serving);
            move || {
                let mut serving = serving.lock().unwrap();
                let Some((host, socket)) = serving.as_ref() else {
                    return Ok(());
                };
                match outcome {
                    // Left in place: it is this test's to end.
                    NewHost::Hangs => host.mute.store(true, Ordering::SeqCst),
                    NewHost::Dies => {
                        host.task.abort();
                        std::fs::remove_file(socket).expect("remove the new host's socket");
                        *serving = None;
                    }
                }
                Err("injected: the new host did not confirm its end".to_string())
            }
        })),
        ..FaultHooks::default()
    };
    let stored = stored_direct_session_shaped(
        &state,
        &agent_offering_models(),
        launch(None),
        Some("s1"),
        faults,
        false,
        Some(RestartPrograms {
            shim: dummy_exe(),
            host: host_program,
        }),
        || {},
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the session to open").await;
    select_pro(&runtime).await;

    // The new host's agent. In a process group of its own: the test must
    // not share one with a tree that gets killed.
    let dir = tree_dir(&state, "tree");
    let mut agent = std::os::unix::process::CommandExt::process_group(
        std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg(unmarked_tree_script(&dir))
            .env_clear()
            .env("PATH", "/usr/local/bin:/usr/bin:/bin")
            .stdin(std::process::Stdio::null()),
        0,
    )
    .spawn()
    .expect("start the new host's agent");
    let tree = UnmarkedTree::read(&dir).await;
    let tag = HostTag {
        session_id: stored.id.clone(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: crate::hosts::HostRole::Agent {
            generation: 2,
            agent_instance: None,
        },
    }
    .encode()
    .expect("a tag");
    let bind = async {
        super::host_terminals::poll_until("the new host's start", || new_socket.exists()).await;
        let socket = PathBuf::from(std::fs::read_to_string(&new_socket).unwrap());
        let host = StandInAgentHost::serve(&socket, tag, tree.agent.pid);
        *serving.lock().unwrap() = Some((host, socket.clone()));
        socket
    };
    let (failed, socket) = tokio::join!(
        stored.sup.restart_session(&stored.id, true, None, None),
        bind
    );
    let chain = format!("{:#}", failed.expect_err("the new host's start failed"));
    // Collects the agent if the sweep ended it. Never a blocking wait: an
    // agent the sweep missed must fail the check below, not hang the test.
    let _ = agent.try_wait();
    tree.assert_reaped(&format!("{outcome:?}: the Restart failed with {chain}"));

    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    let published = entry.direct.clone().expect("a runtime is published");
    assert_eq!(row.generation, 2);
    assert_eq!(
        chain.contains("may still be starting or running"),
        outcome == NewHost::Hangs,
        "{chain}"
    );
    match outcome {
        NewHost::Hangs => {
            assert_rollback_delete_advice(&chain);
            assert!(
                chain.contains("Try restarting the session") && !chain.contains("launch record"),
                "{chain}"
            );
            assert_eq!(row.outcome, LastOutcome::Launching);
            assert_eq!(published.socket(), socket, "on the new host");
            assert!(
                published.status().core.is_none(),
                "premise: it never adopted that host"
            );
            let known = published.known_run();
            assert_eq!(known.pinned_child, Some(tree.agent));
            assert_eq!(known.adopted_host, None);
            assert_eq!(known.config_overrides, None);
            assert_eq!(
                published.pinned_child_root(),
                Ok(None),
                "the pinned agent has ended"
            );
        }
        NewHost::Dies => {
            assert_stopped_chat(&row.outcome);
            assert_eq!(published.socket(), stored.socket, "back on its host");
            // The Restart had already stopped that run's agent. Waiting for
            // its exit is also what makes the teardown below safe: a runtime
            // closed while it still connects can take the host over from the
            // connection that ends it.
            until(&published, "the previous run to be read again", |status| {
                status.link == Link::Connected
                    && status.core.as_ref().is_some_and(|core| core.exit.is_some())
            })
            .await;
        }
    }

    published.close();
    if let Some((host, _)) = serving.lock().unwrap().take() {
        host.task.abort();
    }
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the previous host");
}

/// Chat checks its own working directory. Losing it must refuse Restart
/// before the running agent or its viewer loses the connection (R-2S528).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_missing_folder_refuses_restart_and_keeps_chat_connected() {
    check_chat_after_folder_refusal(false).await;
}

/// An alias can still be searchable while naming the wrong directory.
/// Restart must reject that target and leave the original chat usable.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_repointed_folder_refuses_restart_and_keeps_chat_connected() {
    check_chat_after_folder_refusal(true).await;
}

/// Give Restart consent to stop a resumable session so only the folder stands
/// in its way. A local permission refusal exercises the viewer, but only a
/// fresh reply on that same channel proves the agent is still listening.
#[cfg(target_os = "linux")]
async fn check_chat_after_folder_refusal(repoint: bool) {
    use crate::direct_agent::runtime::Link;
    use std::os::unix::fs::symlink;

    let state = StateDir::new();
    let root = state.path().canonicalize().unwrap();
    let alias = root.join("work");
    let original = root.join("original");
    std::fs::create_dir(&original).unwrap();
    symlink(&original, &alias).unwrap();
    let mut row = direct_row(&uuid::Uuid::new_v4().to_string(), 1);
    row.cwd = alias.to_str().unwrap().to_owned();
    row.canonical_cwd = Some(alias.canonicalize().unwrap().to_str().unwrap().to_owned());
    row.captured_conversation = Some("s1".into());
    row.outcome = LastOutcome::Running;
    let stored = stored_direct_session_from_row(
        &state,
        SH_AGENT,
        launch(None),
        row,
        FaultHooks::default(),
        true,
        None,
        || {},
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the captured conversation to open", |status| {
        status.link == Link::Connected
            && status.session_status() == SessionStatus::Idle
            && status
                .core
                .as_ref()
                .and_then(|core| core.conversation.as_deref())
                == Some("s1")
    })
    .await;
    let mut viewer = attached_viewer(&stored.sup, &stored.id).await;
    assert!(said(&transcript_of(&viewer.on(2)[0])).is_empty());
    let before = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(before.captured_conversation.as_deref(), Some("s1"));
    assert!(before.launch_scoped);
    assert_eq!(alias.canonicalize().unwrap(), original);
    std::fs::remove_file(&alias).unwrap();
    let expected = if repoint {
        let other = root.join("other");
        std::fs::create_dir(&other).unwrap();
        symlink(&other, &alias).unwrap();
        assert_eq!(alias.canonicalize().unwrap(), other);
        format!(
            "working directory {} now resolves to {}, not to {}",
            alias.display(),
            other.display(),
            original.display()
        )
    } else {
        assert!(!alias.try_exists().unwrap());
        format!("working directory does not exist: {}", alias.display())
    };
    let error = stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect_err("Restart must refuse the changed working directory");
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("{error:#}"));
    assert_eq!(refused.kind, ErrorKind::InvalidRequest);
    assert!(
        refused.message.starts_with(&expected),
        "{}",
        refused.message
    );
    assert_eq!(published_runtime(&stored.sup, &stored.id).await, runtime);
    assert!(!runtime.is_closed(), "Restart closed the original runtime");
    assert_eq!(runtime.status().link, Link::Connected);
    assert_still_attached(&mut viewer, "no longer waiting").await;
    viewer
        .input(
            2,
            &DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "after refusal".into(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: "after-refusal".into(),
            },
        )
        .await;
    viewer
        .until("the original agent to answer after refusal", |peer| {
            said(peer.on(2)).contains("echo 2")
        })
        .await;
    assert!(viewer.detached.is_empty());
    assert!(!any_kill(&stored.scope_ops));
    let after = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(after.generation, before.generation);
    drop(viewer);
    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the agent host");
}

/// Why: a Restart first settles the agent hosts of the session's earlier
/// launches, and one that may still run refuses it (R-BQ832). The settle
/// runs before the old runtime is closed, so that refusal must leave the
/// session exactly as it was: the same runtime still connected and taking
/// input, nothing swept and no generation claimed. (Before, the runtime was
/// closed first and a fresh one put back on refusal, and input sent in
/// between was lost.) And the refusal must be honest about the way out:
/// Delete settles the same records and refuses a host tagged for another
/// session the same way, so naming it here would send the user to a second
/// refusal (R-0GZCQ).
///
/// Specified: with an earlier launch's record whose socket is served by a
/// host tagged for another session, Restart fails with a `Conflict` that
/// says the process belongs to another session without naming it,
/// ends with "Try again." and does not suggest Delete.
/// The runtime published before Restart is still published, open and
/// connected; a viewer attached before the Restart is still attached and its
/// input still reaches the runtime; no scope is signalled; the row keeps its
/// generation; and the other session's host still answers.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_refused_by_an_earlier_host_keeps_its_runtime_and_stops_nothing() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{agent_host_answers, launch, tagged_agent_host};
    use crate::service::core::direct_agents::AgentLaunchRecord;

    let state = StateDir::new();
    let stored = stored_direct_session(&state, launch(None), Some("s1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    let mut viewer = attached_viewer(&stored.sup, &stored.id).await;
    let other = tagged_agent_host(state.path(), "another-session", 0).await;
    let record = LaunchArtifacts::for_launch(state.path(), &stored.id, 0)
        .host()
        .to_path_buf();
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(
        &record,
        AgentLaunchRecord {
            socket: crate::hosts::HostName::parse(
                other.file_name().and_then(|name| name.to_str()).unwrap(),
            )
            .unwrap(),
            starter: crate::hosts::HostProcess {
                pid: std::process::id(),
                start: 0,
            },
        }
        .encode(),
    )
    .unwrap();

    let error = stored
        .sup
        .restart_session(&stored.id, false, None, None)
        .await
        .expect_err("an earlier host that may still run refuses the restart");
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused.message.contains("an earlier agent process")
            && refused.message.contains("belongs to another session")
            && !refused.message.contains("another-session"),
        "the settle's refusal, with its cause: {}",
        refused.message
    );
    assert!(
        !refused.message.to_lowercase().contains("delet"),
        "Delete would refuse this host too: {}",
        refused.message
    );
    assert!(
        refused.message.ends_with("Try again."),
        "the refusal still names a way out: {}",
        refused.message
    );
    let kept = published_runtime(&stored.sup, &stored.id).await;
    assert_eq!(
        kept, runtime,
        "the runtime Restart found is still published"
    );
    assert!(!runtime.is_closed(), "and it was never closed");
    assert_eq!(
        runtime.status().link,
        Link::Connected,
        "it still holds its host"
    );
    assert_still_attached(&mut viewer, "no longer waiting").await;
    drop(viewer);
    assert!(!any_kill(&stored.scope_ops), "nothing was swept");
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 1, "no launch generation was claimed");
    assert!(record.exists(), "the record is kept for a later settle");
    assert!(
        agent_host_answers(&other).await,
        "another session's host is left alone"
    );

    runtime.close();
    stored
        .sup
        .end_agent_host(&other, "another-session")
        .await
        .expect("end the other session's host");
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the session's host");
}

/// Why: the counterpart of the refusal above. When the host blocking the
/// settle carries this session's tag (another of its launches answering at
/// a record's socket), Delete does end it, so there, and only there, the
/// refusal names deleting the session as the way out.
///
/// Specified: with an earlier launch's record whose socket is served by a
/// host tagged for a different launch of the same session, Restart fails
/// with a `Conflict` naming an earlier agent process of this session and
/// deleting the session; that host still answers; and Delete's end of it
/// (`end_agent_host` for this session) succeeds.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_refused_by_an_earlier_host_of_this_session_names_delete() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{agent_host_answers, launch, tagged_agent_host};
    use crate::service::core::direct_agents::AgentLaunchRecord;

    let state = StateDir::new();
    let stored = stored_direct_session(&state, launch(None), Some("s1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    // Recorded as launch 0, served by a host tagged as launch 7.
    let other = tagged_agent_host(state.path(), &stored.id, 7).await;
    let record = LaunchArtifacts::for_launch(state.path(), &stored.id, 0)
        .host()
        .to_path_buf();
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(
        &record,
        AgentLaunchRecord {
            socket: crate::hosts::HostName::parse(
                other.file_name().and_then(|name| name.to_str()).unwrap(),
            )
            .unwrap(),
            starter: crate::hosts::HostProcess {
                pid: std::process::id(),
                start: 0,
            },
        }
        .encode(),
    )
    .unwrap();

    let error = stored
        .sup
        .restart_session(&stored.id, false, None, None)
        .await
        .expect_err("an earlier host that may still run refuses the restart");
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused
            .message
            .contains("an earlier agent process of this session")
            && refused
                .message
                .contains("Try again. Delete removes the session and its Farhelm history.")
            && refused.message.contains("try deleting the session"),
        "{}",
        refused.message
    );
    assert!(agent_host_answers(&other).await, "the host is left running");

    published_runtime(&stored.sup, &stored.id).await.close();
    stored
        .sup
        .end_agent_host(&other, &stored.id)
        .await
        .expect("Delete's end accepts a host with this session's tag");
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the session's host");
}

/// Why: a Restart ends an earlier launch's host that carries exactly that
/// launch's tag after its sweep, by the same shutdown Delete uses. When that
/// end is not confirmed, Delete would try the same end and fail alike, so a
/// refusal naming Delete would send the user to a second refusal (R-0GZCQ,
/// R-BQ832). Only another launch's or a tab's host of this session, which
/// the settle leaves alone and Delete ends, earns the Delete wording (the
/// test above). The end comes after the sweep, so the refusal must also say
/// that the agent's processes were already stopped, and keep the record so the host
/// that may still run is settled again.
///
/// Specified: with an earlier launch's record whose socket is served by a
/// host tagged for exactly that launch, and a shutdown of it that is not
/// confirmed, Restart fails with a `Conflict` that says the agent's
/// processes were stopped, names an earlier agent process and the unconfirmed shutdown, ends
/// with "Try again." and does not name deleting the session; that host
/// still answers; the agent's tree was swept; the row keeps its
/// generation; and the record is kept.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_whose_earlier_launch_host_does_not_confirm_its_end_names_no_delete() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{agent_host_answers, launch, tagged_agent_host};
    use crate::service::core::direct_agents::AgentLaunchRecord;
    use std::sync::atomic::{AtomicBool, Ordering};

    // Armed for the Restart only, so the test's cleanup can end the hosts.
    let armed = Arc::new(AtomicBool::new(true));
    let fault_armed = Arc::clone(&armed);
    let state = StateDir::new();
    let stored = stored_direct_session_with(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks {
            agent_host_shutdown_fault: Some(Arc::new(move || {
                if fault_armed.load(Ordering::SeqCst) {
                    Err("the host stopped answering".to_string())
                } else {
                    Ok(())
                }
            })),
            ..FaultHooks::default()
        },
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    // Recorded as launch 0 and tagged as launch 0: the record's own host,
    // which the settle accepts rather than refuses, and which the Restart
    // then tries to end after its sweep.
    let earlier = tagged_agent_host(state.path(), &stored.id, 0).await;
    let record = LaunchArtifacts::for_launch(state.path(), &stored.id, 0)
        .host()
        .to_path_buf();
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(
        &record,
        AgentLaunchRecord {
            socket: crate::hosts::HostName::parse(
                earlier.file_name().and_then(|name| name.to_str()).unwrap(),
            )
            .unwrap(),
            starter: crate::hosts::HostProcess {
                pid: std::process::id(),
                start: 0,
            },
        }
        .encode(),
    )
    .unwrap();
    assert!(
        agent_host_answers(&earlier).await,
        "premise: the earlier launch's host answers"
    );

    let error = stored
        .sup
        .restart_session(&stored.id, false, None, None)
        .await
        .expect_err("an earlier host whose end is not confirmed refuses the restart");
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::Conflict);
    // The shutdown's own wording shows the Restart reached this launch's
    // host and tried to end it, rather than refusing its tag or failing to
    // read it, which are refused without Delete for other reasons.
    assert!(
        refused
            .message
            .contains("Farhelm stopped the agent's processes")
            && refused.message.contains("an earlier agent process")
            && refused.message.contains("did not confirm its shutdown"),
        "the post-sweep end's refusal, with its cause: {}",
        refused.message
    );
    assert!(
        !refused.message.to_lowercase().contains("delet"),
        "Delete would end this host the same way and fail alike: {}",
        refused.message
    );
    assert!(
        refused
            .message
            .ends_with("Nothing was restarted. Try again."),
        "{}",
        refused.message
    );
    assert!(
        agent_host_answers(&earlier).await,
        "the host whose end was not confirmed still runs"
    );
    assert!(
        any_kill(&stored.scope_ops),
        "the agent's tree was swept before the end was tried"
    );
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 1, "no launch generation was claimed");
    assert!(record.exists(), "the record is kept for a later settle");

    armed.store(false, Ordering::SeqCst);
    published_runtime(&stored.sup, &stored.id).await.close();
    stored
        .sup
        .end_agent_host(&earlier, &stored.id)
        .await
        .expect("end the earlier launch's host");
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the session's host");
}

/// Why: a Restart settles every earlier launch's host before it stops
/// anything, and a later record can still refuse it. Had the settle ended
/// the hosts it checked first, that refusal would leave their agents'
/// unmarked trees running with nothing pinned to reach them, and their
/// records gone, so no later Restart or Delete would look for them again
/// (R-BQ832, R-KQHJK). Settling must end no agent host; the hosts are ended only
/// after a confirmed sweep.
///
/// Specified: with two earlier launches' records, the first (launch 0)
/// served by a host tagged for exactly that launch and the second (launch
/// 2) by a host tagged for another session, Restart fails with a
/// `Conflict` explaining the mismatch without naming the file. The first launch's host still answers and
/// its record is kept; nothing was swept; and the row keeps its generation.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_refused_by_one_earlier_host_leaves_those_checked_before_it_running() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{agent_host_answers, launch, tagged_agent_host};

    let state = StateDir::new();
    let stored = stored_direct_session(&state, launch(None), Some("s1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    // Records are settled in name order, so launch 0's host is checked
    // (and, before the fix, ended) before launch 2's refuses.
    let first = tagged_agent_host(state.path(), &stored.id, 0).await;
    let first_record = write_agent_launch_record(&state, &stored.id, 0, &first);
    let foreign = tagged_agent_host(state.path(), "another-session", 0).await;
    let foreign_record = write_agent_launch_record(&state, &stored.id, 2, &foreign);
    assert!(
        agent_host_answers(&first).await,
        "premise: the first earlier launch's host answers"
    );

    let error = stored
        .sup
        .restart_session(&stored.id, false, None, None)
        .await
        .expect_err("a later record's host that may still run refuses the restart");
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused.message.contains("belongs to another session")
            && !refused
                .message
                .contains(&foreign_record.display().to_string()),
        "the second record's refusal: {}",
        refused.message
    );
    assert!(
        agent_host_answers(&first).await,
        "the host settled before the refusal still runs"
    );
    assert!(
        first_record.exists(),
        "its record is kept for a later settle"
    );
    assert!(!any_kill(&stored.scope_ops), "nothing was swept");
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 1, "no launch generation was claimed");

    published_runtime(&stored.sup, &stored.id).await.close();
    stored
        .sup
        .end_agent_host(&first, &stored.id)
        .await
        .expect("end the first earlier launch's host");
    stored
        .sup
        .end_agent_host(&foreign, "another-session")
        .await
        .expect("end the other session's host");
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the session's host");
}

// ---- Restart's last consent check ------------------------------------------------

/// [`SH_AGENT`] with one more prompt case: a prompt containing `hold`
/// starts a turn the agent never ends, so the session reads working until
/// the test is over. For the tests of Restart's last consent check, which
/// need an agent that starts working at a chosen moment and stays so.
#[cfg(target_os = "linux")]
pub(super) fn holding_agent() -> String {
    let script = SH_AGENT.replacen(
        "        *) say",
        "        *hold*) pending=$id ;;\n        *) say",
        1,
    );
    assert_ne!(
        script, SH_AGENT,
        "premise: the agent holds a `hold` turn open"
    );
    script
}

/// Write session `id`'s launch record for launch `generation`, naming an
/// agent host socket nothing serves, with `starter` as a first stage that
/// still runs: a launch that a Restart's settle waits on
/// (`launch_starter_waiting` fires inside that wait) and then finds gone.
/// Returns the record's path.
#[cfg(target_os = "linux")]
pub(super) fn write_waiting_launch_record(
    state: &StateDir,
    id: &str,
    generation: i64,
    starter: crate::hosts::HostProcess,
) -> PathBuf {
    use crate::service::core::direct_agents::AgentLaunchRecord;
    let artifacts = LaunchArtifacts::for_launch(state.path(), id, generation);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
    std::fs::write(
        artifacts.host(),
        AgentLaunchRecord {
            socket: crate::hosts::HostName::parse("abcd2345").expect("a valid name"),
            starter,
        }
        .encode(),
    )
    .unwrap();
    artifacts.host().to_path_buf()
}

/// A viewer of session `id`'s agent, attached on channel 2 and caught up,
/// so the test can send input on a live attachment.
pub(super) async fn attached_viewer(sup: &Arc<Supervisor>, id: &str) -> DirectPeer {
    let mut peer = DirectPeer::connect(sup).await;
    assert!(matches!(
        peer.attach_session(1, id, 2).await,
        ControlMsg::Attached { .. }
    ));
    peer.until("the catch-up", |peer| peer.replayed.contains_key(&2))
        .await;
    peer
}

/// Assert `peer`'s viewer on channel 2 is still attached to the session's
/// runtime: an answer to a permission request that is not waiting reaches
/// the runtime, which refuses it with a notice naming `refusal`, and the
/// channel was never detached. A viewer a Restart detached ("session
/// restarted") gets no such notice, so this waits out [`WAIT`] and fails.
#[cfg(target_os = "linux")]
pub(super) async fn assert_still_attached(peer: &mut DirectPeer, refusal: &str) {
    peer.input(
        2,
        &DirectAgentInput::RespondPermission {
            request_id: "p99".to_string(),
            option_id: "o0".to_string(),
        },
    )
    .await;
    peer.until("the viewer's input to reach the runtime", |peer| {
        !peer.detached.is_empty()
            || peer.on(2).iter().any(|event| {
                matches!(
                    event,
                    DirectAgentOutput::Notice { kind: NoticeKind::InputRefused, text }
                        if text.contains(refusal)
                )
            })
    })
    .await;
    assert!(
        peer.detached.is_empty(),
        "the refused Restart detached the viewer: {:?}",
        peer.detached
    );
}

/// A stand-in first stage for [`write_waiting_launch_record`]: a `sleep`
/// whose identity the record names, in a slot the test's seam ends it from,
/// and a guard that ends it if the test fails first.
#[cfg(target_os = "linux")]
pub(super) fn waiting_starter() -> (
    crate::hosts::HostProcess,
    Arc<std::sync::Mutex<Option<std::process::Child>>>,
    super::host_terminals::EndsChildOnDrop,
) {
    let child = std::process::Command::new("sleep")
        .arg("600")
        .spawn()
        .expect("start a stand-in first stage");
    let identity =
        crate::hosts::HostProcess::current(child.id()).expect("the first stage's identity");
    let slot = Arc::new(std::sync::Mutex::new(Some(child)));
    let guard = super::host_terminals::EndsChildOnDrop(Arc::clone(&slot));
    (identity, slot, guard)
}

/// Why: Restart checks consent when it decides, then settles the session's
/// earlier launches, which can wait seconds on a first stage while the
/// agent still takes input. A prompt sent in that window sets the agent
/// working, and a Restart that went on would stop that work without the
/// consent R-2AHS7 requires (R-BB0YW: the check is repeated right before
/// the stop). Before the fix, the runtime was closed before the settle, so
/// the prompt was taken and silently lost, and the viewer was told the
/// session had restarted although the Restart then failed.
///
/// Specified: an idle session whose earlier launch record names a first
/// stage that still runs, with a viewer attached; while the settle waits on
/// that first stage, a prompt that keeps the agent working is sent to the
/// runtime and is taken. Restart then returns `RestartNeedsStopConsent`
/// asking for consent to stop the working agent. The runtime is
/// the one published before, not closed and still connected; the viewer was
/// not detached, sees the prompt, and its input still reaches the runtime
/// (answering a request that is not waiting brings its warning); nothing
/// was swept, no generation was claimed and the settled record is kept.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_refuses_a_prompt_sent_while_it_settles_and_keeps_the_viewer() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::launch;

    let (starter, first_stage, _first_stage_ends) = waiting_starter();
    let runtime_slot: Arc<std::sync::OnceLock<DirectAgentHandle>> = Arc::default();
    /// What the seam's prompt got back, and the status right after it.
    type Sent = (Result<(), String>, SessionStatus);
    let sent: Arc<std::sync::Mutex<Option<Sent>>> = Arc::default();
    let faults = FaultHooks {
        launch_starter_waiting: Some(Arc::new({
            let runtime_slot = Arc::clone(&runtime_slot);
            let sent = Arc::clone(&sent);
            let first_stage = Arc::clone(&first_stage);
            move || {
                if let Some(runtime) = runtime_slot.get() {
                    let result = runtime.input(DirectAgentInput::SendPrompt {
                        intent: Default::default(),
                        steer_turn: None,
                        synthetic: false,
                        text: "hold".to_string(),
                        attachments: Vec::new(),
                        recordings: Vec::new(),
                        prompt_id: "prompt-1".to_string(),
                    });
                    *sent.lock().unwrap() = Some((result, runtime.status().session_status()));
                }
                super::host_terminals::end_child(&first_stage);
            }
        })),
        ..FaultHooks::default()
    };
    let state = StateDir::new();
    let stored =
        stored_direct_session_with(&state, &holding_agent(), launch(None), Some("s1"), faults)
            .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    let record = write_waiting_launch_record(&state, &stored.id, 0, starter);
    let _ = runtime_slot.set(runtime.clone());
    let mut peer = DirectPeer::connect(&stored.sup).await;
    assert!(matches!(
        peer.attach_session(1, &stored.id, 2).await,
        ControlMsg::Attached { .. }
    ));
    peer.until("the catch-up", |peer| peer.replayed.contains_key(&2))
        .await;

    let error = stored
        .sup
        .restart_session(&stored.id, false, None, None)
        .await
        .expect_err("an agent set working during the settle is not stopped without consent");
    assert_eq!(
        sent.lock().unwrap().clone(),
        Some((Ok(()), SessionStatus::Running)),
        "premise: during the settle a prompt was taken and set the agent working"
    );
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::RestartNeedsStopConsent);
    assert!(
        refused
            .message
            .contains("choose Restart again in the app to confirm"),
        "the refusal asks for consent: {}",
        refused.message
    );

    assert_eq!(
        published_runtime(&stored.sup, &stored.id).await,
        runtime,
        "the runtime Restart found is still published"
    );
    assert!(!runtime.is_closed(), "and it was never closed");
    assert_eq!(runtime.status().link, Link::Connected);
    assert_eq!(runtime.status().session_status(), SessionStatus::Running);
    peer.until("the prompt, live", |peer| {
        peer.on(2).iter().any(
            |event| matches!(event, DirectAgentOutput::UserPrompt { text, .. } if text == "hold"),
        )
    })
    .await;
    peer.input(
        2,
        &DirectAgentInput::RespondPermission {
            request_id: "p99".to_string(),
            option_id: "o0".to_string(),
        },
    )
    .await;
    peer.until("the viewer's input to reach the runtime", |peer| {
        peer.on(2).iter().any(|event| {
            matches!(
                event,
                DirectAgentOutput::Notice { kind: NoticeKind::InputRefused, text }
                    if text.contains("no longer waiting")
            )
        })
    })
    .await;
    assert!(peer.detached.is_empty(), "{:?}", peer.detached);
    assert!(!any_kill(&stored.scope_ops), "nothing was swept");
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 1, "no launch generation was claimed");
    assert!(
        record.exists(),
        "the settled record is kept for the next attempt"
    );

    drop(peer);
    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the session's host");
}

/// Why: a prompt sent during a `/clear` is held until the agent has opened
/// the new conversation, and the session reads idle meanwhile. A Restart
/// decided while a clear is in flight passes its first consent check, and
/// if a prompt sent during the settle is held by that clear and the clear
/// then finishes, the held prompt goes out and the agent is working by the
/// stop. The last check must see that (R-2AHS7, R-BB0YW), although the
/// prompt went out on the clear's last reply rather than as new input.
///
/// Specified: an idle session runs a `/clear` whose new conversation the
/// agent opens only once a gate file exists, holding nothing, so the
/// session reads idle at the first check; its earlier launch record names a
/// first stage that still runs. While the settle waits on that first stage,
/// a prompt that keeps the agent working is sent and held, the gate is
/// opened, and the held prompt sets the agent working. Restart then
/// returns `RestartNeedsStopConsent`. The runtime is the
/// one published before, not closed; nothing was swept and no generation
/// was claimed.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_refuses_when_a_clear_finishing_while_it_settles_sets_the_agent_working() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::launch;

    let state = StateDir::new();
    let gate = state.path().join("clear-gate");
    // The clear's opening is answered only once the test opens the gate, so
    // the clear is in flight for as long as the test needs.
    let script = clear_gated_agent(&gate);
    let (starter, first_stage, _first_stage_ends) = waiting_starter();
    let runtime_slot: Arc<std::sync::OnceLock<DirectAgentHandle>> = Arc::default();
    let held: Arc<std::sync::Mutex<Option<bool>>> = Arc::default();
    let working: Arc<std::sync::Mutex<Option<bool>>> = Arc::default();
    let faults = FaultHooks {
        launch_starter_waiting: Some(Arc::new({
            let runtime_slot = Arc::clone(&runtime_slot);
            let held = Arc::clone(&held);
            let working = Arc::clone(&working);
            let first_stage = Arc::clone(&first_stage);
            let gate = gate.clone();
            move || {
                if let Some(runtime) = runtime_slot.get() {
                    // Recorded rather than asserted here: a panic inside the
                    // supervisor's settle would surface as a confusing
                    // Restart failure instead of a failed premise.
                    let sent = runtime.input(DirectAgentInput::SendPrompt {
                        intent: Default::default(),
                        steer_turn: None,
                        synthetic: false,
                        text: "hold".to_string(),
                        attachments: Vec::new(),
                        recordings: Vec::new(),
                        prompt_id: "prompt-1".to_string(),
                    });
                    *held.lock().unwrap() = Some(sent.is_ok() && !queued_texts(runtime).is_empty());
                    std::fs::write(&gate, b"").expect("open the clear's gate");
                    // The seam runs inside the settle's async wait, so the wait
                    // for the released prompt is made off the async context.
                    let mut status = runtime.subscribe_status();
                    let handle = tokio::runtime::Handle::current();
                    let seen = tokio::task::block_in_place(|| {
                        handle.block_on(tokio::time::timeout(
                            WAIT,
                            status.wait_for(|status| {
                                status.session_status() == SessionStatus::Running
                            }),
                        ))
                    });
                    *working.lock().unwrap() = Some(matches!(seen, Ok(Ok(_))));
                }
                super::host_terminals::end_child(&first_stage);
            }
        })),
        ..FaultHooks::default()
    };
    let stored =
        stored_direct_session_with(&state, &script, launch(None), Some("s1"), faults).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    runtime
        .input(DirectAgentInput::NewConversation)
        .expect("start a clear");
    assert_eq!(
        runtime.status().session_status(),
        SessionStatus::Idle,
        "premise: the session reads idle through the clear"
    );
    assert!(
        queued_texts(&runtime).is_empty(),
        "premise: the clear holds nothing when the Restart decides"
    );
    let record = write_waiting_launch_record(&state, &stored.id, 0, starter);
    let _ = runtime_slot.set(runtime.clone());

    let error = stored
        .sup
        .restart_session(&stored.id, false, None, None)
        .await
        .expect_err("an agent set working during the settle is not stopped without consent");
    assert_eq!(
        *held.lock().unwrap(),
        Some(true),
        "premise: during the settle a prompt was taken and the clear held it"
    );
    assert_eq!(
        *working.lock().unwrap(),
        Some(true),
        "premise: a prompt held during the settle went out as the clear finished and set the agent working"
    );
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::RestartNeedsStopConsent);
    assert!(
        refused
            .message
            .contains("choose Restart again in the app to confirm"),
        "the refusal asks for consent: {}",
        refused.message
    );
    assert_eq!(
        published_runtime(&stored.sup, &stored.id).await,
        runtime,
        "the runtime Restart found is still published"
    );
    assert!(!runtime.is_closed(), "and it was never closed");
    assert!(!any_kill(&stored.scope_ops), "nothing was swept");
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 1, "no launch generation was claimed");
    assert!(
        record.exists(),
        "the settled record is kept for the next attempt"
    );

    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the session's host");
}

/// An idle direct session whose agent holds a `/clear` open: the agent
/// answers the clear's `session/new` (the second opening; the launch's own
/// is a `session/load`) only once `gate` exists, so the clear holds
/// whatever is sent meanwhile for as long as the test keeps the gate shut.
#[cfg(target_os = "linux")]
fn clear_gated_agent(gate: &Path) -> String {
    let script = holding_agent().replacen(
        "*'\"method\":\"session/load\"'*) reply",
        &format!(
            "*'\"method\":\"session/load\"'*) opened=$((opened+1)); if [ \"$opened\" -gt 1 ]; \
             then while [ ! -e '{}' ]; do sleep 0.05; done; fi; reply",
            gate.display()
        ),
        1,
    );
    assert_ne!(
        script,
        holding_agent(),
        "premise: the agent gates the clear"
    );
    script
}

/// The copy for Restart has already settled the queue. Use the live
/// snapshot to establish what was still waiting at the time of a send.
#[cfg(target_os = "linux")]
fn queued_texts(runtime: &DirectAgentHandle) -> Vec<String> {
    let DirectAgentOutput::Snapshot(snapshot) = runtime.attach().expect("attached").0 else {
        panic!("expected a snapshot")
    };
    snapshot
        .queued_prompts
        .into_iter()
        .map(|p| p.text)
        .collect()
}

/// A clear can hold a prompt even while the session reads idle. Whether
/// it arrived before Restart or during the settle, close must catch it
/// and carry it into the new run without waiting for the clear.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_keeps_a_prompt_a_clear_still_holds() {
    for during in [false, true] {
        let state = StateDir::new();
        let gate = state.path().join("clear-gate");
        let (starter, first_stage, _first_stage_ends) = waiting_starter();
        let slot: Arc<std::sync::OnceLock<DirectAgentHandle>> = Arc::default();
        let send = |runtime: &DirectAgentHandle| {
            runtime
                .input(DirectAgentInput::SendPrompt {
                    intent: Default::default(),
                    steer_turn: None,
                    synthetic: false,
                    text: "after the clear".into(),
                    attachments: vec![],
                    recordings: vec![],
                    prompt_id: "held".into(),
                })
                .expect("accepted");
            assert_eq!(queued_texts(runtime), ["after the clear"]);
        };
        let faults = FaultHooks {
            launch_starter_waiting: Some(Arc::new({
                let slot = Arc::clone(&slot);
                let first_stage = Arc::clone(&first_stage);
                move || {
                    if during && let Some(runtime) = slot.get() {
                        send(runtime);
                    }
                    super::host_terminals::end_child(&first_stage);
                }
            })),
            ..FaultHooks::default()
        };
        let stored = stored_direct_session_shaped(
            &state,
            &clear_gated_agent(&gate),
            launch(None),
            Some("s1"),
            faults,
            true,
            Some(RestartPrograms::running(&state, &agent_offering_models())),
            || {},
        )
        .await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        until_caught_up(&runtime, "session to open").await;
        runtime.input(DirectAgentInput::NewConversation).unwrap();
        assert!(queued_texts(&runtime).is_empty());
        if !during {
            send(&runtime);
        }
        assert_eq!(runtime.status().session_status(), SessionStatus::Idle);
        let _record = write_waiting_launch_record(&state, &stored.id, 0, starter);
        let _ = slot.set(runtime.clone());
        stored
            .sup
            .restart_session(&stored.id, false, None, None)
            .await
            .expect("idle run restarts");
        assert!(runtime.is_closed());
        let restarted = published_runtime(&stored.sup, &stored.id).await;
        until_caught_up(&restarted, "the new session to open").await;
        let run = restarted.carried_run();
        let (_, list) = run.prompts.unwrap();
        assert_eq!(list.0.len(), 1);
        assert_eq!(list.0[0].text.as_deref(), Some("after the clear"));
        // A further Restart carries warnings separately. Check what
        // a viewer of this run actually sees.
        let shown = transcript_of(&restarted.attach().expect("attach").0);
        assert_eq!(undelivered(&shown).len(), 1);
        assert!(queued_texts(&restarted).is_empty());
        restarted.close();
        stored
            .sup
            .end_agent_host(restarted.socket(), &stored.id)
            .await
            .unwrap();
    }
}

/// The status of an agent that is ready, between turns and in conversation
/// `s1`: what the tests of Restart's check at the close build their readings
/// from, with no host behind it. It names no run.
fn idle_core_status() -> crate::direct_agent::runtime::CoreStatus {
    crate::direct_agent::runtime::CoreStatus {
        run_id: None,
        phase: crate::direct_agent::driver::DriverPhase::Ready,
        turn: None,
        compacting: false,
        waiting: false,
        exit: None,
        error: None,
        last_activity_ms: 0,
        conversation: Some("s1".to_string()),
        yolo_latched: false,
        permission_summary: None,
        ended_before_opening: false,
        restart_settling: false,
        has_background_work: false,
        background_work_unknown: false,
    }
}

/// A question masks the child's status in the list, so a change to
/// either background flag alone must wake the helm. Answering the
/// question leaves a running child even though the root has no turn.
#[farhelm_testtrace::test]
async fn background_changes_refresh_a_waiting_session() {
    use crate::direct_agent::{DirectStatus, runtime::Link};
    use crate::service::status::entry_info;
    use farhelm_proto::SessionStatus;

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let mut core = idle_core_status();
    core.waiting = true;
    let mut status = DirectStatus {
        link: Link::Connected,
        core: Some(core),
        refused_before: false,
    };
    let runtime = DirectAgentHandle::reporting(status.clone());
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.direct = Some(runtime.clone());
    entry.info.agent_kind = AgentKind::CodexDirect;
    entry.snapshot.kind = entry.info.agent_kind;
    assert_eq!(entry_info(&entry).status, SessionStatus::Waiting);
    let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
    sup.watch_direct_status(&runtime);
    for (active, gap) in [(true, false), (true, true), (false, true), (true, true)] {
        let core = status.core.as_mut().unwrap();
        core.has_background_work = active;
        core.background_work_unknown = gap;
        runtime.report(status.clone());
        hints
            .expect_hint("background status changed during a question")
            .await;
        let row = entry_info(&entry);
        assert_eq!(row.status, SessionStatus::Waiting);
        assert_eq!(row.has_background_work, active);
        assert_eq!(row.background_work_unknown, gap);
    }
    status.core.as_mut().unwrap().waiting = false;
    runtime.report(status.clone());
    assert_eq!(entry_info(&entry).status, SessionStatus::Running);
    status.link = Link::Connecting;
    runtime.report(status);
    let disconnected = entry_info(&entry);
    assert_eq!(disconnected.status, SessionStatus::Unknown);
    assert!(!disconnected.has_background_work);
}

/// Model a Stop from an idle listing. A Stop from a failed run must
/// additionally prove it still names that run before interrupting input.
fn guarded_stop(id: &str, failed_run: Option<farhelm_proto::FailedRun>) -> ControlMsg {
    ControlMsg::StopSession {
        expected_agent: farhelm_proto::AgentTarget::Exact(None),
        req_id: 1,
        session_id: id.into(),
        failed_run,
        refuse_if_tabs_open: true,
        refuse_if_agent_running: false,
        refuse_if_working: true,
    }
}

/// The shell agent waits for permission on "ask". That gives an accepted
/// prompt a lasting, observable effect even if the reply writer stalls.
fn ask_during_stop() -> DirectAgentInput {
    DirectAgentInput::SendPrompt {
        intent: Default::default(),
        steer_turn: None,
        text: "ask".into(),
        prompt_id: "racing-prompt".into(),
        synthetic: false,
        attachments: vec![],
        recordings: vec![],
    }
}

/// Once Stop has admitted an idle run, accepting a prompt would lose it
/// to the sweep. Hold the intent write open until the viewer gets back
/// the very ID it needs to recover the draft. Reattach after the exit to
/// check that the rejected prompt never entered the conversation.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn guarded_stop_refuses_a_racing_prompt() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};

    let state = StateDir::new();
    let stored = stored_unscoped_direct_session(&state, SH_AGENT, None).await;
    let runtime = adopted_unscoped_runtime(&stored).await;
    until(&runtime, "the agent to be idle", |s| {
        s.session_status() == SessionStatus::Idle
    })
    .await;
    let mut peer = attached_viewer(&stored.sup, &stored.id).await;
    assert_eq!(runtime.status().agent_running(), Some(true));

    // This session is already Running. The first outcome write is Stop's
    // intent, on the store's blocking thread. Let the final outcome pass.
    let (intent, writing) = tokio::sync::oneshot::channel();
    let mut intent = Some(intent);
    let (release, resume) = std::sync::mpsc::channel();
    stored
        .sup
        .store
        .conn
        .lock()
        .authorizer(Some(move |ctx: AuthContext<'_>| {
            if let AuthAction::Update {
                table_name: "sessions",
                column_name: "outcome_state",
            } = ctx.action
                && let Some(intent) = intent.take()
                && (intent.send(()).is_err() || resume.recv_timeout(WAIT).is_err())
            {
                return Authorization::Deny;
            }
            Authorization::Allow
        }))
        .unwrap();
    let sup = Arc::clone(&stored.sup);
    let stop = guarded_stop(&stored.id, None);
    let reply = tokio::spawn(async move { super::host_terminals::control_reply(&sup, stop).await });
    tokio::time::timeout(WAIT, writing)
        .await
        .unwrap_or_else(|_| panic!("no Stop intent with status {:?}", runtime.status()))
        .unwrap();
    assert_eq!(runtime.status().session_status(), SessionStatus::Idle);
    peer.input(2, &ask_during_stop()).await;
    peer.until("the viewer's prompt to be accepted or refused", |p| {
        p.on(2).iter().any(|e| {
            matches!(e,
                DirectAgentOutput::PromptRefused { prompt_id, .. }
                    | DirectAgentOutput::UserPrompt { prompt_id: Some(prompt_id), .. }
                    if prompt_id == "racing-prompt"
            )
        })
    })
    .await;
    assert!(
        peer.on(2).iter().any(|e| matches!(e,
            DirectAgentOutput::PromptRefused { prompt_id, text }
                if prompt_id == "racing-prompt" && text == "The session is stopping, so nothing was sent."
        )),
        "expected a recoverable refusal, got {:?}", peer.on(2)
    );
    assert!(peer.detached.is_empty());
    release.send(()).unwrap();
    let reply = reply.await.unwrap();
    assert!(
        matches!(reply, ControlMsg::SessionStopped { .. }),
        "{reply:?}"
    );
    assert!(crate::direct_agent::runtime::tests::stop_committed(
        &runtime
    ));
    until(&runtime, "the agent to exit", |s| {
        s.agent_running() == Some(false)
    })
    .await;
    let reopened = attached_viewer(&stored.sup, &stored.id).await;
    assert!(
        !transcript_of(&reopened.on(2)[0])
            .iter()
            .any(|e| matches!(e, DirectAgentOutput::UserPrompt { text, .. } if text == "ask"))
    );
}

/// Exercise input while Stop is blocked sending its error. On the
/// current-thread executor, releasing the only slot hands it straight
/// to a queued sender, but that sender cannot finish until we yield.
/// An empty channel with no capacity distinguishes that handoff from
/// both a Stop still running and an error already sent.
async fn input_before_stop_reply(
    sup: &Arc<Supervisor>,
    stop: ControlMsg,
    runtime: &DirectAgentHandle,
    input: DirectAgentInput,
) -> ControlMsg {
    let (tx, mut rx) = mpsc::channel(1);
    let mut slot = tx.try_reserve().unwrap();
    let mut tasks = tokio::task::JoinSet::new();
    handle_control(
        sup,
        stop,
        ConnectionCtx {
            panics: &mpsc::channel(1).0,
            tx: &tx,
            priority: &tx,
            channels: &mut ConnectionChannels::default(),
            tasks: &mut tasks,
        },
    )
    .await;
    tokio::time::timeout(WAIT, async {
        loop {
            tokio::task::yield_now().await;
            drop(slot);
            if tx.capacity() == 0 {
                break;
            }
            slot = tx.try_reserve().unwrap();
        }
        assert!(rx.is_empty());
        runtime
            .input(input)
            .expect("input remains available while Stop waits to reply");
        parse_control(&rx.recv().await.unwrap()).unwrap()
    })
    .await
    .unwrap_or_else(|_| panic!("no Stop reply with status {:?}", runtime.status()))
}

/// A failed outcome write can make Stop report an error after it has
/// already ended the agent. Input must stay blocked until the exit,
/// just as on success, regardless of when the runtime learns of it.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn failed_outcome_write_keeps_the_stop_committed() {
    let state = StateDir::new();
    let stored = stored_unscoped_direct_session(&state, SH_AGENT, None).await;
    let runtime = adopted_unscoped_runtime(&stored).await;
    until(&runtime, "the agent to be idle", |s| {
        s.session_status() == SessionStatus::Idle
    })
    .await;
    stored
        .sup
        .store
        .conn
        .lock()
        .execute_batch(
            "CREATE TEMP TRIGGER refuse_outcome BEFORE UPDATE OF outcome_state ON sessions \
         WHEN OLD.outcome_state = 'stop_requested' AND NEW.outcome_state = 'exited' \
         BEGIN SELECT RAISE(FAIL, 'injected outcome failure'); END;",
        )
        .unwrap();
    let reply =
        super::host_terminals::control_reply(&stored.sup, guarded_stop(&stored.id, None)).await;
    assert!(
        matches!(&reply, ControlMsg::Error { kind: ErrorKind::Internal, message, .. }
            if message.contains("injected outcome failure")),
        "{reply:?}"
    );
    assert!(crate::direct_agent::runtime::tests::stop_committed(
        &runtime
    ));
}

/// A failed intent means no sweep. Another client can send work as
/// soon as the write fails, even if the caller never reads its error.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn failed_stop_reopens_input_before_its_error_reply() {
    let state = StateDir::new();
    let stored = stored_unscoped_direct_session(&state, SH_AGENT, None).await;
    let runtime = adopted_unscoped_runtime(&stored).await;
    until(&runtime, "the agent to be idle", |s| {
        s.session_status() == SessionStatus::Idle
    })
    .await;
    stored
        .sup
        .store
        .conn
        .lock()
        .execute_batch(
            "CREATE TEMP TRIGGER refuse_stop BEFORE UPDATE OF outcome_state ON sessions \
             WHEN NEW.outcome_state = 'stop_requested' \
             BEGIN SELECT RAISE(FAIL, 'injected intent failure'); END;",
        )
        .unwrap();
    let reply = input_before_stop_reply(
        &stored.sup,
        guarded_stop(&stored.id, None),
        &runtime,
        ask_during_stop(),
    )
    .await;
    assert!(
        matches!(&reply, ControlMsg::Error { kind: ErrorKind::Internal, message, .. }
        if message.contains("injected intent failure")),
        "{reply:?}"
    );
    until(&runtime, "the accepted prompt's permission request", |s| {
        s.session_status() == SessionStatus::Waiting
    })
    .await;
}

/// A Stop for an old failure must leave both an idle prompt and the
/// answer to its permission question deliverable on the current run.
#[farhelm_testtrace::test]
async fn stale_stop_leaves_live_input_open() {
    let (_state, sup, runtime, _host) = direct_fixture().await;
    let mut peer = attached_viewer(&sup, "s1").await;
    let stale = || guarded_stop("s1", Some(farhelm_proto::FailedRun::Id([1; 16])));
    let check = |reply: ControlMsg| {
        assert!(
            matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
            if message.contains("different agent run")),
            "{reply:?}"
        );
    };
    assert_eq!(runtime.status().session_status(), SessionStatus::Idle);
    check(input_before_stop_reply(&sup, stale(), &runtime, ask_during_stop()).await);
    let answer = |p: &DirectPeer| {
        p.on(2).iter().find_map(|e| match e {
            DirectAgentOutput::PermissionRequested(request) => {
                Some(DirectAgentInput::RespondPermission {
                    request_id: request.request_id.clone(),
                    option_id: request.options[0].id.clone(),
                })
            }
            _ => None,
        })
    };
    peer.until("the permission request", |p| answer(p).is_some())
        .await;
    until(&runtime, "the permission request to list as waiting", |s| {
        s.session_status() == SessionStatus::Waiting
    })
    .await;
    check(input_before_stop_reply(&sup, stale(), &runtime, answer(&peer).unwrap()).await);
    peer.until("the answer reaching the agent", |p| {
        said(p.on(2)).contains("chose yes")
    })
    .await;
}

/// A failed-run mismatch is less useful than the host's recovery
/// advice when the supervisor cannot even read the current run.
#[farhelm_testtrace::test]
async fn unreadable_stop_precedes_stale_run() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let status = link_only(crate::direct_agent::runtime::Link::Connecting);
    let runtime = DirectAgentHandle::reporting(status.clone());
    let expected = crate::service::core::unreadable_direct_stop_refusal(&status, runtime.socket());
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.snapshot.kind = AgentKind::AntigravityAcp;
    entry.info.agent_kind = AgentKind::AntigravityAcp;
    entry.direct = Some(runtime);
    let stale = farhelm_proto::FailedRun::Id([1; 16]);
    assert!(crate::service::core::check_failed_run(&entry, stale).is_err());
    sup.sessions
        .lock()
        .await
        .insert("s1".into(), Arc::new(entry));
    let reply = super::host_terminals::control_reply(&sup, guarded_stop("s1", Some(stale))).await;
    assert!(
        matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
            if message == &expected),
        "{reply:?}"
    );
}

/// Stop can race a compaction that began after the user saw Idle. The
/// new reading must guard that work even though no prompt opened a turn.
#[farhelm_testtrace::test]
async fn unconfirmed_stop_rechecks_direct_compaction() {
    check_stop_rechecks_work(
        idle_core_status(),
        SessionStatus::Idle,
        SessionStatus::Running,
        |core| core.compacting = true,
    )
    .await;
}

/// The parent's status stays Waiting while a child starts work. Stop
/// must see the new background activity even when neither the old nor
/// the new listing says Running. Refusal must leave the runtime open.
#[farhelm_testtrace::test]
async fn unconfirmed_stop_rechecks_direct_background_work() {
    let mut core = idle_core_status();
    core.waiting = true;
    check_stop_rechecks_work(
        core,
        SessionStatus::Waiting,
        SessionStatus::Waiting,
        |core| core.has_background_work = true,
    )
    .await;
}

/// Prepare a guarded Stop against a listing that doesn't require consent.
/// Change only the runtime's report before dispatch, so a refusal depends
/// on checking the newer reading.
async fn check_stop_rechecks_work(
    core: crate::direct_agent::runtime::CoreStatus,
    before: SessionStatus,
    after: SessionStatus,
    start: impl FnOnce(&mut crate::direct_agent::runtime::CoreStatus),
) {
    use crate::direct_agent::{DirectStatus, runtime::Link};
    use crate::service::status::entry_info;

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let mut status = DirectStatus {
        link: Link::Connected,
        core: Some(core),
        refused_before: false,
    };
    let runtime = DirectAgentHandle::reporting(status.clone());
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.direct = Some(runtime.clone());
    entry.info.agent_kind = AgentKind::CodexDirect;
    entry.snapshot.kind = entry.info.agent_kind;
    let entry = Arc::new(entry);
    let shown = entry_info(&entry);
    assert_eq!(shown.status, before);
    assert!(!shown.has_background_work);
    sup.sessions
        .lock()
        .await
        .insert(shown.id.clone(), Arc::clone(&entry));
    let stop = guarded_stop(&shown.id, None);
    let core = status.core.as_mut().unwrap();
    start(core);
    let background = core.has_background_work;
    runtime.report(status);
    let now = entry_info(&entry);
    assert_eq!(now.status, after);
    assert_eq!(now.has_background_work, background);
    let reply = super::host_terminals::control_reply(&sup, stop).await;
    assert!(
        matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
            if message.contains("working")),
        "{reply:?}"
    );
    assert!(!runtime.is_closed());
}

/// A child can start working after the user clicked Restart while
/// the parent was waiting. The check at close must refuse that stop
/// until consent arrives. A gap alone doesn't count as known work.
#[farhelm_testtrace::test]
fn restart_rechecks_background_work_at_close() {
    use crate::direct_agent::{DirectStatus, runtime::Link};
    use crate::service::core::direct_agents::{restart_close_refusal, restart_may_close};

    for active in [true, false] {
        let mut core = idle_core_status();
        core.waiting = true;
        core.has_background_work = active;
        core.background_work_unknown = true;
        let runtime = DirectAgentHandle::reporting(DirectStatus {
            link: Link::Connected,
            core: Some(core),
            refused_before: false,
        });
        let result = runtime.close_if(|reading| restart_may_close(reading, false));
        if active {
            let reading = result.expect_err("closing would stop a working child");
            assert!(!runtime.is_closed());
            let refusal = restart_close_refusal(&reading, runtime.socket(), false);
            assert_eq!(refusal.kind, ErrorKind::RestartNeedsStopConsent);
            assert!(refusal.message.contains("working"), "{}", refusal.message);
            assert!(
                runtime
                    .close_if(|reading| restart_may_close(reading, true))
                    .is_ok()
            );
        } else {
            assert!(result.is_ok());
        }
        assert!(runtime.is_closed());
    }
}

/// A Clear can race Restart after Claude's conversation was chosen.
/// Consent to stop work can't authorize resuming the old conversation,
/// even while the status still names it during a pending withdrawal.
/// A host that went away without leaving a reading has no new ID to
/// contradict the saved one. Restart can still resume that conversation.
#[farhelm_testtrace::test]
fn claude_restart_rechecks_the_conversation_at_close() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::{ClosingReading, Link};
    use crate::service::core::direct_agents::claude_can_resume_at_close;

    let reading = |id: &str, unconfirmed| {
        let mut core = idle_core_status();
        core.conversation = Some(id.to_string());
        ClosingReading {
            status: DirectStatus {
                link: Link::Connected,
                core: Some(core),
                refused_before: false,
            },
            unconfirmed,
        }
    };
    assert!(claude_can_resume_at_close(
        &reading("selected", false),
        "selected"
    ));
    assert!(!claude_can_resume_at_close(
        &reading("changed", false),
        "selected"
    ));
    assert!(!claude_can_resume_at_close(
        &reading("selected", true),
        "selected"
    ));
    let gone = ClosingReading {
        status: DirectStatus {
            link: Link::Gone,
            core: None,
            refused_before: false,
        },
        unconfirmed: false,
    };
    assert!(claude_can_resume_at_close(&gone, "selected"));
}

/// A newer checkpoint can leave Restart unable to identify the run it
/// showed. When the host names another run, the refusal at close must
/// explain how to delete an Error row whose run check won't pass.
#[farhelm_testtrace::test]
fn a_restart_refused_over_another_runs_host_explains_how_to_delete() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::{Link, Stopped};
    use crate::service::core::direct_agents::{restart_close_refusal, restart_may_close};
    use farhelm_proto::FailedRun;

    let run = |id: u8| Some(FailedRun::Id([id; 16]));
    let mut shown = idle_core_status();
    shown.run_id = run(1);
    for (found, needs_warning) in [(run(1), false), (run(2), true)] {
        // What a runtime is left with once it dropped its run: no core, and
        // that core's final status.
        let runtime = DirectAgentHandle::reporting(DirectStatus {
            link: Link::Unavailable {
                retry_refusal: None,
                reason: "a newer checkpoint".to_string(),
                stopped: Some(Stopped::NewerCheckpoint),
                run_id: found,
            },
            core: Some(shown.clone()),
            refused_before: false,
        });
        let reading = runtime
            .close_if(|reading| restart_may_close(reading, true))
            .expect_err("nobody can tell whether that host's agent runs");
        let refused = restart_close_refusal(&reading, runtime.socket(), true);
        assert_eq!(refused.kind, ErrorKind::Conflict);
        super::host_terminals::assert_delete_advice(&refused.message, needs_warning);
    }
}

/// Why: R-BQ832 refuses a Restart while the runtime cannot tell whether its
/// agent runs (connecting, reconnecting, done retrying), with or without
/// consent, since stopping an agent Farhelm cannot see may stop work it
/// never saw start or a host a newer Farhelm now owns. A connection lost
/// during the Restart's own waits leaves the runtime's caught-up core
/// installed, so a check of the transcript alone let such a Restart go on
/// to stop the agent. The check made as the runtime closes must catch it.
///
/// Specified: an idle, caught-up session whose earlier launch record names
/// a first stage that still runs; while the settle waits on that first
/// stage, the agent socket directory is made unsafe and a second connection
/// takes the host over, so the runtime loses its connection and cannot get
/// it back, with its core still installed. The Restart,
/// with consent to stop a working agent, then fails as a `Conflict` naming
/// the cause the check at the close finds (the unsafe socket folder, which
/// the settle never saw); the runtime is the one published before and not
/// closed; a viewer attached before the Restart is still attached, and its
/// input reaches the runtime, which refuses it as not connected; nothing was
/// swept and no generation was claimed. Once the directory is private
/// again, the same runtime reconnects.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_refuses_a_runtime_that_lost_its_host_while_it_settled_even_with_consent() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::launch;
    use std::os::unix::fs::PermissionsExt;

    let state = StateDir::new();
    let agents = crate::hosts::agents_dir(state.path());
    let (starter, first_stage, _first_stage_ends) = waiting_starter();
    let runtime_slot: Arc<std::sync::OnceLock<(DirectAgentHandle, PathBuf)>> = Arc::default();
    // What the runtime looked like once its connection was gone: its link,
    // and whether a core was still installed.
    let lost: Arc<std::sync::Mutex<Option<(Link, bool)>>> = Arc::default();
    let faults = FaultHooks {
        launch_starter_waiting: Some(Arc::new({
            let runtime_slot = Arc::clone(&runtime_slot);
            let lost = Arc::clone(&lost);
            let first_stage = Arc::clone(&first_stage);
            let agents = agents.clone();
            move || {
                if let Some((runtime, socket)) = runtime_slot.get() {
                    // An unsafe socket directory keeps the runtime from
                    // connecting again (R-9K9QQ), so the loss lasts until the
                    // test undoes it rather than one reconnect backoff.
                    std::fs::set_permissions(&agents, std::fs::Permissions::from_mode(0o755))
                        .expect("make the agent socket directory unsafe");
                    // The seam runs inside the settle's async wait, so the
                    // takeover and the wait for the loss are made off the async
                    // context.
                    let mut status = runtime.subscribe_status();
                    let handle = tokio::runtime::Handle::current();
                    let seen = tokio::task::block_in_place(|| {
                        handle.block_on(async {
                            // A second connection takes the host over (R-K6QFQ),
                            // which ends the runtime's own; it is dropped once the
                            // runtime has noticed.
                            let taken = crate::hosts::agent_client::AgentConnection::connect_with(
                                socket,
                                crate::hosts::ClientDeadlines::default(),
                            )
                            .await
                            .expect("take the host over");
                            let seen = tokio::time::timeout(
                                WAIT,
                                status.wait_for(|status| status.link != Link::Connected),
                            )
                            .await
                            .map(|status| status.map(|status| status.link.clone()));
                            drop(taken);
                            seen
                        })
                    });
                    let link = match seen {
                        Ok(Ok(link)) => link,
                        _ => Link::Connected,
                    };
                    *lost.lock().unwrap() = Some((link, runtime.status().core.is_some()));
                }
                super::host_terminals::end_child(&first_stage);
            }
        })),
        ..FaultHooks::default()
    };
    let stored =
        stored_direct_session_with(&state, SH_AGENT, launch(None), Some("s1"), faults).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the session to open").await;
    let mut viewer = attached_viewer(&stored.sup, &stored.id).await;
    let record = write_waiting_launch_record(&state, &stored.id, 0, starter);
    let _ = runtime_slot.set((runtime.clone(), stored.socket.clone()));

    let error = stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect_err("a runtime that lost its host is not restarted, even with consent");
    let (link, core_installed) = lost
        .lock()
        .unwrap()
        .clone()
        .expect("premise: the settle waited on the first stage");
    assert!(
        matches!(link, Link::Unavailable { .. } | Link::Connecting),
        "premise: the runtime lost its connection during the settle: {link:?}"
    );
    assert!(
        core_installed,
        "premise: its caught-up core stayed installed"
    );
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::Conflict, "{}", refused.message);
    assert!(
        refused.message.contains("socket folder is unsafe"),
        "the refusal is the check at the close, naming its cause: {}",
        refused.message
    );
    assert_eq!(
        published_runtime(&stored.sup, &stored.id).await,
        runtime,
        "the runtime Restart found is still published"
    );
    assert!(!runtime.is_closed(), "and it was never closed");
    assert_still_attached(&mut viewer, "isn't connected right now").await;
    drop(viewer);
    assert!(!any_kill(&stored.scope_ops), "nothing was swept");
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 1, "no launch generation was claimed");
    assert!(
        record.exists(),
        "the settled record is kept for the next attempt"
    );

    std::fs::set_permissions(&agents, std::fs::Permissions::from_mode(0o700))
        .expect("make the agent socket directory private again");
    until_caught_up(&runtime, "the same runtime to reconnect").await;

    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the session's host");
}

/// Why: Restart's last consent check is only sound if nothing can reach the
/// agent once the runtime is closed: a prompt taken after the close would
/// never be sent (the runtime's task ends at its next turn) and would be
/// lost without a word. A closed runtime must refuse input, so the sender
/// learns it was not sent.
///
/// Specified: once a session's runtime is closed, a prompt sent to it is
/// refused with an error saying the runtime has closed.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_closed_runtime_refuses_input() {
    let (_state, _sup, handle, _host) = direct_fixture().await;
    handle.close();
    let refused = handle
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "late".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect_err("a closed runtime takes no input");
    assert!(refused.contains("has closed"), "{refused}");
}

/// Why: Delete closes a direct agent's runtime before it ends the session's
/// agent hosts, and a teardown that fails after that must put a runtime
/// back, or the session stays listed with a runtime that serves no viewer
/// and reads no status. The runtime's task publishes `Closed` only once it
/// wakes, so a decision read from the published link right after the close
/// could still see `Connected` and skip the reopen.
///
/// Specified: a closed runtime whose link still says `Connected` (a handle
/// with no task, so the link can never change) is reopened: a different
/// handle that is not closed is published.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_delete_reopens_a_runtime_it_closed_before_its_link_says_so() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::Link;
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connected,
        core: None,
        refused_before: false,
    });
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.snapshot.kind = AgentKind::AntigravityAcp;
    entry.info.agent_kind = AgentKind::AntigravityAcp;
    entry.direct = Some(handle.clone());
    let entry = Arc::new(entry);
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::clone(&entry));

    handle.close();
    assert!(handle.is_closed(), "close() marks the handle at once");
    assert_eq!(
        handle.status().link,
        Link::Connected,
        "premise: the link still says connected"
    );
    sup.reopen_closed_direct_runtime(&entry).await;
    let reopened = sup.sessions.lock().await["s1"]
        .direct
        .clone()
        .expect("a runtime is published again");
    assert_ne!(reopened, handle, "a different handle is published");
    assert!(
        !reopened.is_closed(),
        "the published runtime is a fresh one"
    );
    reopened.close();
}

/// Why: a host refused for good may still run an agent, so its session lists
/// as an authoritative Unknown even when its record holds an exit. The
/// Delete that works there closes the runtime, and one that then fails used
/// to reopen it without the refusal: the recorded exit showed again, for as
/// long as the host hung, and an Uninstall counted the session as ended
/// (R-N0Z5E).
///
/// Specified, for a session recorded as Exited: a runtime closed after it
/// refused its host for good, and reopened, lists as an authoritative Unknown
/// while the host does not answer, and so does one reopened a second time.
/// Once the host is found gone, the recorded exit shows.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_delete_keeps_a_refused_host_s_session_unknown() {
    use crate::direct_agent::runtime::tests::{config_at, until};
    use crate::direct_agent::runtime::{KnownRun, Link};
    use crate::service::status::entry_info;
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let agents = crate::hosts::ensure_agents_dir(state.path()).expect("the agent socket directory");
    let socket = crate::hosts::HostName::random()
        .expect("a socket name")
        .socket_in(&agents);
    // The kernel accepts connections for it and nothing ever answers, as with
    // a host that hangs.
    let hung = std::os::unix::net::UnixListener::bind(&socket).expect("bind the hung host");
    let refused = DirectAgentHandle::start(config_at(
        socket,
        KnownRun {
            refused: true,
            ..KnownRun::default()
        },
    ));
    let exited = LastOutcome::Exited {
        exit_code: Some(0),
        annotation: None,
    };
    let mut entry = entry_with(None, exited);
    entry.snapshot.kind = AgentKind::AntigravityAcp;
    entry.info.agent_kind = AgentKind::AntigravityAcp;
    entry.direct = Some(refused);
    let mut entry = Arc::new(entry);
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::clone(&entry));

    for reopening in ["first", "second"] {
        entry.direct.as_ref().expect("a runtime").close();
        sup.reopen_closed_direct_runtime(&entry).await;
        entry = Arc::clone(&sup.sessions.lock().await["s1"]);
        assert!(
            !entry.direct.as_ref().expect("a runtime").is_closed(),
            "premise: the {reopening} reopening published a fresh runtime"
        );
        let shown = entry_info(&entry);
        assert_eq!(shown.status, SessionStatus::Unknown, "{reopening}");
        assert!(shown.unknown_authoritative, "{reopening}");
    }

    drop(hung);
    let reopened = entry.direct.clone().expect("a runtime");
    until(&reopened, "the host to be found gone", |status| {
        status.link == Link::Gone
    })
    .await;
    let shown = entry_info(&entry);
    assert!(
        matches!(shown.status, SessionStatus::Exited { exit_code: Some(0) }),
        "{:?}",
        shown.status
    );
    assert!(!shown.unknown_authoritative);
    reopened.close();
}

/// Why: a supervisor that has just started has read nobody's host. An
/// exited session whose old process hangs listed as Exited all the same, and
/// an Uninstall passed over it (R-N0Z5E). The other half is the user who
/// marked that session for a Restart: told that "the session changed", they
/// had nothing to act on (R-0GZCQ).
///
/// Specified, for a session the user stopped, with a runtime as a reload
/// starts it, in front of a socket that never answers: it lists as a
/// provisional Unknown with its stop annotation, and a marked Restart is
/// refused with the reason an unmarked one gives, that the host cannot be
/// read. Once the socket is gone the session lists as Exited.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_exited_session_in_front_of_a_hung_host_is_not_called_ended() {
    use crate::direct_agent::runtime::tests::{config_at, until};
    use crate::direct_agent::runtime::{KnownRun, Link};
    use crate::service::status::entry_info;
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    let agents = crate::hosts::ensure_agents_dir(state.path()).expect("the agent socket directory");
    let socket = crate::hosts::HostName::random()
        .expect("a socket name")
        .socket_in(&agents);
    // Accepted by the kernel and never answered, as with a host that hangs.
    let hung = std::os::unix::net::UnixListener::bind(&socket).expect("bind the hung host");
    let runtime = DirectAgentHandle::start(config_at(socket, KnownRun::default()));
    let stopped = LastOutcome::Exited {
        exit_code: Some(0),
        annotation: Some("stopped by user".to_string()),
    };
    let mut row = direct_row("s1", 0);
    row.outcome = stopped.clone();
    row.captured_conversation = Some("c-1".to_string());
    let launch = row.launch.clone();
    sup.store
        .insert_session(row, None)
        .await
        .expect("insert the session's row");
    let mut entry = entry_with(None, stopped);
    entry.info.id = "s1".to_string();
    entry.info.agent_kind = AgentKind::AntigravityAcp;
    entry.info.launch = launch.clone();
    entry.snapshot = crate::agent_kind::IntegrationSnapshot::of(&launch);
    entry.direct = Some(runtime.clone());
    let entry = Arc::new(entry);
    sup.sessions
        .lock()
        .await
        .insert("s1".to_string(), Arc::clone(&entry));

    let shown = entry_info(&entry);
    assert_eq!(shown.status, SessionStatus::Unknown);
    assert!(shown.has_provisional_unknown_status());
    assert_eq!(shown.annotation.as_deref(), Some("stopped by user"));

    let refused = super::host_terminals::control_reply(
        &sup,
        ControlMsg::RestartSession {
            expected_agent_instance: None,
            req_id: 1,
            session_id: "s1".into(),
            bulk: true,
            stop_if_running: false,
            with: None,
            named_start: None,
            goal_consent: None,
            extra_instructions: None,
            expected_launch: None,
            setup_persistent_hooks: Default::default(),
        },
    )
    .await;
    assert!(
        matches!(&refused, ControlMsg::Error { message, .. }
            if message.contains("agent process cannot be checked right now, so this session was not restarted")),
        "{refused:?}"
    );

    drop(hung);
    until(&runtime, "the host to be found gone", |status| {
        status.link == Link::Gone
    })
    .await;
    let shown = entry_info(&entry);
    assert_eq!(shown.status, SessionStatus::Exited { exit_code: Some(0) });
    assert_eq!(shown.annotation.as_deref(), Some("stopped by user"));
    runtime.close();
}

/// Refuse the removal of any session's row in `state`'s database, and so
/// fail a Delete at its last step, once it has ended the session's hosts.
#[cfg(target_os = "linux")]
fn refuse_row_removal(state: &StateDir) -> rusqlite::Connection {
    let db = rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
    db.execute_batch(
        "CREATE TRIGGER refuse_delete BEFORE DELETE ON sessions
         BEGIN SELECT RAISE(ABORT, 'refused row removal'); END;",
    )
    .unwrap();
    db
}

/// Delete session `stored` so that its agent host ends and the Delete then
/// fails, and return the runtime put back in place of `runtime`, once it has
/// read its host as gone.
///
/// The host is suspended first, so `runtime` never sees the agent that the
/// Delete stops end, and still holds what the user last did when it is
/// closed: the case where only the closed runtime knew it.
#[cfg(target_os = "linux")]
async fn lose_the_host_to_a_failed_delete(
    state: &StateDir,
    stored: &StoredDirect,
    runtime: &DirectAgentHandle,
) -> DirectAgentHandle {
    use crate::direct_agent::runtime::Link;
    write_agent_launch_record(state, &stored.id, 1, &stored.socket);
    let adopted = runtime.adopted_process().expect("premise: an adopted host");
    let _stopped = HeldStopped::stop(adopted.pid).await;
    let db = refuse_row_removal(state);
    let refused = delete_reply(
        &stored.sup,
        &stored.id,
        farhelm_proto::DeleteGuard::Unconditional,
    )
    .await;
    assert!(
        matches!(&refused, ControlMsg::Error { message, .. }
            if message.contains("refused row removal")),
        "premise: the Delete fails at its last step: {refused:?}"
    );
    db.execute_batch("DROP TRIGGER refuse_delete").unwrap();
    let reopened = published_runtime(&stored.sup, &stored.id).await;
    assert_ne!(
        &reopened, runtime,
        "premise: a fresh runtime took its place"
    );
    until(&reopened, "the ended host to read as gone", |status| {
        status.link == Link::Gone
    })
    .await;
    assert!(
        reopened.status().core.is_none(),
        "premise: the fresh runtime never adopted the host"
    );
    reopened
}

/// Why: a Delete that fails after ending the agent's host puts a fresh
/// runtime on a host that is gone, which therefore learns nothing about the
/// run. The model the user had just picked and the prompt still waiting for
/// the agent were then forgotten: the next Restart went back to the launch's
/// model and never said that the prompt was not sent (R-K32D7, R-ACCKR,
/// R-BQ832).
///
/// Specified: an agent accepts a switch to "pro" that nothing has saved, and
/// a `/clear` it leaves unanswered holds a prompt. A Delete then ends the
/// host and fails. A plain Restart saves the choice for the new run, whose
/// transcript opens with a warning naming the prompt.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_after_a_failed_delete_ended_the_host_keeps_what_the_user_last_did() {
    let state = StateDir::new();
    let agent = with_models(&clear_gated_agent(&state.path().join("never-opened")));
    let stored = stored_direct_session_shaped(
        &state,
        &agent,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        true,
        Some(RestartPrograms::running(&state, &agent_offering_models())),
        || {},
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the session to open").await;
    switch_before_restart(&stored.sup, &stored.id, &runtime).await;
    let accepted = runtime.settled_config_overrides();
    runtime
        .input(DirectAgentInput::NewConversation)
        .expect("begin the clear");
    runtime
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "still held".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("send a prompt during the clear");
    assert_eq!(queued_texts(&runtime), ["still held"]);

    let reopened = lose_the_host_to_a_failed_delete(&state, &stored, &runtime).await;
    assert_eq!(
        stored.sup.saved_direct_config_for_test(&stored.id),
        None,
        "premise: the failed Delete saved no choice"
    );
    assert_eq!(reopened.settled_config_overrides(), accepted);

    stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect("a session whose host is gone restarts");
    let saved = stored.sup.saved_direct_config_for_test(&stored.id);
    assert_eq!(
        saved.as_ref().and_then(|pair| pair.model.as_deref()),
        Some("pro")
    );
    let restarted = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&restarted, "the restarted session to open").await;
    let transcript = transcript_of(&restarted.attach().expect("attach").0);
    assert!(
        matches!(
            transcript.first(),
            Some(DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                ..
            })
        ),
        "nothing of the ended run comes before the warning: {transcript:?}"
    );
    let warnings: Vec<_> = transcript
        .into_iter()
        .filter_map(|event| match event {
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                text,
            } => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("still held"), "{warnings:?}");
    let (_, list) = restarted.carried_run().prompts.unwrap();
    assert_eq!(list.0[0].text.as_deref(), Some("still held"));

    restarted.close();
    stored
        .sup
        .end_agent_host(restarted.socket(), &stored.id)
        .await
        .expect("end the new host");
}

/// Why: a session whose agent can continue no conversation is not offered
/// Restart, since the Restart would only be refused (R-3XDE5). A Delete that
/// failed after ending the host put a runtime back that no longer knew it,
/// and the session offered Restart again.
///
/// Specified: a session captured as `c-1` whose agent can continue nothing
/// offers no Restart, and still offers none after a Delete ended its host
/// and failed.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_delete_that_ended_the_host_still_withdraws_restart() {
    use crate::direct_agent::driver::DriverPhase;
    let state = StateDir::new();
    let stored = stored_direct_session_running(
        &state,
        AGENT_CONTINUING_NOTHING,
        restart_of_c1(),
        Some("c-1"),
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the run to fail", |status| {
        (status.core.as_ref()).is_some_and(|core| matches!(core.phase, DriverPhase::Failed(_)))
    })
    .await;
    let offer = async || {
        let entry = stored.sup.sessions.lock().await[&stored.id].clone();
        crate::service::status::session_restart_offer(&entry)
    };
    assert_eq!(offer().await, RestartOffer::NotCaptured, "premise");

    lose_the_host_to_a_failed_delete(&state, &stored, &runtime).await;
    assert_eq!(offer().await, RestartOffer::NotCaptured);
}

/// Why: a Delete that may stop the agent ends a host that no longer answers
/// by signalling the process its runtime adopted (R-FYA95). After a Delete
/// failed and put a fresh runtime on that host, the runtime had adopted
/// nothing and could not, so every further Delete kept the session and the
/// host ran on.
///
/// Specified: a no-tabs Delete can't confirm the agent's host ended and
/// fails, and the host stops answering at that moment. The runtime put back
/// knows the host's process without having adopted it, and a second no-tabs
/// Delete ends that process and the session.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_delete_after_a_failed_one_ends_a_host_that_stopped_answering() {
    use crate::hosts::HostProcess;
    use farhelm_proto::DeleteGuard;

    let state = StateDir::new();
    // The host to suspend, taken by the first shutdown, and then its hold.
    let to_stop: Arc<std::sync::Mutex<Option<HostProcess>>> = Arc::default();
    let held: Arc<std::sync::Mutex<Option<HeldStopped>>> = Arc::default();
    let faults = FaultHooks {
        agent_host_shutdown_fault: Some(Arc::new({
            let (to_stop, held) = (Arc::clone(&to_stop), Arc::clone(&held));
            move || {
                let Some(host) = to_stop.lock().unwrap().take() else {
                    return Ok(());
                };
                let stopping = HeldStopped::stop_now(host.pid);
                // The Delete puts the fresh runtime on this host as soon as
                // this returns, so the host has to be stopped by then.
                tokio::task::block_in_place(|| {
                    tokio::runtime::Handle::current().block_on(stopping.until_stopped());
                });
                *held.lock().unwrap() = Some(stopping);
                Err("injected: the host did not end".to_string())
            }
        })),
        ..FaultHooks::default()
    };
    let stored =
        stored_direct_session_with(&state, SH_AGENT, launch(None), Some("s1"), faults).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the session to open").await;
    write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
    let adopted = runtime.adopted_process().expect("premise: an adopted host");
    *to_stop.lock().unwrap() = Some(adopted);

    let refused = delete_reply(&stored.sup, &stored.id, DeleteGuard::NoTabs).await;
    assert!(
        matches!(&refused, ControlMsg::Error { message, .. }
            if message.contains("injected: the host did not end")),
        "premise: the first Delete fails: {refused:?}"
    );
    assert!(held.lock().unwrap().is_some(), "premise: the host hangs");
    let reopened = published_runtime(&stored.sup, &stored.id).await;
    assert_ne!(reopened, runtime);
    assert!(
        reopened.status().core.is_none(),
        "premise: the fresh runtime did not adopt the host"
    );
    assert_eq!(reopened.adopted_process(), Some(adopted));

    let deleted = delete_reply(&stored.sup, &stored.id, DeleteGuard::NoTabs).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert_ne!(
        HostProcess::current(adopted.pid),
        Some(adopted),
        "the host's process ended"
    );
}

/// Why: a runtime reopened on a live host answers with the choice the closed
/// one had until it adopts the host. From then on only the restored run
/// knows what the agent accepted, and an answer still taken from the closed
/// runtime would hide a newer choice (R-K32D7).
///
/// Specified: with the host suspended, a runtime reopened in place of one
/// whose agent accepted "pro" offers that choice before it holds any run.
/// Once the host runs again and is adopted, a further choice shows, at its
/// own later position.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_reopened_runtime_offers_the_closed_ones_choice_until_it_adopts_the_host() {
    let state = StateDir::new();
    let stored =
        stored_direct_session_running(&state, &agent_offering_models(), launch(None), Some("s1"))
            .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the session to open").await;
    select_pro(&runtime).await;
    let accepted = runtime.settled_config_overrides();
    let adopted = runtime.adopted_process().expect("premise: an adopted host");

    let stopped = HeldStopped::stop(adopted.pid).await;
    runtime.close();
    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    stored.sup.reopen_closed_direct_runtime(&entry).await;
    let reopened = published_runtime(&stored.sup, &stored.id).await;
    assert_ne!(reopened, runtime);
    assert_eq!(reopened.settled_config_overrides(), accepted);
    assert!(
        reopened.status().core.is_none(),
        "premise: it offered the choice before adopting the host"
    );

    drop(stopped);
    until_caught_up(&reopened, "the host to be adopted again").await;
    select_pro(&reopened).await;
    assert!(
        reopened.settled_config_overrides().unwrap().accepted_at > accepted.unwrap().accepted_at,
        "the restored run's own choice shows"
    );

    reopened.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the host");
}

/// Why: the ticker commits a direct agent's reported conversation once per
/// value per runtime, so a refused value warns once rather than on every
/// tick. A store error is different: it is usually transient, and keeping
/// the value as tried would leave the session's Restart offer "not
/// captured" for the rest of the run.
///
/// Specified: a value is a first attempt once and not again; a different
/// value is a first attempt; after the attempt is forgotten (what a store
/// failure does), the same value is a first attempt again.
#[farhelm_testtrace::test]
fn a_commit_attempt_lost_to_the_store_is_tried_again() {
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::runtime::Link;
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Connecting,
        core: None,
        refused_before: false,
    });
    assert!(handle.first_commit_attempt("c1"));
    assert!(!handle.first_commit_attempt("c1"), "tried once per value");
    assert!(handle.first_commit_attempt("c2"), "a new value is tried");
    handle.forget_commit_attempt();
    assert!(
        handle.first_commit_attempt("c2"),
        "a forgotten attempt is tried again"
    );
}

/// An agent that advertises no way to continue a conversation, so a run
/// asked to continue one fails.
#[cfg(target_os = "linux")]
const AGENT_CONTINUING_NOTHING: &str = r#"
while IFS= read -r line; do
  case "$line" in
    *'"method":"initialize"'*) printf '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"agentCapabilities":{}}}\n' ;;
  esac
done
"#;

/// A Restart's initial checkpoint for an Antigravity (Farhelm) agent: continue
/// conversation `c-1`, carrying nothing.
#[cfg(target_os = "linux")]
fn restart_of_c1() -> Vec<u8> {
    crate::direct_agent::initial_checkpoint(
        farhelm_proto::AgentKind::AntigravityAcp,
        None,
        crate::direct_agent::driver::LaunchPlan {
            exact_config_overrides: false,
            guarded_reviewer: None,
            cwd: "/tmp".to_string(),
            conversation: Some("c-1".to_string()),
            model: None,
            effort: None,
            guarded: false,
            synthetic_prompt: false,
            initial_prompt: None,
            system_prompt_append: None,
            restart: true,
        },
        Vec::new(),
        crate::direct_agent::TEST_RUN_TAG,
    )
    .expect("direct")
}

/// Why: Restart is offered only for a conversation Farhelm can resume
/// (R-3XDE5), and a Restart known to fail is withdrawn rather than left
/// offered (R-816JY's missing file). An agent that answers its handshake
/// advertising neither `session/resume` nor `session/load` (a Restart with
/// a launch whose agent cannot continue, say) makes a Restart of that
/// launch fail for good, so the listing must stop offering it; an agent
/// that advertises load but fails it may succeed on another try, so its
/// offer must stay. Either way the capture itself must survive, in the
/// store and in memory, and the commit must not erase it: it is the only
/// record of the conversation, which a Restart with a launch that can
/// continue resumes (R-2S4A6, `CONTRACT.md` R-A6JEC).
///
/// Specified: a reloaded session captured as `c-1` (the premise, checked
/// in its row and in memory) whose Restart run fails because its agent
/// advertises neither keeps `c-1` in both after a commit, and lists a
/// Restart offer of NotCaptured; one whose agent advertises load and fails
/// it keeps `c-1` in both and lists Resume. A bulk Replace from the Error
/// row, with consent to stop that agent, can proceed only in the first
/// case. Checking the stored capture alone would refuse both.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_agent_that_can_continue_nothing_withdraws_restart_and_keeps_the_capture() {
    use crate::direct_agent::driver::DriverPhase;
    const LOAD_FAILS: &str = r#"
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}}\n' "$id" ;;
    *'"method":"session/load"'*) printf '{"jsonrpc":"2.0","id":%s,"error":{"code":-32000,"message":"try later"}}\n' "$id" ;;
  esac
done
"#;
    for (script, offered) in [(AGENT_CONTINUING_NOTHING, false), (LOAD_FAILS, true)] {
        let state = StateDir::new();
        let stored =
            stored_direct_session_running(&state, script, restart_of_c1(), Some("c-1")).await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        until(&runtime, "the Restart's run to fail", |status| {
            status
                .core
                .as_ref()
                .is_some_and(|core| matches!(core.phase, DriverPhase::Failed(_)))
        })
        .await;
        let entry = stored.sup.sessions.lock().await[&stored.id].clone();
        let mirror = |entry: &SessionEntry| {
            entry
                .run
                .capture
                .lock()
                .unwrap()
                .committed_conversation()
                .map(str::to_owned)
        };
        let c1 = Some("c-1".to_string());
        let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
        assert_eq!(row.captured_conversation, c1, "the premise, in the row");
        assert_eq!(mirror(&entry), c1, "the premise, in memory");

        stored.sup.commit_direct_conversation(&entry).await;

        let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
        assert_eq!(row.captured_conversation, c1, "offered: {offered}");
        assert_eq!(mirror(&entry), c1, "offered: {offered}");
        assert_eq!(
            crate::service::status::session_restart_offer(&entry),
            if offered {
                RestartOffer::Resume
            } else {
                RestartOffer::NotCaptured
            }
        );

        {
            let _lifecycle = stored.sup.lifecycle_locks.claim(&stored.id).await;
            let info = crate::service::status::entry_info(&entry);
            assert!(matches!(info.status, SessionStatus::Error { .. }));
            let guard = Some(farhelm_proto::DeleteGuard::for_session(&info));
            let result = stored.sup.check_bulk_replace(&entry, guard).await;
            if offered {
                let refusal = result.expect_err("the captured conversation can resume");
                assert_eq!(refusal.kind, ErrorKind::Conflict);
                assert_eq!(
                    Some(refusal.message.as_str()),
                    info.bulk_replace_refusal(guard)
                );
            } else {
                result.expect("the agent cannot continue any conversation");
            }
        }
        runtime.close();
        stored
            .sup
            .end_agent_host(&stored.socket, &stored.id)
            .await
            .expect("end the host");
    }
}

/// Why: an agent that opens another conversation than the one asked for, or
/// speaks another version of its protocol, may do better after an update. The
/// recorded conversation must survive the failed start and Restart must go on
/// offering it, or the user loses the way back (R-3VMY2, R-K9YVJ). A start
/// that named a conversation has recorded none, and a typed ID is never a
/// capture (R-C7SQB), so it has no Restart to offer (R-S249S).
///
/// Specified: a session captured as `c-1` whose Restart run fails because the
/// agent answers its load with `c-2`, or its handshake with version 2, still
/// holds `c-1` in its row after a commit and lists Resume. A session without
/// a capture whose named start of `c-1` fails the first way still has none
/// after a commit and lists NotCaptured.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_refused_opening_keeps_the_capture_and_records_none() {
    use crate::direct_agent::driver::{DriverPhase, LaunchPlan};
    const OPENS_ANOTHER: &str = r#"
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}}\n' "$id" ;;
    *'"method":"session/load"'*) printf '{"jsonrpc":"2.0","id":%s,"result":{"sessionId":"c-2"}}\n' "$id" ;;
  esac
done
"#;
    const SPEAKS_ANOTHER: &str = r#"
while IFS= read -r line; do
  case "$line" in
    *'"method":"initialize"'*) printf '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":2,"agentCapabilities":{"loadSession":true}}}\n' ;;
  esac
done
"#;
    let named_start = crate::direct_agent::initial_checkpoint(
        farhelm_proto::AgentKind::AntigravityAcp,
        None,
        LaunchPlan {
            exact_config_overrides: false,
            guarded_reviewer: None,
            cwd: "/tmp".to_string(),
            conversation: Some("c-1".to_string()),
            model: None,
            effort: None,
            guarded: false,
            synthetic_prompt: false,
            initial_prompt: None,
            system_prompt_append: None,
            restart: false,
        },
        Vec::new(),
        crate::direct_agent::TEST_RUN_TAG,
    )
    .expect("direct");
    for (script, checkpoint, capture, why, offer) in [
        (
            OPENS_ANOTHER,
            restart_of_c1(),
            Some("c-1"),
            "opened conversation c-2 instead",
            RestartOffer::Resume,
        ),
        (
            SPEAKS_ANOTHER,
            restart_of_c1(),
            Some("c-1"),
            "protocol version 2",
            RestartOffer::Resume,
        ),
        (
            OPENS_ANOTHER,
            named_start,
            None,
            "opened conversation c-2 instead",
            RestartOffer::NotCaptured,
        ),
    ] {
        let state = StateDir::new();
        let stored = stored_direct_session_running(&state, script, checkpoint, capture).await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        until(&runtime, "the run to fail for its own reason", |status| {
            status.core.as_ref().is_some_and(
                |core| matches!(&core.phase, DriverPhase::Failed(detail) if detail.contains(why)),
            )
        })
        .await;
        let entry = stored.sup.sessions.lock().await[&stored.id].clone();
        stored.sup.commit_direct_conversation(&entry).await;
        let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
        assert_eq!(row.captured_conversation.as_deref(), capture, "{why}");
        assert_eq!(
            crate::service::status::session_restart_offer(&entry),
            offer,
            "{why}, captured {capture:?}"
        );
        runtime.close();
        stored
            .sup
            .end_agent_host(&stored.socket, &stored.id)
            .await
            .expect("end the host");
    }
}

/// Check that bulk Replace refused because the agent had named a conversation
/// the session never recorded, and says so with the way on, rather than that
/// it could not tell, which trying again would answer.
fn assert_refused_over_an_unsaved_conversation(refused: &crate::service::core::RequestError) {
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused
            .message
            .contains("has a conversation Farhelm hasn't saved")
            && refused.message.contains("the session's own Replace"),
        "{}",
        refused.message
    );
}

/// Why: bulk Replace deletes the session it replaces, so a conversation the
/// agent named just before its host went, which nothing recorded, must stop
/// it (R-M429Y). The check used to read no conversation once the host had gone.
///
/// Specified: an ended run whose last published status names a conversation
/// the store does not hold is refused; without one, the same run passes. A
/// run last recorded as running with no runtime to ask is refused too, unless
/// its launch provably has no host left.
#[farhelm_testtrace::test]
async fn bulk_replace_refuses_an_ended_run_whose_conversation_was_never_recorded() {
    use crate::direct_agent::{DirectStatus, runtime::Link};
    let (_state, sup, live, _host) = direct_fixture().await;
    let mut core = live.status().core.expect("a restored core");
    core.exit = Some(crate::direct_agent::checkpoint::ExitV1 {
        code: Some(0),
        signal: None,
    });
    let row = super::host_terminals::host_row("s1", Path::new("unused"));
    sup.store.insert_session(row, None).await.unwrap();
    for conversation in [Some("c-9".to_string()), None] {
        core.conversation = conversation.clone();
        let ended = DirectAgentHandle::reporting(DirectStatus {
            link: Link::Gone,
            core: Some(core.clone()),
            refused_before: false,
        });
        // As if the store had failed the commit: the row stays without it.
        ended.first_commit_attempt("c-9");
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.snapshot.kind = AgentKind::AntigravityAcp;
        entry.direct = Some(ended);
        let checked = sup.check_bulk_replace(&Arc::new(entry), None).await;
        assert_eq!(checked.is_err(), conversation.is_some(), "{checked:?}");
        if let Err(refused) = checked {
            assert_refused_over_an_unsaved_conversation(&refused);
        }
    }
    for no_host_left in [false, true] {
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.agent_kind = AgentKind::AntigravityAcp;
        entry.snapshot.kind = AgentKind::AntigravityAcp;
        entry.run.launch_boot_ended = no_host_left;
        assert!(entry.direct.is_none(), "the premise: no runtime");
        let checked = sup.check_bulk_replace(&Arc::new(entry), None).await;
        assert_eq!(checked.is_ok(), no_host_left, "{checked:?}");
    }
}

/// Why: a host can die while Farhelm is catching up with it, before it has
/// sent the output in which its agent named a conversation. Nothing of that
/// conversation is known, but that there was more to read is, so the session
/// cannot be verified, and a bulk Replace started it over (R-M429Y).
///
/// Specified: a session whose agent had named nothing in what was read, and
/// whose host died with output left to send, is refused, and the refusal
/// points to the session's own Replace, because trying again cannot help.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn bulk_replace_refuses_a_run_whose_output_was_never_all_read() {
    let (_state, sup, _live, _host) = direct_fixture().await;
    let row = super::host_terminals::host_row("s1", Path::new("unused"));
    sup.store.insert_session(row, None).await.unwrap();
    let runtime = crate::direct_agent::runtime::tests::nameless_run_lost_mid_read().await;
    assert_eq!(runtime.reading().conversation, None, "premise: none known");
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.snapshot.kind = AgentKind::AntigravityAcp;
    entry.direct = Some(runtime);
    let refused = sup
        .check_bulk_replace(&Arc::new(entry), None)
        .await
        .expect_err("a session nobody can verify");
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused
            .message
            .contains("before Farhelm had read all of its output")
            && refused.message.contains("the session's own Replace"),
        "{}",
        refused.message
    );
}

/// A chat with no known conversation can look replaceable even though
/// its host reported more output during a failed pin. Refuse the marked
/// replacement at admission and leave both the session and its row alone.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn bulk_replace_keeps_a_session_lost_during_pinning() {
    use crate::service::status::entry_info;
    use farhelm_proto::{BulkReplace, DeleteGuard};

    let state = StateDir::new();
    let sup = open_failed_start(&state).await;
    let runtime = crate::direct_agent::runtime::tests::nameless_run_lost_during_pin(None, 3).await;
    let row = confirmed_direct_row("s1", runtime.socket());
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.info.launch = row.launch.clone();
    entry.info.agent_kind = AgentKind::AntigravityAcp;
    entry.snapshot.kind = entry.info.agent_kind;
    entry.direct = Some(runtime);
    let entry = Arc::new(entry);
    sup.store.insert_session(row, None).await.unwrap();
    sup.sessions
        .lock()
        .await
        .insert("s1".into(), Arc::clone(&entry));

    let shown = entry_info(&entry);
    let guard = DeleteGuard::for_session(&shown);
    assert_eq!(
        shown.bulk_replace_refusal(Some(guard)),
        None,
        "premise: offered"
    );
    let failure = sup
        .check_create_launch(Some(super::super::ReplaceSource::Bulk(BulkReplace {
            session_id: "s1".into(),
            guard,
        })))
        .await
        .expect_err("the missing output could have named a conversation");
    let refused = failure.downcast_ref::<RequestError>().unwrap();
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused
            .message
            .contains("before Farhelm had read all of its output")
            && refused.message.contains("the session's own Replace"),
        "{}",
        refused.message
    );
    assert!(Arc::ptr_eq(&sup.sessions.lock().await["s1"], &entry));
    assert!(sup.store.session("s1").await.unwrap().is_some());
}

/// Fail even the decision-time capture a Restart makes. The agent can
/// then name a conversation the session's row does not have.
#[cfg(target_os = "linux")]
fn refuse_captures(state: &StateDir) {
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER refuse_capture
             BEFORE UPDATE OF captured_conversation ON sessions
             WHEN NEW.captured_conversation IS NOT NULL
             BEGIN SELECT RAISE(ABORT, 'injected capture failure'); END;",
        )
        .unwrap();
}

/// Let a later tick or the next launch record its conversation again.
#[cfg(target_os = "linux")]
fn allow_captures(state: &StateDir) {
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch("DROP TRIGGER refuse_capture")
        .unwrap();
}

/// Why: a Delete that ends the agent's host and then fails puts a fresh
/// runtime in place that never reads that host. The conversation the agent
/// had named was then known to nobody, and a bulk Replace started the
/// session over (R-M429Y).
///
/// Specified: an agent names a conversation that the store refuses to
/// record, and a Delete then ends its host and fails. The reopened session
/// is refused with the words for an unsaved conversation, though its runtime
/// publishes no run and the store still holds none. The same session of an
/// agent that can continue no conversation, and so names none, passes.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn bulk_replace_refuses_an_unsaved_conversation_after_a_failed_delete() {
    use crate::direct_agent::driver::DriverPhase;
    let nameless = SH_AGENT.replace(r#""loadSession":true"#, "");
    assert_ne!(nameless, SH_AGENT, "premise: the capability was removed");
    for (agent, named) in [(SH_AGENT, Some("s1")), (nameless.as_str(), None)] {
        let state = StateDir::new();
        let stored = stored_direct_session_shaped(
            &state,
            agent,
            launch(None),
            None,
            FaultHooks::default(),
            true,
            None,
            || refuse_captures(&state),
        )
        .await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        // Not `until_caught_up`: it waits for a conversation, which one of
        // the two agents never names.
        until(&runtime, "the session to open", |status| {
            (status.core.as_ref()).is_some_and(|core| {
                core.phase == DriverPhase::Ready && core.conversation.as_deref() == named
            })
        })
        .await;
        assert_eq!(
            runtime.reading().conversation.as_deref(),
            named,
            "premise: what the agent named"
        );

        let reopened = lose_the_host_to_a_failed_delete(&state, &stored, &runtime).await;
        let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
        assert_eq!(row.captured_conversation, None, "premise: never recorded");
        assert_eq!(reopened.status().core, None, "premise: nothing published");

        let entry = Arc::clone(&stored.sup.sessions.lock().await[&stored.id]);
        let checked = stored.sup.check_bulk_replace(&entry, None).await;
        assert_eq!(checked.is_err(), named.is_some(), "{checked:?}");
        if let Err(refused) = checked {
            assert_refused_over_an_unsaved_conversation(&refused);
        }
    }
}

/// Why: a session can list as Error for a launch failure recorded while its
/// run is still going: Stop recorded it before the runtime read the agent's
/// exit, or a restarted supervisor has output left to take in. Error counts
/// as ended, so a bulk Replace deleted such a session although its agent
/// could still name a conversation nobody had recorded (R-M429Y).
///
/// Specified: with a launch error recorded beside a run still opening its
/// conversation, a check is refused as unverifiable, both before creation
/// with the guard drawn from that row and at teardown with none. Once that
/// run's exit was read, the row passes both. A run that failed itself passes
/// both while its process still runs, with the guard naming it, since a
/// failed run can name no conversation any more (R-N0Z5E).
#[farhelm_testtrace::test]
async fn bulk_replace_refuses_a_launch_error_beside_a_run_still_going() {
    use crate::direct_agent::checkpoint::ExitV1;
    use crate::direct_agent::driver::DriverPhase;
    use crate::direct_agent::{DirectStatus, runtime::Link};
    use farhelm_proto::{DeleteGuard, FailedRun};

    let (_state, sup, live, _host) = direct_fixture().await;
    let mut starting = live.status().core.expect("a restored core");
    let run = FailedRun::Id([7; 16]);
    starting.run_id = Some(run);
    starting.phase = DriverPhase::Starting;
    starting.conversation = None;
    let mut exited = starting.clone();
    exited.exit = Some(ExitV1 {
        code: Some(1),
        signal: None,
    });
    let mut failed = starting.clone();
    failed.error = Some("the agent refused its session".to_string());

    let row = super::host_terminals::host_row("s1", Path::new("unused"));
    sup.store.insert_session(row, None).await.unwrap();
    let names_run = DeleteGuard::FailedRun {
        run,
        refuse_if_tabs_open: true,
    };
    for (what, core, drawn, passes) in [
        ("still starting", starting, names_run, false),
        ("exited", exited, DeleteGuard::NothingAlive, true),
        ("failed itself", failed, names_run, true),
    ] {
        let mut entry = entry_with(
            None,
            LastOutcome::Error {
                detail: "the launch never started".to_string(),
            },
        );
        entry.info.agent_kind = AgentKind::AntigravityAcp;
        entry.snapshot.kind = AgentKind::AntigravityAcp;
        entry.direct = Some(DirectAgentHandle::reporting(DirectStatus {
            link: Link::Connected,
            core: Some(core),
            refused_before: false,
        }));
        let entry = Arc::new(entry);
        let info = crate::service::status::entry_info(&entry);
        assert!(
            matches!(info.status, SessionStatus::Error { .. }) && info.bulk_startable(),
            "premise: {what} lists as ended: {:?}",
            info.status
        );
        let guard = DeleteGuard::for_session(&info);
        assert_eq!(guard, drawn, "premise: what {what}'s row consents to");
        for guard in [Some(guard), None] {
            let checked = sup.check_bulk_replace(&entry, guard).await;
            if passes {
                checked.unwrap_or_else(|refused| panic!("{what}, {guard:?}: {refused:?}"));
                continue;
            }
            let refused = checked.expect_err("its agent can still name a conversation");
            assert_eq!(refused.kind, ErrorKind::Conflict);
            assert!(
                refused.message.contains("couldn't verify whether"),
                "{what}, {guard:?}: {}",
                refused.message
            );
        }
    }
}

/// Why: while a direct agent's run can continue no conversation, every
/// Restart of its launch is refused (`direct_agent` `CONTRACT.md`,
/// R-A6JEC), and the refusal is one of the two places the user reads the
/// conversation's ID, which the app's Restart with then asks for
/// (R-0B625). A refusal that dropped the ID, or offered Restart with for a
/// session that kept no conversation, would send the user nowhere.
///
/// Specified: with a kept capture the refusal says the session cannot be
/// restarted with its current launch, names the conversation, and gives
/// Restart with a launch that can continue and Replace as the ways out;
/// with none it gives Replace alone.
#[farhelm_testtrace::test]
fn the_continues_none_refusal_names_the_kept_conversation() {
    use crate::service::core::direct_agents::continues_none_refusal;
    let kept = continues_none_refusal(Some("c-1"));
    assert!(
        kept.starts_with("This session cannot be restarted with its current launch")
            && kept.contains("In the app, use Restart with… to enter conversation ID c-1")
            && kept.contains("choose a launch that can continue it")
            && kept.ends_with("use Replace in the app."),
        "{kept}"
    );
    let none = continues_none_refusal(None);
    assert!(
        !none.contains("Restart with") && none.ends_with("use Replace in the app."),
        "{none}"
    );
}

// ---- Recovering an unconfirmed launch --------------------------------------------

/// Write session `id`'s launch record for launch `generation`, naming the
/// agent host socket `socket`, with a first stage that is long gone (this
/// process's pid under a start identity it never had), as a launch's record
/// reads once its host is up. Returns the record's path.
#[cfg(target_os = "linux")]
pub(super) fn write_agent_launch_record(
    state: &StateDir,
    id: &str,
    generation: i64,
    socket: &Path,
) -> PathBuf {
    let ended = crate::hosts::HostProcess {
        pid: std::process::id(),
        start: 0,
    };
    write_agent_launch_record_from(state, id, generation, socket, ended)
}

/// [`write_agent_launch_record`] with `starter` as the launch's first stage.
#[cfg(target_os = "linux")]
pub(super) fn write_agent_launch_record_from(
    state: &StateDir,
    id: &str,
    generation: i64,
    socket: &Path,
    starter: crate::hosts::HostProcess,
) -> PathBuf {
    use crate::service::core::direct_agents::AgentLaunchRecord;
    let artifacts = LaunchArtifacts::for_launch(state.path(), id, generation);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
    let name = socket.file_name().and_then(|name| name.to_str()).unwrap();
    std::fs::write(
        artifacts.host(),
        AgentLaunchRecord {
            socket: crate::hosts::HostName::parse(name).unwrap(),
            starter,
        }
        .encode(),
    )
    .unwrap();
    artifacts.host().to_path_buf()
}

/// Store `row`, with `claim` as its create reservation when given, through
/// a supervisor that is gone again before this returns, as one that crashed
/// between its host's start and the row's confirmation leaves it.
#[cfg(target_os = "linux")]
pub(super) async fn plant_row(
    state: &StateDir,
    row: crate::store::StoredSession,
    claim: Option<crate::store::IntentClaim>,
) {
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .expect("supervisor");
    sup.store
        .insert_session(row, claim)
        .await
        .expect("insert the session's row");
}

/// The supervisor that starts next on `state`, as after a crash. It owns the
/// state directory, so its reload may contact agent hosts (R-1PMHJ), and it
/// has no scope manager, so a retried create's evidence comes from the
/// launch record alone rather than from a scope a fake would report.
#[cfg(target_os = "linux")]
async fn restarted_supervisor(state: &StateDir) -> Arc<Supervisor> {
    restarted_supervisor_with(state, crate::scope::ScopeManager::disabled()).await
}

/// [`restarted_supervisor`] with `scopes` as its scope manager: for a test
/// whose retried create must find the launch through its scope, as a host
/// with systemd scopes does before it ever reads the launch record.
#[cfg(target_os = "linux")]
pub(super) async fn restarted_supervisor_with(
    state: &StateDir,
    scopes: crate::scope::ScopeManager,
) -> Arc<Supervisor> {
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(scopes),
            ..SupervisorSeams::default()
        },
    )
    .await
    .expect("restart the supervisor");
    assert!(sup.owns_state_dir(), "premise: this supervisor may adopt");
    sup
}

/// Assert that session `id` on `sup` is still an unadopted, unconfirmed
/// launch: no runtime on its entry, and its row `Launching` with no address.
#[cfg(target_os = "linux")]
async fn assert_unadopted(sup: &Supervisor, id: &str) {
    assert!(
        sup.sessions.lock().await[id].direct.is_none(),
        "no runtime adopted the host"
    );
    let row = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(row.outcome, LastOutcome::Launching, "{row:?}");
    assert!(row.terminal_address.is_empty(), "{row:?}");
}

/// Assert that session `id`'s row on `sup` confirms the launch at `socket`:
/// the socket's name as its address, and `Running`.
#[cfg(target_os = "linux")]
async fn assert_confirmed_at(sup: &Supervisor, id: &str, socket: &Path) {
    let row = sup.store.session(id).await.unwrap().unwrap();
    assert_eq!(
        row.terminal_address,
        socket.file_name().unwrap().to_str().unwrap()
    );
    assert_eq!(row.outcome, LastOutcome::Running);
}

/// The result of a keyed create retry with `claim` on `sup`: what
/// `resolve_reservation` answers for the key's stored reservation, which
/// must be an answer (a launch that happened, or could not be told, is
/// never relaunched here).
#[cfg(target_os = "linux")]
pub(super) async fn retry_create(
    sup: &Supervisor,
    claim: &crate::store::IntentClaim,
) -> anyhow::Result<farhelm_proto::SessionInfo> {
    let reservation = sup
        .store
        .reservation(&claim.intent_key)
        .await
        .unwrap()
        .expect("the reservation");
    let Resolution::Answer(answer) = sup.resolve_reservation(reservation, claim).await else {
        panic!("a launch that happened is answered, never relaunched");
    };
    *answer
}

/// The outcome of the reservation `claim` keys on `sup`.
#[cfg(target_os = "linux")]
pub(super) async fn reservation_outcome(
    sup: &Supervisor,
    claim: &crate::store::IntentClaim,
) -> crate::store::ReservationOutcome {
    sup.store
        .reservation(&claim.intent_key)
        .await
        .unwrap()
        .expect("the reservation")
        .outcome
}

/// A keyed create's reservation claim with intent key `key`, scoped to the
/// session's lifetime as the helm's creates are.
pub(super) fn create_claim(key: &str) -> crate::store::IntentClaim {
    crate::store::IntentClaim {
        intent_key: key.to_string(),
        fingerprint: "the create as sent".to_string(),
        dedup_scope: crate::store::DedupScope::SessionLifetime,
    }
}

/// Set the agent socket directory under `state` to `mode`, which the
/// socket folder check refuses unless it is 0700 (R-9Q4QD).
#[cfg(target_os = "linux")]
pub(super) fn set_agents_mode(state: &StateDir, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(
        crate::hosts::agents_dir(state.path()),
        std::fs::Permissions::from_mode(mode),
    )
    .expect("set the agent socket directory's mode");
}

/// Wait until `runtime` has adopted its host and caught up with it: the
/// agent answered (Idle) and the conversation is reported, which a runtime
/// does only once it has replayed the output after its checkpoint
/// (R-K32D7), so the transcript is whole.
#[cfg(target_os = "linux")]
async fn until_caught_up(runtime: &DirectAgentHandle, what: &str) {
    use crate::direct_agent::runtime::Link;
    until(runtime, what, |status| {
        status.link == Link::Connected
            && status.session_status() == SessionStatus::Idle
            && status
                .core
                .as_ref()
                .is_some_and(|core| core.conversation.is_some())
    })
    .await;
}

/// How many prompts the user sent appear in `transcript`.
#[cfg(target_os = "linux")]
fn prompts_in(transcript: &[DirectAgentOutput]) -> usize {
    transcript
        .iter()
        .filter(|event| matches!(event, DirectAgentOutput::UserPrompt { .. }))
        .count()
}

/// Why: a supervisor that crashes after a create started the agent host
/// but before the row recorded its socket leaves a launching row with no
/// address, and only the launch record says where the agent runs. Before
/// this, the next start gave such a row no runtime, so a running agent's
/// transcript and questions were out of reach while it kept working
/// (R-RRTQ6, R-JBGB5). Adopting the host must not repeat what the first
/// supervisor already sent: the agent answered the first prompt once, and
/// a second copy would be a second turn the user never asked for (R-650Q4,
/// R-P62NG).
///
/// Specified: a create's host (launch 0, first prompt `hello`) whose first
/// runtime delivered the prompt and saw it answered, then went away with
/// the row still launching and addressless and the launch record naming
/// the host. The next supervisor publishes a runtime on that host, which
/// catches up to the first runtime's transcript (one user prompt, the same
/// answer), confirms the launch in the row (the socket's
/// name as its address, `Running`), and lists the session with its host
/// present.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_reload_adopts_an_unconfirmed_launch_without_repeating_its_prompt() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_in};
    use crate::service::core::direct_agents::start_reloaded_runtime;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(Some("hello"))).await;
    // The crashed supervisor's runtime: it sends the first prompt and sees
    // it answered, then goes away without the row ever being confirmed.
    let first = start_reloaded_runtime(
        &id,
        0,
        None,
        AgentKind::AntigravityAcp,
        &socket,
        None,
        false,
    );
    until_caught_up(&first, "the first prompt's answer").await;
    let answered = first.carried_run().transcript;
    assert_eq!(prompts_in(&answered), 1, "premise: {answered:?}");
    assert!(said(&answered).contains("echo"), "premise: {answered:?}");
    first.close();
    until(&first, "the first runtime to let go", |status| {
        matches!(status.link, Link::Closed { .. })
    })
    .await;
    write_agent_launch_record(&state, &id, 0, &socket);
    plant_row(&state, direct_row(&id, 0), None).await;
    assert!(
        agent_host_answers(&socket).await,
        "premise: the host still runs"
    );

    let sup = restarted_supervisor(&state).await;
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket().file_name(), socket.file_name());
    until_caught_up(&runtime, "the adopted run").await;
    // Compared by what was asked and said, not event for event: a turn's
    // end the adopting runtime replays is stamped when it reads it.
    let transcript = runtime.carried_run().transcript;
    assert_eq!(prompts_in(&transcript), 1, "{transcript:?}");
    assert_eq!(
        said(&transcript),
        said(&answered),
        "the adopted run is the first one, with nothing sent again"
    );
    assert_confirmed_at(&sup, &id, &socket).await;
    {
        let sessions = sup.sessions.lock().await;
        assert!(!crate::service::status::entry_info(&sessions[&id]).terminal_missing);
    }

    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// An unreadable boot ID means we can't derive the tagged file name or
/// rule out a running host. Even with no confirmed address, reload must
/// find the agent through its record and leave the record intact.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unreadable_boot_id_preserves_and_recovers_a_tagged_launch() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_in};
    use crate::launch::{boot_tag, host_record_path};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    plant_row(&state, direct_row(&id, 0), None).await;
    let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
    let legacy = write_agent_launch_record(&state, &id, 0, &socket);
    let record = host_record_path(&legacy, Some(&boot_tag("unavailable")));
    std::fs::rename(&legacy, &record).unwrap();
    let original = std::fs::read(&record).unwrap();
    assert!(!legacy.try_exists().unwrap());
    assert!(agent_host_answers(&socket).await);

    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            boot_id: Arc::new(|| anyhow::bail!("cannot read boot id")),
            ..scopeless_seams()
        },
    )
    .await
    .unwrap();
    assert!(sup.owns_state_dir());
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket().file_name(), socket.file_name());
    until_caught_up(&runtime, "the launch recovered without a boot id").await;
    assert_eq!(std::fs::read(&record).unwrap(), original);
    // A read error makes reconciliation read-only even when adoption worked.
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert!(row.terminal_address.is_empty());
    assert_eq!(row.outcome, LastOutcome::Launching);
    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Why: an unconfirmed launch's record is the only thing that says which
/// run the row describes, and a host of another launch of the same session
/// is a different run: after a Restart that claimed its generation and
/// crashed, the earlier run's host still answers, and taking it (or
/// whatever answers at the new record's socket under an older tag) would
/// show and drive the run the user was replacing as if it were the new one
/// (R-HQJ57, R-1PMHJ). Nothing may be ended on the way either: a start
/// adds no cleanup (R-7NVTN), and those hosts are left to the session's
/// next Restart or Delete.
///
/// Specified: a row at launch 2, launching with no address, whose launch-2
/// record names a socket where a host tagged for launch 1 answers, and
/// whose launch-1 record names another live launch-1 host. The next
/// supervisor publishes no runtime, leaves the row launching with no
/// address, and both hosts still answer. Once launch 2's record names a
/// host tagged for launch 2 instead, the supervisor after it adopts that
/// host and confirms it, and the two launch-1 hosts still answer.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_reload_never_takes_another_launchs_host_for_an_unconfirmed_launch() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_in};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let stale = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(None)).await;
    let earlier = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 2, &stale);
    write_agent_launch_record(&state, &id, 1, &earlier);
    plant_row(&state, direct_row(&id, 2), None).await;
    // Premise: both hosts run, so "still answers" below means left alone,
    // not never started.
    for socket in [&stale, &earlier] {
        assert!(
            agent_host_answers(socket).await,
            "premise: {} runs",
            socket.display()
        );
    }

    {
        let sup = restarted_supervisor(&state).await;
        assert_unadopted(&sup, &id).await;
    }
    for socket in [&stale, &earlier] {
        assert!(
            agent_host_answers(socket).await,
            "{} was left running",
            socket.display()
        );
    }

    // The neighbouring valid case: launch 2's own host is adopted.
    let current = agent_host_in(state.path(), &id, 2, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 2, &current);
    let sup = restarted_supervisor(&state).await;
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket().file_name(), current.file_name());
    until_caught_up(&runtime, "the adopted launch").await;
    assert_confirmed_at(&sup, &id, &current).await;
    for socket in [&stale, &earlier] {
        assert!(
            agent_host_answers(socket).await,
            "{} was left running",
            socket.display()
        );
    }

    runtime.close();
    for socket in [&current, &stale, &earlier] {
        sup.end_agent_host(socket, &id).await.expect("end the host");
    }
}

/// Why: a keyed create retry that finds the interrupted launch's host
/// answers "created" and starts nothing (R-JBGB5), but before this it left
/// that host unadopted, so the session it reported had no transcript and no
/// questions, for good if no supervisor restart followed. The retry is also
/// where a launch the startup could not settle gets another look. On a host
/// without systemd scopes the launch record is the retry's only evidence,
/// so while the socket folder is refused (R-9K9QQ) the retry cannot tell
/// whether the create launched and says why, rather than replaying a
/// success or starting a second agent (R-VQ08N); once it passes, the same
/// retry adopts the host.
///
/// The same holds where there should be scopes but the user manager does not
/// work: the retry reads the launch record all the same, so a host that
/// still runs settles it without the manager.
///
/// Specified, once on a platform without scopes and once with a user manager
/// that never works: a create's launch (launch 0, first
/// prompt `hello`) whose host runs but whose row stayed launching with no
/// address, under a pending reservation, with `<state>/agents` at mode 0755
/// when the next supervisor starts. That start adopts nothing and leaves
/// the row and the reservation as they were. A retry with the reservation's
/// key then fails, naming the folder's mode and saying it neither replayed
/// nor retried, and still adopts nothing. Back at mode 0700, the same retry
/// answers with the session, its host present; the session's runtime drives
/// the host the record names, the agent answers the first prompt once, the
/// row records that socket as `Running`, and the reservation is settled as
/// created.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retried_create_adopts_an_unconfirmed_launch_once_its_socket_folder_passes() {
    for scopes in [
        crate::scope::ScopeManager::disabled(),
        crate::scope::ScopeManager::fake(false, Arc::new(|_| {})),
    ] {
        retried_create_waits_for_its_socket_folder(scopes).await;
    }
}

/// One pass of the test above, on a supervisor with `scopes`.
#[cfg(target_os = "linux")]
async fn retried_create_waits_for_its_socket_folder(scopes: crate::scope::ScopeManager) {
    use crate::direct_agent::runtime::tests::agent_host_in;
    use crate::store::ReservationOutcome;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(Some("hello"))).await;
    write_agent_launch_record(&state, &id, 0, &socket);
    let claim = create_claim("unconfirmed-create");
    plant_row(&state, direct_row(&id, 0), Some(claim.clone())).await;
    set_agents_mode(&state, 0o755);

    let sup = restarted_supervisor_with(&state, scopes).await;
    assert_unadopted(&sup, &id).await;
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Pending,
        "premise: the start settled nothing"
    );

    let refused = retry_create(&sup, &claim)
        .await
        .expect_err("an unchecked launch is not answered");
    let refused = format!("{refused:#}");
    assert!(
        refused.contains("has mode 0755") && refused.contains("neither replayed nor retried"),
        "{refused}"
    );
    assert_unadopted(&sup, &id).await;

    set_agents_mode(&state, 0o700);
    let info = retry_create(&sup, &claim)
        .await
        .expect("the created session");
    assert_eq!(info.id, id);
    assert!(!info.terminal_missing, "{info:?}");
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket().file_name(), socket.file_name());
    until_caught_up(&runtime, "the adopted run").await;
    let transcript = runtime.carried_run().transcript;
    assert_eq!(prompts_in(&transcript), 1, "{transcript:?}");
    assert!(said(&transcript).contains("echo"), "{transcript:?}");
    assert_confirmed_at(&sup, &id, &socket).await;
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Created
    );

    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Why: on a host with systemd scopes, the launch's scope alone shows that
/// a create launched, so the next start (or a retried create) settles its
/// reservation as created without reading the launch record. If the host
/// could not be adopted then (the socket folder refused), every later retry
/// replays that settled answer, and before this none of them looked at the
/// launch again: once the folder was fixed, the session stayed without its
/// transcript and questions until the next supervisor start. The recovery
/// must also hold to the folder check on its own, since here no evidence
/// step before it reads the folder (R-9K9QQ).
///
/// Specified: a scope manager that reports the launch's scope present, and
/// a create's launch (launch 0, first prompt `hello`) whose host runs but
/// whose row stayed launching with no address under a pending reservation,
/// with `<state>/agents` at mode 0755 when the next supervisor starts. That
/// start adopts nothing and settles the reservation as created. A retry at
/// 0755 answers with the session, its host missing, and adopts nothing: the
/// row stays launching with no address. Back at 0700, a retry answers with
/// the session, its host present; the runtime drives the recorded host, the
/// agent answers the first prompt once, and the row records that socket as
/// `Running`.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retried_create_adopts_an_unconfirmed_launch_its_scope_already_settled() {
    use crate::direct_agent::runtime::tests::agent_host_in;
    use crate::store::ReservationOutcome;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(Some("hello"))).await;
    write_agent_launch_record(&state, &id, 0, &socket);
    let claim = create_claim("scoped-create");
    plant_row(&state, direct_row(&id, 0), Some(claim.clone())).await;
    set_agents_mode(&state, 0o755);

    let sup = restarted_supervisor_with(
        &state,
        crate::scope::ScopeManager::fake(true, Arc::new(|_| {})),
    )
    .await;
    assert_unadopted(&sup, &id).await;
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Created,
        "premise: the start settled the reservation on the scope's word, so every retry \
         replays a settled answer"
    );

    let info = retry_create(&sup, &claim)
        .await
        .expect("the created session");
    assert!(info.terminal_missing, "nothing adopted the host: {info:?}");
    assert_unadopted(&sup, &id).await;

    set_agents_mode(&state, 0o700);
    let info = retry_create(&sup, &claim)
        .await
        .expect("the created session");
    assert_eq!(info.id, id);
    assert!(!info.terminal_missing, "{info:?}");
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket().file_name(), socket.file_name());
    until_caught_up(&runtime, "the adopted run").await;
    let transcript = runtime.carried_run().transcript;
    assert_eq!(prompts_in(&transcript), 1, "{transcript:?}");
    assert!(said(&transcript).contains("echo"), "{transcript:?}");
    assert_confirmed_at(&sup, &id, &socket).await;

    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Why: a launch that no reload could resolve may have a running host, and
/// only its row still being `Launching` makes the next start look for it.
/// The observer used to read the missing runtime as a missing host, record
/// the launch's failure report as an Error with no address, and so abandon
/// the running agent and list it as ended (R-1PMHJ, R-CF6Z6).
///
/// Specified: an unconfirmed launch whose host runs, with a launch failure
/// report on disk and a socket folder the reload refuses. An observation
/// neither records nor caches the failure and removes nothing: the row stays
/// `Launching` with no address and the listing shows no Error. Once the
/// folder is private again, the next supervisor adopts the host and confirms
/// the launch.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unresolved_launchs_failure_report_does_not_abandon_its_host() {
    use crate::direct_agent::runtime::tests::agent_host_in;
    use crate::service::status::entry_info;
    use crate::service::ticker::observe_entries;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 0, &socket);
    plant_row(&state, direct_row(&id, 0), None).await;
    let artifacts = LaunchArtifacts::for_launch(state.path(), &id, 0);
    let report = artifacts.status();
    std::fs::write(report, "the launch failed").unwrap();
    set_agents_mode(&state, 0o755);

    let sup = restarted_supervisor(&state).await;
    assert_unadopted(&sup, &id).await;
    assert!(report.exists(), "premise: there is a report to misread");
    let entry = sup.sessions.lock().await[&id].clone();
    observe_entries(&sup, std::slice::from_ref(&entry)).await;
    assert_unadopted(&sup, &id).await;
    let shown = entry_info(&entry);
    assert!(
        !matches!(shown.status, SessionStatus::Error { .. }),
        "{:?}",
        shown.status
    );
    assert!(report.exists(), "the report is kept for a later reload");
    drop(entry);
    drop(sup);

    set_agents_mode(&state, 0o700);
    let sup = restarted_supervisor(&state).await;
    let runtime = published_runtime(&sup, &id).await;
    until_caught_up(&runtime, "the adopted run").await;
    assert_confirmed_at(&sup, &id, &socket).await;

    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Why: a create refused by a build from before schema 44 kept an Error
/// that cannot say whether its launch left a host. The app's Delete names
/// the failed run of an agent that may still run, and this row has none to
/// name, so unless the next start settles the question the session can
/// never be deleted from the app (R-N0C8H, R-JGQCF).
///
/// Specified: a direct agent's Error row with no address and no stored
/// proof. With no launch record, or with one whose host is gone, a reload
/// lists the agent as ended and the Delete drawn from that listing removes
/// the session. With a record behind a refused socket folder, which proves
/// nothing, the agent is not listed as ended.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_reload_settles_an_older_failed_launch_by_its_launch_record() {
    use super::host_terminals::control_reply;
    use crate::service::status::entry_info;
    use farhelm_proto::DeleteGuard;

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Left {
        NoRecord,
        GoneHost,
        UnreadableFolder,
    }
    for left in [Left::NoRecord, Left::GoneHost, Left::UnreadableFolder] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let mut row = direct_row(&id, 0);
        // Delete would otherwise have to confirm a scope this supervisor's
        // disabled scope manager cannot see.
        row.launch_scoped = false;
        row.outcome = LastOutcome::Error {
            detail: "the launch failed".into(),
        };
        plant_row(&state, row, None).await;
        if left != Left::NoRecord {
            // No host start made the socket folder here, as one would have.
            std::fs::create_dir_all(crate::hosts::agents_dir(state.path())).unwrap();
            set_agents_mode(&state, 0o700);
            let socket = crate::hosts::HostName::random()
                .unwrap()
                .socket_in(&crate::hosts::agents_dir(state.path()));
            write_agent_launch_record(&state, &id, 0, &socket);
            assert!(!socket.exists(), "premise: nothing serves the socket");
        }
        if left == Left::UnreadableFolder {
            set_agents_mode(&state, 0o755);
        }

        let sup = restarted_supervisor(&state).await;
        let entry = sup.sessions.lock().await[&id].clone();
        assert!(entry.direct.is_none() && entry.terminal.is_none());
        let shown = entry_info(&entry);
        let settled = left != Left::UnreadableFolder;
        assert!(
            matches!(
                shown.status,
                SessionStatus::Error { agent_ended, .. } if agent_ended == settled
            ),
            "{left:?}: {:?}",
            shown.status
        );
        if !settled {
            continue;
        }
        let reply = control_reply(
            &sup,
            ControlMsg::DeleteSession {
                expected_agent_instance: None,
                force_damaged_records: false,
                req_id: 1,
                session_id: id.clone(),
                guard: DeleteGuard::for_session(&shown),
                refuse_if_agent_request_in_flight: false,
                bulk_replace: false,
            },
        )
        .await;
        assert!(
            matches!(reply, ControlMsg::SessionDeleted { .. }),
            "{left:?}: {reply:?}"
        );
        assert!(sup.store.session(&id).await.unwrap().is_none());
    }
}

/// Why: databases from before schema 44 can hold an Error with no address
/// for a launch whose host still runs. Calling its agent ended would let
/// Delete, Replace and Uninstall act on a running agent without the warning
/// it needs (R-N0C8H, R-CF6Z6).
///
/// Specified: a direct agent's row that is an Error with no address and is
/// not marked as having left no host, its launch record still naming a
/// running host. After a reload it has no runtime and lists the recorded
/// Error with `agent_ended` false.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_reloaded_error_without_proof_of_no_host_is_not_listed_as_ended() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_in};
    use crate::service::status::entry_info;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 0, &socket);
    let mut row = direct_row(&id, 0);
    row.outcome = LastOutcome::Error {
        detail: "the launch failed".into(),
    };
    plant_row(&state, row, None).await;

    let sup = restarted_supervisor(&state).await;
    let entry = sup.sessions.lock().await[&id].clone();
    assert!(entry.direct.is_none() && entry.terminal.is_none());
    assert!(
        agent_host_answers(&socket).await,
        "premise: the host still runs"
    );
    let shown = entry_info(&entry);
    assert!(
        matches!(
            shown.status,
            SessionStatus::Error {
                agent_ended: false,
                ..
            }
        ),
        "{:?}",
        shown.status
    );

    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Why: a Stop sent from a display showing an ended agent promises to stop
/// nothing that runs. A chat agent with no runtime has nothing to ask, and
/// Stop used to take that for an ended agent, although a failed launch can
/// have left a host that nobody reads (R-JGQCF, R-1PMHJ). The refusal must
/// not name a Delete that would itself be refused (R-1P2ZG).
///
/// Specified, for a chat session with neither runtime nor terminal: the
/// ended-agent Stop is refused with a `Conflict` that says Farhelm can't
/// tell, and changes no outcome, where the row records an Error, a running
/// agent or a pending Stop and nothing proves that no host is left. The
/// message names Restart only where it is offered. Where the row shows an
/// Error it names both ways to delete the session. The
/// same Stop goes through where the launch provably left no host, or an exit
/// or an interruption is recorded; and a Stop without the guard goes through
/// in the refused states too.
#[farhelm_testtrace::test]
async fn an_ended_agents_stop_needs_proof_that_a_chat_agent_ended() {
    use super::host_terminals::control_reply;
    use crate::service::status::entry_info;
    use farhelm_proto::RestartOffer;

    let failed = || LastOutcome::Error {
        detail: "the launch failed".into(),
    };
    let exited = LastOutcome::Exited {
        exit_code: Some(0),
        annotation: None,
    };
    // Only an ended-agent guard needs proof that the agent ended.
    for (outcome, no_host, captured, needs_proof) in [
        (failed(), false, None, true),
        (failed(), false, Some("conversation-1"), true),
        (LastOutcome::Running, false, None, true),
        (
            LastOutcome::StopRequested,
            false,
            Some("conversation-1"),
            true,
        ),
        (failed(), true, None, false),
        (exited, false, None, false),
        (LastOutcome::Interrupted, false, None, false),
    ] {
        for guarded in [true, false] {
            let what = format!("{outcome:?}, no host: {no_host}, guarded: {guarded}");
            let state = StateDir::new();
            let sup = open_failed_start(&state).await;
            let id = uuid::Uuid::new_v4().to_string();
            let mut row = direct_row(&id, 0);
            row.launch_scoped = false;
            row.outcome = outcome.clone();
            row.failed_before_host = no_host;
            row.captured_conversation = captured.map(str::to_string);
            sup.store.insert_session(row.clone(), None).await.unwrap();
            sup.publish_retained_stored_session(&row, false, None).await;
            let entry = sup.sessions.lock().await[&id].clone();
            assert!(
                entry.direct.is_none() && entry.terminal.is_none(),
                "premise: nothing reads this agent ({what})"
            );
            assert_eq!(
                entry_info(&entry).restart_offer == RestartOffer::Resume,
                captured.is_some(),
                "premise: Restart is offered only with a conversation ({what})"
            );

            let reply = control_reply(
                &sup,
                ControlMsg::StopSession {
                    expected_agent: farhelm_proto::AgentTarget::Exact(None),
                    req_id: 1,
                    session_id: id.clone(),
                    failed_run: None,
                    refuse_if_tabs_open: false,
                    refuse_if_agent_running: guarded,
                    refuse_if_working: false,
                },
            )
            .await;
            if !guarded || !needs_proof {
                assert!(
                    matches!(reply, ControlMsg::SessionStopped { .. }),
                    "{what}: {reply:?}"
                );
                continue;
            }
            let ControlMsg::Error { kind, message, .. } = &reply else {
                panic!("the Stop is refused ({what}): {reply:?}");
            };
            assert_eq!(*kind, ErrorKind::Conflict, "{what}: {message}");
            if matches!(outcome, LastOutcome::Error { .. }) {
                super::host_terminals::assert_delete_advice(message, true);
            } else {
                assert!(
                    message.contains("Delete removes the session and its Farhelm history.")
                        && message.contains("try deleting the session"),
                    "{message}"
                );
            }
            assert_eq!(
                message.contains("try restarting"),
                captured.is_some(),
                "{message}"
            );
            assert!(
                message.contains("can't tell whether this session's agent has ended")
                    && message.contains("Nothing was stopped."),
                "{what}: {message}"
            );
            assert_eq!(
                sup.store.session(&id).await.unwrap().unwrap().outcome,
                outcome,
                "a refused Stop records nothing ({what})"
            );
        }
    }
}

/// Why: the row's confirmation is what lets Delete, Restart and the next
/// start find the host by its address, but a host verified as this launch's
/// is the run whether or not the write lands. A reload that could not write
/// it must still adopt the host (the transcript and questions are the point
/// of recovering it) and leave the row unconfirmed rather than claim an
/// address it did not record, so that the next start finds the host the
/// same way and confirms it then.
///
/// Specified: an unconfirmed launch (launch 0) whose host runs, with the
/// database refusing any write of a non-empty address. The next supervisor
/// publishes a runtime on the recorded host, which connects, while the row
/// stays launching with no address. With the refusal lifted, the
/// supervisor after it adopts the same host and confirms it in the row.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_recovered_launch_whose_confirmation_fails_is_confirmed_at_the_next_start() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::agent_host_in;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 0, &socket);
    plant_row(&state, direct_row(&id, 0), None).await;
    let db = || rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
    db().execute_batch(
        "CREATE TRIGGER refuse_address BEFORE UPDATE OF terminal_address ON sessions \
         WHEN NEW.terminal_address <> '' \
         BEGIN SELECT RAISE(ABORT, 'refused address'); END;",
    )
    .unwrap();

    {
        let sup = restarted_supervisor(&state).await;
        let runtime = published_runtime(&sup, &id).await;
        assert_eq!(runtime.socket().file_name(), socket.file_name());
        until(&runtime, "the recovered host to be adopted", |status| {
            status.link == Link::Connected
        })
        .await;
        let row = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(row.outcome, LastOutcome::Launching, "{row:?}");
        assert!(row.terminal_address.is_empty(), "{row:?}");
        runtime.close();
        until(&runtime, "the runtime to let go", |status| {
            matches!(status.link, Link::Closed { .. })
        })
        .await;
    }

    db().execute_batch("DROP TRIGGER refuse_address").unwrap();
    let sup = restarted_supervisor(&state).await;
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket().file_name(), socket.file_name());
    until_caught_up(&runtime, "the host to be adopted again").await;
    assert_confirmed_at(&sup, &id, &socket).await;

    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// A child process that is killed and reaped when dropped, so that a test
/// panicking before its own cleanup leaves no stand-in process behind
/// (`std::process::Child` does neither on drop). Killing one already ended
/// and reaped is harmless; the errors are ignored for that reason.
pub(super) struct KillOnDrop(std::process::Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A process that Farhelm takes for the first stage of a launch whose host
/// serves `socket`, for as long as the caller keeps it.
///
/// Farhelm signals a recorded first stage only while its command line still
/// ends in the host's `--socket <path>` (the verified signal, R-BY6RJ), so
/// this carries those as `sh`'s positional arguments. A stand-in without
/// them could never be ended, and a test that finds it alive would show
/// nothing. It loops rather than `exec`ing a long `sleep`, which would
/// replace that command line.
#[cfg(target_os = "linux")]
fn stand_in_first_stage(socket: &Path) -> KillOnDrop {
    KillOnDrop(
        std::process::Command::new("sh")
            .args(["-c", "while :; do sleep 1; done", "sh", "--socket"])
            .arg(socket)
            .spawn()
            .expect("start a stand-in first stage"),
    )
}

/// Why: a launch's first stage exits once its host is up, and a first stage
/// still running means the launch may not be settled yet. A retried create
/// waits for it and ends it (R-FHJE0). A start does not, for a session the
/// database lists: it leaves such a launch unadopted, and the next start or
/// a retry looks again (R-HQJ57).
///
/// Specified: an unconfirmed launch (launch 0) whose host runs and whose
/// record names a live process with its real start identity as the first
/// stage, with a first stage's command line. The next supervisor adopts
/// nothing, leaves the row launching with no address, and that process is
/// still running. The signal a retried create uses then ends it, so it
/// survived the start because the start let it live, not because nothing
/// could have ended it. After that, the next supervisor adopts the host and
/// confirms it.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_reload_leaves_an_unconfirmed_launch_whose_first_stage_still_runs() {
    use crate::direct_agent::runtime::tests::agent_host_in;
    use crate::service::core::direct_agents::AgentLaunchRecord;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
    let mut starter = stand_in_first_stage(&socket);
    let identity =
        crate::hosts::HostProcess::current(starter.0.id()).expect("the first stage's identity");
    let artifacts = LaunchArtifacts::for_launch(state.path(), &id, 0);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
    std::fs::write(
        artifacts.host(),
        AgentLaunchRecord {
            socket: crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
                .unwrap(),
            starter: identity,
        }
        .encode(),
    )
    .unwrap();
    plant_row(&state, direct_row(&id, 0), None).await;

    {
        let sup = restarted_supervisor(&state).await;
        assert_unadopted(&sup, &id).await;
    }
    assert!(
        starter
            .0
            .try_wait()
            .expect("look at the first stage")
            .is_none(),
        "the start signalled nothing"
    );

    let ended = crate::hosts::terminate_verified(&identity, &socket)
        .await
        .expect("the stand-in passes for the launch's first stage");
    assert!(
        matches!(
            ended,
            crate::hosts::Termination::Terminated | crate::hosts::Termination::Killed
        ),
        "{ended:?}"
    );
    starter.0.wait().expect("reap the first stage");
    let sup = restarted_supervisor(&state).await;
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket().file_name(), socket.file_name());
    until_caught_up(&runtime, "the adopted launch").await;
    assert_confirmed_at(&sup, &id, &socket).await;

    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Why: a retried create that verified the host as its launch's adopts it
/// whether or not the row's confirmation can be written: the host is the
/// run either way, and the user's transcript and questions are the point
/// of recovering it. The row must then stay unconfirmed rather than claim
/// an address it did not record, so that the next start finds the host the
/// same way and confirms it then, as a reload whose confirmation fails
/// leaves it.
///
/// Specified: an unconfirmed launch (launch 0) whose host runs, under a
/// pending reservation, with `<state>/agents` at mode 0755 when the next
/// supervisor starts, so that start adopts nothing. With the folder back
/// at 0700 and the database refusing any write of a non-empty address, a
/// retry answers with the session and publishes a runtime on the recorded
/// host, which connects, while the row stays launching with no address.
/// With the refusal lifted, the supervisor after it adopts the same host
/// and confirms it in the row.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retried_create_adopts_its_launch_when_the_confirmation_cannot_be_written() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::agent_host_in;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 0, &socket);
    let claim = create_claim("unwritable-confirmation");
    plant_row(&state, direct_row(&id, 0), Some(claim.clone())).await;
    set_agents_mode(&state, 0o755);

    {
        let sup = restarted_supervisor(&state).await;
        assert_unadopted(&sup, &id).await;
        set_agents_mode(&state, 0o700);
        let db = || rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
        db().execute_batch(
            "CREATE TRIGGER refuse_address BEFORE UPDATE OF terminal_address ON sessions \
             WHEN NEW.terminal_address <> '' \
             BEGIN SELECT RAISE(ABORT, 'refused address'); END;",
        )
        .unwrap();
        let info = retry_create(&sup, &claim)
            .await
            .expect("the created session");
        assert_eq!(info.id, id);
        let runtime = published_runtime(&sup, &id).await;
        assert_eq!(runtime.socket().file_name(), socket.file_name());
        until(&runtime, "the recovered host to be adopted", |status| {
            status.link == Link::Connected
        })
        .await;
        let row = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(row.outcome, LastOutcome::Launching, "{row:?}");
        assert!(row.terminal_address.is_empty(), "{row:?}");
        runtime.close();
        until(&runtime, "the runtime to let go", |status| {
            matches!(status.link, Link::Closed { .. })
        })
        .await;
        db().execute_batch("DROP TRIGGER refuse_address").unwrap();
    }

    let sup = restarted_supervisor(&state).await;
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket().file_name(), socket.file_name());
    until_caught_up(&runtime, "the host to be adopted again").await;
    assert_confirmed_at(&sup, &id, &socket).await;

    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Start an Antigravity (Farhelm) host for session `id`'s launch 0 running the
/// mode-flipping agent, drive it with a runtime of its own until the run
/// has latched YOLO and that latch is in the host's stored checkpoint,
/// then let that runtime go and write the launch's record: what an earlier
/// supervisor leaves when it stops between a create's start and its
/// confirmation after the agent went YOLO and back. The caller plants the
/// row. Returns the host's socket.
#[cfg(target_os = "linux")]
async fn latched_unconfirmed_host(state: &StateDir, id: &str, working: bool) -> PathBuf {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{FLIP_AGENT, agent_host_in};
    use crate::service::core::direct_agents::start_reloaded_runtime;

    // Keep the second prompt open only for the consent check. The first
    // must finish so its permission changes make it into the checkpoint.
    let script = if working {
        FLIP_AGENT.replace("*flip*)", "*again*) continue ;;\n        *flip*)")
    } else {
        FLIP_AGENT.to_string()
    };
    let socket = agent_host_in(state.path(), id, 0, &script, launch(Some("flip"))).await;
    let first =
        start_reloaded_runtime(id, 0, None, AgentKind::AntigravityAcp, &socket, None, false);
    until(&first, "the flip's turn to end, latched", |status| {
        status.session_status() == SessionStatus::Idle
            && status.core.as_ref().is_some_and(|core| core.yolo_latched)
    })
    .await;
    // A prompt is checkpointed before it is sent, so once it is delivered
    // the stored checkpoint holds the latch, with the mode switched back to
    // one that asks.
    first
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "again".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("prompt");
    assert!(first.delivered(WAIT).await, "the latch reached the host");
    first.close();
    until(&first, "the first runtime to let go", |status| {
        matches!(status.link, Link::Closed { .. })
    })
    .await;
    write_agent_launch_record(state, id, 0, &socket);
    socket
}

/// Why: only a supervisor restart may clear a run's YOLO latch (R-P951M,
/// R-3CZP5), on the starting supervisor's first adoption of the host. A
/// retried create that recovers an unconfirmed launch adopts a host either
/// an earlier supervisor left, whose run this supervisor has never shown
/// (its first adoption, which clears the latch as the startup reload's
/// would have), or one this supervisor already drove and showed latched
/// (a reconnect, which must keep it, or the session list's YOLO marker
/// disappears from a run that went YOLO). The choice rests on whether a
/// runtime of this process has driven the host
/// (`Supervisor::agent_hosts_driven_here`).
///
/// Specified: two sessions, each an unconfirmed launch (launch 0) whose
/// host's stored checkpoint has the YOLO latch set and a current mode that
/// asks, under pending reservations, with `<state>/agents` at mode 0755
/// when the next supervisor starts, so that start adopts neither. With the
/// folder back at 0700, and only the second host's name entered as driven
/// by this supervisor (the premise: the first's is not), a retry of each
/// create adopts its host: the first session's runtime, once caught up,
/// reads unlatched, and the second's reads latched.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retried_create_clears_the_yolo_latch_only_for_a_host_left_by_an_earlier_supervisor() {
    let state = StateDir::new();
    let left = uuid::Uuid::new_v4().to_string();
    let driven = uuid::Uuid::new_v4().to_string();
    let left_claim = create_claim("left-by-an-earlier-supervisor");
    let driven_claim = create_claim("driven-by-this-supervisor");
    let left_socket = latched_unconfirmed_host(&state, &left, false).await;
    let driven_socket = latched_unconfirmed_host(&state, &driven, false).await;
    // Refused before any row is planted: planting starts a supervisor, whose
    // reload would otherwise recover the row planted before it.
    set_agents_mode(&state, 0o755);
    plant_row(&state, direct_row(&left, 0), Some(left_claim.clone())).await;
    plant_row(&state, direct_row(&driven, 0), Some(driven_claim.clone())).await;

    let sup = restarted_supervisor(&state).await;
    assert_unadopted(&sup, &left).await;
    assert_unadopted(&sup, &driven).await;
    set_agents_mode(&state, 0o700);
    let name = |socket: &Path| {
        crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap()).unwrap()
    };
    {
        let mut hosts = sup.agent_hosts_driven_here.lock().unwrap();
        assert!(
            !hosts.contains(&name(&left_socket)),
            "premise: no runtime of this supervisor drove the first host"
        );
        hosts.insert(name(&driven_socket));
    }

    let latched =
        |runtime: &DirectAgentHandle| runtime.status().core.is_some_and(|core| core.yolo_latched);
    retry_create(&sup, &left_claim)
        .await
        .expect("the first created session");
    let left_runtime = published_runtime(&sup, &left).await;
    until_caught_up(&left_runtime, "the first host's adoption").await;
    assert!(
        !latched(&left_runtime),
        "a host an earlier supervisor left is this supervisor's first adoption, which clears it"
    );
    retry_create(&sup, &driven_claim)
        .await
        .expect("the second created session");
    let driven_runtime = published_runtime(&sup, &driven).await;
    until_caught_up(&driven_runtime, "the second host's adoption").await;
    assert!(
        latched(&driven_runtime),
        "a host this supervisor already drove is a reconnect, which keeps it"
    );

    left_runtime.close();
    driven_runtime.close();
    sup.end_agent_host(&left_socket, &left)
        .await
        .expect("end the first host");
    sup.end_agent_host(&driven_socket, &driven)
        .await
        .expect("end the second host");
}

/// Why: a keyed create retry runs under the host-wide create guards, so a
/// retry that waited for a session's lifecycle claim would stall every
/// other create and Delete on the host for as long as the session's
/// Restart, tab open or Stop held it. A direct Restart keeps its
/// entry on the map with the row unchanged until it claims the next
/// generation, so nothing short of the claim itself shows that one is
/// running. The recovery therefore only tries the claim, and leaves the
/// session for a later retry while anything holds it.
///
/// Specified: two sessions, each with a reservation: one an unconfirmed
/// launch (launch 0) whose host runs, the other a launch confirmed at its
/// host's socket, with `<state>/agents` at mode 0755 when the next
/// supervisor starts, so that start leaves the unconfirmed one's host
/// unadopted. With the folder back at 0700 and both sessions' lifecycle
/// claims held, a retry of each create answers within a bound with the
/// session, and the unconfirmed launch stays unadopted: no runtime, the
/// row launching with no address. Once its claim is let go, a further
/// retry adopts the host and confirms it.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retried_create_never_waits_for_the_sessions_lifecycle_claim() {
    use crate::direct_agent::runtime::tests::agent_host_in;

    let state = StateDir::new();
    let unconfirmed = uuid::Uuid::new_v4().to_string();
    let confirmed = uuid::Uuid::new_v4().to_string();
    let unconfirmed_claim = create_claim("unconfirmed-under-a-claim");
    let confirmed_claim = create_claim("confirmed-under-a-claim");
    let unconfirmed_socket =
        agent_host_in(state.path(), &unconfirmed, 0, SH_AGENT, launch(None)).await;
    let confirmed_socket = agent_host_in(state.path(), &confirmed, 0, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &unconfirmed, 0, &unconfirmed_socket);
    write_agent_launch_record(&state, &confirmed, 0, &confirmed_socket);
    // Refused before any row is planted: planting starts a supervisor, whose
    // reload would otherwise recover the row planted before it.
    set_agents_mode(&state, 0o755);
    plant_row(
        &state,
        direct_row(&unconfirmed, 0),
        Some(unconfirmed_claim.clone()),
    )
    .await;
    let mut row = direct_row(&confirmed, 0);
    row.terminal_address = confirmed_socket
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    row.outcome = LastOutcome::Running;
    plant_row(&state, row, Some(confirmed_claim.clone())).await;

    let sup = restarted_supervisor(&state).await;
    assert_unadopted(&sup, &unconfirmed).await;
    set_agents_mode(&state, 0o700);

    // The bound: far more than a retry's own work takes, far less than
    // the claims are held (until the end of this block).
    let bound = Duration::from_secs(10);
    {
        let _unconfirmed_held = sup.lifecycle_locks.claim(&unconfirmed).await;
        let _confirmed_held = sup.lifecycle_locks.claim(&confirmed).await;
        for (id, claim) in [
            (&unconfirmed, &unconfirmed_claim),
            (&confirmed, &confirmed_claim),
        ] {
            let info = tokio::time::timeout(bound, retry_create(&sup, claim))
                .await
                .expect("the retry answers without waiting for the claim")
                .expect("the created session");
            assert_eq!(&info.id, id);
        }
        assert_unadopted(&sup, &unconfirmed).await;
    }

    retry_create(&sup, &unconfirmed_claim)
        .await
        .expect("the created session");
    let runtime = published_runtime(&sup, &unconfirmed).await;
    assert_eq!(runtime.socket().file_name(), unconfirmed_socket.file_name());
    until_caught_up(&runtime, "the adopted launch").await;
    assert_confirmed_at(&sup, &unconfirmed, &unconfirmed_socket).await;

    runtime.close();
    published_runtime(&sup, &confirmed).await.close();
    sup.end_agent_host(&unconfirmed_socket, &unconfirmed)
        .await
        .expect("end the first host");
    sup.end_agent_host(&confirmed_socket, &confirmed)
        .await
        .expect("end the second host");
}

// ---- Delete checks every recorded run first ---------------------------------------

/// The reply to an ordinary `DeleteSession` of session `id` on `sup` with
/// `guard`, through the supervisor's own request handling.
#[cfg(target_os = "linux")]
async fn delete_reply(
    sup: &Arc<Supervisor>,
    id: &str,
    guard: farhelm_proto::DeleteGuard,
) -> ControlMsg {
    super::host_terminals::control_reply(
        sup,
        ControlMsg::DeleteSession {
            expected_agent_instance: sup.current_agent_for_test(id).await,
            force_damaged_records: false,
            req_id: 1,
            session_id: id.to_string(),
            guard,
            refuse_if_agent_request_in_flight: false,
            bulk_replace: false,
        },
    )
    .await
}

/// Assert that a refused Delete left session `id` exactly as it was: its
/// row and `records` are still there, no scope was signalled, and
/// `runtime` is still the published runtime and was never closed. The last
/// is what tells a preflight refusal from one after teardown: a teardown
/// closes the runtime to end its host, and a failed one publishes a fresh
/// runtime in its place.
#[cfg(target_os = "linux")]
async fn assert_untouched(stored: &StoredDirect, runtime: &DirectAgentHandle, records: &[&Path]) {
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_some(),
        "the session's row stays"
    );
    for record in records {
        assert!(record.exists(), "the launch record {record:?} stays");
    }
    assert!(!any_kill(&stored.scope_ops), "no scope was signalled");
    assert_eq!(
        &published_runtime(&stored.sup, &stored.id).await,
        runtime,
        "the runtime was never replaced"
    );
    assert!(!runtime.is_closed(), "the runtime was never closed");
}

/// How long [`LinkWatch::assert_stayed_connected`] gives a runtime to show
/// a takeover it may not have noticed yet. A host taken over closes the old
/// connection at once and the runtime reads that end straight away, so a
/// second is generous on a loaded machine; a takeover the runtime has
/// already recovered from is caught by the watch's own task, not by this.
#[cfg(target_os = "linux")]
const TAKEOVER_GRACE: Duration = Duration::from_secs(1);

/// A record of whether a direct runtime's link ever left `Connected` while
/// it was watched: the observable a second connection to the runtime's own
/// host leaves, since connecting takes the host over (R-K6QFQ), the host
/// drops the runtime's connection and the runtime reconnects. Comparing the
/// handle alone cannot see that: the runtime is the same one throughout.
#[cfg(target_os = "linux")]
pub(super) struct LinkWatch {
    left: Arc<std::sync::atomic::AtomicBool>,
    status: tokio::sync::watch::Receiver<crate::direct_agent::runtime::DirectStatus>,
    task: tokio::task::JoinHandle<()>,
}

#[cfg(target_os = "linux")]
impl LinkWatch {
    /// Start watching `runtime`, which must be connected now (asserted, as
    /// the premise every later check rests on).
    pub(super) fn start(runtime: &DirectAgentHandle) -> Self {
        use crate::direct_agent::runtime::Link;
        use std::sync::atomic::Ordering;
        assert_eq!(
            runtime.status().link,
            Link::Connected,
            "premise: the runtime is connected to its host"
        );
        let left = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut watched = runtime.subscribe_status();
        let flag = Arc::clone(&left);
        let task = tokio::spawn(async move {
            loop {
                if watched.borrow_and_update().link != Link::Connected {
                    flag.store(true, Ordering::SeqCst);
                }
                if watched.changed().await.is_err() {
                    break;
                }
            }
        });
        Self {
            left,
            status: runtime.subscribe_status(),
            task,
        }
    }

    /// Assert the link never left `Connected` since [`Self::start`], given
    /// [`TAKEOVER_GRACE`] for a takeover the runtime has yet to notice.
    pub(super) async fn assert_stayed_connected(mut self, what: &str) {
        use crate::direct_agent::runtime::Link;
        use std::sync::atomic::Ordering;
        let left_now = tokio::time::timeout(
            TAKEOVER_GRACE,
            self.status
                .wait_for(|status| status.link != Link::Connected),
        )
        .await
        .is_ok();
        self.task.abort();
        assert!(
            !left_now && !self.left.load(Ordering::SeqCst),
            "the runtime's link left Connected: {what}"
        );
    }
}

/// Plant, beside reloaded direct session `stored` (its runtime's host at
/// launch 1), its current run's launch record and an earlier run (launch 0)
/// whose agent host is tagged for this session and still runs its agent,
/// with that run's record. Returns the current record, the earlier record
/// and the earlier host's socket.
#[cfg(target_os = "linux")]
async fn plant_earlier_live_run(
    state: &StateDir,
    stored: &StoredDirect,
) -> (PathBuf, PathBuf, PathBuf) {
    use crate::direct_agent::runtime::tests::{agent_host_answers, tagged_agent_host};
    let current = write_agent_launch_record(state, &stored.id, 1, &stored.socket);
    let earlier_host = tagged_agent_host(state.path(), &stored.id, 0).await;
    let earlier = write_agent_launch_record(state, &stored.id, 0, &earlier_host);
    assert!(
        agent_host_answers(&earlier_host).await,
        "premise: the earlier run's host answers"
    );
    (current, earlier, earlier_host)
}

/// Wait until reloaded session `stored`'s agent (`exit 0`, so it ends
/// before its session opens) shows as an Error with an identified failed
/// run whose agent has ended, and return what the list shows for it.
///
/// The row carries the run's identity even though the app no longer guards
/// on it once the agent ended: a failed-run guard the app sent while the
/// row still showed the agent alive must keep matching this run (R-399SH).
#[cfg(target_os = "linux")]
pub(super) async fn until_failed_run_shown(
    stored: &StoredDirect,
    runtime: &DirectAgentHandle,
) -> SessionInfo {
    use crate::service::status::entry_info;
    until(
        runtime,
        "the run to fail before its session opened",
        |status| {
            status.agent_running() == Some(false)
                && matches!(status.session_status(), SessionStatus::Error { .. })
        },
    )
    .await;
    let shown = entry_info(&stored.sup.sessions.lock().await[&stored.id]);
    assert!(
        matches!(shown.failed_run(), Some(farhelm_proto::FailedRun::Id(_)))
            && shown.agent_known_ended(),
        "premise: the row identifies its failed run and shows its agent ended: {:?}",
        shown.status
    );
    shown
}

/// The earlier run [`plant_earlier_live_run`] left in `earlier_host`: its
/// agent (`sleep 600`) as it runs now, read over a test connection that is
/// dropped before any Delete looks, for asserting the Delete reaped it.
#[cfg(target_os = "linux")]
async fn earlier_agent_process(earlier_host: &Path) -> crate::hosts::HostProcess {
    let (connection, info) = crate::hosts::agent_client::AgentConnection::connect_with(
        earlier_host,
        crate::hosts::client::ClientDeadlines::default(),
    )
    .await
    .expect("the earlier host answers");
    drop(connection);
    assert!(
        info.child_exit.is_none(),
        "premise: the earlier run's agent runs"
    );
    crate::hosts::HostProcess::current(info.child_pid).expect("premise: the earlier agent runs")
}

/// Assert a guarded Delete of reloaded direct session `stored` ended its
/// earlier run as well as its current one: the row is gone, both agent
/// hosts ended, the earlier run's agent `agent` no longer runs, and both
/// launch records are removed. `what` names the case in failures.
#[cfg(target_os = "linux")]
async fn assert_deleted_with_earlier_run(
    stored: &StoredDirect,
    records: &[&Path],
    earlier_host: &Path,
    agent: crate::hosts::HostProcess,
    what: &str,
) {
    use crate::direct_agent::runtime::tests::agent_host_ended;
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_none(),
        "{what}: the session is deleted"
    );
    assert!(
        agent_host_ended(earlier_host).await,
        "{what}: the earlier host ended"
    );
    assert!(
        agent_host_ended(&stored.socket).await,
        "{what}: the current host ended"
    );
    // `is_running` errs on an unreadable process table, where
    // `HostProcess::current` would read as gone and pass vacuously.
    assert_eq!(
        agent.is_running(),
        Ok(false),
        "{what}: the earlier run's agent was reaped"
    );
    assert!(
        records.iter().all(|record| !record.exists()),
        "{what}: both records went"
    );
}

/// Why: a direct session's current run can have ended while an earlier run
/// of its agent still works in an agent host only a launch record names (a
/// Restart whose end of the old host failed leaves one). The app knows only
/// the latest run, so it shows the agent ended and its Delete carries that
/// guard. Delete used to refuse over the earlier run and send the user to a
/// Restart, which left the session undeletable from the app whenever Restart
/// was unavailable. The maintainer decided such a run, which the user could
/// neither see nor reach, is ended like a leftover background job (R-9BG71,
/// R-QNMRT); the guard still covers the run on screen.
///
/// Specified: a reloaded direct session whose agent has exited, with the
/// launch record of its current run (launch 1, the runtime's host) and of
/// an earlier run (launch 0) whose host is tagged for this session and
/// whose agent still runs. A Delete guarded on the agent having ended (and,
/// in a second case, on nothing being alive) deletes the session, ends both
/// hosts, reaps the earlier run's agent and removes both records.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_ended_agent_delete_ends_an_earlier_run_still_alive_in_its_agent_host() {
    use farhelm_proto::DeleteGuard;

    for guard in [DeleteGuard::AgentEnded, DeleteGuard::NothingAlive] {
        let state = StateDir::new();
        let stored = stored_direct_session_running(&state, "exit 0", launch(None), None).await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        until(&runtime, "the current run's agent to end", |status| {
            status.agent_running() == Some(false)
        })
        .await;
        let (current, earlier, earlier_host) = plant_earlier_live_run(&state, &stored).await;
        let agent = earlier_agent_process(&earlier_host).await;

        let deleted = delete_reply(&stored.sup, &stored.id, guard).await;
        assert!(
            matches!(deleted, ControlMsg::SessionDeleted { .. }),
            "{guard:?}: {deleted:?}"
        );
        assert_deleted_with_earlier_run(
            &stored,
            &[&current, &earlier],
            &earlier_host,
            agent,
            &format!("{guard:?}"),
        )
        .await;
    }
}

/// Why: the app's Delete of a direct session in Error whose agent is not
/// shown ended carries consent to stop only the failed run on screen
/// (`DeleteGuard::FailedRun`), with or without the condition that no tab is
/// open. An earlier run still working in an agent host of its own was never
/// shown; refusing over it left the session undeletable from the app, so it
/// is ended with the session like a leftover background job (R-9BG71,
/// R-QNMRT). The guard still binds the run on screen: a guard naming
/// another run refuses before anything is touched.
///
/// Specified: a reloaded direct session whose current run (launch 1) failed
/// before its session opened, with an earlier run (launch 0) still alive in
/// an agent host tagged for this session. For `FailedRun` with and without
/// the tabs condition: a guard naming a different run is refused as a
/// different agent run, leaving the row, both records, the runtime and the
/// earlier host as they were; the guard naming the row's run then deletes
/// the session, ends both hosts, reaps the earlier run's agent and removes
/// both records.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_run_delete_ends_an_earlier_run_still_alive_with_or_without_tabs() {
    use crate::direct_agent::runtime::tests::agent_host_answers;
    use farhelm_proto::{DeleteGuard, FailedRun};

    for refuse_if_tabs_open in [true, false] {
        let state = StateDir::new();
        let stored = stored_direct_session_running(&state, "exit 0", launch(None), None).await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        let shown = until_failed_run_shown(&stored, &runtime).await;
        let (current, earlier, earlier_host) = plant_earlier_live_run(&state, &stored).await;
        let agent = earlier_agent_process(&earlier_host).await;
        let run = shown.failed_run().unwrap();
        let Some(FailedRun::Id(mut other)) = shown.failed_run() else {
            unreachable!("until_failed_run_shown checked the run");
        };
        other[0] ^= 0xff;

        let refused = delete_reply(
            &stored.sup,
            &stored.id,
            DeleteGuard::FailedRun {
                run: FailedRun::Id(other),
                refuse_if_tabs_open,
            },
        )
        .await;
        assert!(
            matches!(
                &refused,
                ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
                    if message.contains("different agent run")
            ),
            "a guard naming another run refuses (tabs condition {refuse_if_tabs_open}): \
             {refused:?}"
        );
        assert_untouched(&stored, &runtime, &[&current, &earlier]).await;
        assert!(
            agent_host_answers(&earlier_host).await,
            "a refused Delete leaves the earlier run (tabs condition {refuse_if_tabs_open})"
        );

        let guard = DeleteGuard::FailedRun {
            run,
            refuse_if_tabs_open,
        };
        let deleted = delete_reply(&stored.sup, &stored.id, guard).await;
        assert!(
            matches!(deleted, ControlMsg::SessionDeleted { .. }),
            "{guard:?}: {deleted:?}"
        );
        assert_deleted_with_earlier_run(
            &stored,
            &[&current, &earlier],
            &earlier_host,
            agent,
            &format!("{guard:?}"),
        )
        .await;
    }
}

/// Why: the app freezes a direct Error row's failed run into the Stop,
/// Delete or Replace it sends while the row shows the agent possibly alive,
/// and the agent can exit before the supervisor handles that request. The
/// listing then shows the agent ended, and the app's next guard would name
/// no run, but the request already in flight was consent for exactly that
/// run: refusing it as a changed run would leave the user's Stop or Delete
/// failing for no reason, and a Replace with two sessions. A guard naming
/// another run must still be refused (R-9BG71, R-JGQCF).
///
/// Specified: a reloaded direct session whose agent (`exit 0`) fails before
/// its session opened and exits, so the row lists Error with its run and
/// shows the agent ended. A Stop and a Delete naming a different run are
/// refused as a different agent run and leave the row; a Stop naming the
/// listed run, sent as the row drew it before the exit (no ended-agent
/// condition), goes through; and a Delete guarded on that run with open
/// tabs refused deletes the session.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_run_guard_sent_before_its_agent_ended_still_matches_that_run() {
    use super::host_terminals::control_reply;
    use farhelm_proto::{DeleteGuard, FailedRun};

    let state = StateDir::new();
    let stored = stored_direct_session_running(&state, "exit 0", launch(None), None).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    let shown = until_failed_run_shown(&stored, &runtime).await;
    let Some(FailedRun::Id(mut other)) = shown.failed_run() else {
        unreachable!("until_failed_run_shown checked the run");
    };
    other[0] ^= 0xff;
    let other = FailedRun::Id(other);
    let run = shown.failed_run().unwrap();
    // Recovery hides the exit until the tab scan completes. A request
    // already in flight must still match just this run. Hold adoption
    // across the simulated outage so the retry cannot race the assertions.
    {
        let _adoption = stored.sup.host_adoption.lock().await;
        let entry = stored.sup.sessions.lock().await[&stored.id].clone();
        let unread = &entry.session.unread_tabs;
        unread.store(true, std::sync::atomic::Ordering::Release);
        assert!(crate::service::status::entry_info(&entry).unknown_authoritative);
        assert!(crate::service::core::check_failed_run(&entry, run).is_ok());
        assert!(crate::service::core::check_failed_run(&entry, other).is_err());
        unread.store(false, std::sync::atomic::Ordering::Release);
    }
    let stop = |failed_run| ControlMsg::StopSession {
        expected_agent: farhelm_proto::AgentTarget::Exact(None),
        req_id: 2,
        session_id: stored.id.clone(),
        failed_run: Some(failed_run),
        refuse_if_tabs_open: true,
        refuse_if_agent_running: false,
        refuse_if_working: false,
    };
    let different = |reply: &ControlMsg| {
        matches!(
            reply,
            ControlMsg::Error {
                kind: ErrorKind::Conflict,
                message,
                ..
            } if message.contains("different agent run")
        )
    };

    let refused = control_reply(&stored.sup, stop(other)).await;
    assert!(different(&refused), "a Stop for another run: {refused:?}");
    let refused = delete_reply(
        &stored.sup,
        &stored.id,
        DeleteGuard::FailedRun {
            run: other,
            refuse_if_tabs_open: true,
        },
    )
    .await;
    assert!(different(&refused), "a Delete for another run: {refused:?}");
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_some()
    );

    let stopped = control_reply(&stored.sup, stop(run)).await;
    assert!(
        matches!(stopped, ControlMsg::SessionStopped { .. }),
        "the in-flight Stop for the listed run: {stopped:?}"
    );
    let deleted = delete_reply(
        &stored.sup,
        &stored.id,
        DeleteGuard::FailedRun {
            run,
            refuse_if_tabs_open: true,
        },
    )
    .await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "the in-flight Delete for the listed run: {deleted:?}"
    );
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_none()
    );
}

/// Ask for the displayed failed run and all tabs. Both routes owe the
/// same checks, even when success would seal the environment (R-JGQCF).
#[cfg(target_os = "linux")]
async fn delete_failed_run(
    sup: &Arc<Supervisor>,
    id: &str,
    run: farhelm_proto::FailedRun,
    environment: bool,
) -> ControlMsg {
    let request = if environment {
        ControlMsg::DeleteSessionOrSeal {
            expected_agent_instance: None,
            req_id: 1,
            session_id: id.into(),
            failed_run: Some(run),
        }
    } else {
        ControlMsg::DeleteSession {
            expected_agent_instance: None,
            force_damaged_records: false,
            req_id: 1,
            session_id: id.into(),
            guard: farhelm_proto::DeleteGuard::FailedRun {
                run,
                refuse_if_tabs_open: false,
            },
            refuse_if_agent_request_in_flight: false,
            bulk_replace: false,
        }
    };
    super::host_terminals::control_reply_within(sup, request, WAIT).await
}

/// Keep the agent alive after it fails initialization. Otherwise the app
/// would ask to delete an ended session and never send a failed-run guard.
#[cfg(target_os = "linux")]
pub(super) fn incompatible_agent() -> String {
    SH_AGENT.replace(r#""protocolVersion":1"#, r#""protocolVersion":2"#)
}

/// Wait for a failed chat that still has a running agent. A refusal for
/// an unidentified run would tell us nothing about the tab guard.
#[cfg(target_os = "linux")]
pub(super) async fn live_failed_run(
    sup: &Supervisor,
    id: &str,
    runtime: &DirectAgentHandle,
) -> farhelm_proto::FailedRun {
    until(
        runtime,
        "the still-running agent to fail initialization",
        |status| {
            status.agent_running() == Some(true)
                && matches!(status.session_status(), SessionStatus::Error { .. })
        },
    )
    .await;
    let shown = crate::service::status::entry_info(&sup.sessions.lock().await[id]);
    let Some(run @ farhelm_proto::FailedRun::Id(_)) = shown.failed_run_guard() else {
        panic!(
            "premise: the row must guard its failed run: {:?}",
            shown.status
        );
    };
    run
}

/// Start a real tab before reload so that the supervisor can either
/// adopt it or find it already frozen. The child carries the shell's
/// markers, the only sweep evidence available in the second case.
/// A test that restarts the agent needs a UUID for the tab. The sweep
/// ignores malformed tab markers, so a shell with just the session
/// marker would be swept as a legacy agent.
#[cfg(target_os = "linux")]
pub(super) async fn recorded_shell(
    state: &StateDir,
    id: &str,
    tab_id: &str,
) -> (crate::hosts::HostProcess, crate::hosts::HostProcess) {
    use crate::hosts::{self, HostProcess};
    let child = hosts::ChildSpec {
        argv: vec!["/bin/sleep".into(), "600".into()],
        cwd: state.path().into(),
        env: vec![
            (crate::launch::SESSION_ID_ENV_VAR.into(), id.into()),
            (crate::launch::TAB_ID_ENV_VAR.into(), tab_id.into()),
        ],
        size: terminal_host::protocol::Size { cols: 80, rows: 24 },
        journal_cap: hosts::DEFAULT_JOURNAL_CAP,
        initial_snapshot: None,
    };
    let tag = hosts::HostTag {
        session_id: id.into(),
        created_ns: hosts::tag::creation_stamp(),
        role: hosts::HostRole::Tab {
            number: None,
            tab_id: tab_id.into(),
            scoped: false,
        },
    };
    let start = hosts::start_host(
        &hosts::test_program::unit_test_host_program(),
        state.path(),
        hosts::free_host_name(state.path()).unwrap(),
        child,
        &tag,
    )
    .expect("start a tab");
    let path = crate::launch::tab_host_record_path(state.path(), id, tab_id);
    let record = super::super::host_launch::LaunchHostRecord {
        socket: start.name().clone(),
        starter: start.starter().expect("the first stage runs"),
    };
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, record.encode()).unwrap();
    let spawned = start.finish().await.expect("the tab started");
    let mut connection = hosts::HostConnection::connect(&spawned.socket)
        .await
        .unwrap();
    let info = connection.info().await.unwrap();
    assert!(info.child_exit.is_none());
    (
        connection.peer().expect("the tab host's process"),
        HostProcess::current(info.child_pid).expect("the tab's shell runs"),
    )
}

/// A warning covering tabs suffices both for a tab the supervisor
/// adopted and one already frozen at reload (R-9BG71). Verify the two
/// real hosts, their children and both records go with the failed chat,
/// including when it is the last session in an environment. A sealed
/// reply alone would hide a teardown failure in its notice.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_run_delete_ends_verified_frozen_tabs() {
    use crate::direct_agent::runtime::tests::{agent_host_ended, agent_host_in};
    use crate::hosts::{Liveness, Unavailability};
    for environment in [false, true] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let agent = agent_host_in(state.path(), &id, 0, &incompatible_agent(), launch(None)).await;
        // The row is enough for reload to find the agent, but Delete
        // settles the host through its launch record.
        let agent_record = write_agent_launch_record(&state, &id, 0, &agent);
        plant_row(&state, confirmed_direct_row(&id, &agent), None).await;
        let (recorded, first) = recorded_shell(&state, &id, "t1").await;
        let (adopted, second) = recorded_shell(&state, &id, "t2").await;
        let _frozen_at_reload = HeldStopped::stop(recorded.pid).await;
        let sup = restarted_supervisor(&state).await;
        let runtime = published_runtime(&sup, &id).await;
        let run = live_failed_run(&sup, &id, &runtime).await;
        let placeholder = sup
            .tab_host_for_test(&id, "t1")
            .await
            .expect("a listed placeholder");
        assert!(placeholder.is_startup_placeholder());
        assert!(matches!(
            placeholder.liveness(),
            Liveness::Unavailable { .. }
        ));
        let host = sup
            .tab_host_for_test(&id, "t2")
            .await
            .expect("an adopted tab");
        assert_eq!(host.adopted_process(), Some(adopted));
        let _frozen_after_reload = HeldStopped::stop(adopted.pid).await;
        // Inject the result of losing contact, so the test does not
        // depend on the runtime's probe schedule.
        host.abort();
        let entry = sup.sessions.lock().await[&id].clone();
        {
            let mut tabs = entry.session.host_tabs.lock().unwrap();
            let tab = tabs.iter_mut().find(|tab| tab.tab_id == "t2").unwrap();
            tab.host = host.unavailable_again(Unavailability::Busy, None);
            assert_eq!(tab.host.adopted_process(), Some(adopted));
        }
        assert_eq!(sup.session_tabs(&entry).len(), 2);
        let processes = [recorded, first, adopted, second];
        for process in processes {
            assert_eq!(process.is_running(), Ok(true), "premise: {process:?}");
        }
        let reply = delete_failed_run(&sup, &id, run, environment).await;
        assert!(
            matches!(
                (environment, &reply),
                (false, ControlMsg::SessionDeleted { .. })
                    | (
                        true,
                        ControlMsg::SessionDeletedOrSealed {
                            outcome: farhelm_proto::SealOutcome::Sealed,
                            notice: None,
                            ..
                        }
                    )
            ),
            "{reply:?}"
        );
        assert_eq!(sup.store.is_sealed().await.unwrap(), environment);
        assert!(sup.store.session(&id).await.unwrap().is_none());
        assert!(agent_host_ended(&agent).await);
        assert!(!agent_record.exists());
        for process in processes {
            assert_eq!(process.is_running(), Ok(false), "{process:?}");
        }
        for tab in ["t1", "t2"] {
            assert!(!crate::launch::tab_host_record_path(state.path(), &id, tab).exists());
        }
    }
}

/// Losing a tab's socket doesn't lose the process we adopted. An
/// unconditional Delete can still end it. Beside a damaged record, ask
/// for the stronger confirmation up front and still end the frozen tab.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_gone_tab_and_a_frozen_tab_beside_damage_get_the_right_confirmation() {
    use crate::direct_agent::runtime::tests::{agent_host_ended, agent_host_in};
    use crate::hosts::{HostTerminal, Unavailability};
    use farhelm_proto::DeleteGuard;
    for gone in [true, false] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let agent = agent_host_in(state.path(), &id, 0, &incompatible_agent(), launch(None)).await;
        let agent_record = write_agent_launch_record(&state, &id, 0, &agent);
        plant_row(&state, confirmed_direct_row(&id, &agent), None).await;
        let (adopted, shell) = recorded_shell(&state, &id, "t1").await;
        let sup = restarted_supervisor(&state).await;
        let runtime = published_runtime(&sup, &id).await;
        let run = live_failed_run(&sup, &id, &runtime).await;
        let host = sup.tab_host_for_test(&id, "t1").await.unwrap();
        assert_eq!(host.adopted_process(), Some(adopted));
        let _frozen = HeldStopped::stop(adopted.pid).await;
        host.abort();
        let damaged = crate::launch::tab_host_record_path(state.path(), &id, "t2");
        // Pin the runtime's observation while the host is stopped. It
        // can't reconnect or exit while the supervisor checks the guard.
        let entry = sup.sessions.lock().await[&id].clone();
        {
            let mut tabs = entry.session.host_tabs.lock().unwrap();
            let tab = tabs.iter_mut().find(|tab| tab.tab_id == "t1").unwrap();
            tab.host = if gone {
                std::fs::remove_file(host.socket()).unwrap();
                HostTerminal::gone(host.socket(), Some(&host))
            } else {
                std::fs::write(&damaged, "damaged").unwrap();
                host.unavailable_again(Unavailability::Busy, None)
            };
            assert_eq!(tab.host.adopted_process(), Some(adopted));
        }
        assert_eq!(sup.session_tabs(&entry).is_empty(), gone);
        assert_eq!(shell.is_running(), Ok(true));
        let guard = DeleteGuard::FailedRun {
            run,
            refuse_if_tabs_open: true,
        };
        let reply = delete_reply(&sup, &id, guard).await;
        let ControlMsg::Error { kind, message, .. } = &reply else {
            panic!("expected the tab to block Delete: {reply:?}");
        };
        if gone {
            assert_eq!(*kind, ErrorKind::DeleteNeedsUnconditional, "{message}");
            assert!(message.contains("lost its connection"), "{message}");
        } else {
            assert_eq!(*kind, ErrorKind::DeleteNeedsForce, "{message}");
            assert!(message.contains(damaged.to_str().unwrap()), "{message}");
        }
        super::host_terminals::assert_delete_advice(message, true);
        assert_eq!(adopted.is_running(), Ok(true));
        assert_eq!(shell.is_running(), Ok(true));
        let reply =
            super::host_terminals::delete_with_force(&sup, &id, DeleteGuard::Unconditional, !gone)
                .await;
        assert!(
            matches!(reply, ControlMsg::SessionDeleted { .. }),
            "{reply:?}"
        );
        assert_eq!(adopted.is_running(), Ok(false));
        assert_eq!(shell.is_running(), Ok(false));
        assert!(agent_host_ended(&agent).await);
        assert!(sup.store.session(&id).await.unwrap().is_none());
        assert!(!agent_record.try_exists().unwrap() && !damaged.try_exists().unwrap());
        assert!(
            !crate::launch::tab_host_record_path(state.path(), &id, "t1")
                .try_exists()
                .unwrap()
        );
    }
}

/// A matching run never authorizes ending an unidentified process or
/// a tab the strip hid. Both Deletes must refuse before sealing or
/// stopping the agent. Only the hidden tab has an adopted process
/// that an unconditional Delete can reach.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_run_delete_refuses_unverified_hosts_before_sealing() {
    use crate::hosts::{HostProcess, HostTerminal, Unavailability};
    let state = StateDir::new();
    let stored =
        stored_direct_session_running(&state, &incompatible_agent(), launch(None), None).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    let run = live_failed_run(&stored.sup, &stored.id, &runtime).await;
    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    let process = HostProcess::current(std::process::id()).expect("this process");
    let socket = crate::hosts::HostName::random()
        .unwrap()
        .socket_in(&crate::hosts::ensure_hosts_dir(state.path()).unwrap());
    assert!(
        !socket.try_exists().unwrap(),
        "no host can answer with a tag"
    );
    for (host, hidden, reason) in [
        (
            HostTerminal::unnamed_at_for_test(&socket, Unavailability::Busy),
            false,
            "a terminal tab cannot be read",
        ),
        (
            HostTerminal::gone_for_test(process),
            true,
            "lost its connection",
        ),
    ] {
        assert!(!host.is_startup_placeholder());
        assert_eq!(host.adopted_process(), hidden.then_some(process));
        entry
            .session
            .host_tabs
            .lock()
            .unwrap()
            .push(super::super::host_tabs::HostTab {
                number: None,
                tab_id: "t1".into(),
                created_ns: 1,
                scoped: false,
                host,
                shell_reaped: false,
                end_failed: false,
                host_ended: false,
                failed_ends: 0,
                retry_at: None,
            });
        assert_eq!(stored.sup.session_tabs(&entry).is_empty(), hidden);
        for environment in [false, true] {
            let reply = delete_failed_run(&stored.sup, &stored.id, run, environment).await;
            let ControlMsg::Error { kind, message, .. } = &reply else {
                panic!("expected a refusal for {reason}: {reply:?}");
            };
            assert_eq!(
                *kind,
                if hidden {
                    ErrorKind::DeleteNeedsUnconditional
                } else {
                    ErrorKind::Conflict
                },
                "{message}"
            );
            assert!(message.contains(reason), "{message}");
            assert!(!message.contains("try again"), "{message}");
            super::host_terminals::assert_delete_advice(message, hidden && !environment);
            assert_untouched(&stored, &runtime, &[]).await;
            assert_eq!(runtime.status().agent_running(), Some(true));
            assert!(!stored.sup.store.is_sealed().await.unwrap());
        }
        if !hidden {
            // Permission to stop everything cannot identify the process.
            // Even force must refuse before taking down the agent.
            for force in [false, true] {
                let reply = super::host_terminals::delete_with_force(
                    &stored.sup,
                    &stored.id,
                    farhelm_proto::DeleteGuard::Unconditional,
                    force,
                )
                .await;
                assert!(
                    matches!(&reply, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. }
                    if message.contains(reason)),
                    "{reply:?}"
                );
                assert_untouched(&stored, &runtime, &[]).await;
                assert_eq!(runtime.status().agent_running(), Some(true));
            }
        }
        entry.session.host_tabs.lock().unwrap().clear();
    }
}

/// Delete needs neither socket directory when its only terminal is
/// already adopted. A refused agent folder must not block an unrelated
/// terminal, and the terminal's own record must not cause a second
/// connection to a socket its runtime already holds (R-9K9QQ, R-K6QFQ).
#[farhelm_testtrace::test]
async fn delete_checks_only_the_socket_directories_it_needs() {
    use crate::hosts::terminal::test_host::adopt_test_host_at;
    use crate::hosts::{HostName, HostRole, HostTag, ensure_agents_dir, ensure_hosts_dir};
    use std::os::unix::fs::PermissionsExt;

    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let terminals = ensure_hosts_dir(state.path()).unwrap();
    let agents = ensure_agents_dir(state.path()).unwrap();
    let name = HostName::random().unwrap();
    let socket = name.socket_in(&terminals);
    let tag = HostTag {
        session_id: "s1".into(),
        created_ns: 1,
        role: HostRole::Agent {
            generation: 0,
            agent_instance: None,
        },
    }
    .encode()
    .unwrap();
    let (host, peer) = adopt_test_host_at(&socket, tag, None).await;
    assert!(host.adopted_process().is_some());
    let record = super::super::host_launch::LaunchHostRecord {
        socket: name,
        starter: super::host_terminals::ended_starter(),
    };
    let launch = LaunchArtifacts::for_launch(state.path(), "s1", 0);
    std::fs::create_dir_all(launch.host().parent().unwrap()).unwrap();
    std::fs::write(launch.host(), record.encode()).unwrap();
    let _claim = sup.lifecycle_locks.claim("s1").await;
    for (dir, check) in [
        (
            agents,
            crate::hosts::existing_agents_dir as fn(&std::path::Path) -> _,
        ),
        (terminals, crate::hosts::existing_hosts_dir),
    ] {
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o750)).unwrap();
        assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o777, 0o750);
        assert!(check(state.path()).is_err(), "the folder check must refuse");
        assert_eq!(peer.connections(), 1, "only the adoption connected");
        sup.session_hosts(
            "s1",
            Some(&host),
            None,
            vec![],
            WAIT,
            super::super::DeleteMode::Ordinary,
        )
        .await
        .expect("the refused folder is not used");
        assert_eq!(peer.connections(), 1, "the runtime kept its connection");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    peer.close().await;
}

/// A tab record names a socket in a directory that has lost its privacy.
/// Even forcing past a damaged record cannot vouch for the listener. Check the
/// first-stage fence separately from the connection, since it can signal
/// a process before a single connection attempt (R-9K9QQ).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_refused_terminal_directory_blocks_every_delete_before_contact() {
    use crate::hosts::terminal::test_host::start_test_host_at;
    use crate::hosts::{HostName, HostProcess, ensure_hosts_dir};
    use farhelm_proto::DeleteGuard;
    use std::os::unix::fs::PermissionsExt;

    let state = StateDir::new();
    let fencing = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let faults = FaultHooks {
        launch_starter_waiting: Some(Arc::new({
            let fencing = Arc::clone(&fencing);
            move || fencing.store(true, std::sync::atomic::Ordering::SeqCst)
        })),
        ..Default::default()
    };
    let stored = stored_direct_session_with(&state, "exit 0", launch(None), None, faults).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    let run = until_failed_run_shown(&stored, &runtime)
        .await
        .failed_run()
        .unwrap();
    let dir = ensure_hosts_dir(state.path()).unwrap();
    let name = HostName::random().unwrap();
    let socket = name.socket_in(&dir);
    let starter = stand_in_first_stage(&socket);
    let process = HostProcess::current(starter.0.id()).expect("the first stage runs");
    let peer = start_test_host_at(&socket, Vec::new(), true);
    let child = HostProcess::current(peer.child_pid()).expect("the tab's child runs");
    let record = super::super::host_launch::LaunchHostRecord {
        socket: name,
        starter: process,
    };
    let path = crate::launch::tab_host_record_path(state.path(), &stored.id, "t1");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, record.encode()).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o750)).unwrap();
    assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o777, 0o750);
    let damaged = crate::launch::tab_host_record_path(state.path(), &stored.id, "t2");
    std::fs::write(&damaged, b"").unwrap();
    let forced = super::host_terminals::delete_with_force(
        &stored.sup,
        &stored.id,
        DeleteGuard::Unconditional,
        true,
    )
    .await;
    assert!(
        matches!(&forced, ControlMsg::Error { kind: ErrorKind::Conflict, message, .. } if message.contains("0700")),
        "{forced:?}"
    );
    assert_untouched(&stored, &runtime, &[&path, &damaged]).await;

    // The environment route can seal with or without a failed-run guard.
    // It has no ended-agent variant.
    for guard in [
        DeleteGuard::AgentEnded,
        DeleteGuard::FailedRun {
            run,
            refuse_if_tabs_open: false,
        },
        DeleteGuard::Unconditional,
    ] {
        for environment in [false, true] {
            let reply = match (environment, guard) {
                (false, _) => delete_reply(&stored.sup, &stored.id, guard).await,
                (true, DeleteGuard::AgentEnded) => continue,
                (true, _) => {
                    super::host_terminals::control_reply(
                        &stored.sup,
                        ControlMsg::DeleteSessionOrSeal {
                            expected_agent_instance: None,
                            req_id: 1,
                            session_id: stored.id.clone(),
                            failed_run: (guard != DeleteGuard::Unconditional).then_some(run),
                        },
                    )
                    .await
                }
            };
            let ControlMsg::Error {
                kind: ErrorKind::Conflict,
                message,
                ..
            } = &reply
            else {
                panic!("the directory must refuse {guard:?}: {reply:?}");
            };
            assert!(
                message.contains("0700") && !message.contains("try again"),
                "{message}"
            );
            assert!(!fencing.load(std::sync::atomic::Ordering::SeqCst));
            assert_eq!(process.is_running(), Ok(true));
            assert_eq!(peer.connections(), 0);
            assert!(!peer.shutdown_seen());
            assert_eq!(child.is_running(), Ok(true));
            assert_untouched(&stored, &runtime, &[&path]).await;
            assert!(!stored.sup.store.is_sealed().await.unwrap());
        }
    }
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    peer.close().await;
}

/// Why: a Delete drawn from a failed run on screen names that run rather
/// than an ended agent. If the run's host goes before the request arrives,
/// the request falls back to the checks of an ended agent, and must then
/// treat a hung tab as those do: end it when the user was told about the
/// tabs and Farhelm knows its process (R-9BG71).
///
/// Specified: a reloaded direct session whose agent failed and whose agent
/// host is then killed, with one tab whose host does not answer usefully,
/// and a Delete guarded on that run whose warning covered the tabs. When
/// the tab's runtime had adopted its host, the guard passes and teardown
/// keeps the tab's shell as a root. For a placeholder, the stand-in
/// server runs inside this test process. Its command line cannot verify
/// it as the recorded host, so both routes must refuse before teardown.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_run_delete_whose_host_went_away_treats_a_hung_tab_as_an_ended_agents() {
    use super::super::host_launch::LaunchHostRecord;
    use super::super::host_tabs::HostTab;
    use super::host_terminals::wait_for;
    use crate::hosts::terminal::test_host::{adopt_test_host_at, start_test_host_at};
    use crate::hosts::{
        HostName, HostRole, HostTag, HostTerminal, Liveness, Unavailability, ensure_hosts_dir,
    };

    for adopted in [true, false] {
        let state = StateDir::new();
        let stored = stored_direct_session_running(&state, "exit 0", launch(None), None).await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        let run = until_failed_run_shown(&stored, &runtime)
            .await
            .failed_run()
            .expect("the row names its failed run");
        let agent_host = runtime.adopted_process().expect("the runtime's own host");
        // SAFETY: `kill` takes no pointers; the pid is this test's own agent
        // host, as the runtime that adopted it identified it.
        unsafe { libc::kill(agent_host.pid as libc::pid_t, libc::SIGKILL) };
        until(&runtime, "the runtime to read its host as gone", |status| {
            status.host_missing()
        })
        .await;

        let name = HostName::random().expect("a socket name");
        let socket = name.socket_in(&ensure_hosts_dir(state.path()).expect("the socket directory"));
        let tag = HostTag {
            session_id: stored.id.clone(),
            created_ns: 1,
            role: HostRole::Tab {
                number: None,
                tab_id: "t1".into(),
                scoped: false,
            },
        }
        .encode()
        .expect("the tab's tag");
        let record = LaunchHostRecord {
            socket: name,
            starter: super::host_terminals::ended_starter(),
        };
        let path = crate::launch::tab_host_record_path(state.path(), &stored.id, "t1");
        std::fs::create_dir_all(path.parent().unwrap()).expect("the launch directory");
        std::fs::write(&path, record.encode()).expect("the tab's record");
        let (host, peer) = if adopted {
            let (host, peer) = adopt_test_host_at(&socket, tag, None).await;
            peer.become_unreadable();
            wait_for(&host, "the tab becoming unreadable", |host| {
                matches!(host.liveness(), Liveness::Unavailable { .. })
            })
            .await;
            (host, peer)
        } else {
            // A reason the background retries leave alone.
            let reason = Unavailability::Unidentified("not adopted at startup".into());
            let peer = start_test_host_at(&socket, tag, true);
            (HostTerminal::unavailable(&socket, reason, None), peer)
        };
        let entry = stored.sup.sessions.lock().await[&stored.id].clone();
        entry.session.host_tabs.lock().unwrap().push(HostTab {
            number: None,
            tab_id: "t1".into(),
            created_ns: 1,
            scoped: false,
            host,
            shell_reaped: false,
            end_failed: false,
            host_ended: false,
            failed_ends: 0,
            retry_at: None,
        });

        if !adopted {
            for environment in [false, true] {
                let reply = delete_failed_run(&stored.sup, &stored.id, run, environment).await;
                let ControlMsg::Error { message, .. } = &reply else {
                    panic!("expected the stand-in to fail verification: {reply:?}");
                };
                assert!(
                    message.contains("not the terminal host") && !message.contains("try again"),
                    "{message}"
                );
                assert!(!stored.sup.store.is_sealed().await.unwrap());
                assert!(
                    stored
                        .sup
                        .store
                        .session(&stored.id)
                        .await
                        .unwrap()
                        .is_some()
                );
                assert!(path.exists() && !peer.shutdown_seen());
            }
            continue;
        }
        let _admission = stored.sup.working_copy_operations.lock().await;
        let _lifecycle = stored.sup.lifecycle_locks.claim(&stored.id).await;
        let (refused, hosts) = stored
            .sup
            .still_alive_for_delete(
                &entry,
                farhelm_proto::DeleteGuard::FailedRun {
                    run,
                    refuse_if_tabs_open: false,
                },
                crate::service::core::DeleteMode::Ordinary,
            )
            .await
            .expect("the check itself succeeds");
        assert_eq!(refused, None);
        assert!(hosts.is_some(), "the guarded Delete settled its hosts");
        let Ok(prepared) = stored.sup.prepare_teardown(&entry, &stored.id, hosts).await else {
            panic!("the user agreed to close this tab");
        };
        let roots: Vec<u32> = prepared.tab_roots().iter().map(|root| root.pid).collect();
        assert_eq!(roots, [peer.child_pid()]);
    }
}

/// Why: Delete shuts each verified earlier-run host down over the
/// connection its preflight checked, so it never ends a replacement at the
/// socket (R-FYA95). When that host dies between the preflight and the end,
/// the kept connection breaks and its shutdown cannot be confirmed; the
/// host is gone all the same, and failing the Delete then would keep a
/// session whose teardown is done for a retry that has nothing left to do.
/// A host that still answers must stay an unconfirmed end.
///
/// Specified: a reloaded direct session (current run at launch 1, its
/// agent ended) with an earlier run (launch 0) alive in an agent host
/// tagged for this session; Delete with consent to stop the agent (no
/// tabs). When the earlier host and its agent are killed after the
/// preflight has checked them (at the live-tab count, which follows it),
/// the Delete deletes the session and the earlier host is found ended.
/// When instead every shutdown is reported unconfirmed and the earlier host
/// keeps running, Delete reports an unconfirmed agent process shutdown
/// without exposing the socket path. The row stays and the earlier host still
/// answers.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_delete_counts_an_earlier_host_that_died_after_its_check_as_ended() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_ended};
    use farhelm_proto::DeleteGuard;
    use std::sync::Mutex as StdMutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    for dies in [true, false] {
        // The earlier host's pids, once known, for the gate to kill; and
        // whether the shutdown fault still reports every end unconfirmed.
        let victims: Arc<StdMutex<Option<(libc::pid_t, libc::pid_t)>>> =
            Arc::new(StdMutex::new(None));
        let armed = Arc::new(AtomicBool::new(true));
        let (gate_victims, fault_armed) = (Arc::clone(&victims), Arc::clone(&armed));
        let faults = if dies {
            FaultHooks {
                delete_tab_count_gate: Some(Arc::new(move || {
                    let victims = *gate_victims.lock().unwrap();
                    Box::pin(async move {
                        if let Some((host, child)) = victims {
                            kill_until_gone(host, child).await;
                        }
                    })
                })),
                ..FaultHooks::default()
            }
        } else {
            FaultHooks {
                agent_host_shutdown_fault: Some(Arc::new(move || {
                    if fault_armed.load(Ordering::SeqCst) {
                        Err("the host stopped answering".to_string())
                    } else {
                        Ok(())
                    }
                })),
                ..FaultHooks::default()
            }
        };
        let state = StateDir::new();
        let stored = stored_direct_session_with(&state, "exit 0", launch(None), None, faults).await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        until(&runtime, "the current run's agent to end", |status| {
            status.agent_running() == Some(false)
        })
        .await;
        let (_, earlier, earlier_host) = plant_earlier_live_run(&state, &stored).await;
        // A test connection to a host no runtime holds, for its pids.
        let (connection, info) = crate::hosts::agent_client::AgentConnection::connect_with(
            &earlier_host,
            crate::hosts::client::ClientDeadlines::default(),
        )
        .await
        .expect("the earlier host answers");
        drop(connection);
        *victims.lock().unwrap() = Some((
            libc::pid_t::try_from(info.host_pid).unwrap(),
            libc::pid_t::try_from(info.child_pid).unwrap(),
        ));

        let reply = delete_reply(&stored.sup, &stored.id, DeleteGuard::NoTabs).await;
        if dies {
            assert!(
                matches!(reply, ControlMsg::SessionDeleted { .. }),
                "a host gone by its end counts as ended: {reply:?}"
            );
            assert!(
                stored
                    .sup
                    .store
                    .session(&stored.id)
                    .await
                    .unwrap()
                    .is_none()
            );
            assert!(agent_host_ended(&earlier_host).await);
            assert!(!earlier.exists(), "the earlier record went");
        } else {
            let ControlMsg::Error { kind, message, .. } = &reply else {
                panic!("an unconfirmed end of a live host fails the Delete: {reply:?}");
            };
            assert_eq!(*kind, ErrorKind::Internal, "{message}");
            assert!(
                !message.contains(&earlier_host.display().to_string())
                    && !message.contains("terminal host")
                    && message
                        .contains("could not confirm that this session's agent process ended")
                    && message.contains("did not confirm its shutdown"),
                "{message}"
            );
            assert!(
                stored
                    .sup
                    .store
                    .session(&stored.id)
                    .await
                    .unwrap()
                    .is_some()
            );
            assert!(
                agent_host_answers(&earlier_host).await,
                "the earlier host still runs"
            );
            armed.store(false, Ordering::SeqCst);
            let deleted = delete_reply(&stored.sup, &stored.id, DeleteGuard::NoTabs).await;
            assert!(
                matches!(deleted, ControlMsg::SessionDeleted { .. }),
                "cleanup: {deleted:?}"
            );
        }
    }
}

/// Kill the agent host `host` and its agent `child` with SIGKILL, and wait
/// until the host is no longer a live process: dead or a zombie, whose
/// listening socket the kernel has closed and whose command line (which
/// names the socket, and keeps the client from calling the socket gone)
/// reads empty. A process's end announces nothing a test can wait on, so
/// this polls through the shared helper, bounded by that helper's own
/// wait (`host_terminals`' `WAIT`).
#[cfg(target_os = "linux")]
async fn kill_until_gone(host: libc::pid_t, child: libc::pid_t) {
    // SAFETY: `kill` takes no pointers; both pids are the test's own
    // earlier host and its agent, read from that host just before.
    unsafe {
        libc::kill(child, libc::SIGKILL);
        libc::kill(host, libc::SIGKILL);
    }
    let cmdline = format!("/proc/{host}/cmdline");
    super::host_terminals::poll_until("the killed host to end", || {
        !std::fs::read(&cmdline).is_ok_and(|line| !line.is_empty())
    })
    .await;
}

/// An agent or terminal host held stopped with SIGSTOP for as long as this
/// lives: it keeps its socket bound but answers nothing, as a wedged or
/// debugger-stopped host does. Dropping it sends SIGCONT, so a test that
/// fails before the host ends leaves an ordinary running host for
/// its state directory's cleanup, never a stopped one.
#[cfg(target_os = "linux")]
pub(super) struct HeldStopped(crate::hosts::HostProcess);

#[cfg(target_os = "linux")]
impl HeldStopped {
    /// Stop `host` and wait until the kernel reports it stopped (state `T`
    /// in `/proc/<pid>/stat`), since SIGSTOP lands asynchronously and the
    /// tests' premise is a host that answers nothing.
    pub(super) async fn stop(host: u32) -> Self {
        let held = Self::stop_now(host);
        held.until_stopped().await;
        held
    }

    /// Send SIGSTOP to `host` without waiting for it to land: for a
    /// fixture hook that cannot await. The caller awaits
    /// [`Self::until_stopped`] before relying on the host being stopped.
    fn stop_now(host: u32) -> Self {
        let process =
            crate::hosts::HostProcess::current(host).expect("premise: the host to stop runs");
        let pid = libc::pid_t::try_from(host).unwrap();
        // SAFETY: `kill` takes no pointers. `pid` is a host this test
        // started and read back from that host or its runtime.
        assert_eq!(
            unsafe { libc::kill(pid, libc::SIGSTOP) },
            0,
            "stop the host"
        );
        Self(process)
    }

    /// Wait until the kernel reports the held process stopped.
    async fn until_stopped(&self) {
        let stat = format!("/proc/{}/stat", self.0.pid);
        super::host_terminals::poll_until("the host to show as stopped", || {
            std::fs::read_to_string(&stat).is_ok_and(|stat| {
                // The state follows the parenthesised command name.
                stat.rsplit_once(") ")
                    .is_some_and(|(_, rest)| rest.starts_with('T'))
            })
        })
        .await;
    }

    /// The pid of the one agent host process serving a socket under
    /// `state`: the process whose command line holds `--socket` and a path
    /// inside that state directory. A fixture hook knows the state
    /// directory but not the socket, and a test's state directory is its
    /// own, so exactly one such process is the test's host.
    fn host_in(state: &Path) -> u32 {
        let state = state.to_string_lossy().into_owned();
        let found: Vec<u32> = std::fs::read_dir("/proc")
            .expect("the process table")
            .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
            .filter(|pid| {
                std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|line| {
                    let args: Vec<String> = line
                        .split(|byte| *byte == 0)
                        .map(|arg| String::from_utf8_lossy(arg).into_owned())
                        .collect();
                    args.windows(2)
                        .any(|pair| pair[0] == "--socket" && pair[1].starts_with(&state))
                })
            })
            .collect();
        assert_eq!(
            found.len(),
            1,
            "premise: one agent host under {state}: {found:?}"
        );
        found[0]
    }
}

#[cfg(target_os = "linux")]
impl Drop for HeldStopped {
    fn drop(&mut self) {
        // Only the very process stopped: a host Delete ended was reparented
        // by its first stage and reaped elsewhere, so its pid may already
        // name an unrelated process, which the start identity tells apart.
        if self.0.is_running() == Ok(true) {
            // SAFETY: as in `stop`; the pid is still that host.
            unsafe {
                libc::kill(libc::pid_t::try_from(self.0.pid).unwrap(), libc::SIGCONT);
            }
        }
    }
}

/// Why: Delete used to end an agent host only over the protocol, so an
/// earlier run's host that was stopped or wedged (bound to its socket but
/// answering nothing) kept the session undeletable even unconditionally,
/// while a terminal host in that state gets the verified signal (R-JTD92,
/// R-FYA95). A guarded Delete still cannot tell whether that earlier run is
/// alive, so it must keep refusing; only the unconditional one ends it.
/// That holds for the failed-run guard whose warning covered every tab
/// too. Consent to close a frozen tab never covers an unreadable agent
/// host (R-9BG71), even on the route that can seal the environment.
///
/// Specified: a reloaded direct session whose current run failed before its
/// session opened and whose agent has exited, with its current run's record
/// and an earlier run's (launch 0), whose host is tagged for this session
/// and then held stopped with SIGSTOP. A Delete guarded on the agent having
/// ended, one guarded on no open tabs, and one guarded on the failed run
/// shown with and without the tabs condition, are each refused with a
/// message explaining the uncertainty without naming the socket, blaming a
/// terminal host or suggesting another try. Only ordinary Delete mentions
/// the app. The row, both records and the runtime stay, and the stopped host still runs.
/// An unconditional Delete then deletes the session: the stopped host's
/// process is gone, the current host ended and both records removed.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_stopped_earlier_agent_host_is_guarded_and_then_signalled() {
    use crate::direct_agent::runtime::tests::agent_host_ended;
    use crate::hosts::HostProcess;
    use farhelm_proto::DeleteGuard;

    let state = StateDir::new();
    let stored = stored_direct_session_running(&state, "exit 0", launch(None), None).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    let shown = until_failed_run_shown(&stored, &runtime).await;
    let run = shown.failed_run().unwrap();
    let (current, earlier, earlier_host) = plant_earlier_live_run(&state, &stored).await;
    // A test connection to a host no runtime holds, for its pid.
    let (connection, info) = crate::hosts::agent_client::AgentConnection::connect_with(
        &earlier_host,
        crate::hosts::client::ClientDeadlines::default(),
    )
    .await
    .expect("the earlier host answers");
    drop(connection);
    let host = info.host_pid;
    let _stopped = HeldStopped::stop(host).await;

    for guard in [
        Some(DeleteGuard::AgentEnded),
        Some(DeleteGuard::NoTabs),
        Some(DeleteGuard::FailedRun {
            run,
            refuse_if_tabs_open: true,
        }),
        Some(DeleteGuard::FailedRun {
            run,
            refuse_if_tabs_open: false,
        }),
        None,
    ] {
        let refused = match guard {
            Some(guard) => delete_reply(&stored.sup, &stored.id, guard).await,
            None => delete_failed_run(&stored.sup, &stored.id, run, true).await,
        };
        let ControlMsg::Error {
            kind: ErrorKind::DeleteNeedsUnconditional,
            message,
            ..
        } = &refused
        else {
            panic!("a guarded Delete is refused ({guard:?}): {refused:?}");
        };
        super::host_terminals::assert_delete_advice(message, guard.is_some());
        assert!(
            !message.contains(&earlier_host.display().to_string())
                && !message.contains("terminal host")
                && message.contains("cannot tell whether this session's agent is still running"),
            "the refusal explains the uncertainty ({guard:?}): {message}"
        );
        assert!(!message.contains("try again"), "{message}");
        assert!(!stored.sup.store.is_sealed().await.unwrap());
        assert_untouched(&stored, &runtime, &[&current, &earlier]).await;
        assert!(
            HostProcess::current(host).is_some(),
            "a refused Delete leaves the stopped host ({guard:?})"
        );
    }

    let deleted = delete_reply(&stored.sup, &stored.id, DeleteGuard::Unconditional).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        HostProcess::current(host).is_none(),
        "the stopped earlier host was ended by its signal"
    );
    assert!(
        agent_host_ended(&stored.socket).await,
        "the current host ended"
    );
    assert!(!current.exists() && !earlier.exists(), "both records went");
}

/// Why: the host a direct session's runtime drives is ended by Delete over
/// a new connection once the runtime has closed. When that host was stopped
/// or wedged, the connection got no answer and Delete failed for good,
/// since nothing else could end it; the runtime now keeps the process it
/// adopted, as a terminal agent's runtime does, and Delete ends that
/// process with the verified signal instead (R-FYA95).
///
/// Specified: a reloaded direct session whose runtime is connected to its
/// host and idle, with its run's launch record, and whose host is then held
/// stopped with SIGSTOP. An unconditional Delete deletes the session, the
/// adopted host process is gone and the record is removed.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unconditional_delete_signals_its_runtimes_stopped_agent_host() {
    use crate::direct_agent::runtime::Link;
    use crate::hosts::HostProcess;
    use farhelm_proto::DeleteGuard;

    let state = StateDir::new();
    let stored = stored_direct_session(&state, launch(None), Some("s1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    let current = write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
    let adopted = runtime
        .adopted_process()
        .expect("premise: the runtime adopted its host");
    let _stopped = HeldStopped::stop(adopted.pid).await;

    let deleted = delete_reply(&stored.sup, &stored.id, DeleteGuard::Unconditional).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        HostProcess::current(adopted.pid).is_none(),
        "the stopped host was ended by its signal"
    );
    assert!(!current.exists(), "the record went");
}

/// Why: a runtime holds the process of its host only once it has adopted
/// that host. After a supervisor restart while the host was already stopped,
/// the new runtime never adopts it, so ending it by the adopted process is
/// impossible, and every unconditional Delete used to fail on it for good.
/// The approved rule ends it, on an unconditional Delete only, with the
/// verified signal to the process found serving its socket, as for any
/// recorded socket that does not answer (R-FYA95, R-JTD92).
///
/// Specified: a direct session whose host is stopped with SIGSTOP before a
/// supervisor reloads it. The reloaded runtime has adopted no process.
/// A guarded Delete must offer unconditional consent without taking
/// the runtime down. With that consent, the stopped host's process is
/// gone and its record removed.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unconditional_delete_signals_a_stopped_host_its_runtime_never_adopted() {
    use crate::hosts::HostProcess;
    use farhelm_proto::DeleteGuard;

    let state = StateDir::new();
    let stopped = std::sync::Mutex::new(None);
    let stored = stored_direct_session_prepared(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        || {
            let host = HeldStopped::host_in(state.path());
            *stopped.lock().unwrap() = Some(HeldStopped::stop_now(host));
        },
    )
    .await;
    let stopped = stopped
        .into_inner()
        .unwrap()
        .expect("the host was stopped before the reload");
    stopped.until_stopped().await;
    let host = stopped.0;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    assert!(
        runtime.adopted_process().is_none(),
        "premise: the reloaded runtime never adopted the stopped host"
    );
    let record = write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
    assert!(super::super::direct_agents::direct_runtime_retrying(
        &runtime.status()
    ));
    let refused = delete_reply(&stored.sup, &stored.id, DeleteGuard::AgentEnded).await;
    let ControlMsg::Error {
        kind: ErrorKind::DeleteNeedsUnconditional,
        message,
        ..
    } = &refused
    else {
        panic!("expected an offer for the retrying runtime: {refused:?}");
    };
    assert!(message.contains("agent process"), "{message}");
    super::host_terminals::assert_delete_advice(message, true);
    assert_untouched(&stored, &runtime, &[&record]).await;
    assert_eq!(host.is_running(), Ok(true));

    let deleted = delete_reply(&stored.sup, &stored.id, DeleteGuard::Unconditional).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{deleted:?}"
    );
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        HostProcess::current(host.pid).is_none_or(|now| now != host),
        "the stopped host was ended by its signal"
    );
    assert!(!record.exists(), "the record went");
}

/// Why: a direct agent's launch records used to be read only after the
/// sweep, so a Delete that had to refuse one (a record this build cannot
/// read, or a socket now serving another session's agent host) had
/// already cancelled uploads, swept the session's processes and closed its
/// runtime and tabs. Every agent record is checked before teardown now,
/// and either case refuses with the session whole, even unconditionally:
/// neither the record nor the foreign tag ties any process to this session,
/// so there is nothing Delete may end (R-M9NRD, R-EEMBV, R-JTD92, R-FYA95).
/// A host of this session that only stops answering is another matter
/// (`a_stopped_earlier_agent_host_is_guarded_and_then_signalled`).
///
/// Specified: a reloaded direct session with its current run's record and
/// an earlier launch's record that is either corrupt (the agent header
/// with no socket line) or names a socket served by a host tagged for
/// another session. An unconditional Delete offers force only for damage
/// and names the cause in both cases. The row, both records
/// and the runtime stay, no scope is signalled, the runtime's link stays
/// `Connected` (nothing took the current host over), and any foreign host
/// still answers. Once the earlier record names only a
/// gone socket (the foreign host ended, or the corrupt record rewritten),
/// the same Delete deletes the session and ends its host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{
        agent_host_answers, agent_host_ended, tagged_agent_host,
    };
    use farhelm_proto::DeleteGuard;

    for foreign in [false, true] {
        let state = StateDir::new();
        let stored = stored_direct_session(&state, launch(None), Some("s1")).await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        until(&runtime, "the session to open", |status| {
            status.link == Link::Connected && status.session_status() == SessionStatus::Idle
        })
        .await;
        let current = write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
        let other = if foreign {
            Some(tagged_agent_host(state.path(), "another-session", 0).await)
        } else {
            None
        };
        let earlier = match &other {
            Some(other) => write_agent_launch_record(&state, &stored.id, 0, other),
            None => {
                let path = LaunchArtifacts::for_launch(state.path(), &stored.id, 0)
                    .host()
                    .to_path_buf();
                std::fs::write(
                    &path,
                    format!(
                        "{}\nnot a socket line\n",
                        crate::service::core::direct_agents::AGENT_RECORD_HEADER
                    ),
                )
                .unwrap();
                path
            }
        };

        let link = LinkWatch::start(&runtime);
        let refused = delete_reply(&stored.sup, &stored.id, DeleteGuard::Unconditional).await;
        let ControlMsg::Error { kind, message, .. } = &refused else {
            panic!("the Delete is refused (foreign: {foreign}): {refused:?}");
        };
        super::host_terminals::assert_delete_advice(message, !foreign);
        if foreign {
            assert_eq!(*kind, ErrorKind::Conflict, "{message}");
            assert!(message.contains("belongs to another session"), "{message}");
        } else {
            assert_eq!(*kind, ErrorKind::DeleteNeedsForce, "{message}");
            assert!(
                message.contains(&earlier.display().to_string()),
                "{message}"
            );
        }
        // The runtime's status speaks for the current host: connecting to
        // it here would take it over from the runtime (R-K6QFQ).
        link.assert_stayed_connected("the current host is left to the runtime")
            .await;
        assert_untouched(&stored, &runtime, &[&current, &earlier]).await;
        if let Some(other) = &other {
            assert!(
                agent_host_answers(other).await,
                "another session's host is left running"
            );
        }

        // The neighbouring valid Delete: once the earlier record names a
        // socket nothing serves, it settles as gone and the Delete goes on.
        match &other {
            Some(other) => stored
                .sup
                .end_agent_host(other, "another-session")
                .await
                .expect("end the other session's host"),
            None => {
                let gone = crate::hosts::HostName::random()
                    .expect("a host name")
                    .socket_in(&crate::hosts::agents_dir(state.path()));
                write_agent_launch_record(&state, &stored.id, 0, &gone);
            }
        }
        let deleted = delete_reply(&stored.sup, &stored.id, DeleteGuard::Unconditional).await;
        assert!(
            matches!(deleted, ControlMsg::SessionDeleted { .. }),
            "{deleted:?}"
        );
        assert!(
            stored
                .sup
                .store
                .session(&stored.id)
                .await
                .unwrap()
                .is_none()
        );
        assert!(agent_host_ended(&stored.socket).await, "the host ended");
        assert!(!current.exists() && !earlier.exists(), "both records went");
    }
}

/// Why: a runtime that stopped trying its host because the host's tag is
/// not this session's has shown that no Delete can end that host (Delete
/// ends an agent host only once its tag reads as the session's). Going
/// ahead anyway used to sweep the processes and close the runtime before
/// refusing the host; an unconditional Delete must refuse first, with the
/// same way out Stop and Restart name (R-NNGTQ, R-0GZCQ). A host of this
/// session that is merely unusable is still Delete's to end.
///
/// Specified: a reloaded direct session with a recorded Error whose host
/// is tagged for another session (the runtime stops with `OtherSession`): an
/// unconditional Delete is refused with a `Conflict` saying nothing was
/// deleted and that Farhelm leaves that host running; the row and the
/// record stay, the runtime is the same one and not closed, and the host
/// still answers. With a host of this session from another launch instead
/// (`LaterLaunch`), the same Delete deletes the session and ends the host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unconditional_delete_refuses_a_host_its_runtime_found_foreign_before_teardown() {
    use crate::direct_agent::runtime::tests::{
        agent_host_answers, agent_host_ended, agent_host_in,
    };
    use crate::direct_agent::runtime::{Link, Stopped};
    use farhelm_proto::DeleteGuard;

    for (owner, generation, cause) in [
        ("s2", 1, Stopped::OtherSession),
        ("s1", 2, Stopped::LaterLaunch),
    ] {
        let state = StateDir::new();
        let sup = open_failed_start(&state).await;
        let socket = agent_host_in(
            state.path(),
            owner,
            generation,
            "exec sleep 600",
            launch(None),
        )
        .await;
        let row = failed_direct_row(&socket);
        let record = write_agent_launch_record(&state, &row.id, row.generation, &socket);
        sup.store.insert_session(row, None).await.unwrap();
        drop(sup);

        let sup = open_failed_start(&state).await;
        let runtime = sup.sessions.lock().await["s1"].direct.clone().unwrap();
        until(&runtime, "the permanent refusal", |status| {
            matches!(status.link, Link::Unavailable { stopped: Some(why), .. } if why == cause)
        })
        .await;

        let reply = delete_reply(&sup, "s1", DeleteGuard::Unconditional).await;
        if cause == Stopped::OtherSession {
            let ControlMsg::Error { kind, message, .. } = &reply else {
                panic!("the Delete is refused: {reply:?}");
            };
            assert_eq!(*kind, ErrorKind::Conflict, "{message}");
            assert!(
                message.contains("Nothing was deleted.")
                    && message.contains("Farhelm left that process alone"),
                "{message}"
            );
            assert!(sup.store.session("s1").await.unwrap().is_some());
            assert!(record.exists(), "the record stays");
            assert_eq!(
                sup.sessions.lock().await["s1"].direct.as_ref(),
                Some(&runtime)
            );
            assert!(!runtime.is_closed(), "the runtime was never closed");
            assert!(agent_host_answers(&socket).await, "the host is left alone");
            sup.end_agent_host(&socket, owner)
                .await
                .expect("end the test host");
        } else {
            assert!(
                matches!(reply, ControlMsg::SessionDeleted { .. }),
                "{reply:?}"
            );
            assert!(sup.store.session("s1").await.unwrap().is_none());
            assert!(agent_host_ended(&socket).await, "Delete ended the host");
            assert!(!record.exists(), "the record went");
        }
    }
}

/// Why: the Delete the app sends for a failed agent names the failed run,
/// and a host whose tag is not this session's can never identify one. The
/// run check used to come first, so the user was told to check the session
/// and try again, which can never work, instead of what holds the host, as
/// Stop and Restart say (R-NNGTQ, R-0GZCQ).
///
/// Specified: after reload, Delete from the Error row must say which
/// identity check failed and that nothing was deleted. Only a tag from a
/// newer Farhelm warrants update advice. The row, record and runtime stay
/// and the host still answers.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_runs_delete_names_the_host_no_delete_ends() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_tagged_with};
    use crate::direct_agent::runtime::{Link, Stopped};
    use crate::hosts::tag::{HostRole, HostTag, TAG_MAGIC, TAG_VERSION};
    use crate::service::status::entry_info;
    use farhelm_proto::{DeleteGuard, FailedRun};

    let tag = |session_id: &str| {
        HostTag {
            session_id: session_id.to_string(),
            created_ns: crate::hosts::tag::creation_stamp(),
            role: HostRole::Agent {
                generation: 1,
                agent_instance: None,
            },
        }
        .encode()
        .expect("a tag")
    };
    let mut newer = tag("s1");
    newer[TAG_MAGIC.len()..TAG_MAGIC.len() + 2].copy_from_slice(&(TAG_VERSION + 1).to_be_bytes());

    for (tag, cause, said) in [
        (
            tag("s2"),
            Stopped::OtherSession,
            "belongs to another session",
        ),
        (
            b"unknown identity".to_vec(),
            Stopped::Foreign,
            "can't verify that this agent belongs to this session",
        ),
        (newer, Stopped::NewerTag, "newer version of Farhelm started"),
    ] {
        let state = StateDir::new();
        let sup = open_failed_start(&state).await;
        let socket =
            agent_host_tagged_with(state.path(), tag, "exec sleep 600", launch(None)).await;
        let row = failed_direct_row(&socket);
        let record = write_agent_launch_record(&state, &row.id, row.generation, &socket);
        sup.store.insert_session(row, None).await.unwrap();
        drop(sup);

        let sup = open_failed_start(&state).await;
        let entry = sup.sessions.lock().await["s1"].clone();
        let runtime = entry.direct.clone().unwrap();
        until(&runtime, "the permanent refusal", |status| {
            matches!(status.link, Link::Unavailable { stopped: Some(why), .. } if why == cause)
        })
        .await;
        let guard = DeleteGuard::for_session(&entry_info(&entry));
        assert_eq!(
            guard,
            DeleteGuard::FailedRun {
                run: FailedRun::Unknown,
                refuse_if_tabs_open: true,
            },
            "premise: the listed row names a failed run it cannot identify ({cause:?})"
        );

        let reply = delete_reply(&sup, "s1", guard).await;
        let ControlMsg::Error { kind, message, .. } = &reply else {
            panic!("the Delete is refused ({cause:?}): {reply:?}");
        };
        assert_eq!(*kind, ErrorKind::Conflict, "{message}");
        assert!(
            message.contains("Nothing was deleted.") && message.contains(said),
            "{cause:?}: {message}"
        );
        super::host_terminals::assert_delete_advice(message, false);
        assert_eq!(
            message.contains("update Farhelm on this host"),
            cause == Stopped::NewerTag,
            "{message}"
        );
        assert!(!message.to_lowercase().contains("try again"), "{message}");
        assert!(!message.contains("tag"), "{message}");
        assert!(
            !message.contains("identify"),
            "the refusal is about the host, not the run ({cause:?}): {message}"
        );
        assert!(sup.store.session("s1").await.unwrap().is_some());
        assert!(record.exists(), "the record stays ({cause:?})");
        assert_eq!(
            sup.sessions.lock().await["s1"].direct.as_ref(),
            Some(&runtime)
        );
        assert!(!runtime.is_closed(), "the runtime was never closed");
        assert!(agent_host_answers(&socket).await, "the host is left alone");

        // No Farhelm action ends such a host, so the test ends its own over
        // a connection that asks nothing about the tag.
        crate::hosts::agent_client::AgentConnection::connect_with(
            &socket,
            crate::hosts::client::ClientDeadlines::default(),
        )
        .await
        .expect("connect to the test host")
        .0
        .shutdown()
        .await
        .expect("end the test host");
    }
}

/// Why: this is the deadlock the authoritative Unknown ends. A session
/// recorded as ended, whose host a restarted supervisor then refuses for
/// good, used to list as Exited. The app's Delete for such a row promises
/// that no agent runs, the supervisor refused it as unreadable "right now",
/// and nothing ever offered the Delete that would have worked. The refusal
/// must name that way out (R-0GZCQ), and the listing must lead to it.
///
/// Specified, for a session recorded as Exited whose live host a reloaded
/// supervisor refuses for good, once because a newer Farhelm wrote its
/// checkpoint and once because it is another launch of this session:
/// - it lists as an authoritative Unknown, with no annotation;
/// - a Delete that needs the agent ended is refused with `DeleteNeedsUnconditional` naming
///   the cause, saying nothing was deleted, and giving the recovery advice
///   once, never telling the user to retry or wait. Only the
///   newer checkpoint also names updating Farhelm. Nothing is torn down;
/// - both the Delete from a fresh listing and an unconditional Delete
///   from the follow-up question succeed and end the host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_refused_host_s_guarded_delete_names_the_delete_that_works() {
    for follow_up in [false, true] {
        check_delete_after_a_permanent_refusal(follow_up).await;
    }
}

/// A fresh row can supply its own consent. Exercise the follow-up from
/// the stale row separately so neither success can mask the other's failure.
#[cfg(target_os = "linux")]
async fn check_delete_after_a_permanent_refusal(follow_up: bool) {
    use crate::direct_agent::runtime::tests::{
        agent_host_answers, agent_host_ended, agent_host_in,
    };
    use crate::direct_agent::runtime::{Link, Stopped};
    use crate::service::status::entry_info;
    use farhelm_proto::DeleteGuard;

    let newer = b"FHDA\x00\x15from the future".to_vec();
    for (generation, checkpoint, cause, reason) in [
        (
            1,
            newer,
            Stopped::NewerCheckpoint,
            "newer version of Farhelm saved",
        ),
        (2, launch(None), Stopped::LaterLaunch, "later run"),
    ] {
        let state = StateDir::new();
        let sup = open_failed_start(&state).await;
        let socket =
            agent_host_in(state.path(), "s1", generation, "exec sleep 600", checkpoint).await;
        let mut row = failed_direct_row(&socket);
        row.outcome = LastOutcome::Exited {
            exit_code: Some(0),
            annotation: Some("stopped by user".into()),
        };
        write_agent_launch_record(&state, &row.id, row.generation, &socket);
        sup.store.insert_session(row, None).await.unwrap();
        drop(sup);

        let sup = open_failed_start(&state).await;
        let entry = sup.sessions.lock().await["s1"].clone();
        let runtime = entry.direct.clone().unwrap();
        until(&runtime, "the permanent refusal", |status| {
            matches!(status.link, Link::Unavailable { stopped: Some(why), .. } if why == cause)
        })
        .await;

        let shown = entry_info(&entry);
        assert_eq!(shown.status, SessionStatus::Unknown, "{cause:?}");
        assert!(shown.unknown_authoritative, "{cause:?}");
        assert_eq!(shown.annotation, None, "{cause:?}");

        let reply = delete_reply(&sup, "s1", DeleteGuard::NothingAlive).await;
        let ControlMsg::Error { kind, message, .. } = &reply else {
            panic!("the guarded Delete is refused: {reply:?}");
        };
        assert_eq!(*kind, ErrorKind::DeleteNeedsUnconditional, "{message}");
        super::host_terminals::assert_delete_advice(message, true);
        assert!(!message.contains("the session again"), "{message}");
        for said in [reason, "Nothing was deleted.", "may still be running"] {
            assert!(message.contains(said), "{said:?} in {message}");
        }
        assert_eq!(
            message.contains("pdate Farhelm on this host"),
            cause == Stopped::NewerCheckpoint,
            "{message}"
        );
        for misleading in ["try again", "right now", "restart Farhelm"] {
            assert!(!message.contains(misleading), "{misleading:?} in {message}");
        }
        assert!(sup.store.session("s1").await.unwrap().is_some());
        assert!(!runtime.is_closed(), "nothing was torn down");
        assert!(agent_host_answers(&socket).await, "the host is left alone");

        let guard = DeleteGuard::for_session(&shown);
        assert!(
            !guard.only_if_agent_ended() && !guard.only_if_nothing_alive(),
            "the premise: the row's own Delete promises nothing about the agent: {guard:?}"
        );
        let guard = if follow_up {
            DeleteGuard::Unconditional
        } else {
            guard
        };
        let reply = delete_reply(&sup, "s1", guard).await;
        assert!(
            matches!(reply, ControlMsg::SessionDeleted { .. }),
            "{cause:?}: {reply:?}"
        );
        assert!(sup.store.session("s1").await.unwrap().is_none());
        assert!(agent_host_ended(&socket).await, "Delete ended the host");
    }
}

// ---- Stop, Restart and Delete reap the agent's unmarked tree ----------------------

/// The `sh -c` script of an agent host's child whose process tree only a
/// sweep rooted at that child can reach: it ignores the hangup, starts
/// `sleep 600` in the background (its own child, so still in its
/// foreground tree, never detached), writes that pid and then its own to
/// `child` and `agent` in `dir` (each renamed into place, so a reader never
/// sees half a number), and becomes `sleep 600` itself, keeping its pid and
/// start identity. The test host program gives the child an environment of
/// `PATH` alone, so neither process carries a `FARHELM_*` marker; both ignore
/// SIGHUP, so an agent host's shutdown, which hangs up its child's process
/// group, leaves them running; and neither reads its stdin, so the runtime
/// reads the agent as running from its adoption on.
#[cfg(target_os = "linux")]
pub(super) fn unmarked_tree_script(dir: &Path) -> String {
    let agent = dir.join("agent");
    let child = dir.join("child");
    format!(
        "trap '' HUP\n\
         sleep 600 &\n\
         echo $! > {child}.tmp && mv {child}.tmp {child}\n\
         echo $$ > {agent}.tmp && mv {agent}.tmp {agent}\n\
         exec sleep 600\n",
        agent = agent.display(),
        child = child.display(),
    )
}

/// The agent process an [`unmarked_tree_script`] host runs and the process
/// it started, with the agent host's pid, each read once from the process
/// table. Dropping it kills whichever of the two is still that very process,
/// so a failing test leaves no `sleep 600` behind.
#[cfg(target_os = "linux")]
pub(super) struct UnmarkedTree {
    host: u32,
    agent: crate::hosts::terminal::ProcessRoot,
    child: crate::hosts::terminal::ProcessRoot,
}

#[cfg(target_os = "linux")]
impl UnmarkedTree {
    /// [`Self::read`] for a tree under the agent host at `socket`, asserting
    /// also the premise that the agent is the child of the host serving
    /// `socket` (whose command line names that socket).
    async fn reported(dir: &Path, socket: &Path) -> UnmarkedTree {
        let tree = Self::read(dir).await;
        let name = socket.file_name().unwrap().as_encoded_bytes();
        let host_argv = crate::procs::read_process_argv(tree.host).unwrap_or_default();
        assert!(
            host_argv.iter().any(|arg| arg.ends_with(name)),
            "premise: the agent is the child of the agent host at {}: {host_argv:?}",
            socket.display()
        );
        tree
    }

    /// Wait for the tree an [`unmarked_tree_script`] writing to `dir`
    /// started, and assert the premise the tests rest on: both processes
    /// run, the started one is the agent's own child, and neither carries a
    /// marker the sweep could find it by. `host` is whatever process started
    /// the agent.
    pub(super) async fn read(dir: &Path) -> UnmarkedTree {
        let read_pid = |name: &str| -> Option<u32> {
            std::fs::read_to_string(dir.join(name))
                .ok()?
                .trim()
                .parse()
                .ok()
        };
        super::host_terminals::poll_until("the agent to report its tree", || {
            read_pid("agent").is_some() && read_pid("child").is_some()
        })
        .await;
        let root = |pid: u32| {
            let (parent, start, state) = crate::procs::read_process(pid)
                .expect("the process table can be read")
                .unwrap_or_else(|| panic!("premise: process {pid} runs"));
            assert_eq!(
                state,
                crate::procs::ProcessState::Running,
                "premise: process {pid} runs"
            );
            (crate::hosts::terminal::ProcessRoot { pid, start }, parent)
        };
        let (agent, host) = root(read_pid("agent").unwrap());
        let (child, parent) = root(read_pid("child").unwrap());
        assert_eq!(
            parent, agent.pid,
            "premise: the started process is the agent's own child"
        );
        for process in [agent, child] {
            let environ = std::fs::read(format!("/proc/{}/environ", process.pid))
                .expect("the process's environment can be read");
            assert!(
                !environ
                    .split(|&byte| byte == 0)
                    .any(|entry| entry.starts_with(b"FARHELM_")),
                "premise: process {} carries no Farhelm marker",
                process.pid
            );
        }
        UnmarkedTree { host, agent, child }
    }

    /// Assert the premise that `runtime` pinned this tree's agent, under its
    /// start identity, as its host's child: the root the fix gives the sweep.
    fn assert_pinned_by(&self, runtime: &DirectAgentHandle) {
        assert_eq!(
            runtime.pinned_child_root(),
            Ok(Some(self.agent)),
            "premise: the runtime pinned the agent as its host's child"
        );
    }

    /// Assert the agent and its child have both ended: neither pid runs
    /// under the start identity it had (a zombie has ended too).
    pub(super) fn assert_reaped(&self, what: &str) {
        for (role, process) in [("agent", self.agent), ("agent's child", self.child)] {
            assert_eq!(
                process.recheck(),
                Ok(None),
                "{what}: the {role} (process {}) still runs",
                process.pid
            );
        }
    }

    /// Assert the agent and its child both still run.
    pub(super) fn assert_running(&self, what: &str) {
        for (role, process) in [("agent", self.agent), ("agent's child", self.child)] {
            assert_eq!(
                process.recheck(),
                Ok(Some(process)),
                "{what}: the {role} (process {}) runs",
                process.pid
            );
        }
    }
}

#[cfg(target_os = "linux")]
impl Drop for UnmarkedTree {
    fn drop(&mut self) {
        for process in [self.agent, self.child] {
            drop(KillProcess(process));
        }
    }
}

/// Kills this process when dropped, if it is still that very process, so that
/// a failing test leaves nothing running that no host or scope of the test
/// would end.
#[cfg(target_os = "linux")]
pub(super) struct KillProcess(pub(super) crate::hosts::terminal::ProcessRoot);

#[cfg(target_os = "linux")]
impl Drop for KillProcess {
    fn drop(&mut self) {
        if self.0.recheck() == Ok(Some(self.0)) {
            // SAFETY: `kill` takes no pointers; the pid was just checked to
            // be this test's own process under its start identity.
            unsafe {
                libc::kill(self.0.pid as libc::pid_t, libc::SIGKILL);
            }
        }
    }
}

/// A directory under `state` for one [`unmarked_tree_script`] to write to.
#[cfg(target_os = "linux")]
pub(super) fn tree_dir(state: &StateDir, name: &str) -> PathBuf {
    let dir = state.path().join(name);
    std::fs::create_dir(&dir).expect("the tree's directory");
    dir
}

/// Stored session `stored`'s runtime, once it has adopted its host, with the
/// premise that the launch has no scope: the process sweep is then the whole
/// of cleanup. The runtime pins the host's child before it reads the host as
/// connected, so a connected link means the pin is in place. The agent of an
/// [`unmarked_tree_script`] never speaks the protocol, so the run stays
/// starting and a wait for it to catch up would never end.
#[cfg(target_os = "linux")]
async fn adopted_unscoped_runtime(stored: &StoredDirect) -> DirectAgentHandle {
    use crate::direct_agent::runtime::Link;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the agent host's adoption", |status| {
        status.link == Link::Connected && status.core.is_some()
    })
    .await;
    assert!(
        stored.sup.sessions.lock().await[&stored.id].scope.is_none(),
        "premise: the launch has no scope"
    );
    runtime
}

/// Stop a direct session whose agent has already exited, and return the
/// session's stored outcome afterwards. The reply must be `SessionStopped`:
/// with nothing running, Stop only records what it witnessed.
#[cfg(target_os = "linux")]
async fn stop_an_exited_direct_agent(stored: &StoredDirect) -> LastOutcome {
    use super::host_terminals::control_reply;
    let reply = control_reply(
        &stored.sup,
        ControlMsg::StopSession {
            expected_agent: farhelm_proto::AgentTarget::Exact(None),
            req_id: 1,
            session_id: stored.id.clone(),
            failed_run: None,
            refuse_if_tabs_open: false,
            refuse_if_agent_running: false,
            refuse_if_working: false,
        },
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionStopped { .. }),
        "{reply:?}"
    );
    stored
        .sup
        .store
        .session(&stored.id)
        .await
        .unwrap()
        .expect("the row stays")
        .outcome
}

/// Wait until reloaded direct session `stored`'s runtime has processed its
/// agent's exit, and check that nothing recorded an outcome for it yet, so
/// that what the row holds afterwards is what a Stop recorded.
#[cfg(target_os = "linux")]
async fn until_exit_processed_unrecorded(stored: &StoredDirect) {
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the agent's exit to be processed", |status| {
        status.core.as_ref().is_some_and(|core| core.exit.is_some())
    })
    .await;
    let recorded = stored
        .sup
        .store
        .session(&stored.id)
        .await
        .unwrap()
        .expect("the row")
        .outcome;
    assert!(
        !matches!(
            recorded,
            LastOutcome::Exited { .. } | LastOutcome::Error { .. }
        ),
        "premise: no outcome recorded before the Stop: {recorded:?}"
    );
}

/// Stop can reach disk before the supervisor reads the host's final
/// bytes. An adopted exit still belongs to that Stop, while an ordinary
/// recorded exit with the same code can explain a real crash.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn adopted_stops_do_not_look_like_crashes() {
    use crate::direct_agent::runtime::tests::opened_checkpoint;
    for (outcome, stopped) in [
        (LastOutcome::StopRequested, true),
        (
            LastOutcome::Exited {
                exit_code: Some(3),
                annotation: Some("stopped".into()),
            },
            true,
        ),
        (
            LastOutcome::Exited {
                exit_code: Some(3),
                annotation: None,
            },
            false,
        ),
    ] {
        let state = StateDir::new();
        let mut row = direct_row(&uuid::Uuid::new_v4().to_string(), 1);
        row.outcome = outcome;
        let stored = stored_direct_session_from_row(
            &state,
            "echo final-diagnostic >&2; exit 3",
            opened_checkpoint("s1"),
            row,
            FaultHooks::default(),
            false,
            None,
            || {},
        )
        .await;
        let handle = published_runtime(&stored.sup, &stored.id).await;
        until(&handle, "replayed exit", |s| {
            s.core.as_ref().is_some_and(|c| c.exit.is_some())
        })
        .await;
        assert_eq!(handle.known_run().user_ended, stopped);
        let shown = handle.carried_run().transcript;
        assert_eq!(shown.iter().any(|event| matches!(event,
            farhelm_proto::direct_agent::DirectAgentOutput::Notice {kind: farhelm_proto::direct_agent::NoticeKind::Error, text}
            if text.contains("final-diagnostic"))), !stopped, "{shown:?}");
    }
}

/// Why: Stop on a session whose agent had already ended records the exit it
/// witnessed, with the code the host's exit record holds (R-JDZK3). For a
/// directly integrated agent it read only the agent terminal, which such a
/// session does not have, so the code was dropped and the session showed
/// an exit with none (R-N0Z5E).
///
/// Specified: a reloaded direct session whose agent exits with status 3,
/// with no launch spec left (so not a launch that never started). Once its
/// runtime has processed the exit and before anything else recorded it, a
/// Stop replies `SessionStopped` and the row records an exit with code 3
/// and no stop annotation.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn stop_records_an_exited_direct_agents_exit_code() {
    let state = StateDir::new();
    let stored = stored_direct_session_running(&state, "exit 3", launch(None), None).await;
    until_exit_processed_unrecorded(&stored).await;

    assert_eq!(
        stop_an_exited_direct_agent(&stored).await,
        LastOutcome::Exited {
            exit_code: Some(3),
            annotation: None
        }
    );
}

/// Why: a launch whose agent never started (its launch spec still
/// unconsumed under a dead agent) is classified as an error quoting the
/// agent's last output, and a Stop that witnesses it first makes that
/// classification (R-2SM19, R-HD3P3). A directly integrated agent has no
/// screen; its excerpt is the last lines of its stderr (R-NB4RF). Stop read
/// only the agent terminal, so for a direct agent it never saw the agent
/// dead, skipped the classification and recorded a plain exit, which then
/// outran the error for good.
///
/// Specified: a reloaded scoped direct session whose agent writes
/// "agent: cannot start" to stderr and exits with status 3, with its launch
/// spec still unconsumed and no scope waypoint expected. A Stop once the
/// exit is processed replies `SessionStopped`, and the row records an error
/// saying the agent was never started, with code 3, quoting that stderr
/// line.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn stop_classifies_a_never_started_direct_launch_quoting_its_stderr() {
    let state = StateDir::new();
    let stored = stored_direct_session_running(
        &state,
        "echo 'agent: cannot start' >&2; exit 3",
        launch(None),
        None,
    )
    .await;
    assert!(
        stored.sup.sessions.lock().await[&stored.id].scope.is_some(),
        "premise: the launch is scoped"
    );
    let spec = LaunchArtifacts::for_launch(state.path(), &stored.id, 1)
        .spec()
        .to_path_buf();
    std::fs::create_dir_all(spec.parent().unwrap()).expect("the launch directory");
    std::fs::write(&spec, br#"{"scope_waypoint_expected":false}"#)
        .expect("an unconsumed launch spec");
    until_exit_processed_unrecorded(&stored).await;
    // No wait for the stderr line: the agent host passes on the error
    // output it drained before it reports the exit (R-W8GJX), so a processed exit
    // already holds it. Waiting here would hide a regression in that order,
    // which is exactly what makes the quoted excerpt final.
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    assert!(
        runtime
            .stderr_tail_text()
            .is_some_and(|tail| tail.contains("agent: cannot start")),
        "premise: the processed exit already holds the agent's stderr line"
    );

    let outcome = stop_an_exited_direct_agent(&stored).await;
    let LastOutcome::Error { detail } = &outcome else {
        panic!("a launch that never started is an error: {outcome:?}");
    };
    assert!(
        detail.contains("never started")
            && detail.contains("(code 3)")
            && detail.contains("agent: cannot start"),
        "{detail}"
    );
}

/// Why: the tick's observer, not only Stop, is what normally records a
/// direct agent's launch that never started, and it read the agent terminal
/// alone in the same two places Stop did. Without the stderr excerpt the
/// recorded error says nothing about why the agent failed, and it outranks the
/// runtime's own report for good (R-NB4RF, R-HD3P3). Without the agent host's
/// socket name the error row keeps no address, so a supervisor restart can no
/// longer find a host that may still run (R-0HQSX). The Stop paths have their
/// own tests; this pins the observer's.
///
/// Specified: a reloaded scoped direct session whose agent writes
/// "agent: cannot start" to stderr and exits with status 3, with its launch
/// spec still unconsumed and no scope waypoint expected. Once the exit is
/// processed, observing the session yields a launch error saying the agent
/// was never started, with code 3 from the runtime's exit, quoting that
/// stderr line, and a `SentinelError`
/// transition carrying the agent host's socket name as its address.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn the_observer_classifies_a_never_started_direct_launch_with_its_stderr_and_address() {
    let state = StateDir::new();
    let stored = stored_direct_session_running(
        &state,
        "echo 'agent: cannot start' >&2; exit 3",
        launch(None),
        None,
    )
    .await;
    assert!(
        stored.sup.sessions.lock().await[&stored.id].scope.is_some(),
        "premise: the launch is scoped"
    );
    let spec = LaunchArtifacts::for_launch(state.path(), &stored.id, 1)
        .spec()
        .to_path_buf();
    std::fs::create_dir_all(spec.parent().unwrap()).expect("the launch directory");
    std::fs::write(&spec, br#"{"scope_waypoint_expected":false}"#)
        .expect("an unconsumed launch spec");
    until_exit_processed_unrecorded(&stored).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    assert!(
        runtime
            .stderr_tail_text()
            .is_some_and(|tail| tail.contains("agent: cannot start")),
        "premise: the processed exit already holds the agent's stderr line"
    );

    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    let observed = crate::service::status::observe_entry(&stored.sup, &entry)
        .await
        .expect("observe");
    let detail = observed
        .sentinel
        .expect("a launch that never started is classified");
    assert!(
        detail.contains("never started")
            && detail.contains("(code 3)")
            && detail.contains("agent: cannot start"),
        "{detail}"
    );
    let socket_name = stored
        .socket
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned);
    assert!(socket_name.is_some(), "premise: the host has a socket name");
    match observed.transition {
        Some(Transition::SentinelError { address, .. }) => assert_eq!(
            address, socket_name,
            "the error row keeps the agent host's address"
        ),
        other => panic!("expected a launch error transition, got {other:?}"),
    }
}

/// Why: a directly integrated agent's agent host starts its child with no
/// session marker (the launch shim adds it later), and a wrapper or a
/// program the agent runs may scrub its environment or have it withheld.
/// Stop used to sweep a direct agent with no root at all, so on macOS or a
/// Linux host without a usable user manager it reported the session stopped
/// while that whole foreground tree ran on (R-VWAAM, R-KQHJK). Its agent
/// host stays (R-BYFGV), and a host killed outright leaves a child that
/// ignored the hangup running with nothing else to reach it (R-SB991).
///
/// Specified: a reloaded unscoped direct session whose agent (unmarked,
/// ignoring SIGHUP) runs an unmarked child in its foreground tree. Stop,
/// with the agent running, replies `SessionStopped`, ends the agent and its
/// child, and leaves the agent host answering. With the agent host killed
/// first (the runtime then reads the host as gone, and the agent outlives
/// it), Stop again replies `SessionStopped` and ends the agent and its
/// child.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn stop_reaps_a_direct_agents_unmarked_tree_from_its_pinned_child() {
    use super::host_terminals::control_reply;
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::agent_host_answers;

    for host_killed in [false, true] {
        let state = StateDir::new();
        let dir = tree_dir(&state, "tree");
        let stored =
            stored_unscoped_direct_session(&state, &unmarked_tree_script(&dir), None).await;
        let runtime = adopted_unscoped_runtime(&stored).await;
        let tree = UnmarkedTree::reported(&dir, &stored.socket).await;
        tree.assert_pinned_by(&runtime);
        if host_killed {
            // SAFETY: `kill` takes no pointers; the pid is the agent host
            // this test started, read as the agent's parent just above.
            unsafe {
                libc::kill(tree.host as libc::pid_t, libc::SIGKILL);
            }
            until(&runtime, "the runtime to read its host as gone", |status| {
                status.link == Link::Gone
            })
            .await;
            tree.assert_running("premise: the agent outlived its host");
        } else {
            assert_eq!(
                runtime.status().agent_running(),
                Some(true),
                "premise: the agent runs"
            );
        }

        let reply = control_reply(
            &stored.sup,
            ControlMsg::StopSession {
                expected_agent: farhelm_proto::AgentTarget::Exact(None),
                req_id: 1,
                session_id: stored.id.clone(),
                failed_run: None,
                refuse_if_tabs_open: false,
                refuse_if_agent_running: false,
                refuse_if_working: false,
            },
        )
        .await;
        assert!(
            matches!(reply, ControlMsg::SessionStopped { .. }),
            "host killed: {host_killed}: {reply:?}"
        );
        tree.assert_reaped(&format!("Stop (host killed: {host_killed})"));
        if !host_killed {
            // This connection takes the host over from the session's runtime
            // (R-6JZWR). That is harmless here: the Stop has already
            // returned and been checked, and nothing after this reads the
            // runtime.
            assert!(
                agent_host_answers(&stored.socket).await,
                "Stop leaves the agent host running"
            );
        }
    }
}

/// Why: Restart stops the old agent's whole tree before it starts the new
/// agent on the same conversation (R-6EZDQ); one left running would work
/// beside its replacement. A direct Restart swept with no root, so on a
/// launch with no confirmed scope an unmarked agent and what it started ran
/// on, and an earlier run's host the Restart ended (which only hangs up its
/// child's process group) left a hangup-ignoring agent running too
/// (R-KQHJK, R-SB991).
///
/// Specified: a reloaded unscoped direct session with a captured
/// conversation whose current run (launch 1, the runtime's host) and an
/// earlier run (launch 0, an agent host tagged for this session that only
/// its launch record names) each run an unmarked agent ignoring SIGHUP with
/// an unmarked child. A Restart allowed to stop a running agent ends the
/// earlier run's host, and by the time it returns (its new host cannot
/// start in a unit-test supervisor, which has no host program) both agents
/// and both children have ended.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn restart_reaps_the_unmarked_trees_of_the_current_and_earlier_runs() {
    use crate::direct_agent::runtime::tests::{agent_host_ended, agent_host_in};

    let state = StateDir::new();
    let current_dir = tree_dir(&state, "current");
    let stored =
        stored_unscoped_direct_session(&state, &unmarked_tree_script(&current_dir), Some("s1"))
            .await;
    let runtime = adopted_unscoped_runtime(&stored).await;
    let current = UnmarkedTree::reported(&current_dir, &stored.socket).await;
    current.assert_pinned_by(&runtime);
    let earlier_dir = tree_dir(&state, "earlier");
    let earlier_host = agent_host_in(
        state.path(),
        &stored.id,
        0,
        &unmarked_tree_script(&earlier_dir),
        launch(None),
    )
    .await;
    let earlier = UnmarkedTree::reported(&earlier_dir, &earlier_host).await;
    write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
    write_agent_launch_record(&state, &stored.id, 0, &earlier_host);
    assert_eq!(
        runtime.status().agent_running(),
        Some(true),
        "premise: the current agent runs"
    );

    let restarted = stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await;
    assert!(
        agent_host_ended(&earlier_host).await,
        "the Restart ended the earlier run's host (it returned {restarted:?})"
    );
    current.assert_reaped(&format!("the current run (Restart returned {restarted:?})"));
    earlier.assert_reaped(&format!("the earlier run (Restart returned {restarted:?})"));
}

/// Why: Delete ends a direct agent's hosts only after the sweep, and ending
/// one only hangs up its child's process group. A direct Delete swept with
/// no root from either the runtime's host or a recorded earlier run's, so on
/// a launch with no confirmed scope it reported the session deleted while
/// unmarked agents, hangup-ignoring ones included, and what they started ran
/// on (R-KQHJK, R-QNMRT, R-SB991, R-VWAAM).
///
/// Specified: a reloaded unscoped direct session whose current run (launch
/// 1, the runtime's host) and an earlier run (launch 0, an agent host tagged
/// for this session that only its launch record names) each run an unmarked
/// agent ignoring SIGHUP with an unmarked child. An unconditional Delete,
/// and a guarded one with consent to stop the agent (no tabs open), each
/// delete the session, end both agent hosts, and end both agents and both
/// children.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts() {
    use farhelm_proto::DeleteGuard;

    for guard in [DeleteGuard::Unconditional, DeleteGuard::NoTabs] {
        delete_reaps_unmarked_trees_under(guard).await;
    }
}

/// One case of [`delete_reaps_the_unmarked_trees_of_the_runtimes_and_recorded_hosts`]:
/// a Delete under `guard`, which differ in whether the hosts' liveness is
/// checked again before the sweep takes its roots (`SessionHosts::sweep_roots`).
#[cfg(target_os = "linux")]
async fn delete_reaps_unmarked_trees_under(guard: farhelm_proto::DeleteGuard) {
    use crate::direct_agent::runtime::tests::{agent_host_ended, agent_host_in};

    let state = StateDir::new();
    let current_dir = tree_dir(&state, "current");
    let stored =
        stored_unscoped_direct_session(&state, &unmarked_tree_script(&current_dir), None).await;
    let runtime = adopted_unscoped_runtime(&stored).await;
    let current = UnmarkedTree::reported(&current_dir, &stored.socket).await;
    current.assert_pinned_by(&runtime);
    let earlier_dir = tree_dir(&state, "earlier");
    let earlier_host = agent_host_in(
        state.path(),
        &stored.id,
        0,
        &unmarked_tree_script(&earlier_dir),
        launch(None),
    )
    .await;
    let earlier = UnmarkedTree::reported(&earlier_dir, &earlier_host).await;
    write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
    write_agent_launch_record(&state, &stored.id, 0, &earlier_host);

    let deleted = delete_reply(&stored.sup, &stored.id, guard).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{guard:?}: {deleted:?}"
    );
    assert!(
        stored
            .sup
            .store
            .session(&stored.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        agent_host_ended(&stored.socket).await,
        "the current host ended"
    );
    assert!(
        agent_host_ended(&earlier_host).await,
        "the earlier host ended"
    );
    current.assert_reaped(&format!("{guard:?}: the current run"));
    earlier.assert_reaped(&format!("{guard:?}: the earlier run"));
}

// ---- Restart with no runtime settles the row's own launch ------------------------

/// Session `id`'s unconfirmed launch 0, recorded at `socket` with `starter`
/// as its first stage and `s1` as its captured conversation, made with no
/// scope, and the supervisor that starts next on `state`. With
/// `scopes_usable` that supervisor has a fake scope manager, which records
/// every operation in the returned sink and reports a usable user manager
/// and a signalled scope gone, so a Restart's sweep signals launch 0's
/// derived unit (a `Kill` in the sink shows a sweep ran). Without, the
/// platform has no scopes: the process sweep from its roots is the whole of
/// cleanup, and the sink stays empty.
///
/// The caller arranges for that supervisor's reload to leave the launch
/// unadopted (a first stage that still runs, or a host whose tag is not
/// this launch's), which this asserts: no runtime holds the row's own host,
/// the premise every test of this section rests on.
#[cfg(target_os = "linux")]
async fn unadopted_launch(
    state: &StateDir,
    id: &str,
    socket: &Path,
    starter: crate::hosts::HostProcess,
    scopes_usable: bool,
) -> (
    Arc<Supervisor>,
    PathBuf,
    Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>>,
) {
    use crate::service::core::direct_agents::AgentLaunchRecord;
    let record = LaunchArtifacts::for_launch(state.path(), id, 0)
        .host()
        .to_path_buf();
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(
        &record,
        AgentLaunchRecord {
            socket: crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
                .unwrap(),
            starter,
        }
        .encode(),
    )
    .unwrap();
    let mut row = direct_row(id, 0);
    row.captured_conversation = Some("s1".to_string());
    row.launch_scoped = false;
    plant_row(state, row, None).await;
    let scope_ops = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&scope_ops);
    let sink: crate::scope::ScopeOpSink = Arc::new(move |op| sink.lock().unwrap().push(op.clone()));
    let scopes = if scopes_usable {
        crate::scope::ScopeManager::fake_vanishing_after_signal("SIGTERM", sink)
    } else {
        crate::scope::ScopeManager::disabled()
    };
    let sup = restarted_supervisor_with(state, scopes).await;
    assert_unadopted(&sup, id).await;
    (sup, record, scope_ops)
}

/// Why: a launch the supervisor never confirmed, whose first stage still ran
/// when the next supervisor started (or whose host it could not read then),
/// gets no runtime (R-1PMHJ). Restart used to set that launch's record aside
/// as if a runtime held its host, then start the new agent without fencing
/// the first stage, sweeping the old agent's tree or ending its host, and
/// with nothing to end it after either: two agents resumed one conversation
/// in one working directory, and the old host ran until Delete (R-RZ3CE,
/// R-BQ832). Only a host a runtime holds may be left for later.
///
/// Specified: an unconfirmed launch 0 with no runtime, whose first stage (a
/// stand-in naming the host's socket, as a first stage's command line does)
/// still runs and whose host runs an unmarked agent ignoring SIGHUP with an
/// unmarked child, on a launch with no scope. A Restart (no consent given:
/// the run never started, so its host reports no work) gets as far as
/// starting its new host, which fails in a unit-test supervisor with no host
/// program; by then the first stage has ended, the host is ended, the agent
/// and its child are gone, and the launch's record is removed.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_with_no_runtime_settles_the_rows_own_launch_first() {
    use crate::direct_agent::runtime::tests::{
        agent_host_answers, agent_host_ended, agent_host_in,
    };

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let dir = tree_dir(&state, "tree");
    let socket = agent_host_in(
        state.path(),
        &id,
        0,
        &unmarked_tree_script(&dir),
        launch(None),
    )
    .await;
    let tree = UnmarkedTree::reported(&dir, &socket).await;
    let mut starter = stand_in_first_stage(&socket);
    let identity =
        crate::hosts::HostProcess::current(starter.0.id()).expect("the first stage's identity");
    let (sup, record, _scope_ops) = unadopted_launch(&state, &id, &socket, identity, false).await;
    assert!(
        starter
            .0
            .try_wait()
            .expect("look at the first stage")
            .is_none(),
        "premise: the first stage still runs"
    );
    // Nothing holds this host, so a probe takes nothing over.
    assert!(
        agent_host_answers(&socket).await,
        "premise: the row's own launch's host runs"
    );
    tree.assert_running("premise: the row's own launch's agent");

    let error = sup
        .restart_session(&id, false, None, None)
        .await
        .expect_err("the new host cannot start in a unit-test supervisor");
    let chain = format!("{error:#}");
    assert!(
        chain.contains("starting the session's agent process"),
        "premise: the Restart got past its settle and sweep to its new host's start: {chain}"
    );
    assert!(
        starter
            .0
            .try_wait()
            .expect("look at the first stage")
            .is_some(),
        "the Restart fenced the launch's first stage"
    );
    assert!(
        agent_host_ended(&socket).await,
        "the Restart ended the row's own launch's host"
    );
    tree.assert_reaped("the row's own launch's agent");
    assert!(
        !record.exists(),
        "the launch's record goes once its host is ended"
    );
}

/// Why: with no runtime, the host that refuses a Restart's settle may be the
/// row's own launch's rather than an earlier one's, and a refusal calling it
/// "an earlier agent process" would describe a different run than the one in
/// the way (R-0GZCQ). And the refusal must leave everything as it was: the
/// record kept for the next Restart or Delete, nothing swept and no launch
/// generation claimed (R-RZ3CE).
///
/// Specified: an unconfirmed launch 0 with no runtime whose record names a
/// socket served by another session's host. A Restart fails with a
/// `Conflict` that says an agent process recorded for this session may still be
/// running and belongs to another session, ends with "Try again.",
/// and calls the process neither earlier nor one Delete would end. No
/// scope is signalled; the session keeps no runtime and an addressless
/// launching row at launch 0; the record is kept; and the other session's
/// host still answers.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_with_no_runtime_refused_by_its_own_launchs_record_says_so() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, tagged_agent_host};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let foreign = tagged_agent_host(state.path(), "another-session", 0).await;
    // A first stage long gone: the reload reads the tag, finds it is not
    // this launch's, and adopts nothing.
    let gone = crate::hosts::HostProcess {
        pid: std::process::id(),
        start: 0,
    };
    // A usable user manager, so a sweep would signal launch 0's derived
    // unit and the sink would record it: "nothing was swept" below can fail.
    let (sup, record, scope_ops) = unadopted_launch(&state, &id, &foreign, gone, true).await;

    let error = sup
        .restart_session(&id, false, None, None)
        .await
        .expect_err("the row's own launch's record refuses the restart");
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused
            .message
            .starts_with("Nothing was restarted because an agent process recorded for this session may still be running")
            && refused.message.contains("belongs to another session"),
        "the settle's refusal, with its cause: {}",
        refused.message
    );
    assert!(
        !refused.message.contains("earlier"),
        "the host in the way is the row's own launch's: {}",
        refused.message
    );
    assert!(
        !refused.message.to_lowercase().contains("delet"),
        "Delete would refuse this host too: {}",
        refused.message
    );
    assert!(
        refused.message.ends_with("Try again."),
        "{}",
        refused.message
    );
    assert!(!any_kill(&scope_ops), "nothing was swept");
    assert_unadopted(&sup, &id).await;
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(row.generation, 0, "no launch generation was claimed");
    assert!(record.exists(), "the record is kept for a later settle");
    assert!(
        agent_host_answers(&foreign).await,
        "another session's host is left alone"
    );

    sup.end_agent_host(&foreign, "another-session")
        .await
        .expect("end the other session's host");
}

/// Why: R-5B6V2: a Restart's run carries the earlier run's transcript, its
/// tool calls on screen above the separator, and its new agent may number
/// its calls as the earlier one did. Only the run's tag keeps the new
/// calls' stream IDs off the carried ones, so a host spawn that reused a
/// tag (a constant, or the earlier run's) would hand a carried call's ID,
/// with the user's fold for it, to a new call.
/// The runtime and driver tests pin the tag, so this is the test that sees
/// the spawn path's own choice; it calls the helper every host spawn goes
/// through, not a whole create or Restart, so a spawn path that bypassed
/// the helper would escape it.
///
/// Specified: two initial checkpoints from `run_initial_checkpoint`, the
/// first with a create's plan and the second with a Restart's plan and a
/// carried transcript, hold driver states whose run tags are non-zero,
/// differ from each other and from the tests' fixed tag.
#[farhelm_testtrace::test]
fn each_run_s_host_starts_with_a_tag_of_its_own() {
    use crate::direct_agent::checkpoint::decode;
    use crate::direct_agent::driver::LaunchPlan;
    use crate::service::core::direct_agents::run_initial_checkpoint;
    let plan = |restart: bool| LaunchPlan {
        exact_config_overrides: false,
        guarded_reviewer: None,
        cwd: "/tmp".to_string(),
        conversation: restart.then(|| "c-1".to_string()),
        model: None,
        effort: None,
        guarded: false,
        synthetic_prompt: false,
        initial_prompt: None,
        system_prompt_append: None,
        restart,
    };
    let tag = |blob: Vec<u8>| {
        decode(&blob).expect("decodes").driver["run_tag"]
            .as_u64()
            .expect("a run tag")
    };
    let create =
        tag(
            run_initial_checkpoint(AgentKind::AntigravityAcp, None, plan(false), Vec::new())
                .expect("a direct agent"),
        );
    let carried = vec![DirectAgentOutput::AssistantTextDelta {
        item_id: "prior".into(),
        revision: 1,
        replace: false,
        observed_at_ms: None,
        text: "the earlier run's reply".to_string(),
    }];
    let restart = tag(
        run_initial_checkpoint(AgentKind::AntigravityAcp, None, plan(true), carried)
            .expect("a direct agent"),
    );
    for run in [create, restart] {
        assert_ne!(
            run, 0,
            "0 is the tag adopted format 1 and 2 state mints under"
        );
        assert_ne!(run, crate::direct_agent::TEST_RUN_TAG);
    }
    assert_ne!(
        create, restart,
        "a Restart's run shares no tag with the run it follows"
    );
}

// ---- The startup reclaim of agent hosts ------------------------------------------

/// A socket file in `state`'s agent socket directory that nothing serves, as
/// a host killed before it could remove its socket leaves one: bound and let
/// go at once. The directory is made in the private shape the reclaim
/// checks for.
fn stale_agent_socket(state: &StateDir) -> PathBuf {
    let dir = crate::hosts::ensure_agents_dir(state.path()).expect("the agent socket directory");
    let socket = crate::hosts::HostName::random()
        .expect("a socket name")
        .socket_in(&dir);
    drop(std::os::unix::net::UnixListener::bind(&socket).expect("bind a socket"));
    assert!(socket.exists(), "premise: the stale socket file is there");
    socket
}

/// A restarted supervisor on `state` whose store knows one session (a
/// direct agent's launch with no host), so the agent-host reclaim does not
/// stop at "the database knows no session" (R-45HRB).
#[cfg(target_os = "linux")]
async fn reclaiming_supervisor(state: &StateDir) -> Arc<Supervisor> {
    plant_row(
        state,
        direct_row(&uuid::Uuid::new_v4().to_string(), 0),
        None,
    )
    .await;
    restarted_supervisor(state).await
}

/// Why: a session only its launch records know (its row lost with a
/// database that went backwards) has no Delete to clear those records, so
/// the startup reclaim is the only thing that ever does. Before this, the
/// agent-host reclaim only counted such records as known and never removed
/// one, so a record whose host had ended stayed forever, keeping its
/// session known at every start (R-QGMNC, R-CKFZJ). The live host of such
/// a session must still be left: it is a running agent the database merely
/// forgot.
///
/// Specified: with the store knowing an unrelated session, a record-only
/// session whose record names a socket nothing serves, and another whose
/// record names its live agent host, one reclaim pass removes the first
/// record and its socket file, and leaves the second record and its host
/// answering.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn the_startup_reclaim_clears_a_record_only_agent_launch_once_its_host_is_gone() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, tagged_agent_host};

    let state = StateDir::new();
    let live_id = uuid::Uuid::new_v4().to_string();
    let live = tagged_agent_host(state.path(), &live_id, 0).await;
    let live_record = write_agent_launch_record(&state, &live_id, 0, &live);
    let gone_id = uuid::Uuid::new_v4().to_string();
    let gone = stale_agent_socket(&state);
    let gone_record = write_agent_launch_record(&state, &gone_id, 0, &gone);
    let sup = reclaiming_supervisor(&state).await;
    assert!(
        agent_host_answers(&live).await,
        "premise: the live record-only host answers"
    );

    sup.reclaim_orphaned_agent_hosts(tokio::time::Instant::now() + WAIT)
        .await;

    assert!(
        !gone_record.exists(),
        "the record of a host that has ended is removed"
    );
    assert!(!gone.exists(), "and so is its socket file");
    assert!(live_record.exists(), "a live host's record stays");
    assert!(
        agent_host_answers(&live).await,
        "and the host it names still runs"
    );
    sup.end_agent_host(&live, &live_id)
        .await
        .expect("end the live host");
}

/// Why: a Restart that could not confirm its failed launch's processes gone
/// leaves a pending cleanup, retried at the next start beside this reclaim
/// and under the same deadline. The retry owns that launch's record and
/// socket (R-3QJK3); a reclaim that connected to the socket, removed it, or
/// cleared the record would race it, and could leave the retry without the
/// record it needs to fence the launch's first stage.
///
/// Specified: with a pending cleanup for launch 1 of a session the store no
/// longer knows, whose record names a socket nothing serves, one reclaim
/// pass leaves both the record and the socket file.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn the_startup_reclaim_leaves_a_pending_restart_cleanup_to_its_retry() {
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = stale_agent_socket(&state);
    let record = write_agent_launch_record(&state, &id, 1, &socket);
    let sup = reclaiming_supervisor(&state).await;
    sup.store
        .record_pending_scope_cleanup(&id, 1)
        .await
        .expect("record the pending cleanup");

    sup.reclaim_orphaned_agent_hosts(tokio::time::Instant::now() + WAIT)
        .await;

    assert!(record.exists(), "the retry's record is left to it");
    assert!(socket.exists(), "and so is the socket it names");
}

/// Why: the agent-host reclaim is optional cleanup that runs before the
/// supervisor binds its socket. A pass that hung on one host, or a bug that
/// panicked in it, must cost only that pass, never the supervisor's start
/// (R-S9BVK, R-45HRB); a deadline checked only between sockets did neither.
///
/// Specified: with the pass held forever at its start, the reclaim returns
/// once its deadline passes, having stopped the pass; with the pass
/// panicking there, the reclaim returns well before its deadline and the
/// panic does not reach its caller.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn the_agent_host_reclaim_ends_at_its_deadline_and_survives_a_panic() {
    async fn supervisor_with(
        state: &StateDir,
        gate: crate::service::AgentReclaimGate,
    ) -> Arc<Supervisor> {
        Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: FaultHooks {
                    agent_reclaim_gate: Some(gate),
                    ..FaultHooks::default()
                },
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor")
    }

    /// Sets its flag when dropped: held by the gate's future, it shows that
    /// future was dropped, so the pass was stopped rather than left parked
    /// beside the supervisor that goes on to bind. It does not show that
    /// the reclaim waits for a pass still mid-step: a pass parked at the
    /// gate is idle, and aborting an idle task drops it at once, so this
    /// passes with or without that wait (checked by mutation).
    struct DroppedFlag(Arc<std::sync::atomic::AtomicBool>);
    impl Drop for DroppedFlag {
        fn drop(&mut self) {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }

    let state = StateDir::new();
    let stopped = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = Arc::clone(&stopped);
    let held = supervisor_with(
        &state,
        Arc::new(move || {
            let guard = DroppedFlag(Arc::clone(&flag));
            Box::pin(async move {
                let _guard = guard;
                std::future::pending::<()>().await;
            })
        }),
    )
    .await;
    tokio::time::timeout(
        WAIT,
        held.reclaim_orphaned_agent_hosts(tokio::time::Instant::now() + Duration::from_millis(200)),
    )
    .await
    .expect("a pass that never finishes ends at the deadline");
    assert!(
        stopped.load(std::sync::atomic::Ordering::SeqCst),
        "the pass was stopped before the reclaim returned"
    );
    drop(held);

    // The deadline is far beyond the wait, so returning within the wait
    // shows the panic ended the reclaim, not the deadline.
    let state = StateDir::new();
    let panicking = supervisor_with(
        &state,
        Arc::new(|| Box::pin(async { panic!("an injected bug in the agent host reclaim") })),
    )
    .await;
    tokio::time::timeout(
        WAIT,
        panicking.reclaim_orphaned_agent_hosts(tokio::time::Instant::now() + 10 * WAIT),
    )
    .await
    .expect("a pass that panics ends the reclaim at once");
}

/// Why: a Restart must account for every earlier launch's host before it
/// starts a new agent on the same conversation (R-RZ3CE, R-BQ832). A launch
/// record whose header this build does not read (a newer Farhelm's, or a
/// damaged one) still names a host that may run, and skipping it silently,
/// as the settle did, let the Restart start a second agent beside it.
///
/// Specified: with an earlier launch's record that carries a newer agent
/// record header, Restart fails with a `Conflict` that names that record as
/// one this build does not read and says to update Farhelm if a newer one
/// wrote it (retrying alone can never succeed), before anything stops: the runtime is
/// still published and not closed, no scope is signalled, the row keeps
/// its generation, and the record is kept. A damaged record with a known
/// header must also identify the file. Here the file itself needs attention,
/// unlike a valid record whose process no longer answers.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_refuses_an_earlier_launch_record_this_build_cannot_read() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::launch;

    let state = StateDir::new();
    let stored = stored_direct_session(&state, launch(None), Some("s1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the session to open", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Idle
    })
    .await;
    let record = LaunchArtifacts::for_launch(state.path(), &stored.id, 0)
        .host()
        .to_path_buf();
    std::fs::create_dir_all(record.parent().unwrap()).unwrap();
    std::fs::write(
        &record,
        "farhelm launch agent-host 2\nsocket abcdefgh\nstarter 1 0\nmore 1\n",
    )
    .unwrap();

    let error = stored
        .sup
        .restart_session(&stored.id, false, None, None)
        .await
        .expect_err("an unreadable earlier record refuses the restart");
    let refused = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("a request error: {error:#}"));
    assert_eq!(refused.kind, ErrorKind::Conflict, "{}", refused.message);
    super::host_terminals::assert_delete_advice(&refused.message, true);
    assert!(
        refused.message.contains(&record.display().to_string())
            && refused.message.contains("update Farhelm on this machine"),
        "the refusal names the record it cannot read: {}",
        refused.message
    );
    std::fs::write(&record, "farhelm launch agent-host 1\nsocket abcdefgh\n").unwrap();
    let error = stored
        .sup
        .restart_session(&stored.id, false, None, None)
        .await
        .expect_err("a damaged launch record refuses Restart");
    let refused = error.downcast_ref::<RequestError>().unwrap();
    assert_eq!(refused.kind, ErrorKind::Conflict, "{}", refused.message);
    super::host_terminals::assert_delete_advice(&refused.message, true);
    assert!(
        refused.message.contains(&record.display().to_string())
            && refused.message.contains("still running"),
        "the refusal names the damaged record and the problem: {}",
        refused.message
    );
    assert_eq!(
        published_runtime(&stored.sup, &stored.id).await,
        runtime,
        "the runtime Restart found is still published"
    );
    assert!(!runtime.is_closed(), "and it was never closed");
    assert!(!any_kill(&stored.scope_ops), "nothing was swept");
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.generation, 1, "no launch generation was claimed");
    assert!(record.exists(), "the record is kept");

    runtime.close();
    stored
        .sup
        .end_agent_host(&stored.socket, &stored.id)
        .await
        .expect("end the session's host");
}

// ---- The last conversation seen before a host went away --------------------------

/// A failed Delete left only the runtime's memory of `seen`. Even once
/// writes work again, there's no published conversation to save.
#[cfg(target_os = "linux")]
async fn lost_conversation(state: &StateDir, saved: Option<&str>, seen: &str) -> StoredDirect {
    lost_conversation_with_restarts(
        state,
        saved,
        seen,
        FaultHooks::default(),
        RestartPrograms::running(state, &resuming_agent()),
    )
    .await
}

/// The same loss with control over whether the next host starts and
/// how far its agent gets through opening a conversation.
#[cfg(target_os = "linux")]
async fn lost_conversation_with_restarts(
    state: &StateDir,
    saved: Option<&str>,
    seen: &str,
    faults: FaultHooks,
    programs: RestartPrograms,
) -> StoredDirect {
    let script = SH_AGENT.replace("session=s1", &format!("session={seen}"));
    let stored = stored_direct_session_shaped(
        state,
        &script,
        launch(None),
        saved,
        faults,
        true,
        Some(programs),
        || refuse_captures(state),
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the agent to name its conversation").await;
    assert_eq!(runtime.reading().conversation.as_deref(), Some(seen));
    let reopened = lose_the_host_to_a_failed_delete(state, &stored, &runtime).await;
    assert_eq!(reopened.reading().conversation.as_deref(), Some(seen));
    allow_captures(state);
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.captured_conversation.as_deref(), saved);
    stored.scope_ops.lock().unwrap().clear();
    stored
}

/// A refusal must precede the scope sweep and leave the session and
/// runtime available for the user's next attempt.
#[cfg(target_os = "linux")]
async fn unnamed_refusal(stored: &StoredDirect, bulk: bool, with: bool) -> String {
    let StoredDirect { sup, id, .. } = stored;
    let before = Arc::clone(&sup.sessions.lock().await[id]);
    let error = sup
        .restart_session_named(
            None,
            id,
            None,
            bulk,
            false,
            with.then(|| direct_row(id, 1).launch),
            None,
            None,
            Default::default(),
            None,
        )
        .await
        .expect_err("unnamed Restart");
    let refusal = error
        .downcast_ref::<RequestError>()
        .unwrap_or_else(|| panic!("{error:#}"));
    assert_eq!(refusal.kind, ErrorKind::Conflict);
    assert!(!any_kill(&stored.scope_ops));
    assert_eq!(
        sup.store.session(id).await.unwrap().unwrap().generation,
        before.generation
    );
    assert!(Arc::ptr_eq(&sup.sessions.lock().await[id], &before));
    refusal.message.clone()
}

/// Check what the new agent actually opened, since the row alone says
/// nothing about what Restart passed to it.
#[cfg(target_os = "linux")]
async fn assert_resumed(sup: &Supervisor, id: &str, expected: &str) {
    let runtime = published_runtime(sup, id).await;
    until_caught_up(&runtime, "the resumed conversation").await;
    assert_eq!(runtime.reading().conversation.as_deref(), Some(expected));
    runtime.close();
    sup.end_agent_host(runtime.socket(), id).await.unwrap();
}

/// Use the original launch so the only choice under test is the ID.
#[cfg(target_os = "linux")]
async fn choose_conversation(stored: &StoredDirect, selected: &str) -> anyhow::Result<SessionInfo> {
    let launch = direct_row(&stored.id, 1).launch;
    let named = farhelm_proto::NamedConversationStart {
        conversation: selected.to_string(),
        argv: launch.start_argv().unwrap(),
    };
    stored
        .sup
        .restart_session_named(
            None,
            &stored.id,
            None,
            false,
            false,
            Some(launch),
            None,
            Some(named),
            Default::default(),
            None,
        )
        .await
}

/// Losing the host doesn't settle which conversation the user wants.
/// All three unnamed forms must leave the choice open. Both IDs in the
/// refusal must actually work in Restart with… (R-BPTZ2).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_gone_host_leaves_both_conversations_for_restart_with() {
    for selected in ["s1", "c-1"] {
        let state = StateDir::new();
        let stored = lost_conversation(&state, Some("c-1"), "s1").await;
        for (bulk, with) in [(false, false), (true, false), (false, true)] {
            let reason = unnamed_refusal(&stored, bulk, with).await;
            assert!(
                reason.contains("last conversation Farhelm saw was “s1”")
                    && reason.contains("c-1")
                    && reason.contains("Restart with…")
                    && !reason.contains("cannot record"),
                "{reason}"
            );
        }
        let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
        assert_eq!(row.captured_conversation.as_deref(), Some("c-1"));
        choose_conversation(&stored, selected).await.unwrap();
        assert_resumed(&stored.sup, &stored.id, selected).await;
    }
}

/// A failed choice is no evidence the agent ever opened it. An
/// unconfirmed sweep leaves no runtime at all. Both a second such
/// failure and a definitive rollback to that state must keep the same
/// warning, including on the listing when there was no capture.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn failed_named_restarts_keep_the_last_observed_conversation() {
    use crate::service::status::entry_info;
    use std::sync::atomic::{AtomicBool, Ordering};
    for saved in [Some("c-1"), None] {
        let state = StateDir::new();
        let broken = state.path().join("hosts-broken");
        let ambiguous = Arc::new(AtomicBool::new(true));
        let inject = Arc::clone(&ambiguous);
        let faults = FaultHooks {
            failed_direct_restart_sweep_fault: Some(Arc::new(move || {
                if inject.load(Ordering::SeqCst) {
                    return Err("injected sweep failure".to_owned());
                }
                Ok(())
            })),
            ..FaultHooks::default()
        };
        let stored = lost_conversation_with_restarts(
            &state,
            saved,
            "s1",
            faults,
            breakable_programs(&state, &broken),
        )
        .await;
        std::fs::write(&broken, "").unwrap();
        for (generation, selected, fail_sweep) in [
            (2, "s1", true),
            (3, "never-opened", true),
            (4, "never-opened", false),
        ] {
            ambiguous.store(fail_sweep, Ordering::SeqCst);
            let error = choose_conversation(&stored, selected).await.unwrap_err();
            let chain = format!("{error:#}");
            assert_eq!(
                chain.contains("injected sweep failure"),
                fail_sweep,
                "{chain}"
            );
            let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
            assert_eq!(row.generation, generation, "{chain}");
            assert_eq!(row.captured_conversation.as_deref(), saved);
            let entry = Arc::clone(&stored.sup.sessions.lock().await[&stored.id]);
            assert!(entry.direct.is_none(), "no runtime left: {chain}");
            assert_eq!(
                entry_info(&entry).unsaved_conversation.as_deref(),
                saved.is_none().then_some("s1")
            );
            stored.scope_ops.lock().unwrap().clear();
            let refused = unnamed_refusal(&stored, false, false).await;
            assert!(
                refused.contains("“s1”") && !refused.contains("never-opened"),
                "{refused}"
            );
            assert_eq!(refused.contains("“c-1”"), saved.is_some(), "{refused}");
        }
    }
}

/// Starting a host doesn't mean its agent opened anything. Until it
/// reports a conversation, even an exit must leave the previous warning
/// intact. A real opening of the saved conversation then makes plain
/// Restart safe again.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_new_hosts_report_supersedes_the_previous_conversation() {
    use crate::direct_agent::runtime::Link;
    let state = StateDir::new();
    let broken = state.path().join("fail-before-opening");
    let script = format!(
        "[ -e '{}' ] && exit 1\n{}",
        broken.display(),
        resuming_agent()
    );
    let stored = lost_conversation_with_restarts(
        &state,
        Some("c-1"),
        "s1",
        FaultHooks::default(),
        RestartPrograms::running(&state, &script),
    )
    .await;
    std::fs::write(&broken, "").unwrap();
    choose_conversation(&stored, "never-opened").await.unwrap();
    let failed = published_runtime(&stored.sup, &stored.id).await;
    until(&failed, "the replacement agent to exit", |status| {
        status.link == Link::Connected && status.agent_running() == Some(false)
    })
    .await;
    assert_eq!(failed.reading().conversation, None);
    stored.scope_ops.lock().unwrap().clear();
    let reason = unnamed_refusal(&stored, false, false).await;
    assert!(
        reason.contains("“s1”") && reason.contains("“c-1”") && !reason.contains("never-opened"),
        "{reason}"
    );

    std::fs::remove_file(broken).unwrap();
    choose_conversation(&stored, "c-1").await.unwrap();
    let opened = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&opened, "the saved conversation to open").await;
    assert_eq!(opened.reading().conversation.as_deref(), Some("c-1"));
    stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .unwrap();
    assert_resumed(&stored.sup, &stored.id, "c-1").await;
}

/// The exit survives the disconnect. The previous ID becoming visible
/// on reconnect can be the only change a listing needs a hint for.
#[farhelm_testtrace::test]
async fn a_failed_opening_hints_when_the_previous_conversation_becomes_visible() {
    use crate::direct_agent::{DirectStatus, runtime::Link};
    use crate::service::status::entry_info;
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let mut status = DirectStatus {
        link: Link::Unavailable {
            retry_refusal: None,
            reason: "lost connection".into(),
            stopped: None,
            run_id: None,
        },
        core: Some(crate::direct_agent::runtime::CoreStatus {
            conversation: None,
            exit: Some(crate::direct_agent::checkpoint::ExitV1 {
                code: Some(1),
                signal: None,
            }),
            ended_before_opening: true,
            error: Some("failed before opening".into()),
            ..idle_core_status()
        }),
        refused_before: false,
    };
    let runtime = DirectAgentHandle::reporting(status.clone());
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.direct = Some(runtime.clone());
    entry.info.agent_kind = AgentKind::AntigravityAcp;
    entry.snapshot.kind = entry.info.agent_kind;
    entry.run.previous_gone_conversation = Some("s1".into());
    let before = entry_info(&entry);
    assert_eq!(before.unsaved_conversation, None);
    let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
    sup.watch_direct_status(&runtime);
    status.link = Link::Connected;
    runtime.report(status);
    hints
        .expect_hint("previous conversation visible again")
        .await;
    let after = entry_info(&entry);
    assert_eq!(before.status, after.status);
    assert_eq!(after.unsaved_conversation.as_deref(), Some("s1"));
}

/// With nothing saved the app can't ask for a plain Restart. Its listing
/// must give it the same ID as the refusal. Neither should suggest a
/// conversation the capture would refuse, even beside a saved one.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_gone_host_names_an_unsaved_conversation_only_when_recordable() {
    use crate::service::status::entry_info;
    for (saved, seen, shown) in [
        (None, "s1.", Some("s1.")),
        (None, "bad-é", None),
        (Some("c-1"), "bad-é", None),
    ] {
        let state = StateDir::new();
        let stored = lost_conversation(&state, saved, seen).await;
        let info = entry_info(&stored.sup.sessions.lock().await[&stored.id]);
        assert_eq!(info.unsaved_conversation.as_deref(), shown);
        assert_eq!(
            info.restart_offer == RestartOffer::NotCaptured,
            saved.is_none()
        );
        for with in [false, true] {
            let reason = unnamed_refusal(&stored, false, with).await;
            assert_eq!(reason.contains(seen), shown.is_some(), "{reason}");
            if shown.is_some() {
                assert!(
                    reason.contains("last conversation Farhelm saw was “s1.”")
                        && reason.contains("Restart with…"),
                    "{reason}"
                );
            }
            if let Some(saved) = saved {
                assert!(
                    reason.contains("cannot record") && reason.contains(saved),
                    "{reason}"
                );
            }
        }
    }
}

/// A runtime may have read an ID without publishing a run. While it can
/// still catch up, the listing must say nothing about that ID. Losing
/// the host changes the listing even though it publishes no core.
#[farhelm_testtrace::test]
async fn a_lost_conversation_appears_only_once_the_host_is_gone() {
    use crate::direct_agent::runtime::{Link, Stopped, tests::interrupted_catchup};
    use crate::service::core::direct_agents::direct_restart_may_stop;
    use crate::service::status::entry_info;
    let state = StateDir::new();
    let socket = socket_passing_the_check(&state);
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.snapshot.kind = AgentKind::AntigravityAcp;
    entry.info.agent_kind = entry.snapshot.kind;
    for link in [
        Link::Connecting,
        Link::Unavailable {
            retry_refusal: None,
            reason: "lost connection".into(),
            stopped: None,
            run_id: None,
        },
        Link::Unavailable {
            retry_refusal: None,
            reason: "unknown checkpoint".into(),
            stopped: Some(Stopped::NewerCheckpoint),
            run_id: None,
        },
    ] {
        let (runtime, gone) = interrupted_catchup(link);
        entry.direct = Some(runtime.clone());
        assert!(runtime.status().core.is_none());
        assert_eq!(runtime.reading().conversation.as_deref(), Some("s1"));
        assert_eq!(entry_info(&entry).unsaved_conversation, None);
        let status = runtime.status();
        let refused = direct_restart_may_stop(Some((&status, &socket))).unwrap_err();
        if status.stopped_for_good().is_some() {
            assert!(
                refused.message.contains("newer version of Farhelm saved"),
                "{}",
                refused.message
            );
            continue;
        }
        assert!(
            refused.message.contains("try again shortly"),
            "{}",
            refused.message
        );
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        sup.watch_direct_status(&runtime);
        gone();
        hints.expect_hint("host gone").await;
        assert_eq!(
            entry_info(&entry).unsaved_conversation.as_deref(),
            Some("s1")
        );
    }
}

/// An agent's exit still leaves its published conversation available
/// for capture. After the host dies, Restart must name both until a tick
/// succeeds, then resume the conversation that tick saved.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_later_capture_after_exit_makes_restart_safe() {
    use crate::direct_agent::runtime::Link;
    let state = StateDir::new();
    // Let the agent exit as soon as it has named s1. Its host still
    // serves the conversation until we end that process separately.
    let script = SH_AGENT.replacen("]}]}' ;;", "]}]}'; exit 0 ;;", 1);
    assert_ne!(script, SH_AGENT);
    let stored = stored_direct_session_shaped(
        &state,
        &script,
        launch(None),
        Some("c-1"),
        FaultHooks::default(),
        true,
        Some(RestartPrograms::running(&state, &resuming_agent())),
        || refuse_captures(&state),
    )
    .await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_exit_processed_unrecorded(&stored).await;
    assert_eq!(runtime.status().link, Link::Connected);
    assert_eq!(runtime.reading().conversation.as_deref(), Some("s1"));
    let live = unnamed_refusal(&stored, false, false).await;
    assert!(live.contains("Try again shortly."), "{live}");
    let host = runtime.adopted_process().expect("a verified host");
    let ended = crate::hosts::terminate_verified(&host, runtime.socket())
        .await
        .unwrap();
    assert!(
        matches!(
            ended,
            crate::hosts::Termination::Terminated | crate::hosts::Termination::Killed
        ),
        "{ended:?}"
    );
    until(&runtime, "host gone", |status| status.link == Link::Gone).await;
    assert_eq!(
        runtime.status().core.unwrap().conversation.as_deref(),
        Some("s1")
    );
    let gone = unnamed_refusal(&stored, false, false).await;
    assert!(
        gone.contains("last conversation Farhelm saw was “s1”") && gone.contains("c-1"),
        "{gone}"
    );
    allow_captures(&state);
    let entry = Arc::clone(&stored.sup.sessions.lock().await[&stored.id]);
    stored.sup.commit_direct_conversation(&entry).await;
    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!(row.captured_conversation.as_deref(), Some("s1"));
    stored
        .sup
        .restart_session(&stored.id, false, None, None)
        .await
        .unwrap();
    assert_resumed(&stored.sup, &stored.id, "s1").await;
}

// ---- The conversation after a Restart that failed --------------------------------

/// A supervisor on `state` whose agent hosts start from `programs` and whose
/// fake scope manager records every operation in the returned sink, reporting
/// a signalled scope gone: the one that starts next after a failed Restart.
/// `faults` as in [`stored_direct_session_with`].
#[cfg(target_os = "linux")]
async fn restarting_supervisor(
    state: &StateDir,
    programs: RestartPrograms,
    faults: FaultHooks,
) -> (
    Arc<Supervisor>,
    Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>>,
) {
    let scope_ops = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = Arc::clone(&scope_ops);
    let sink: crate::scope::ScopeOpSink = Arc::new(move |op| sink.lock().unwrap().push(op.clone()));
    let sup = Supervisor::new_with_seams(
        state.path(),
        programs.shim,
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes: Arc::new(crate::scope::ScopeManager::fake_vanishing_after_signal(
                "SIGTERM", sink,
            )),
            faults,
            host_program: Some(programs.host),
            ..SupervisorSeams::default()
        },
    )
    .await
    .expect("start the next supervisor");
    assert!(sup.owns_state_dir(), "premise: this supervisor may adopt");
    (sup, scope_ops)
}

/// What a Restart that failed without its cleanup being confirmed leaves
/// behind, as the next supervisor finds it: session `id` on launch 2, never
/// confirmed and with no address, captured in `captured`, while launch 1's
/// agent host at `socket` still runs under its launch record. The session has
/// no runtime, which is asserted.
///
/// Planted rather than reached through a real failure, so a test chooses
/// exactly what the old host holds. The real path is
/// [`a_conversation_survives_restarts_that_fail`]'s.
#[cfg(target_os = "linux")]
struct FailedRestart {
    sup: Arc<Supervisor>,
    id: String,
    socket: PathBuf,
    record: PathBuf,
    scope_ops: Arc<std::sync::Mutex<Vec<crate::scope::ScopeOp>>>,
}

#[cfg(target_os = "linux")]
impl FailedRestart {
    /// The old host runs `agent` from `checkpoint`; a new one would run
    /// [`resuming_agent`], which leaves a carried transcript alone. Returns
    /// once the old agent's first output is journaled.
    async fn leaving(state: &StateDir, agent: &str, checkpoint: Vec<u8>, captured: &str) -> Self {
        use crate::direct_agent::runtime::tests::{agent_host_in, until_agent_host_has_output};
        let id = uuid::Uuid::new_v4().to_string();
        let socket = agent_host_in(state.path(), &id, 1, agent, checkpoint).await;
        until_agent_host_has_output(&socket).await;
        Self::around(state, id, socket, captured).await
    }

    /// The same around a host the caller already started for launch 1.
    async fn around(state: &StateDir, id: String, socket: PathBuf, captured: &str) -> Self {
        let record = write_agent_launch_record(state, &id, 1, &socket);
        let mut row = direct_row(&id, 2);
        row.captured_conversation = Some(captured.to_string());
        plant_row(state, row, None).await;
        let programs = RestartPrograms::running(state, &resuming_agent());
        let (sup, scope_ops) = restarting_supervisor(state, programs, FaultHooks::default()).await;
        assert_unadopted(&sup, &id).await;
        Self {
            sup,
            id,
            socket,
            record,
            scope_ops,
        }
    }

    /// The message of the `Conflict` a plain Restart is refused with, having
    /// checked that the refusal stopped and removed nothing: no scope was
    /// signalled, the row is still at launch 2, and the old host's record is
    /// still there. The caller checks the host, which a stand-in cannot
    /// answer for.
    async fn refused(&self) -> String {
        let error = self
            .sup
            .restart_session(&self.id, true, None, None)
            .await
            .expect_err("the restart is refused");
        let refused = error
            .downcast_ref::<RequestError>()
            .unwrap_or_else(|| panic!("a request error: {error:#}"));
        assert_eq!(refused.kind, ErrorKind::Conflict);
        assert!(!any_kill(&self.scope_ops), "nothing was stopped");
        assert!(self.record.exists(), "the old host's record is kept");
        let row = self.sup.store.session(&self.id).await.unwrap().unwrap();
        assert_eq!(row.generation, 2, "no launch was claimed");
        refused.message.clone()
    }

    /// The transcript the session shows once a Restart that worked has its
    /// new agent open, having checked that the old host ended and its record
    /// went. Ends the new host too.
    async fn restarted(self) -> Vec<DirectAgentOutput> {
        use crate::direct_agent::runtime::tests::agent_host_ended;
        let transcript = shown_after_restart(&self.sup, &self.id).await;
        assert!(agent_host_ended(&self.socket).await, "the old host ended");
        assert!(!self.record.exists(), "and its record went");
        transcript
    }
}

/// The transcript session `id`'s restarted agent shows once it is open. Then
/// ends that agent's host.
#[cfg(target_os = "linux")]
async fn shown_after_restart(sup: &Arc<Supervisor>, id: &str) -> Vec<DirectAgentOutput> {
    let restarted = published_runtime(sup, id).await;
    until_caught_up(&restarted, "the restarted session to open").await;
    let transcript = transcript_of(&restarted.attach().expect("attach").0);
    restarted.close();
    sup.end_agent_host(restarted.socket(), id)
        .await
        .expect("end the new host");
    transcript
}

/// Programs whose new agent hosts run [`resuming_agent`], and fail to start
/// while a file exists at `broken`.
#[cfg(target_os = "linux")]
fn breakable_programs(state: &StateDir, broken: &Path) -> RestartPrograms {
    let real = RestartPrograms::running(state, &resuming_agent());
    RestartPrograms {
        host: executable(
            state,
            "breakable-host",
            &format!(
                "[ -e '{}' ] && exit 1\nexec '{}' \"$@\"\n",
                broken.display(),
                real.host.display()
            ),
        ),
        shim: real.shim,
    }
}

/// What a transcript says above the Restart separator, which it must hold
/// exactly once.
fn above_the_separator(transcript: &[DirectAgentOutput]) -> &[DirectAgentOutput] {
    let at: Vec<usize> = (0..transcript.len())
        .filter(|at| transcript[*at] == separator())
        .collect();
    assert_eq!(at.len(), 1, "one separator: {transcript:?}");
    &transcript[..at[0]]
}

/// The prompts `transcript` warns were not delivered, by their notices' text.
fn undelivered(transcript: &[DirectAgentOutput]) -> Vec<&str> {
    transcript
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::Notice {
                kind: NoticeKind::Warning,
                text,
            } if text.contains("was not delivered") => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// Leave only the supervisor's copy of a waiting prompt. The old host
/// can't supply the queue from a checkpoint after a failed Restart.
#[cfg(target_os = "linux")]
async fn lost_waiting_prompt(
    state: &StateDir,
    programs: RestartPrograms,
    faults: FaultHooks,
) -> StoredDirect {
    use crate::direct_agent::runtime::Link;

    let stored = stored_direct_session_shaped(
        state,
        SH_AGENT,
        launch(Some("ask me")),
        Some("s1"),
        faults,
        true,
        Some(programs),
        || {},
    )
    .await;
    let StoredDirect { sup, id, .. } = &stored;
    write_agent_launch_record(state, id, 1, &stored.socket);
    let runtime = published_runtime(sup, id).await;
    until(&runtime, "the agent's question", |status| {
        status.link == Link::Connected && status.session_status() == SessionStatus::Waiting
    })
    .await;
    runtime
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "still waiting".into(),
            attachments: vec![],
            recordings: vec![],
            prompt_id: "held".into(),
        })
        .expect("a prompt held by the permission request");
    assert_eq!(queued_texts(&runtime), ["still waiting"]);

    let pid = |pid: u32| libc::pid_t::try_from(pid).expect("a pid");
    kill_until_gone(
        pid(runtime.adopted_process().expect("an adopted host").pid),
        pid(runtime
            .known_run()
            .pinned_child
            .expect("a pinned agent")
            .pid),
    )
    .await;
    until(&runtime, "the host to read as gone", |status| {
        status.link == Link::Gone
    })
    .await;
    let (_, lost) = runtime.carried_run().prompts.unwrap();
    assert!(
        lost.0.iter().any(|prompt| {
            prompt.prompt_id == "held" && prompt.text.as_deref() == Some("still waiting")
        }),
        "{lost:?}"
    );
    stored
}

/// The new viewer needs both the warning and the prompt under Up.
/// The host's disappearance still rules out carrying its transcript.
#[cfg(target_os = "linux")]
async fn assert_waiting_prompt_restored(stored: &StoredDirect) {
    let StoredDirect { sup, id, .. } = stored;
    sup.restart_session(id, true, None, None).await.unwrap();
    let restarted = published_runtime(sup, id).await;
    let transcript = shown_after_restart(sup, id).await;
    assert!(!transcript.contains(&separator()), "{transcript:?}");
    let named = undelivered(&transcript);
    assert_eq!(named.len(), 1, "{transcript:?}");
    assert!(named[0].contains("still waiting"), "{named:?}");
    let (_, list) = restarted.carried_run().prompts.unwrap();
    let held: Vec<_> = list
        .0
        .iter()
        .filter(|entry| entry.prompt_id == "held")
        .collect();
    assert_eq!(held.len(), 1, "{list:?}");
    assert_eq!(held[0].text.as_deref(), Some("still waiting"));
}

/// Two failed starts whose sweeps can't be confirmed leave neither
/// the original host nor a runtime to read. The next Restart must
/// still name the waiting prompt once.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn failed_restarts_keep_waiting_prompts_after_the_host_is_gone() {
    let state = StateDir::new();
    let broken = state.path().join("hosts-broken");
    let stored = lost_waiting_prompt(
        &state,
        breakable_programs(&state, &broken),
        FaultHooks {
            failed_direct_restart_sweep_fault: Some(Arc::new(|| {
                Err("injected sweep failure".to_owned())
            })),
            ..FaultHooks::default()
        },
    )
    .await;
    let StoredDirect { sup, id, .. } = &stored;

    std::fs::write(&broken, "").unwrap();
    for generation in [2, 3] {
        let error = sup.restart_session(id, true, None, None).await.unwrap_err();
        assert!(
            format!("{error:#}").contains("injected sweep failure"),
            "{error:#}"
        );
        assert_eq!(
            sup.store.session(id).await.unwrap().unwrap().generation,
            generation
        );
        assert_unadopted(sup, id).await;
    }

    std::fs::remove_file(&broken).unwrap();
    assert_waiting_prompt_restored(&stored).await;
}

/// The surviving host supplies the transcript, but its checkpoint can
/// predate the last send. Two failed Restarts leave no runtime to ask
/// for that prompt. The next Restart must add it to the host's record
/// and name it once below the separator (R-BQ832).
#[cfg(target_os = "linux")]
#[test]
fn failed_restarts_keep_waiting_prompts_the_surviving_host_never_saved() {
    use crate::direct_agent::runtime::tests::agent_host_info;

    let state = StateDir::new();
    let broken = state.path().join("hosts-broken");
    // Park the original agent's task between accepting the prompt and
    // writing its checkpoint. A current-thread executor runs no tasks
    // outside block_on. The host itself is a separate process and can
    // still answer every Restart.
    let original = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let (stored, runtime) = original.block_on(async {
        let stored = stored_direct_session_shaped(
            &state,
            SH_AGENT,
            launch(Some("ask me")),
            Some("s1"),
            FaultHooks {
                failed_direct_restart_sweep_fault: Some(Arc::new(|| {
                    Err("injected sweep failure".to_owned())
                })),
                ..FaultHooks::default()
            },
            true,
            Some(breakable_programs(&state, &broken)),
            || {},
        )
        .await;
        write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        until(&runtime, "the agent's question", |status| {
            status.session_status() == SessionStatus::Waiting
        })
        .await;
        (stored, runtime)
    });

    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let StoredDirect { sup, id, .. } = &stored;
        runtime
            .input(DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: "only in memory".into(),
                attachments: vec![],
                recordings: vec![],
                prompt_id: "unsaved".into(),
            })
            .unwrap();
        assert_eq!(queued_texts(&runtime), ["only in memory"]);
        let (_, _, _, prompts) = runtime.attach().unwrap();
        assert!(
            matches!(&prompts[..], [DirectAgentOutput::Prompts { record, .. }]
            if record.iter().any(|p| p.prompt_id == "unsaved" && !p.saved))
        );

        std::fs::write(&broken, "").unwrap();
        for _ in 0..2 {
            let error = sup.restart_session(id, true, None, None).await.unwrap_err();
            assert!(
                format!("{error:#}").contains("injected sweep failure"),
                "{error:#}"
            );
            assert!(runtime.is_closed());
            assert_unadopted(sup, id).await;
            agent_host_info(&stored.socket).await;
        }
        std::fs::remove_file(&broken).unwrap();
        sup.restart_session(id, true, None, None).await.unwrap();
        let restarted = published_runtime(sup, id).await;
        let transcript = shown_after_restart(sup, id).await;
        let above = above_the_separator(&transcript);
        assert_eq!(prompts_in(above), 1, "{transcript:?}");
        let named = undelivered(&transcript[above.len()..]);
        assert_eq!(named.len(), 1, "{transcript:?}");
        assert!(named[0].contains("only in memory"), "{named:?}");
        let (_, list) = restarted.carried_run().prompts.unwrap();
        assert!(
            list.0
                .iter()
                .any(|p| p.prompt_id == "unsaved" && p.text.as_deref() == Some("only in memory")),
            "{list:?}"
        );
    });
}

/// A replacement host can stop answering before any runtime reads it.
/// A second Restart refuses while that process is unreachable. When it
/// dies, the next Restart still owes the user the original waiting prompt.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn failed_restarts_keep_waiting_prompts_when_the_replacement_stops_answering() {
    use super::failed_creates::{HelperMode, helper_ready, host_program, lost_helper};
    use crate::direct_agent::runtime::Link;

    let state = StateDir::new();
    let mut programs = RestartPrograms::running(&state, &resuming_agent());
    programs.host = host_program(&state);
    let stored = lost_waiting_prompt(&state, programs, FaultHooks::default()).await;
    let StoredDirect { sup, id, .. } = &stored;
    let broken = state.path().join("lose-host-starts");
    std::fs::write(&broken, "").unwrap();
    let (failed, mut helper) = tokio::join!(
        sup.restart_session(id, true, None, None),
        lost_helper(&state, sup, HelperMode::Check(ChildCheck::Freeze))
    );
    helper_ready(&mut helper, b"pin\n").await;
    let error = format!("{:#}", failed.expect_err("the first stage died"));
    assert!(
        error.contains("may still be starting or running"),
        "{error}"
    );
    let replacement = published_runtime(sup, id).await;
    assert_ne!(replacement.socket(), stored.socket);
    assert!(helper.try_wait().unwrap().is_none());
    let refused = sup.restart_session(id, true, None, None).await.unwrap_err();
    let reason = refused.downcast_ref::<RequestError>().unwrap();
    assert_eq!(reason.kind, ErrorKind::Conflict);
    assert!(
        reason.message.contains("agent process cannot be checked"),
        "{refused:#}"
    );
    assert_eq!(published_runtime(sup, id).await, replacement);
    helper.kill().await.unwrap();
    until(&replacement, "the replacement to read as gone", |status| {
        status.link == Link::Gone
    })
    .await;
    assert!(!replacement.followed_a_run());

    std::fs::remove_file(&broken).unwrap();
    assert_waiting_prompt_restored(&stored).await;
}

/// Why: a Restart that failed, and whose cleanup could not be confirmed, left
/// the session with no runtime. The next Restart then found no transcript to
/// carry, started the agent with an empty history, and ended the old agent
/// host, which held the only copy (R-BQ832, R-RZ3CE). The user's
/// conversation was gone from Farhelm for good.
///
/// A prompt still waiting for the old agent is part of that. The failed
/// Restart stops that agent itself, so the exit that drops the prompt is
/// recorded where nobody follows it, and only the new run can name it
/// (R-ACCKR).
///
/// Specified: a session whose agent answered one prompt, asks a question
/// about a second and has a third waiting behind it is restarted while its
/// new agent host cannot start and the sweep after it fails, twice, once with
/// the supervisor restarted in between and once without. Neither failure
/// ends the old host, takes an input position there or stores a checkpoint.
/// The Restart that then works shows the sent prompts and the answer above one
/// separator and names the waiting one below it, and only it ends the old
/// host and removes its record.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_conversation_survives_restarts_that_fail() {
    for supervisor_restarts in [false, true] {
        check_conversation_survives_failed_restarts(supervisor_restarts).await;
    }
}

#[cfg(target_os = "linux")]
async fn check_conversation_survives_failed_restarts(supervisor_restarts: bool) {
    use crate::direct_agent::runtime::tests::{agent_host_ended, agent_host_info};

    let state = StateDir::new();
    // New agent hosts start only while this file is missing.
    let broken = state.path().join("hosts-broken");
    let programs = || breakable_programs(&state, &broken);
    let faults = || FaultHooks {
        failed_direct_restart_sweep_fault: Some(Arc::new(|| {
            Err("injected: the failed launch's scope would not empty".to_string())
        })),
        ..FaultHooks::default()
    };
    let stored = stored_direct_session_shaped(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        faults(),
        true,
        Some(programs()),
        || {},
    )
    .await;
    let record = write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the session to open").await;
    let send = |text: &str, id: &str| {
        runtime
            .input(DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: text.to_string(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: id.to_string(),
            })
            .expect("prompt");
    };
    send("hello", "prompt-1");
    super::host_terminals::poll_until("the agent's answer", || {
        said(&runtime.carried_run().transcript).starts_with("echo")
    })
    .await;
    // The agent asks permission for this one, which holds the next back.
    send("ask me", "prompt-2");
    until(&runtime, "the agent's question", |status| {
        status.session_status() == SessionStatus::Waiting
    })
    .await;
    send("still waiting", "prompt-3");
    // Only what the old host's checkpoint holds outlives the runtime. A
    // withdrawn prompt is shown as gone only once a checkpoint holds that
    // (R-650Q4), and so holds the prompt sent before it.
    send("taken back", "prompt-4");
    assert_eq!(queued_texts(&runtime), ["still waiting", "taken back"]);
    runtime
        .input(crate::direct_agent::take_back("prompt-4"))
        .expect("retracted");
    super::host_terminals::poll_until("the queue to be saved", || runtime.attach().is_ok()).await;
    let waiting = queued_texts(&runtime);
    assert_eq!(
        waiting,
        ["still waiting"],
        "premise: the third prompt waits"
    );

    std::fs::write(&broken, "").unwrap();
    let mut sup = Arc::clone(&stored.sup);
    let mut left = None;
    for (attempt, generation) in [("first", 2), ("second", 3)] {
        let error = sup
            .restart_session(&stored.id, true, None, None)
            .await
            .expect_err("the new host cannot start");
        assert!(
            format!("{error:#}").contains("process tree could not be swept"),
            "premise: the {attempt} failure is ambiguous: {error:#}"
        );
        let row = sup.store.session(&stored.id).await.unwrap().unwrap();
        assert_eq!(row.generation, generation);
        assert_unadopted(&sup, &stored.id).await;
        assert!(record.exists(), "the old host's record survives");
        let info = agent_host_info(&stored.socket).await;
        let now = (info.checkpoint_seq, info.input_accepted);
        assert_eq!(*left.get_or_insert(now), now, "reading changed nothing");
        if supervisor_restarts {
            drop(sup);
            sup = restarting_supervisor(&state, programs(), faults()).await.0;
            assert_unadopted(&sup, &stored.id).await;
        }
    }

    std::fs::remove_file(&broken).unwrap();
    sup.restart_session(&stored.id, true, None, None)
        .await
        .expect("the new host starts");
    let transcript = shown_after_restart(&sup, &stored.id).await;
    let above = above_the_separator(&transcript);
    assert_eq!(prompts_in(above), 2, "{transcript:?}");
    assert!(said(above).starts_with("echo"), "{transcript:?}");
    let named = undelivered(&transcript[above.len()..]);
    assert!(
        named.len() == 1 && named[0].contains("still waiting"),
        "the new run names the waiting prompt: {transcript:?}"
    );
    assert!(
        agent_host_ended(&stored.socket).await,
        "the old host ended once the new one ran"
    );
    assert!(!record.exists(), "and its record went");
}

/// Why: the old host's stored checkpoint can be a moment older than what its
/// agent last said, and prompts still waiting for that agent never reach it:
/// both would be lost without a word (R-BQ832, R-ACCKR). And a session can
/// have more than one recorded host left. The newest already holds what came
/// before it, so taking an older one, or both, would show the wrong history.
///
/// Specified: launch 1's host holds a checkpoint with one prompt sent and one
/// waiting, and its agent wrote a line after that checkpoint; launch 0's host
/// is still recorded and says something else. A plain Restart shows the sent
/// prompt and that last line above the separator, names the waiting prompt
/// below it as not delivered, shows nothing of launch 0's, and ends both
/// hosts.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_carries_the_newest_old_hosts_last_words_and_waiting_prompts() {
    use crate::direct_agent::runtime::tests::{
        agent_host_ended, agent_host_in, agent_host_info, last_words_agent, run_checkpoint,
    };
    let state = StateDir::new();
    let left = FailedRestart::leaving(
        &state,
        &last_words_agent("last words"),
        run_checkpoint("sent", "waiting"),
        "s1",
    )
    .await;
    let older = agent_host_in(
        state.path(),
        &left.id,
        0,
        &last_words_agent("older words"),
        run_checkpoint("older", "older still"),
    )
    .await;
    let older_record = write_agent_launch_record(&state, &left.id, 0, &older);
    assert_eq!(
        agent_host_info(&left.socket).await.checkpoint_offset,
        0,
        "premise: the last words follow the checkpoint"
    );

    left.sup
        .restart_session(&left.id, true, None, None)
        .await
        .expect("the restart works");
    let transcript = left.restarted().await;
    let above = above_the_separator(&transcript);
    assert_eq!(prompts_in(above), 1, "{transcript:?}");
    assert_eq!(said(above), "last words", "{transcript:?}");
    let named = undelivered(&transcript);
    assert!(
        named.len() == 1 && named[0].contains("waiting"),
        "{transcript:?}"
    );
    assert!(undelivered(above).is_empty(), "named as the new run's");
    assert!(agent_host_ended(&older).await, "the older host ended too");
    assert!(!older_record.exists());
}

/// Restart can't offer an old ID after a lost clear. With no capture
/// that same ID can still be the only evidence that marked Replace
/// would delete a session whose conversation was never saved (R-M429Y).
#[farhelm_testtrace::test]
async fn a_lost_clear_hides_the_old_id_but_still_blocks_bulk_replace() {
    use crate::service::status::entry_info;
    let (_state, sup, _live, _host) = direct_fixture().await;
    let row = super::host_terminals::host_row("s1", Path::new("unused"));
    sup.store.insert_session(row, None).await.unwrap();
    let runtime = crate::direct_agent::runtime::tests::lost_clear();
    assert!(!runtime.reading().unread);
    let mut entry = entry_with(None, LastOutcome::Running);
    entry.info.agent_kind = AgentKind::AntigravityAcp;
    entry.snapshot.kind = entry.info.agent_kind;
    entry.direct = Some(runtime);
    entry.run.previous_gone_conversation = Some("older".into());
    let info = entry_info(&entry);
    assert_eq!(info.restart_offer, RestartOffer::NotCaptured);
    assert_eq!(info.unsaved_conversation, None);
    let refused = sup
        .check_bulk_replace(&Arc::new(entry), None)
        .await
        .unwrap_err();
    assert_refused_over_an_unsaved_conversation(&refused);
}

/// The clear to s3 died with its host before a checkpoint saved the
/// switch. Even a reopened runtime that remembers s1 from an earlier
/// replay must leave plain Restart free to resume the saved s2 (R-BWGME).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_clear_lost_with_its_host_resumes_the_saved_conversation() {
    use crate::direct_agent::runtime::{
        Link,
        tests::{config_at, lost_clear},
    };
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut row = direct_row(&id, 1);
    row.captured_conversation = Some("s2".into());
    plant_row(&state, row, None).await;
    let programs = RestartPrograms::running(&state, &resuming_agent());
    let (sup, _) = restarting_supervisor(&state, programs, FaultHooks::default()).await;
    assert_unadopted(&sup, &id).await;

    // Plant the result of the lost clear instead of racing an actual
    // host's checkpoint acknowledgement.
    let dir = crate::hosts::ensure_agents_dir(state.path()).unwrap();
    let socket = crate::hosts::HostName::random().unwrap().socket_in(&dir);
    let runtime = DirectAgentHandle::start(config_at(socket, lost_clear().known_run()));
    until(&runtime, "the clear's host to read as gone", |status| {
        status.link == Link::Gone
    })
    .await;
    assert_eq!(runtime.reading().conversation.as_deref(), Some("s1"));
    assert!(runtime.reading().lost_clear);
    {
        let mut sessions = sup.sessions.lock().await;
        let entry = Arc::get_mut(sessions.get_mut(&id).unwrap()).expect("no other readers");
        entry.direct = Some(runtime);
        // Losing the switch must not revive a still older warning.
        entry.run.previous_gone_conversation = Some("older".into());
    }
    sup.restart_session(&id, false, None, None).await.unwrap();
    assert_resumed(&sup, &id, "s2").await;
}

/// The transcript read from an earlier launch's surviving host already
/// belongs to the new conversation, even though only the journal holds
/// the answer to the clear. Never carry it into s1 unasked. Its ID,
/// including the trailing comma, takes precedence over the observation
/// inherited from an even older run.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_clear_read_from_an_earlier_launch_refuses_an_unnamed_restart() {
    use crate::direct_agent::runtime::tests::host_with_uncheckpointed_clear;
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = host_with_uncheckpointed_clear(state.path(), &id).await;
    let left = FailedRestart::around(&state, id, socket, "s1").await;
    {
        let mut sessions = left.sup.sessions.lock().await;
        let entry = Arc::get_mut(sessions.get_mut(&left.id).unwrap()).expect("no other readers");
        entry.run.previous_gone_conversation = Some("older".into());
    }
    let reason = left.refused().await;
    assert!(
        reason.contains("previous launch")
            && reason.contains("“s1”")
            && reason.contains("“s2,”")
            && reason.contains("Restart with…")
            && !reason.contains("“older”")
            && !reason.contains("cannot record"),
        "{reason}"
    );
    left.sup
        .end_agent_host(&left.socket, &left.id)
        .await
        .unwrap();
}

/// Why: Restart never shows one conversation's history above another
/// (R-BPTZ2). An ordinary mismatch says to try again shortly, since the
/// running session is about to record its conversation; here nothing ever
/// will, so that advice would refuse for good. The refusal has to name
/// both conversations, and doing what it says has to work (R-0GZCQ,
/// R-RG0ME).
///
/// Specified: the old host is in `s1` while the session recorded `c-1`. A
/// plain Restart is refused naming both, without suggesting a retry, with
/// nothing stopped and the old host as it was. Restart with, naming `c-1`,
/// then goes ahead and shows the old host's history. If the old run
/// opened an unrecordable ID, the refusal offers only `c-1`.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_old_host_in_another_conversation_refuses_only_an_unnamed_restart() {
    use crate::direct_agent::runtime::tests::{
        agent_host_in, agent_host_info, last_words_agent, opened_checkpoint, run_checkpoint,
    };
    {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let socket = agent_host_in(
            state.path(),
            &id,
            1,
            "exec cat >/dev/null",
            opened_checkpoint("bad-é"),
        )
        .await;
        let left = FailedRestart::around(&state, id, socket, "c-1").await;
        let reason = left.refused().await;
        assert!(
            reason.contains("cannot record")
                && reason.contains("“c-1”")
                && reason.contains("Restart with…")
                && !reason.contains("bad-é"),
            "{reason}"
        );
        left.sup
            .end_agent_host(&left.socket, &left.id)
            .await
            .unwrap();
    }
    let state = StateDir::new();
    let left = FailedRestart::leaving(
        &state,
        &last_words_agent("last words"),
        run_checkpoint("sent", "waiting"),
        "c-1",
    )
    .await;
    let before = agent_host_info(&left.socket).await;
    let refused = left.refused().await;
    assert!(
        refused.contains("previous launch")
            && refused.contains("hasn't saved")
            && refused.contains("s1")
            && refused.contains("c-1")
            && refused.contains("Restart with…")
            && !refused.contains("cannot record")
            && !refused.to_ascii_lowercase().contains("try again"),
        "{refused}"
    );
    assert_eq!(
        agent_host_info(&left.socket).await,
        before,
        "the old host is as it was"
    );

    let launch = direct_row(&left.id, 2).launch;
    let named = farhelm_proto::NamedConversationStart {
        conversation: "c-1".to_string(),
        argv: launch.start_argv().expect("a start command"),
    };
    left.sup
        .restart_session_named(
            None,
            &left.id,
            None,
            false,
            true,
            Some(launch),
            None,
            Some(named),
            Default::default(),
            None,
        )
        .await
        .expect("a restart naming the conversation goes ahead");
    let transcript = left.restarted().await;
    assert_eq!(said(above_the_separator(&transcript)), "last words");
}

/// Why: a checkpoint this build cannot read is another build's to read, so
/// its host is left alone (R-HADPJ), and starting without its history would
/// lose the conversation silently. The refusal must name ways out that work:
/// the session has no runtime, so nothing else tells the user why
/// (R-0GZCQ).
///
/// Specified: the old host's checkpoint was written by a newer Farhelm. A
/// plain Restart is refused, saying to update Farhelm on this host or delete
/// the session, with nothing stopped and the old host still running on its
/// checkpoint. Deleting the session then works and ends that host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unreadable_old_host_refuses_the_restart_and_delete_ends_it() {
    use crate::direct_agent::runtime::tests::{
        agent_host_ended, agent_host_info, last_words_agent,
    };
    let state = StateDir::new();
    let left = FailedRestart::leaving(
        &state,
        &last_words_agent("last words"),
        b"FHDA\x00\x15from the future".to_vec(),
        "s1",
    )
    .await;
    let before = agent_host_info(&left.socket).await;
    let refused = left.refused().await;
    assert!(
        refused.contains("newer version of Farhelm saved")
            && refused.contains("Nothing was restarted.")
            && refused.contains("update Farhelm on this host")
            && refused.contains("Delete removes the session and its Farhelm history.")
            && refused.contains("try deleting it")
            && !refused.contains("checkpoint"),
        "{refused}"
    );
    let after = agent_host_info(&left.socket).await;
    assert_eq!(after, before, "the old host is as it was");
    assert_eq!(after.child_exit, None, "its agent still runs");

    let shown = {
        let sessions = left.sup.sessions.lock().await;
        crate::service::status::entry_info(&sessions[&left.id])
    };
    let guard = farhelm_proto::DeleteGuard::for_session(&shown);
    let deleted = delete_reply(&left.sup, &left.id, guard).await;
    assert!(
        matches!(deleted, ControlMsg::SessionDeleted { .. }),
        "{guard:?}: {deleted:?}"
    );
    assert!(
        agent_host_ended(&left.socket).await,
        "delete ended the host"
    );
}

/// A connection lost while reading the history says nothing about the
/// conversation being gone. Restart leaves the host alone, says to try
/// again first and explains the cost of deleting the session (R-BQ832).
///
/// Specified: the old host answers for its tag and its child and then hangs
/// up when asked for its output. This is past the point where a guarded
/// Delete would also have refused the connection.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_old_host_that_hangs_up_refuses_the_restart_for_now() {
    use crate::direct_agent::runtime::tests::StandInAgentHost;
    use crate::hosts::{HostName, HostRole, HostTag};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let agents = crate::hosts::ensure_agents_dir(state.path()).expect("the agent socket directory");
    let socket = HostName::random().expect("a name").socket_in(&agents);
    // A real process for the settle to pin, in place of the host's child.
    let child = KillOnDrop(
        std::process::Command::new("sleep")
            .arg("600")
            .spawn()
            .expect("start a stand-in agent"),
    );
    let tag = HostTag {
        session_id: id.clone(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: HostRole::Agent {
            generation: 1,
            agent_instance: None,
        },
    }
    .encode()
    .expect("a tag");
    let host = StandInAgentHost::serve(&socket, tag, child.0.id());
    let left = FailedRestart::around(&state, id, socket, "s1").await;

    let refused = left.refused().await;
    assert!(
        refused.starts_with(
            "Farhelm lost its connection to the process holding the conversation history, \
             so nothing was restarted. Try again."
        ) && !refused.contains("terminal host")
            && !refused.contains("ended"),
        "{refused}"
    );
    assert_delete_fallback(&refused);
    assert!(!host.shut_down.load(std::sync::atomic::Ordering::SeqCst));
    host.task.abort();
}

/// Deleting a session can destroy the agent's own copy too. The retry
/// must come first and the fallback must say what can be lost.
fn assert_delete_fallback(message: &str) {
    assert!(
        message.ends_with(
            "Try again. Delete removes the session and its Farhelm history. If the agent saved a \
             copy, that copy stays on disk unless you also delete its sandbox or container. \
             If retrying doesn't help, you can try deleting the session."
        ),
        "{message}"
    );
}

/// The app has no run ID for either Error. Only the one that may still
/// be running requires it. A transient read failure must omit the fallback
/// then, and a permanent refusal must qualify it (R-BQ832, R-399SH).
#[farhelm_testtrace::test]
fn history_read_advice_tracks_the_guard_on_an_unidentified_error() {
    use crate::direct_agent::runtime::{HostRunUnread, Stopped, conversation_read_error};
    use crate::hosts::client::ClientError;
    use crate::service::core::direct_agents::history_read_refusal;

    let mut shown = entry_with(None, LastOutcome::Running).info;
    shown.agent_kind = AgentKind::AntigravityAcp;
    for agent_ended in [true, false] {
        shown.status = SessionStatus::Error {
            detail: "failed".into(),
            failed_run: None,
            agent_ended,
        };
        for (error, cause) in [
            (
                ClientError::Timeout,
                "The process holding the conversation history didn't answer in time",
            ),
            (
                ClientError::Io("terminal host ended".into()),
                "Farhelm couldn't read the conversation history from the process holding it",
            ),
        ] {
            let why = conversation_read_error(Path::new("unused"), error);
            assert_eq!(why, cause);
            let message = history_read_refusal(&shown, HostRunUnread::NotNow(why.into()));
            assert!(
                message.starts_with(&format!("{cause}, so nothing was restarted. Try again.")),
                "{message}"
            );
            assert!(
                !message.contains("terminal host") && !message.contains("ended"),
                "{message}"
            );
            if agent_ended {
                assert_delete_fallback(&message);
            } else {
                assert!(
                    message.ends_with("Try again.") && !message.contains("delet"),
                    "{message}"
                );
            }
        }
        let message = history_read_refusal(
            &shown,
            HostRunUnread::Unusable {
                reason: "newer checkpoint".into(),
                stopped: Stopped::NewerCheckpoint,
            },
        );
        assert!(
            message.contains("Nothing was restarted.")
                && message.contains("Delete removes the session")
                && !message.contains("checkpoint"),
            "{message}"
        );
        super::host_terminals::assert_delete_advice(&message, !agent_ended);
    }
}

/// A guarded Delete has to verify the recorded process too. If Restart
/// cannot connect or loses the connection while pinning the child, offer
/// only a retry. Neither failure establishes that the process ended.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_that_cannot_check_an_old_process_offers_only_retry() {
    use crate::direct_agent::runtime::tests::StandInAgentHost;
    use crate::hosts::{HostRole, HostTag};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = unserved_agent_socket(&state);
    // A stream connect to a datagram socket fails with EPROTOTYPE on
    // Linux. A missing socket would count as a host known to be gone.
    let datagram = std::os::unix::net::UnixDatagram::bind(&socket).unwrap();
    let left = FailedRestart::around(&state, id, socket, "s1").await;
    let refused = left.refused().await;
    assert!(
        refused.starts_with(
            "Farhelm couldn't connect to the process holding the conversation history."
        ),
        "{refused}"
    );
    drop(datagram);
    std::fs::remove_file(&left.socket).unwrap();

    let tag = HostTag {
        session_id: left.id.clone(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: HostRole::Agent {
            generation: 1,
            agent_instance: None,
        },
    }
    .encode()
    .unwrap();
    let host = StandInAgentHost::dying_before_its_child_is_read(&left.socket, tag, 1);
    let lost = left.refused().await;
    assert!(!left.socket.exists(), "the host received the pin's Info");
    assert!(
        lost.starts_with(
            "Farhelm lost its connection to the process holding the conversation history."
        ),
        "{lost}"
    );
    host.task.abort();
    for message in [refused, lost] {
        assert!(
            message.ends_with(
                ". That process may still be running, so nothing was restarted. Try again."
            ),
            "{message}"
        );
        assert!(
            !message.contains("terminal host")
                && !message.contains("agent host")
                && !message.contains("ended")
                && !message.contains("delet"),
            "{message}"
        );
    }
}

/// Why: an older host still recorded holds the history without the session's
/// last run. Bringing it back when that run was confirmed, or when Farhelm
/// followed it, would show a conversation with a hole and nothing to say so
/// (R-BQ832). Its runtime having lost the run with its host is the case that
/// tempts one to look further back.
///
/// Specified: launch 1's host is still recorded, and launch 2's is gone. A
/// Restart carries nothing when the row confirms launch 2, and nothing when
/// it does not but the session's runtime had followed a run. When that
/// runtime never had one, the Restart carries launch 1's history, and names
/// the prompt the runtime held beside the one waiting in the host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn only_an_unconfirmed_launch_nothing_followed_reads_an_older_host() {
    use crate::direct_agent::runtime::tests::recovery_with_prompt;
    use crate::direct_agent::runtime::tests::{config_at, last_words_agent, run_checkpoint};
    use crate::direct_agent::runtime::{KnownRun, Link};

    for (confirmed, followed) in [(true, false), (false, true), (false, false)] {
        let case = format!("confirmed {confirmed}, followed {followed}");
        let state = StateDir::new();
        let left = FailedRestart::leaving(
            &state,
            &last_words_agent("last words"),
            run_checkpoint("sent", "waiting"),
            "s1",
        )
        .await;
        let gone = crate::hosts::HostName::random().expect("a name");
        if confirmed {
            rusqlite::Connection::open(state.path().join("supervisor.db"))
                .unwrap()
                .execute(
                    "UPDATE sessions SET terminal_address = ?1, outcome_state = 'running'",
                    [gone.to_string()],
                )
                .unwrap();
        }
        // The runtime of launch 2, on a socket nothing serves.
        let runtime = DirectAgentHandle::start(config_at(
            gone.socket_in(&crate::hosts::agents_dir(state.path())),
            KnownRun {
                followed,
                recovery: recovery_with_prompt("held-here", "held here"),
                ..KnownRun::default()
            },
        ));
        until(&runtime, "launch 2's host to read as gone", |status| {
            status.link == Link::Gone
        })
        .await;
        {
            let mut sessions = left.sup.sessions.lock().await;
            let entry = Arc::clone(&sessions[&left.id]);
            let outcome = entry.run.outcome.lock().unwrap().clone();
            let published = crate::service::core::relaunched_entry_with(
                &entry,
                entry.info.clone(),
                None,
                Some(runtime),
                2,
                None,
                outcome,
                false,
            );
            sessions.insert(left.id.clone(), published);
        }

        left.sup
            .restart_session(&left.id, true, None, None)
            .await
            .unwrap_or_else(|error| panic!("{case}: {error:#}"));
        let transcript = left.restarted().await;
        let named = undelivered(&transcript);
        if confirmed || followed {
            assert!(!transcript.contains(&separator()), "{case}: {transcript:?}");
            assert_eq!(said(&transcript), "", "{case}");
            assert_eq!(named.len(), 1, "{case}: {named:?}");
        } else {
            let above = above_the_separator(&transcript);
            assert_eq!(said(above), "last words", "{case}");
            assert_eq!(named.len(), 2, "{case}: {named:?}");
            assert!(named[0].contains("waiting") && named[1].contains("held here"));
        }
    }
}

// ---- A failed Restart whose undo cannot be saved ---------------------------------

/// Refuse the write that leaves Launching on undo. The previous run
/// may already carry the exit of the agent Restart just stopped.
/// Also refuses a new launch's confirmation, so a Restart that is meant to
/// work needs [`accept_writes`] first.
#[cfg(target_os = "linux")]
fn refuse_the_undo(state: &StateDir) {
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER refuse_undo BEFORE UPDATE OF outcome_state ON sessions \
             WHEN OLD.outcome_state = 'launching' AND NEW.outcome_state IN ('running', 'exited') \
             BEGIN SELECT RAISE(ABORT, 'injected undo failure'); END;",
        )
        .unwrap();
}

/// Take back [`refuse_the_undo`].
#[cfg(target_os = "linux")]
fn accept_writes(state: &StateDir) {
    rusqlite::Connection::open(state.path().join("supervisor.db"))
        .unwrap()
        .execute_batch("DROP TRIGGER refuse_undo;")
        .unwrap();
}

/// Why: a caller decides by the kind whether a failed Restart is worth
/// another try, and the unsaved undo says nothing about that. The reasons
/// themselves have to reach the user in an order that reads as a sentence,
/// with the advice last (R-0GZCQ, R-BQ832).
///
/// Specified: the reply has the kind of the failed start, also when that
/// error sits under added context, and "internal" when the start named none.
/// Its text gives the failed start with its context, then the undo.
#[farhelm_testtrace::test]
fn an_unsaved_undo_is_reported_as_the_failed_start_it_follows() {
    use super::super::direct_agents::unsaved_undo_error;

    let refused = anyhow::Error::from(RequestError::new(ErrorKind::Unavailable, "no manager"))
        .context("preparing the start");
    let undo = anyhow::anyhow!("disk full").context("saving the session");
    let reply = unsaved_undo_error(&refused, &undo);
    assert_eq!(reply.kind, ErrorKind::Unavailable);
    assert_eq!(
        reply.message,
        "Farhelm couldn't start the agent again (preparing the start: no manager) and couldn't \
         save that the restart was undone (saving the session: disk full). Restart the session \
         again once Farhelm can save on this host."
    );
    assert_eq!(
        unsaved_undo_error(&anyhow::anyhow!("no such file"), &undo).kind,
        ErrorKind::Internal
    );
}

/// What happens between a failed Restart whose undo could not be saved and
/// the next Restart, for [`check_restart_after_unsaved_undo`].
#[cfg(target_os = "linux")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AfterUnsavedUndo {
    Stop,
    SupervisorRestart,
    StopThenSupervisorRestart,
}

/// Why: when the new agent did not start and the database then refused to put
/// the old run back, the session was left on the runtime the Restart had
/// closed. It could not be opened, stopped or restarted until Farhelm
/// restarted on that host, and the Restart after that lost the history
/// (R-BQ832, R-DCCV6).
///
/// Specified: a session whose agent answered a prompt is restarted while new
/// agent hosts cannot start and the undo is refused. The error names the
/// failed start and the unsaved undo. The session stays on the claimed
/// launch as launching, and opens with its conversation, read from the
/// old host. Once the database accepts writes, a Restart shows the prompt and
/// the answer above the separator and ends the old host, whether the session
/// was stopped first, the supervisor restarted first (the session then has no
/// runtime), or both.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_whose_undo_cannot_be_saved_leaves_the_session_usable() {
    for after in [
        AfterUnsavedUndo::Stop,
        AfterUnsavedUndo::SupervisorRestart,
        AfterUnsavedUndo::StopThenSupervisorRestart,
    ] {
        check_restart_after_unsaved_undo(after).await;
    }
}

#[cfg(target_os = "linux")]
async fn check_restart_after_unsaved_undo(after: AfterUnsavedUndo) {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_ended};

    let state = StateDir::new();
    let broken = state.path().join("hosts-broken");
    let stored = stored_direct_session_shaped(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        true,
        Some(breakable_programs(&state, &broken)),
        || {},
    )
    .await;
    let record = write_agent_launch_record(&state, &stored.id, 1, &stored.socket);
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the session to open").await;
    runtime
        .input(DirectAgentInput::SendPrompt {
            intent: Default::default(),
            steer_turn: None,
            synthetic: false,
            text: "hello".to_string(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: "prompt-1".to_string(),
        })
        .expect("prompt");
    super::host_terminals::poll_until("the agent's answer", || {
        said(&runtime.carried_run().transcript).starts_with("echo")
    })
    .await;

    std::fs::write(&broken, "").unwrap();
    refuse_the_undo(&state);
    let error = stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect_err("the new host cannot start");
    let shown = format!("{error:#}");
    let (start, undo) = shown
        .strip_prefix(
            "The old agent was stopped. Restart failed: Farhelm couldn't start the agent again (",
        )
        .and_then(|rest| rest.split_once(") and couldn't save that the restart was undone ("))
        .unwrap_or_else(|| panic!("{after:?}: one sentence names both failures: {shown}"));
    assert!(
        start.contains("starting the session's agent process"),
        "{after:?}: the start's reason comes first: {shown}"
    );
    assert!(
        undo.contains("injected undo failure")
            && undo.ends_with("). Restart the session again once Farhelm can save on this host."),
        "{after:?}: the undo's reason, then the advice: {shown}"
    );

    let row = stored.sup.store.session(&stored.id).await.unwrap().unwrap();
    assert_eq!((row.generation, &row.outcome), (2, &LastOutcome::Launching));
    assert!(row.terminal_address.is_empty(), "{after:?}: {row:?}");
    let entry = stored.sup.sessions.lock().await[&stored.id].clone();
    assert_eq!(entry.generation, 2, "{after:?}: as the row has it");
    assert_eq!(*entry.run.outcome.lock().unwrap(), LastOutcome::Launching);
    let reopened = entry.direct.clone().expect("a runtime is published");
    drop(entry);
    assert_eq!(reopened.socket(), stored.socket, "on the old host");
    assert!(
        reopened.known_run().user_ended,
        "undo failed after the sweep"
    );
    until(&reopened, "the old host to be read", |status| {
        status.link == Link::Connected
            && status.core.as_ref().is_some_and(|core| core.exit.is_some())
    })
    .await;
    let shown = transcript_of(&reopened.attach().expect("the session opens").0);
    assert_eq!(prompts_in(&shown), 1, "{after:?}: {shown:?}");
    assert!(said(&shown).starts_with("echo"), "{after:?}: {shown:?}");

    accept_writes(&state);
    std::fs::remove_file(&broken).unwrap();
    if after != AfterUnsavedUndo::SupervisorRestart {
        let outcome = stop_an_exited_direct_agent(&stored).await;
        assert!(
            matches!(outcome, LastOutcome::Exited { .. }),
            "{after:?}: Stop records the end: {outcome:?}"
        );
    }
    let StoredDirect {
        sup, id, socket, ..
    } = stored;
    let sup = if after == AfterUnsavedUndo::Stop {
        sup
    } else {
        reopened.close();
        drop(sup);
        let programs = breakable_programs(&state, &broken);
        let sup = restarting_supervisor(&state, programs, FaultHooks::default())
            .await
            .0;
        assert!(
            sup.sessions.lock().await[&id].direct.is_none(),
            "{after:?}: premise: the next supervisor does not follow an earlier launch's host"
        );
        assert!(agent_host_answers(&socket).await, "which still runs");
        sup
    };

    sup.restart_session(&id, true, None, None)
        .await
        .expect("the session restarts");
    let transcript = shown_after_restart(&sup, &id).await;
    let above = above_the_separator(&transcript);
    assert_eq!(prompts_in(above), 1, "{after:?}: {transcript:?}");
    assert!(said(above).starts_with("echo"), "{after:?}: {transcript:?}");
    assert!(agent_host_ended(&socket).await, "{after:?}: the old host");
    assert!(!record.exists(), "{after:?}: and its record");
}

/// Why: after a Restart with other settings whose undo could not be saved,
/// the session holds the new settings but reads the old agent's host, which
/// still says which model was picked there. Saved for the session, that pick
/// would override the settings the user just chose at the next Restart
/// (R-K32D7, R-ZRWZT, R-RXD4A).
///
/// Specified: an agent accepts a switch to "pro", and the session is then
/// restarted, plainly or with a launch on "flash", with a start that fails
/// and an undo that is refused. A tick right away, one after the reopened
/// runtime has read "pro" from the old host again, and one after another
/// Restart that the database refused, which reopens the runtime once more,
/// leave the row with no choice after the Restart with. After the plain one
/// the row keeps "pro".
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unsaved_undo_leaves_the_replacement_launchs_model_alone() {
    for replaced in [false, true] {
        let state = StateDir::new();
        // This supervisor has no host program, so no new host can start.
        let stored = stored_direct_session_running(
            &state,
            &agent_offering_models(),
            launch(None),
            Some("s1"),
        )
        .await;
        let runtime = published_runtime(&stored.sup, &stored.id).await;
        until_caught_up(&runtime, "the session to open").await;
        switch_before_restart(&stored.sup, &stored.id, &runtime).await;
        let accepted = runtime.settled_config_overrides();
        let mut other = stored.sup.sessions.lock().await[&stored.id]
            .info
            .launch
            .clone();
        let SessionLaunch::Agent { selection, .. } = &mut other else {
            panic!("an agent launch");
        };
        selection.model = Some("flash".to_string());

        refuse_the_undo(&state);
        let error = stored
            .sup
            .restart_session(&stored.id, true, replaced.then(|| other.clone()), None)
            .await
            .expect_err("the new host cannot start");
        assert!(
            format!("{error:#}").contains("injected undo failure"),
            "premise: the undo was refused: {error:#}"
        );
        accept_writes(&state);

        let entry = stored.sup.sessions.lock().await[&stored.id].clone();
        assert_eq!(entry.info.launch == other, replaced, "as the row has it");
        let reopened = entry.direct.clone().expect("a runtime is published");
        let expected = accepted.clone().filter(|_| !replaced);
        let tick = async |when: &str| {
            let entry = stored.sup.sessions.lock().await[&stored.id].clone();
            stored
                .sup
                .commit_direct_config_overrides(&entry, None)
                .await
                .expect("tick");
            assert_eq!(
                stored.sup.saved_direct_config_for_test(&stored.id),
                expected,
                "replaced {replaced}, {when}"
            );
        };
        let read_again = async |runtime: &DirectAgentHandle| {
            until(runtime, "the old agent's exit", |status| {
                status.core.as_ref().is_some_and(|core| core.exit.is_some())
            })
            .await;
            assert_eq!(
                runtime.known_run().config_overrides,
                accepted,
                "premise: the old host still says which model was picked"
            );
        };
        tick("before the old host is read").await;
        read_again(&reopened).await;
        tick("after the old host is read").await;

        let db = rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
        db.execute_batch(
            "CREATE TRIGGER refuse_claim BEFORE UPDATE OF generation ON sessions \
             BEGIN SELECT RAISE(ABORT, 'injected claim failure'); END;",
        )
        .unwrap();
        let refused = stored
            .sup
            .restart_session(&stored.id, true, None, None)
            .await
            .expect_err("the database refuses the next Restart");
        assert!(
            format!("{refused:#}").contains("injected claim failure"),
            "premise: refused after the runtime was closed: {refused:#}"
        );
        db.execute_batch("DROP TRIGGER refuse_claim;").unwrap();
        let again = published_runtime(&stored.sup, &stored.id).await;
        assert_ne!(again, reopened, "premise: the runtime was reopened");
        read_again(&again).await;
        tick("after another refused Restart").await;

        again.close();
        stored
            .sup
            .end_agent_host(&stored.socket, &stored.id)
            .await
            .expect("end the old host");
    }
}

/// Why: when an agent can continue no conversation, every Restart of its
/// launch is refused, and the way on is a Restart with another launch
/// (R-A6JEC). If that one fails and cannot be undone, the session has the new
/// launch but reads the old agent's host. Taking the old agent's answer for
/// the new launch's would refuse every further Restart, for a reason that is
/// not true, until Farhelm restarted on that host (R-BQ832, R-DCCV6).
///
/// Specified: a session keeps conversation `c-1`, which its agent cannot
/// continue, and is not offered Restart. A Restart with another launch fails
/// to start and its undo is refused. Once the old host has been read again
/// the session is offered Restart, and a plain one works as soon as hosts
/// start and the database accepts writes.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unsaved_undo_does_not_hold_the_old_agents_limits_against_the_new_launch() {
    use crate::direct_agent::driver::DriverPhase;
    let state = StateDir::new();
    let broken = state.path().join("hosts-broken");
    let stored = stored_direct_session_shaped(
        &state,
        AGENT_CONTINUING_NOTHING,
        restart_of_c1(),
        Some("c-1"),
        FaultHooks::default(),
        true,
        Some(breakable_programs(&state, &broken)),
        || {},
    )
    .await;
    let run_failed = |status: &crate::direct_agent::DirectStatus| {
        (status.core.as_ref()).is_some_and(|core| matches!(core.phase, DriverPhase::Failed(_)))
    };
    let offer = async || {
        let entry = stored.sup.sessions.lock().await[&stored.id].clone();
        crate::service::status::session_restart_offer(&entry)
    };
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until(&runtime, "the agent's start to fail", run_failed).await;
    assert_eq!(offer().await, RestartOffer::NotCaptured, "premise");

    let mut other = stored.sup.sessions.lock().await[&stored.id]
        .info
        .launch
        .clone();
    let SessionLaunch::Agent { selection, .. } = &mut other else {
        panic!("an agent launch");
    };
    selection.model = Some("flash".to_string());
    std::fs::write(&broken, "").unwrap();
    refuse_the_undo(&state);
    let error = stored
        .sup
        .restart_session(&stored.id, true, Some(other), None)
        .await
        .expect_err("the new host cannot start");
    assert!(
        format!("{error:#}").contains("injected undo failure"),
        "premise: the undo was refused: {error:#}"
    );

    let reopened = published_runtime(&stored.sup, &stored.id).await;
    until(&reopened, "the old host to be read again", run_failed).await;
    assert!(
        reopened.known_run().continues_none,
        "premise: the old agent still says it can continue nothing"
    );
    assert_eq!(offer().await, RestartOffer::Resume);
    assert!(!reopened.reading().continues_none);

    accept_writes(&state);
    std::fs::remove_file(&broken).unwrap();
    stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .expect("the new launch restarts");
    shown_after_restart(&stored.sup, &stored.id).await;
}

// ---- Rows an older database left behind ------------------------------------------

/// A launch's first stage that still runs, and its identity for the launch
/// record. While it runs nothing can tell whether the launch's host will come
/// up, which is how these tests make a later launch unreadable.
pub(super) fn running_first_stage() -> (KillOnDrop, crate::hosts::HostProcess) {
    let child = KillOnDrop(
        std::process::Command::new("sleep")
            .arg("600")
            .spawn()
            .expect("start a stand-in first stage"),
    );
    let identity =
        crate::hosts::HostProcess::current(child.0.id()).expect("the first stage's identity");
    (child, identity)
}

/// An agent socket path in `state` that nothing serves, in a socket folder
/// that passes its check.
#[cfg(target_os = "linux")]
pub(super) fn unserved_agent_socket(state: &StateDir) -> PathBuf {
    crate::hosts::ensure_agents_dir(state.path()).expect("the agent socket folder");
    crate::hosts::HostName::random()
        .unwrap()
        .socket_in(&crate::hosts::agents_dir(state.path()))
}

/// [`direct_row`] at launch 0 as a confirmed launch at `socket`, recorded with
/// no scope: these tests' supervisors have no scope manager, and a refusal must
/// be about the agent rather than about a scope they cannot check.
fn confirmed_direct_row(id: &str, socket: &Path) -> crate::store::StoredSession {
    let mut row = direct_row(id, 0);
    row.terminal_address = socket.file_name().unwrap().to_str().unwrap().to_string();
    row.outcome = LastOutcome::Running;
    row.launch_scoped = false;
    row
}

/// A real agent host for a session that has already changed agents. No
/// production path creates such a session yet. Check what the host reports
/// before a runtime takes the socket (asking again would displace it).
#[cfg(target_os = "linux")]
async fn chat_host_for_agent(
    state: &StateDir,
    id: &str,
    generation: i64,
    instance: &str,
    script: &str,
    checkpoint: Vec<u8>,
) -> PathBuf {
    use crate::direct_agent::runtime::tests::{agent_host_info, agent_host_tagged_with};
    use crate::hosts::tag::{HostRole, HostTag, creation_stamp};
    let tag = HostTag {
        session_id: id.into(),
        created_ns: creation_stamp(),
        role: HostRole::Agent {
            generation,
            agent_instance: Some(instance.into()),
        },
    };
    let socket =
        agent_host_tagged_with(state.path(), tag.encode().unwrap(), script, checkpoint).await;
    assert_eq!(
        HostTag::decode(&agent_host_info(&socket).await.tag).unwrap(),
        tag
    );
    socket
}

/// A restored row can have the right session, generation and even address
/// for the wrong chat. Neither a runtime at that address nor recovery by
/// record (including a retried create's second look) may read that chat.
/// Delete still owns the host and can end it with consent.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_cannot_adopt_another_agent_at_its_own_generation() {
    use crate::direct_agent::runtime::tests::{agent_host_ended, agent_host_in, agent_host_info};
    use crate::direct_agent::runtime::{Link, Stopped};
    use crate::service::status::entry_info;
    use farhelm_proto::DeleteGuard;

    for confirmed in [false, true] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let socket = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(Some("private"))).await;
        write_agent_launch_record(&state, &id, 1, &socket);
        let mut row = direct_row(&id, 1);
        row.agent_instance = Some("current".into());
        row.captured_conversation = Some("s1".into());
        row.launch_scoped = false;
        if confirmed {
            row.terminal_address = socket.file_name().unwrap().to_str().unwrap().into();
            row.outcome = LastOutcome::Running;
        }
        plant_row(&state, row, None).await;
        let before = agent_host_info(&socket).await;
        assert!(before.child_exit.is_none());
        assert_eq!(before.input_accepted, 0);
        let sup = restarted_supervisor(&state).await;
        if confirmed {
            let runtime = published_runtime(&sup, &id).await;
            until(&runtime, "refusal of another agent's host", |status| {
                matches!(
                    status.link,
                    Link::Unavailable {
                        stopped: Some(Stopped::OtherAgent { generation: 1 }),
                        ..
                    }
                )
            })
            .await;
            assert!(Stopped::OtherAgent { generation: 1 }.delete_ends_host());
            assert!(!runtime.followed_a_run());
            let shown = entry_info(&sup.sessions.lock().await[&id]);
            assert_eq!(shown.status, SessionStatus::Unknown);
            assert!(shown.unknown_authoritative);
        } else {
            assert_unadopted(&sup, &id).await;
            sup.recover_unconfirmed_direct_launch(&id).await;
            assert_unadopted(&sup, &id).await;
        }
        let error = sup
            .restart_session(&id, true, None, None)
            .await
            .unwrap_err();
        assert!(
            format!("{error:#}")
                .to_lowercase()
                .contains("another agent"),
            "{error:#}"
        );
        let after = agent_host_info(&socket).await;
        assert!(after.child_exit.is_none());
        assert_eq!(after.input_accepted, 0, "the runtime sent no input");
        let reply = delete_reply(&sup, &id, DeleteGuard::NoTabs).await;
        assert!(
            matches!(reply, ControlMsg::SessionDeleted { .. }),
            "{reply:?}"
        );
        assert!(agent_host_ended(&socket).await);
    }
}

/// Without the launch directory a running child at the saved socket
/// normally suffices for recovery. Another agent's live child must not
/// satisfy that exception, even at the exact generation in the row.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unlisted_chat_at_the_saved_address_must_be_the_same_agent() {
    use super::host_terminals::hide_launch_folder;
    use crate::direct_agent::runtime::tests::agent_host_info;
    let state = StateDir::new();
    let sup = restarted_supervisor(&state).await;
    let id = uuid::Uuid::new_v4().to_string();
    let socket = chat_host_for_agent(&state, &id, 1, "other", SH_AGENT, launch(None)).await;
    let mut row = confirmed_direct_row(&id, &socket);
    row.generation = 1;
    row.agent_instance = Some("current".into());
    sup.store.insert_session(row, None).await.unwrap();
    write_agent_launch_record(&state, &id, 1, &socket);
    assert!(agent_host_info(&socket).await.child_exit.is_none());
    let repair = hide_launch_folder(&state, &sup).await;
    let entry = sup.sessions.lock().await[&id].clone();
    assert!(entry.direct.is_none());
    assert!(crate::service::status::entry_info(&entry).unknown_authoritative);
    repair();
    assert!(agent_host_info(&socket).await.child_exit.is_none());
    sup.end_agent_host(&socket, &id).await.unwrap();
}

/// A gone replacement cannot block the restored agent. Fail its first
/// Restart after claiming the next generation so the old tag has to work
/// under a higher one, then check the tag the successful retry wrote.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_restart_keeps_the_agent_instance_through_undo() {
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::{agent_host_ended, agent_host_info};
    use crate::hosts::tag::{HostRole, HostTag};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let own = chat_host_for_agent(&state, &id, 1, "current", SH_AGENT, launch(None)).await;
    let later = chat_host_for_agent(&state, &id, 2, "other", SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 1, &own);
    let later_record = write_agent_launch_record(&state, &id, 2, &later);
    let mut row = confirmed_direct_row(&id, &own);
    row.generation = 1;
    row.agent_instance = Some("current".into());
    row.captured_conversation = Some("s1".into());
    {
        let sup = restarted_supervisor(&state).await;
        sup.end_agent_host(&later, &id).await.unwrap();
        sup.store.insert_session(row, None).await.unwrap();
    }
    assert!(agent_host_ended(&later).await && later_record.exists());
    let broken = state.path().join("broken");
    let programs = breakable_programs(&state, &broken);
    let (sup, _) = restarting_supervisor(&state, programs, FaultHooks::default()).await;
    let initial = published_runtime(&sup, &id).await;
    assert_eq!(initial.socket(), own);
    until_caught_up(&initial, "the restored agent").await;
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 1);

    std::fs::write(&broken, "").unwrap();
    let failure = sup
        .restart_session(&id, true, None, None)
        .await
        .unwrap_err();
    assert!(
        format!("{failure:#}").contains("starting the session's agent process"),
        "{failure:#}"
    );
    let undone = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(undone.generation, 3);
    assert_eq!(undone.agent_instance.as_deref(), Some("current"));
    assert_eq!(
        sup.sessions.lock().await[&id].agent_instance,
        undone.agent_instance
    );
    assert_eq!(
        undone.terminal_address,
        own.file_name().unwrap().to_str().unwrap()
    );
    let reopened = published_runtime(&sup, &id).await;
    assert_eq!(reopened.socket(), own);
    until(
        &reopened,
        "the previous host to report its child's exit",
        |status| {
            status.link == Link::Connected
                && status.core.as_ref().is_some_and(|core| core.exit.is_some())
        },
    )
    .await;

    std::fs::remove_file(&broken).unwrap();
    sup.restart_session(&id, true, None, None)
        .await
        .expect("retry");
    let next = published_runtime(&sup, &id).await;
    until_caught_up(&next, "the new chat").await;
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(row.generation, 4);
    assert_eq!(row.agent_instance, undone.agent_instance);
    assert_eq!(
        sup.sessions.lock().await[&id].agent_instance,
        row.agent_instance
    );
    assert!(agent_host_ended(&own).await);
    next.close();
    until(&next, "the runtime to release the host", |status| {
        matches!(status.link, Link::Closed { .. })
    })
    .await;
    let tag = HostTag::decode(&agent_host_info(next.socket()).await.tag).unwrap();
    assert_eq!(tag.session_id, id);
    assert_eq!(
        tag.role,
        HostRole::Agent {
            generation: row.generation,
            agent_instance: row.agent_instance
        }
    );
    sup.end_agent_host(next.socket(), &id).await.unwrap();
}

/// A newer leftover can even have the same conversation ID. Recover
/// only the older matching agent's words and waiting prompt. Without
/// a match, the other agent's open turn must neither supply history
/// nor withhold Restart for lack of consent to stop work.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_restart_carries_only_its_own_agents_history() {
    use crate::direct_agent::runtime::tests::{
        agent_host_ended, agent_host_in, last_words_agent, run_checkpoint, turn_checkpoint,
        until_agent_host_has_output,
    };
    for matching in [true, false] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let other = chat_host_for_agent(
            &state,
            &id,
            1,
            "other",
            &last_words_agent("other reply"),
            turn_checkpoint("other question", matching.then_some("other waiting")),
        )
        .await;
        until_agent_host_has_output(&other).await;
        let left = FailedRestart::around(&state, id, other, "s1").await;
        let own = if matching {
            let socket = agent_host_in(
                state.path(),
                &left.id,
                0,
                &last_words_agent("own reply"),
                run_checkpoint("own question", "own waiting"),
            )
            .await;
            until_agent_host_has_output(&socket).await;
            let record = write_agent_launch_record(&state, &left.id, 0, &socket);
            Some((socket, record))
        } else {
            None
        };
        left.sup
            .restart_session(&left.id, false, None, None)
            .await
            .expect("restart without consent to stop work");
        let transcript = left.restarted().await;
        let named = undelivered(&transcript);
        if let Some((socket, record)) = own {
            let above = above_the_separator(&transcript);
            assert_eq!(said(above), "own reply", "{transcript:?}");
            assert_eq!(prompts_in(above), 1);
            assert!(
                named.len() == 1 && named[0].contains("own waiting"),
                "{named:?}"
            );
            assert!(agent_host_ended(&socket).await && !record.exists());
        } else {
            assert_eq!(prompts_in(&transcript), 0);
            assert!(
                said(&transcript).is_empty() && named.is_empty(),
                "{transcript:?}"
            );
            assert!(!transcript.contains(&separator()), "{transcript:?}");
        }
    }
}

/// Restoring the database can leave both agents' hosts answering. Even
/// a newer run of the original agent (launch 1) must stay untouched when
/// the newest host (launch 2) belongs to its replacement. An exit still
/// leaves that host answering and holding its agent's history.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_later_chat_of_another_agent_blocks_restart_but_not_confirmed_delete() {
    use super::host_terminals::{assert_shows_unread_launch, store_row};
    use crate::direct_agent::runtime::tests::{
        agent_host_ended, agent_host_in, agent_host_info, until_host_info,
    };
    use crate::service::status::entry_info;
    use farhelm_proto::DeleteGuard;

    for exited in [false, true] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let own = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
        let first = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(None)).await;
        let script = if exited { "exit 0" } else { SH_AGENT };
        let newest = chat_host_for_agent(&state, &id, 2, "other", script, launch(None)).await;
        if exited {
            until_host_info(&newest, "the replacement to exit", |info| {
                info.child_exit.is_some()
            })
            .await;
        }
        let records = [
            write_agent_launch_record(&state, &id, 0, &own),
            write_agent_launch_record(&state, &id, 1, &first),
            write_agent_launch_record(&state, &id, 2, &newest),
        ];
        let mut row = confirmed_direct_row(&id, &own);
        row.captured_conversation = Some("s1".into());
        let stored = store_row(&state, row).await;
        let untouched = async || {
            for socket in [&own, &first, &newest] {
                let info = agent_host_info(socket).await;
                assert_eq!(
                    info.child_exit.is_some(),
                    exited && socket == &newest,
                    "{socket:?}"
                );
                assert_eq!(info.input_accepted, 0, "no runtime spoke to {socket:?}");
            }
            assert!(records.iter().all(|record| record.exists()));
        };
        untouched().await;
        let sup = restarted_supervisor(&state).await;
        let check_reload = async || {
            let entry = sup.sessions.lock().await[&id].clone();
            assert!(entry.direct.is_none());
            let shown = entry_info(&entry);
            assert_eq!(shown.status, SessionStatus::Unknown);
            assert!(shown.unknown_authoritative);
            assert_eq!(sup.store.session(&id).await.unwrap().unwrap(), stored);
        };
        check_reload().await;
        let served = serve_until_answering(&sup).await;
        check_reload().await;
        assert_shows_unread_launch(&sup, &stored, "another chat", "Another agent").await;
        // Explicit consent to stop work still covers only the agent shown.
        let refusal = sup
            .restart_session(&id, true, None, None)
            .await
            .unwrap_err();
        let message = format!("{refusal:#}");
        assert!(
            message.contains("Nothing was restarted.")
                && message.contains("Replace")
                && message.contains("Delete"),
            "{message}"
        );
        assert_eq!(
            message.contains("may still be running"),
            !exited,
            "{message}"
        );
        assert!(!message.to_lowercase().contains("try again"), "{message}");
        check_reload().await;
        untouched().await;

        let reply = delete_reply(&sup, &id, DeleteGuard::NoTabs).await;
        assert!(
            matches!(reply, ControlMsg::SessionDeleted { .. }),
            "{reply:?}"
        );
        for socket in [&own, &first, &newest] {
            assert!(agent_host_ended(socket).await, "{socket:?}");
        }
        served.abort();
    }
}

// ---- Chat sessions with terminal launches --------------------------------------

/// The session's current kind says nothing about the records a restore
/// left behind. Give each terminal launch the record its starter writes.
#[cfg(target_os = "linux")]
pub(super) fn write_terminal_launch_record(
    state: &StateDir,
    id: &str,
    generation: i64,
    socket: &Path,
    starter: crate::hosts::HostProcess,
) -> PathBuf {
    let record = super::super::host_launch::LaunchHostRecord {
        socket: crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
            .unwrap(),
        starter,
    };
    let artifacts = LaunchArtifacts::for_launch(state.path(), id, generation);
    std::fs::create_dir_all(artifacts.host().parent().unwrap()).unwrap();
    std::fs::write(artifacts.host(), record.encode()).unwrap();
    artifacts.host().to_owned()
}

/// A chat-only database skips the terminal scan. The launch record
/// must still keep both reloads from opening the old conversation, and
/// only consent to stop the agent may take down either host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_later_terminal_blocks_chat_restart_but_not_confirmed_delete() {
    use super::host_terminals::{
        AgentTerminal, assert_shows_unread_launch, ended_starter, store_row,
    };
    use crate::direct_agent::runtime::tests::{agent_host_ended, agent_host_in, agent_host_info};

    for exited in [false, true] {
        let state = StateDir::new();
        let own = agent_host_in(state.path(), "s1", 0, SH_AGENT, launch(None)).await;
        let later = AgentTerminal::start(&state, 1, "other", exited).await;
        let current = write_agent_launch_record(&state, "s1", 0, &own);
        let record = write_terminal_launch_record(&state, "s1", 1, &later.socket, ended_starter());
        let mut row = confirmed_direct_row("s1", &own);
        row.captured_conversation = Some("s1".into());
        let stored = store_row(&state, row).await;
        let sup = restarted_supervisor(&state).await;
        let check = async || {
            let entry = sup.sessions.lock().await["s1"].clone();
            let shown = crate::service::status::entry_info(&entry);
            assert!(entry.direct.is_none() && entry.terminal.is_none());
            assert_eq!(shown.status, SessionStatus::Unknown);
            assert!(shown.unknown_authoritative);
            assert_eq!(sup.store.session("s1").await.unwrap().unwrap(), stored);
            later.assert_running(true);
            let info = agent_host_info(&own).await;
            assert!(info.child_exit.is_none());
            assert_eq!(info.input_accepted, 0);
            assert!(current.exists() && record.exists());
        };
        check().await;
        let served = serve_until_answering(&sup).await;
        check().await;
        assert_shows_unread_launch(&sup, &stored, "later terminal", "Another agent").await;
        let error = sup
            .restart_session("s1", true, None, None)
            .await
            .unwrap_err();
        let message = format!("{error:#}");
        assert!(message.contains("Another agent"), "{message}");
        assert_eq!(
            message.contains("may still be running"),
            !exited,
            "{message}"
        );
        check().await;
        let reply = delete_reply(&sup, "s1", farhelm_proto::DeleteGuard::NoTabs).await;
        assert!(
            matches!(reply, ControlMsg::SessionDeleted { .. }),
            "{reply:?}"
        );
        assert!(agent_host_ended(&own).await);
        later.assert_running(false);
        served.abort();
    }
}

/// Undo keeps the launch number. The terminal record at that number
/// must neither hide a chat at the saved address nor supply an address
/// of its own. A live terminal blocks Restart in both cases. After it
/// goes away, either Restart or Delete must work on the first attempt.
/// A gone launch *after* the row also leaves the chat usable, but its
/// number is taken. The new host has to start after it.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_can_outlive_a_terminal_record_at_its_own_generation() {
    use super::host_terminals::{AgentTerminal, ended_starter, store_row};
    use crate::direct_agent::runtime::tests::{agent_host_ended, agent_host_in};
    use farhelm_proto::DeleteGuard;

    for addressed in [false, true] {
        for (generation, live, restart) in [
            (1, true, false),
            (1, false, false),
            (1, false, true),
            (2, false, true),
        ] {
            let state = StateDir::new();
            let id = uuid::Uuid::new_v4().to_string();
            let mut row = direct_row(&id, 1);
            row.captured_conversation = Some("s1".into());
            let own = if addressed {
                let socket = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
                write_agent_launch_record(&state, &id, 0, &socket);
                row.terminal_address = socket.file_name().unwrap().to_str().unwrap().into();
                row.outcome = LastOutcome::Running;
                Some(socket)
            } else {
                None
            };
            let terminal = if live {
                Some(AgentTerminal::for_session(&state, &id, generation, "other", false).await)
            } else {
                None
            };
            let gone = crate::hosts::HostName::random()
                .unwrap()
                .socket_in(&crate::hosts::ensure_hosts_dir(state.path()).unwrap());
            let socket = terminal.as_ref().map_or(&gone, |t| &t.socket);
            let record =
                write_terminal_launch_record(&state, &id, generation, socket, ended_starter());
            let stored = store_row(&state, row).await;
            let programs = RestartPrograms::running(&state, &resuming_agent());
            let (sup, ops) = restarting_supervisor(&state, programs, FaultHooks::default()).await;
            assert!(record.exists());
            assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 1);
            if let Some(own) = &own {
                let runtime = published_runtime(&sup, &id).await;
                assert_eq!(runtime.socket(), own.as_path());
                until_caught_up(&runtime, "the saved chat").await;
            } else if live {
                let entry = sup.sessions.lock().await[&id].clone();
                assert!(entry.direct.is_none() && entry.terminal.is_none());
                let shown = crate::service::status::entry_info(&entry);
                assert_eq!(shown.status, SessionStatus::Unknown);
                assert!(shown.unknown_authoritative);
                assert_eq!(sup.store.session(&id).await.unwrap().unwrap(), stored);
                let denied = delete_reply(&sup, &id, DeleteGuard::AgentEnded).await;
                assert!(matches!(denied, ControlMsg::Error { .. }), "{denied:?}");
            }
            if let Some(t) = &terminal {
                t.assert_running(true);
                let refused = sup
                    .restart_session(&id, true, None, None)
                    .await
                    .unwrap_err();
                assert!(
                    format!("{refused:#}").contains("Another agent"),
                    "{refused:#}"
                );
                assert!(!any_kill(&ops));
                t.assert_running(true);
                assert!(record.exists());
            }
            if restart {
                sup.restart_session(&id, true, None, None).await.unwrap();
                assert_eq!(
                    sup.store.session(&id).await.unwrap().unwrap().generation,
                    generation + 1
                );
                assert_resumed(&sup, &id, "s1").await;
            } else {
                let deleted = delete_reply(&sup, &id, DeleteGuard::NoTabs).await;
                assert!(
                    matches!(deleted, ControlMsg::SessionDeleted { .. }),
                    "{deleted:?}"
                );
                if let Some(t) = terminal {
                    t.assert_running(false);
                }
            }
            assert!(!record.exists());
            if let Some(own) = own {
                assert!(agent_host_ended(&own).await);
            }
        }
    }
}

/// A failed chat with no address may have no failed run the app can
/// identify. Once the terminal at the same generation is gone, the
/// listing must let the app delete the session as an ended agent.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_gone_terminal_leaves_a_failed_chat_deletable_as_ended() {
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut row = direct_row(&id, 1);
    row.launch_scoped = false;
    row.outcome = LastOutcome::Error {
        detail: "the launch failed".into(),
    };
    plant_row(&state, row, None).await;
    let gone = crate::hosts::HostName::random()
        .unwrap()
        .socket_in(&crate::hosts::ensure_hosts_dir(state.path()).unwrap());
    let record = write_terminal_launch_record(
        &state,
        &id,
        1,
        &gone,
        super::host_terminals::ended_starter(),
    );
    assert!(record.exists() && !gone.exists());
    let sup = restarted_supervisor(&state).await;
    let entry = sup.sessions.lock().await[&id].clone();
    let shown = crate::service::status::entry_info(&entry);
    assert!(
        matches!(
            shown.status,
            SessionStatus::Error {
                agent_ended: true,
                ..
            }
        ),
        "{shown:?}"
    );
    let reply = delete_reply(&sup, &id, farhelm_proto::DeleteGuard::for_session(&shown)).await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{reply:?}"
    );
    assert!(!record.exists());
}

/// A terminal whose connection count can distinguish leaving a socket
/// alone from briefly displacing the runtime and letting it reconnect.
#[cfg(target_os = "linux")]
fn terminal_probe(
    state: &StateDir,
    id: &str,
    role: crate::hosts::HostRole,
) -> crate::hosts::terminal::test_host::TestHost {
    use crate::hosts::{
        HostName, HostTag, ensure_hosts_dir, terminal::test_host::start_test_host_at,
    };
    let tag = HostTag {
        session_id: id.into(),
        created_ns: 1,
        role,
    };
    let socket = HostName::random()
        .unwrap()
        .socket_in(&ensure_hosts_dir(state.path()).unwrap());
    start_test_host_at(&socket, tag.encode().unwrap(), false)
}

/// Startup has to exclude the terminals it just adopted as well as
/// those already on the map when serve reloads. A terminal record
/// under the chat's name must not cost a different session its
/// connection in either pass.
/// The same holds for a tab, including one in the chat itself.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_record_cannot_displace_an_adopted_terminal_or_tab() {
    use super::host_terminals::{ended_starter, host_row};
    use crate::hosts::HostRole;

    for tab in [false, true] {
        let state = StateDir::new();
        let mut row = direct_row("s1", 0);
        row.launch_scoped = false;
        row.captured_conversation = Some("s1".into());
        plant_row(&state, row, None).await;
        let host = if tab {
            terminal_probe(
                &state,
                "s1",
                HostRole::Tab {
                    number: None,
                    tab_id: "t1".into(),
                    scoped: false,
                },
            )
        } else {
            terminal_probe(
                &state,
                "other",
                HostRole::Agent {
                    generation: 0,
                    agent_instance: None,
                },
            )
        };
        if !tab {
            plant_row(&state, host_row("other", host.socket()), None).await;
        }
        let record = write_terminal_launch_record(&state, "s1", 1, host.socket(), ended_starter());
        if tab {
            // Tabs are adopted after the chat lookup in the constructor.
            // Give that pass just the tab's record. It is the second
            // lookup that could steal an already held socket.
            let path = crate::launch::tab_host_record_path(state.path(), "s1", "t1");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::rename(&record, path).unwrap();
        }
        let before = host.connections();
        let sup = restarted_supervisor(&state).await;
        if tab {
            write_terminal_launch_record(&state, "s1", 1, host.socket(), ended_starter());
        }
        let still_connected = async || {
            let held = if tab {
                sup.tab_host_for_test("s1", "t1").await.unwrap()
            } else {
                sup.sessions.lock().await["other"].terminal.clone().unwrap()
            };
            assert_eq!(held.socket(), host.socket());
            assert_eq!(held.live_root().unwrap().unwrap().pid, host.child_pid());
            assert_eq!(
                host.connections(),
                before + 1,
                "only the adoption connected"
            );
            assert!(record.exists());
        };
        still_connected().await;
        let served = serve_until_answering(&sup).await;
        still_connected().await;
        let error = sup
            .restart_session("s1", true, None, None)
            .await
            .unwrap_err();
        let message = format!("{error:#}");
        let remedy = if tab {
            "Close that tab"
        } else {
            "Restart or delete that session"
        };
        assert!(
            message.contains(&record.display().to_string()) && message.contains(remedy),
            "{message}"
        );
        still_connected().await;
        served.abort();
        host.close().await;
    }
}

/// A chat record naming another session's earlier terminal must leave
/// the scan's connection intact until reload can decide whether to end
/// that host. Counting connections catches even a brief takeover.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_record_cannot_displace_an_earlier_terminal_kept_by_the_scan() {
    use super::host_terminals::{ended_starter, host_row};
    use crate::hosts::HostRole;

    let state = StateDir::new();
    let setup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let mut chat = direct_row("chat", 0);
    chat.launch_scoped = false;
    setup.store.insert_session(chat, None).await.unwrap();
    let host = terminal_probe(
        &state,
        "other",
        HostRole::Agent {
            generation: 0,
            agent_instance: None,
        },
    );
    // Leave the earlier terminal without its own record, so reload
    // cannot adopt it. An unconfirmed new launch keeps it from being
    // shut down, so the test host never needs a signal fallback.
    let mut row = host_row("other", host.socket());
    row.generation = 1;
    row.terminal_address.clear();
    row.outcome = LastOutcome::Launching;
    setup.store.insert_session(row, None).await.unwrap();
    drop(setup);
    let starter = ended_starter();
    assert_eq!(starter.is_running(), Ok(false));
    let record = write_terminal_launch_record(&state, "chat", 0, host.socket(), starter);
    assert!(record.exists() && host.socket().exists());
    let before = host.connections();

    let sup = restarted_supervisor(&state).await;
    {
        let sessions = sup.sessions.lock().await;
        assert!(sessions["other"].terminal.is_none());
        assert!(sessions["chat"].run.recovery.unreadable());
    }
    assert_eq!(host.connections(), before + 1, "only the scan connected");
    host.close().await;
}

/// The old terminal still owns its socket while Restart has the entry
/// off the map. A chat's stray record mustn't take that connection.
/// Force the new host's start to fail so that undo has to republish
/// the original terminal.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn chat_restart_spares_the_terminal_another_restart_keeps_for_undo() {
    use super::host_terminals::{ended_starter, host_row, wait_for};
    use crate::hosts::{HostRole, Liveness};
    use tokio::sync::Notify;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let host = terminal_probe(
        &state,
        &id,
        HostRole::Agent {
            generation: 0,
            agent_instance: None,
        },
    );
    let mut terminal = host_row(&id, host.socket());
    terminal.captured_conversation = Some("s1".into());
    terminal.launch = SessionLaunch::Legacy {
        invocation: "agent".into(),
        agent_kind: AgentKind::Claude,
        resume_template: Some(vec!["agent".into(), "{conversation}".into()]),
    };
    let mut chat = direct_row("chat", 1);
    chat.captured_conversation = Some("s1".into());
    chat.launch_scoped = false;
    plant_row(&state, chat, None).await;
    plant_row(&state, terminal, None).await;

    let reached = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let mut seams = scopeless_seams();
    let (program, starts) = refusable_host_program(&state);
    starts.refuse();
    seams.host_program = Some(program);
    seams.faults.restart_window_gate = Some(Arc::new({
        let (reached, release) = (reached.clone(), release.clone());
        move || {
            let (reached, release) = (reached.clone(), release.clone());
            Box::pin(async move {
                reached.notify_one();
                release.notified().await;
            })
        }
    }));
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .unwrap();
    let original = sup.agent_host_for_test(&id).await.unwrap();
    assert_eq!(original.socket(), host.socket());
    host.exit(0);
    wait_for(&original, "the terminal agent's exit", |held| {
        matches!(held.liveness(), Liveness::Exited { .. })
    })
    .await;
    let record = write_terminal_launch_record(&state, "chat", 0, host.socket(), ended_starter());
    let connections = host.connections();
    assert_eq!(connections, 1);

    let restart = sup.restart_session(&id, true, None, None);
    tokio::pin!(restart);
    tokio::time::timeout(WAIT, async {
        tokio::select! {
            () = reached.notified() => {}
            done = &mut restart => panic!("Restart ended before taking the terminal off the map: {done:?}"),
        }
    }).await.expect("the terminal Restart reaches its window");
    assert!(!sup.sessions.lock().await.contains_key(&id));
    let refused = tokio::time::timeout(WAIT, sup.restart_session("chat", true, None, None))
        .await
        .expect("the chat Restart runs while the terminal Restart waits")
        .unwrap_err();
    assert_eq!(
        host.connections(),
        connections,
        "even checking the tag would take the terminal over"
    );
    assert!(
        format!("{refused:#}").contains("a terminal that is still in use. Wait a moment"),
        "{refused:#}"
    );
    assert!(record.exists());
    release.notify_one();
    tokio::time::timeout(WAIT, restart)
        .await
        .expect("the terminal Restart finishes")
        .expect_err("the replacement host refused to start");
    assert_eq!(sup.agent_host_for_test(&id).await.unwrap(), original);
    assert_eq!(host.connections(), connections);
    host.close().await;
}

/// The terminal stand-in acknowledges Shutdown but keeps listening
/// in the test process. Its command line doesn't name the socket, so
/// the verified signal can't end it either. A chat Restart must keep
/// the record and refuse even after sweeping the agent successfully.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn chat_restart_keeps_a_terminal_record_until_the_host_ends() {
    use super::host_terminals::ended_starter;
    use crate::hosts::{HostProcess, HostRole};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut chat = direct_row(&id, 1);
    chat.captured_conversation = Some("s1".into());
    plant_row(&state, chat, None).await;
    let host = terminal_probe(
        &state,
        &id,
        HostRole::Agent {
            generation: 0,
            agent_instance: None,
        },
    );
    let record = write_terminal_launch_record(&state, &id, 0, host.socket(), ended_starter());
    let programs = RestartPrograms::running(&state, &resuming_agent());
    let (sup, _) = restarting_supervisor(&state, programs, FaultHooks::default()).await;
    let child = HostProcess::current(host.child_pid()).unwrap();
    assert!(!host.shutdown_seen() && record.exists());
    let refused = sup
        .restart_session(&id, true, None, None)
        .await
        .unwrap_err();
    assert!(host.shutdown_seen(), "{refused:#}");
    assert_eq!(child.is_running(), Ok(false));
    assert!(
        format!("{refused:#}").contains("couldn't confirm"),
        "{refused:#}"
    );
    assert!(record.exists());
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 1);
    host.close().await;
    sup.restart_session(&id, true, None, None).await.unwrap();
    assert!(!record.exists());
    assert_resumed(&sup, &id, "s1").await;
}

/// Merely checking the folder on connect is too late. Settling the
/// first record can signal the starter before the connection attempt.
/// Include a second record with a finished starter so that the live
/// starter can't by itself explain why startup skipped both sockets.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_refused_terminal_directory_blocks_chat_restart_and_delete() {
    use super::host_terminals::{ended_starter, store_row};
    use crate::hosts::{HostProcess, HostRole};
    use std::os::unix::fs::PermissionsExt;

    let state = StateDir::new();
    let mut row = confirmed_direct_row("s1", &unserved_agent_socket(&state));
    row.captured_conversation = Some("s1".into());
    let stored = store_row(&state, row).await;
    let (_child, starter) = running_first_stage();
    let first = terminal_probe(
        &state,
        "s1",
        HostRole::Agent {
            generation: 1,
            agent_instance: None,
        },
    );
    let later = terminal_probe(
        &state,
        "s1",
        HostRole::Agent {
            generation: 2,
            agent_instance: None,
        },
    );
    let records = [
        write_terminal_launch_record(&state, "s1", 1, first.socket(), starter),
        write_terminal_launch_record(&state, "s1", 2, later.socket(), ended_starter()),
    ];
    let children = [&first, &later].map(|h| HostProcess::current(h.child_pid()).unwrap());
    let folder = crate::hosts::hosts_dir(state.path());
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(crate::hosts::existing_hosts_dir(state.path()).is_err());
    let untouched = || {
        assert_eq!(starter.is_running(), Ok(true));
        for child in children {
            assert_eq!(child.is_running(), Ok(true));
        }
        assert_eq!((first.connections(), later.connections()), (0, 0));
        assert!(records.iter().all(|r| r.exists()));
    };
    untouched();
    let sup = restarted_supervisor(&state).await;
    let entry = sup.sessions.lock().await["s1"].clone();
    assert!(entry.direct.is_none());
    let shown = crate::service::status::entry_info(&entry);
    assert_eq!(shown.status, SessionStatus::Unknown);
    assert!(shown.unknown_authoritative);
    untouched();
    let error = sup
        .restart_session("s1", true, None, None)
        .await
        .unwrap_err();
    assert!(format!("{error:#}").contains("0700"), "{error:#}");
    untouched();
    let reply = delete_reply(&sup, "s1", farhelm_proto::DeleteGuard::Unconditional).await;
    assert!(matches!(reply, ControlMsg::Error { .. }), "{reply:?}");
    assert_eq!(sup.store.session("s1").await.unwrap().unwrap(), stored);
    untouched();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    first.close().await;
    later.close().await;
}

/// Restart and Delete must name the truncated terminal record the user
/// needs to investigate. Discarding it could leave its agent running.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_damaged_terminal_record_blocks_chat_restart_and_delete() {
    let state = StateDir::new();
    let stored = stored_direct_session(&state, launch(None), Some("s1")).await;
    let runtime = published_runtime(&stored.sup, &stored.id).await;
    until_caught_up(&runtime, "the current chat").await;
    let launch = LaunchArtifacts::for_launch(state.path(), &stored.id, 0);
    std::fs::create_dir_all(launch.host().parent().unwrap()).unwrap();
    let damaged = "farhelm launch host 1\nsocket abcd2345\n";
    std::fs::write(launch.host(), damaged).unwrap();
    let watch = LinkWatch::start(&runtime);
    let error = stored
        .sup
        .restart_session(&stored.id, true, None, None)
        .await
        .unwrap_err();
    let refused = error.downcast_ref::<RequestError>().unwrap();
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(
        refused.message.contains("still running"),
        "{}",
        refused.message
    );
    super::host_terminals::assert_delete_advice(&refused.message, true);
    let deleted = delete_reply(
        &stored.sup,
        &stored.id,
        farhelm_proto::DeleteGuard::Unconditional,
    )
    .await;
    let ControlMsg::Error {
        kind: ErrorKind::DeleteNeedsForce,
        message,
        ..
    } = deleted
    else {
        panic!("expected a refusal naming the damaged record: {deleted:?}");
    };
    for reason in [&refused.message, &message] {
        assert!(reason.contains(launch.host().to_str().unwrap()), "{reason}");
    }
    assert_eq!(std::fs::read_to_string(launch.host()).unwrap(), damaged);
    assert!(!any_kill(&stored.scope_ops));
    watch
        .assert_stayed_connected("the current chat keeps its connection")
        .await;
    runtime.close();
    stored
        .sup
        .end_agent_host(runtime.socket(), &stored.id)
        .await
        .unwrap();
}

/// Checking one launch gives no permission to end it yet. A different
/// launch at the next socket or a host that can't report its tag must
/// leave both agents running and neither scope signalled.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn chat_restart_checks_all_terminal_hosts_before_retiring_any() {
    use super::host_terminals::{AgentTerminal, ended_starter};
    for frozen in [false, true] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let mut row = direct_row(&id, 3);
        row.captured_conversation = Some("s1".into());
        plant_row(&state, row, None).await;
        let first = AgentTerminal::for_session(&state, &id, 0, "previous", false).await;
        let next =
            AgentTerminal::for_session(&state, &id, if frozen { 1 } else { 2 }, "other", false)
                .await;
        let records = [
            write_terminal_launch_record(&state, &id, 0, &first.socket, ended_starter()),
            write_terminal_launch_record(&state, &id, 1, &next.socket, ended_starter()),
        ];
        let programs = RestartPrograms::running(&state, &resuming_agent());
        let (sup, ops) = restarting_supervisor(&state, programs, FaultHooks::default()).await;
        first.assert_running(true);
        next.assert_running(true);
        let _held = if frozen {
            Some(HeldStopped::stop(next.host.pid).await)
        } else {
            None
        };
        let error = sup
            .restart_session(&id, true, None, None)
            .await
            .unwrap_err();
        let reason = if frozen {
            "may still be running"
        } else {
            "another process from this session"
        };
        assert!(format!("{error:#}").contains(reason), "{error:#}");
        assert!(!any_kill(&ops));
        first.assert_running(true);
        next.assert_running(true);
        assert!(records.iter().all(|r| r.exists()));
        assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 3);
    }
}

/// A terminal launch can leave work in its scope even after its host
/// disappears. Sweep both scopes and stop the running agent and its
/// host, without interrupting the shell tab sharing the same session.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn chat_restart_retires_earlier_terminals_and_spares_tabs() {
    use super::host_terminals::{AgentTerminal, ended_starter};
    use crate::scope::{ScopeOp, unit_name};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut row = direct_row(&id, 2);
    row.captured_conversation = Some("s1".into());
    plant_row(&state, row, None).await;
    let old = AgentTerminal::for_session(&state, &id, 0, "previous", false).await;
    let gone = crate::hosts::HostName::random()
        .unwrap()
        .socket_in(&crate::hosts::hosts_dir(state.path()));
    let records = [
        write_terminal_launch_record(&state, &id, 0, &old.socket, ended_starter()),
        write_terminal_launch_record(&state, &id, 1, &gone, ended_starter()),
    ];
    let tab_id = uuid::Uuid::new_v4().to_string();
    let (tab, shell) = recorded_shell(&state, &id, &tab_id).await;
    let tab_record = crate::launch::tab_host_record_path(state.path(), &id, &tab_id);
    let programs = RestartPrograms::running(&state, &resuming_agent());
    let (sup, ops) = restarting_supervisor(&state, programs, FaultHooks::default()).await;
    let connected = async || {
        let held = sup.tab_host_for_test(&id, &tab_id).await.unwrap();
        assert_eq!(held.adopted_process(), Some(tab));
        assert_eq!(held.live_root().unwrap().unwrap().pid, shell.pid);
        assert_eq!(shell.is_running(), Ok(true));
        assert!(tab_record.exists());
    };
    connected().await;
    old.assert_running(true);
    assert!(records.iter().all(|r| r.exists()));
    ops.lock().unwrap().clear();
    sup.restart_session(&id, true, None, None).await.unwrap();
    for generation in [0, 1] {
        let expected = unit_name(&id, generation).unwrap();
        let seen = ops.lock().unwrap();
        assert!(
            seen.iter()
                .any(|op| matches!(op, ScopeOp::Kill { unit, .. } if unit == &expected)),
            "{expected}: {seen:?}"
        );
    }
    old.assert_running(false);
    assert!(records.iter().all(|r| !r.exists()));
    connected().await;
    assert_resumed(&sup, &id, "s1").await;
    sup.close_tab(&id, &tab_id).await.unwrap();
}

// ---- Which of several chat hosts the supervisor can adopt ----------------------

/// The newest answering chat decides in either order. A live host for
/// another agent below it must not hide the matching host or keep the
/// row at its backup generation.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn the_latest_matching_chat_wins_over_another_agents_earlier_launch() {
    use crate::direct_agent::runtime::tests::agent_host_info;
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let other = chat_host_for_agent(&state, &id, 2, "other", SH_AGENT, launch(None)).await;
    let own = chat_host_for_agent(&state, &id, 3, "current", SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 2, &other);
    write_agent_launch_record(&state, &id, 3, &own);
    let mut row = direct_row(&id, 1);
    row.agent_instance = Some("current".into());
    plant_row(&state, row, None).await;
    assert!(agent_host_info(&other).await.child_exit.is_none());
    let sup = restarted_supervisor(&state).await;
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket(), own);
    until_caught_up(&runtime, "the latest matching chat").await;
    assert_confirmed_at(&sup, &id, &own).await;
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(row.generation, 3);
    assert_eq!(row.agent_instance.as_deref(), Some("current"));
    assert!(agent_host_info(&other).await.child_exit.is_none());
    runtime.close();
    sup.end_agent_host(&own, &id).await.unwrap();
    sup.end_agent_host(&other, &id).await.unwrap();
}

/// A later host can go quiet between verification and the first state. Its launch
/// already invalidates the backup's Exited, even through the second reload. Only
/// the runtime should have to reconnect (R-N0Z5E).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_later_direct_host_needs_only_one_probe_before_its_first_status() {
    use crate::direct_agent::runtime::{Link, tests::agent_host_in};
    use crate::service::status::entry_info;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 1, &socket);
    let mut row = confirmed_direct_row(&id, Path::new("/hosts/ABCDEFGH"));
    row.outcome = LastOutcome::Exited {
        exit_code: Some(0),
        annotation: None,
    };
    super::host_terminals::store_row(&state, row).await;

    let agents = crate::hosts::agents_dir(state.path());
    let real = state.path().join("agents-real");
    let faults = FaultHooks {
        agent_record_verified: Some(Arc::new({
            let (agents, real) = (agents.clone(), real.clone());
            move || {
                // Leave the host alive but make the runtime refuse its directory
                // until we have seen the listing from both reloads.

                std::fs::rename(&agents, &real).unwrap();
                std::os::unix::fs::symlink(&real, &agents).unwrap();
            }
        })),
        ..FaultHooks::default()
    };
    let (sup, _) =
        restarting_supervisor(&state, RestartPrograms::running(&state, SH_AGENT), faults).await;
    // A second lookup would refuse the directory and publish no runtime.
    let runtime = published_runtime(&sup, &id).await;
    until(&runtime, "directory refusal", |s| {
        matches!(s.link, Link::Unavailable { stopped: None, .. })
    })
    .await;
    let shown = || async { entry_info(&sup.sessions.lock().await[&id]) };
    let waiting = || async {
        let info = shown().await;
        assert_eq!(info.status, farhelm_proto::SessionStatus::Unknown);
        assert!(info.unknown_authoritative);
    };
    waiting().await;
    let served = serve_until_answering(&sup).await;
    waiting().await;
    // Exercise the failed Delete path on both sides of the first state.
    // Closing a handle must neither discard a pending wait nor recreate it.
    let reopen = || async {
        let entry = sup.sessions.lock().await[&id].clone();
        entry.direct.as_ref().unwrap().close();
        sup.reopen_closed_direct_runtime(&entry).await;
        let next = published_runtime(&sup, &id).await;
        until(&next, "the reopened runtime to retry", |s| {
            matches!(s.link, Link::Unavailable { stopped: None, .. })
        })
        .await;
        next
    };
    let runtime = reopen().await;
    waiting().await;

    std::fs::remove_file(&agents).unwrap();
    std::fs::rename(&real, &agents).unwrap();
    until_caught_up(&runtime, "the later launch's first status").await;
    let info = shown().await;
    assert!(!info.unknown_authoritative);
    assert_eq!(info.status, SessionStatus::Idle);
    std::fs::rename(&agents, &real).unwrap();
    std::os::unix::fs::symlink(&real, &agents).unwrap();
    let runtime = reopen().await;
    let info = shown().await;
    assert_eq!(info.status, SessionStatus::Unknown);
    assert!(!info.unknown_authoritative);
    std::fs::remove_file(&agents).unwrap();
    std::fs::rename(&real, &agents).unwrap();
    served.abort();
    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Refusing a Restart should restore the same YOLO marker as retrying
/// creation. Only the first adoption in this supervisor can clear the
/// latch when the agent switched back to a mode that asks (R-3CZP5).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_working_chat_reconnected_on_refusal_keeps_a_local_yolo_latch() {
    for driven in [false, true] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let socket = latched_unconfirmed_host(&state, &id, true).await;
        set_agents_mode(&state, 0o755);
        let mut row = direct_row(&id, 0);
        row.captured_conversation = Some("s1".into());
        plant_row(&state, row, None).await;
        let sup = restarted_supervisor(&state).await;
        assert_unadopted(&sup, &id).await;
        set_agents_mode(&state, 0o700);
        if driven {
            let name = crate::hosts::HostName::parse(socket.file_name().unwrap().to_str().unwrap())
                .unwrap();
            sup.agent_hosts_driven_here.lock().unwrap().insert(name);
        }
        let error = sup
            .restart_session(&id, false, None, None)
            .await
            .unwrap_err();
        assert!(
            format!("{error:#}").contains("choose Restart again in the app to confirm"),
            "{error:#}"
        );
        let runtime = published_runtime(&sup, &id).await;
        until(&runtime, "the agent still working", |s| {
            s.session_status() == SessionStatus::Running
        })
        .await;
        assert_eq!(runtime.status().yolo_latched(), driven);
        runtime.close();
        sup.end_agent_host(&socket, &id).await.unwrap();
    }
}

/// A session with no runtime cannot accept a new viewer. Leave a viewer
/// from an old connection in the map to detect Restart taking it before
/// it has permission to stop the recovered agent (R-SBZ3E).
#[cfg(target_os = "linux")]
async fn leave_restart_viewer(sup: &Supervisor, id: &str) -> AttachmentKey {
    use crate::direct_agent::{DirectStatus, runtime::Link};
    use crate::service::{direct_stream::DirectInput, terminals::AttachInput};
    let key = AttachmentKey::new(id, TerminalId::Agent);
    let handle = DirectAgentHandle::reporting(DirectStatus {
        link: Link::Gone,
        core: None,
        refused_before: false,
    });
    let (input, _) = DirectInput::new(handle, Default::default());
    let (forwarder_shutdown, mut shutdown) = tokio::sync::watch::channel(false);
    sup.attachments.lock().await.insert(
        key.clone(),
        ActiveAttach {
            channel: 1,
            lease: "viewer".into(),
            notify: tokio::sync::mpsc::channel(1).0,
            input: AttachInput::Direct(input),
            forwarder_shutdown,
            pause: tokio::sync::watch::channel(None).0,
            forwarder: tokio::spawn(async move {
                let _ = shutdown.changed().await;
            }),
        },
    );
    key
}

/// Reaching a host that startup missed is not itself evidence of work.
/// Restart without consent still succeeds for an idle chat, a question
/// waiting on the user alone, and a host that recorded the agent's exit
/// during an open turn (R-2AHS7, R-BQ832).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_recovered_chat_without_work_restarts_unasked() {
    use crate::direct_agent::runtime::tests::{
        agent_host_in, opened_checkpoint, run_checkpoint, turn_checkpoint, until_host_info,
    };
    for (what, checkpoint, ended) in [
        ("idle", opened_checkpoint("s1"), false),
        ("waiting", run_checkpoint("asked", "queued"), false),
        ("ended", turn_checkpoint("sent", None), true),
    ] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let script = if ended {
            "exit 0"
        } else {
            "exec cat >/dev/null"
        };
        let socket = agent_host_in(state.path(), &id, 1, script, checkpoint).await;
        if ended {
            until_host_info(&socket, "the child to exit", |info| {
                info.child_exit.is_some()
            })
            .await;
        }
        let (_stage, starter) = running_first_stage();
        write_agent_launch_record_from(&state, &id, 1, &unserved_agent_socket(&state), starter);
        let mut row = direct_row(&id, 0);
        row.launch_scoped = false;
        row.captured_conversation = Some("s1".into());
        plant_row(&state, row, None).await;
        let programs = RestartPrograms::running(&state, &resuming_agent());
        let (sup, _) = restarting_supervisor(&state, programs, FaultHooks::default()).await;
        assert!(sup.sessions.lock().await[&id].direct.is_none(), "{what}");
        write_agent_launch_record(&state, &id, 1, &socket);
        sup.restart_session(&id, false, None, None)
            .await
            .unwrap_or_else(|error| panic!("{what}: {error:#}"));
        let next = published_runtime(&sup, &id).await;
        until_caught_up(&next, what).await;
        assert_eq!(
            sup.store.session(&id).await.unwrap().unwrap().generation,
            2,
            "{what}"
        );
        next.close();
        sup.end_agent_host(next.socket(), &id).await.unwrap();
    }
}

/// If the requested conversation's goal changes while Replace settles
/// other launches, reconnect the newest idle chat it read. Otherwise
/// the session would still show an exit while that agent runs.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_refused_replace_reconnects_the_idle_chat_it_read() {
    use super::super::{relaunch::ReplaceFailure, replace::Consent};
    use super::replace_checks::{
        edit_goal_during_settlement, goal_supervisor, inspected_replacement_for,
    };
    use crate::direct_agent::runtime::tests::{agent_host_in, agent_host_info, opened_checkpoint};
    use crate::hosts::HostProcess;
    use crate::service::status::{TerminalEvidence, entry_evidence, entry_info};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut row = direct_row(&id, 0);
    row.cwd = state
        .path()
        .canonicalize()
        .unwrap()
        .to_str()
        .unwrap()
        .into();
    row.launch_scoped = false;
    // The reboot accounts for launch 0. A restored database can
    // still be missing later launches from the current boot.
    row.launch_boot_ended = true;
    row.outcome = LastOutcome::Exited {
        exit_code: Some(0),
        annotation: None,
    };
    plant_row(&state, row, None).await;
    let (starter, faults, _ends) = edit_goal_during_settlement(&state);
    let sup = goal_supervisor(&state, faults).await;
    let entry = sup.sessions.lock().await[&id].clone();
    assert!(entry_info(&entry).agent_known_ended());
    assert!(matches!(entry_evidence(&entry), TerminalEvidence::Absent));

    // Make the hosts visible only after startup, so Replace discovers
    // the later launches while the row still describes the old exit.
    let mut children = Vec::new();
    let mut sockets = Vec::new();
    for generation in [1, 2] {
        let socket = agent_host_in(
            state.path(),
            &id,
            generation,
            SH_AGENT,
            opened_checkpoint("s1"),
        )
        .await;
        let info = agent_host_info(&socket).await;
        assert!(info.child_exit.is_none());
        children.push(HostProcess::current(info.child_pid).unwrap());
        write_agent_launch_record(&state, &id, generation, &socket);
        sockets.push(socket);
    }
    // The two verified launches need no extra consent. Fence a third
    // start to change the goal between the initial check and the one
    // after Replace has read the newest chat.
    write_waiting_launch_record(&state, &id, 3, starter);
    let (_, mut req) = inspected_replacement_for(&sup, &id).await;
    req.consent = Consent::Idle;
    req.allow_unknown = false;
    assert_eq!(req.expected_generation, 0);
    assert!(sup.sessions.lock().await[&id].direct.is_none());
    assert!(!state.path().join("changed").exists());
    let error = sup.replace_agent(req).await.unwrap_err();
    let ReplaceFailure::Refused(reason) = error else {
        panic!("expected refusal after the goal changed, got {error:?}");
    };
    assert!(state.path().join("changed").exists());
    assert!(format!("{reason:#}").contains("goal changed"), "{reason:#}");
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket(), sockets[1]);
    until(&runtime, "the recovered idle chat", |s| {
        s.session_status() == SessionStatus::Idle
    })
    .await;
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 2);
    for child in children {
        assert_eq!(HostProcess::current(child.pid), Some(child));
    }
}

/// A backup can hide a working agent, even one that has since switched
/// conversations. Restart must report missing stop consent before a
/// conversation mismatch, even if it cannot save the recovered generation.
/// With consent the next attempt carries the reconnected agent's transcript. A
/// first attempt with consent needs no intermediate adoption (R-BQ832).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_recovered_working_chat_requires_consent_before_restart() {
    use crate::direct_agent::runtime::tests::{
        agent_host_in, last_words_agent, turn_checkpoint, until_agent_host_has_output,
    };
    for (generation, conversation, consent) in [
        (0, "s1", false),
        (1, "s1", false),
        (1, "older", false),
        (1, "s1", true),
    ] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let socket = agent_host_in(
            state.path(),
            &id,
            generation,
            &last_words_agent("still working"),
            turn_checkpoint("sent", None),
        )
        .await;
        until_agent_host_has_output(&socket).await;
        let (_first_stage, starter) = running_first_stage();
        write_agent_launch_record_from(
            &state,
            &id,
            generation,
            &unserved_agent_socket(&state),
            starter,
        );
        let mut row = direct_row(&id, 0);
        row.launch_scoped = false;
        row.captured_conversation = Some(conversation.into());
        plant_row(&state, row, None).await;
        let programs = RestartPrograms::running(&state, &resuming_agent());
        // Hold the first connection before replay so the listing is
        // deterministic even on a fast host.
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        let hook = gate.clone();
        let faults = FaultHooks {
            agent_adoption_gate: Some(Arc::new(move || {
                let hook = hook.clone();
                Box::pin(async move {
                    drop(hook.acquire().await.unwrap());
                })
            })),
            ..FaultHooks::default()
        };
        let (sup, _) = restarting_supervisor(&state, programs, faults).await;
        assert!(sup.sessions.lock().await[&id].direct.is_none());
        write_agent_launch_record(&state, &id, generation, &socket);
        if consent {
            gate.add_permits(1);
        }
        if !consent {
            let viewer = leave_restart_viewer(&sup, &id).await;
            if generation == 1 && conversation == "s1" {
                let db = rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
                db.execute_batch("CREATE TRIGGER refuse_generation BEFORE UPDATE OF generation ON sessions BEGIN SELECT RAISE(ABORT, 'refused generation'); END;").unwrap();
                let refusal = sup
                    .restart_session(&id, false, None, None)
                    .await
                    .unwrap_err();
                assert_eq!(error_kind(&refusal), ErrorKind::RestartNeedsStopConsent);
                assert!(
                    format!("{refusal:#}").contains("choose Restart again in the app to confirm"),
                    "{refusal:#}"
                );
                assert!(sup.sessions.lock().await[&id].direct.is_none());
                assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 0);
                db.execute_batch("DROP TRIGGER refuse_generation").unwrap();
            }
            let error = sup
                .restart_session(&id, false, None, None)
                .await
                .expect_err("consent required");
            assert_eq!(error_kind(&error), ErrorKind::RestartNeedsStopConsent);
            assert!(
                format!("{error:#}").contains("choose Restart again in the app to confirm"),
                "{error:#}"
            );
            assert!(sup.attachments.lock().await.remove(&viewer).is_some());
            let runtime = published_runtime(&sup, &id).await;
            assert_eq!(runtime.socket(), socket.as_path());
            let pending = crate::service::status::entry_info(&sup.sessions.lock().await[&id]);
            assert_eq!(pending.status, SessionStatus::Unknown);
            assert_eq!(pending.unknown_authoritative, generation == 1);
            gate.add_permits(1);
            until(&runtime, "the agent still working", |status| {
                status.session_status() == SessionStatus::Running
            })
            .await;
            let info = crate::service::status::entry_info(&sup.sessions.lock().await[&id]);
            assert_eq!(info.status, SessionStatus::Running);
            assert_eq!(
                sup.store.session(&id).await.unwrap().unwrap().generation,
                generation
            );
            if conversation != "s1" {
                runtime.close();
                sup.end_agent_host(&socket, &id).await.unwrap();
                continue;
            }
        }
        sup.restart_session(&id, true, None, None)
            .await
            .expect("consent permits restart");
        let transcript = shown_after_restart(&sup, &id).await;
        assert_eq!(
            said(above_the_separator(&transcript)),
            "still working",
            "{transcript:?}"
        );
        let runtime = published_runtime(&sup, &id).await;
        runtime.close();
        sup.end_agent_host(runtime.socket(), &id).await.unwrap();
    }
}

/// A crash after Restart started the replacement but before it saved the
/// address leaves two answering hosts. The old agent has exited, but its
/// host still serves history. Reload must confirm and drive the current
/// launch by its record or the user would miss the running chat.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_reload_adopts_the_new_host_of_an_interrupted_direct_restart() {
    use super::host_terminals::store_row;
    use crate::direct_agent::runtime::tests::{
        agent_host_in, agent_host_info, opened_checkpoint, until_host_info,
    };

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let old = agent_host_in(state.path(), &id, 0, "exit 0", opened_checkpoint("c-1")).await;
    let new = agent_host_in(state.path(), &id, 1, SH_AGENT, restart_of_c1()).await;
    let old_record = write_agent_launch_record(&state, &id, 0, &old);
    let new_record = write_agent_launch_record(&state, &id, 1, &new);
    let mut row = direct_row(&id, 1);
    row.captured_conversation = Some("c-1".into());
    let before = store_row(&state, row).await;
    assert_eq!(before.generation, 1);
    assert_eq!(before.outcome, LastOutcome::Launching);
    assert!(before.terminal_address.is_empty());
    assert!(old_record.exists() && new_record.exists());
    until_host_info(&old, "the old agent to exit", |info| {
        info.child_exit.is_some()
    })
    .await;
    assert!(agent_host_info(&new).await.child_exit.is_none());

    let sup = restarted_supervisor(&state).await;
    let runtime = published_runtime(&sup, &id).await;
    assert_eq!(runtime.socket(), new);
    until_caught_up(&runtime, "the replacement to resume the conversation").await;
    assert_eq!(runtime.reading().conversation.as_deref(), Some("c-1"));
    assert_confirmed_at(&sup, &id, &new).await;
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 1);

    runtime.close();
    sup.end_agent_host(&new, &id).await.unwrap();
    sup.end_agent_host(&old, &id).await.unwrap();
}

/// A chat agent restarted after its database's backup was taken is found and
/// adopted by the next start, whatever the backup says of the session, and
/// nothing is sent to it again.
///
/// Why: the backup names the launch before that Restart, so the session listed
/// as ended, or as having no reachable agent, while the agent worked on, and
/// Restart stopped it without asking (R-9BG71). Agent hosts are never scanned
/// for (R-1PMHJ), so the launch record is all there is to find it by. The
/// agent answered its first prompt once, and a second copy would be a turn the
/// user never asked for (R-650Q4).
///
/// Specified: launch 1's host, whose first runtime delivered the prompt
/// `hello` and saw it answered, and launch 1's record, under a row still at
/// launch 0, in each state of [`backup_rows`]. The next supervisor's runtime
/// for the session drives launch 1's host and holds the first one's
/// transcript, with one prompt; the row is at launch 1, running at that host's
/// address, and names the recorded launch and conversation still.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_reload_finds_a_direct_agent_restarted_after_the_backup() {
    use super::host_terminals::{backup_rows, store_row};
    use crate::direct_agent::runtime::Link;
    use crate::direct_agent::runtime::tests::agent_host_in;
    use crate::service::core::direct_agents::start_reloaded_runtime;

    let id = uuid::Uuid::new_v4().to_string();
    for (what, mut row) in backup_rows(&confirmed_direct_row(&id, Path::new("/hosts/ABCDEFGH"))) {
        let state = StateDir::new();
        row.captured_conversation = Some("s1".into());
        let socket = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(Some("hello"))).await;
        let first = start_reloaded_runtime(
            &id,
            1,
            None,
            AgentKind::AntigravityAcp,
            &socket,
            None,
            false,
        );
        until_caught_up(&first, "the first prompt's answer").await;
        let answered = first.carried_run().transcript;
        assert_eq!(prompts_in(&answered), 1, "premise: {answered:?}");
        first.close();
        until(&first, "the first runtime to let go", |status| {
            matches!(status.link, Link::Closed { .. })
        })
        .await;
        write_agent_launch_record(&state, &id, 1, &socket);
        let before = store_row(&state, row).await;

        let sup = restarted_supervisor(&state).await;
        let runtime = published_runtime(&sup, &id).await;
        assert_eq!(
            runtime.socket().file_name(),
            socket.file_name(),
            "{what}: the later launch's host"
        );
        until_caught_up(&runtime, "the adopted run").await;
        let transcript = runtime.carried_run().transcript;
        assert_eq!(prompts_in(&transcript), 1, "{what}: {transcript:?}");
        assert_eq!(said(&transcript), said(&answered), "{what}");
        assert_confirmed_at(&sup, &id, &socket).await;
        let row = sup.store.session(&id).await.unwrap().unwrap();
        assert_eq!(row.generation, 1, "{what}");
        assert_eq!(row.launch, before.launch, "{what}");
        assert_eq!(
            row.captured_conversation, before.captured_conversation,
            "{what}"
        );

        runtime.close();
        sup.end_agent_host(&socket, &id)
            .await
            .expect("end the host");
    }
}

/// A chat session whose newer launch cannot be read lists as unknown whatever
/// the backup says of it, and the older launch's host is not adopted for it.
///
/// Why: as for a terminal session
/// (`an_unreadable_later_terminal_launch_is_unknown_whatever_the_backup_says`),
/// with one more way to go wrong. A chat session has no terminal handle to
/// stand for the newer host, so an entry with no runtime is all there is, and
/// a backup that has the session as ended would otherwise read as proof that
/// its agent is gone (R-6EKEX, R-JGQCF).
///
/// Specified: a row at launch 0 in each state of [`backup_rows`], with a
/// running host of launch 0 at its address, and launch 1's record naming a
/// first stage that still runs. The supervisor serves; the session has no
/// runtime, `assert_shows_unread_launch` holds, and launch 0's host still
/// answers.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn an_unreadable_later_direct_launch_is_unknown_whatever_the_backup_says() {
    use super::host_terminals::{assert_shows_unread_launch, backup_rows, store_row};
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_in};

    let (_first_stage, starter) = running_first_stage();
    let id = uuid::Uuid::new_v4().to_string();
    for (what, mut row) in backup_rows(&confirmed_direct_row(&id, Path::new("/hosts/ABCDEFGH"))) {
        let state = StateDir::new();
        let older = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
        if !row.terminal_address.is_empty() {
            row.terminal_address = older.file_name().unwrap().to_str().unwrap().to_string();
        }
        write_agent_launch_record(&state, &id, 0, &older);
        write_agent_launch_record_from(&state, &id, 1, &unserved_agent_socket(&state), starter);
        row.captured_conversation = Some("s1".into());
        let stored = store_row(&state, row).await;

        let sup = restarted_supervisor(&state).await;
        let served = serve_until_answering(&sup).await;
        assert!(
            sup.sessions.lock().await[&id].direct.is_none(),
            "{what}: no runtime drives an older launch's host in its place"
        );
        assert_shows_unread_launch(&sup, &stored, what, "agent process").await;
        assert!(agent_host_answers(&older).await, "{what}");
        served.abort();
        sup.end_agent_host(&older, &id).await.expect("end the host");
    }
}

/// Of the launches later than the row's, the newest one that is not gone
/// decides what a chat session is. A gone terminal launch counts as
/// gone just like a chat launch.
///
/// Why: as for a terminal session
/// (`the_newest_later_terminal_launch_that_is_not_gone_decides`): a gone host
/// must not hide an older one that still runs, one that may run must not be
/// passed over for it, and when none is left the backup's record is judged as
/// at any start. A terminal agent's record under a chat session's name is no
/// launch the row can be moved to.
///
/// Specified: a row at launch 0, running at a live host's address, and a
/// running host of launch 1 with its record, except when both are gone.
/// With launch 2's chat or terminal record naming an empty socket, the session's
/// runtime drives launch 1's host and the row is at launch 1. With either
/// kind's first stage still running, the session has no runtime, the row is as it
/// was and launch 1's host still answers. With launch 1's and launch 2's
/// records both naming sockets nothing serves, the runtime drives launch
/// 0's host and the row is as it was.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn the_newest_later_direct_launch_that_is_not_gone_decides() {
    use super::host_terminals::store_row;
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_in};

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Later {
        NewestGone,
        NewestStarting,
        AllGone,
        OtherKind,
        TerminalStarting,
    }
    let (_first_stage, starter) = running_first_stage();
    for later in [
        Later::NewestGone,
        Later::NewestStarting,
        Later::AllGone,
        Later::OtherKind,
        Later::TerminalStarting,
    ] {
        let state = StateDir::new();
        let id = uuid::Uuid::new_v4().to_string();
        let own = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
        let first = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(None)).await;
        write_agent_launch_record(&state, &id, 0, &own);
        match later {
            Later::NewestGone => {
                write_agent_launch_record(&state, &id, 1, &first);
                write_agent_launch_record(&state, &id, 2, &unserved_agent_socket(&state));
            }
            Later::NewestStarting => {
                write_agent_launch_record(&state, &id, 1, &first);
                write_agent_launch_record_from(
                    &state,
                    &id,
                    2,
                    &unserved_agent_socket(&state),
                    starter,
                );
            }
            Later::AllGone => {
                for generation in [1, 2] {
                    write_agent_launch_record(
                        &state,
                        &id,
                        generation,
                        &unserved_agent_socket(&state),
                    );
                }
            }
            Later::OtherKind | Later::TerminalStarting => {
                write_agent_launch_record(&state, &id, 1, &first);
                // The folder passes and nothing serves this socket yet.
                // Only the starter can distinguish gone from still starting.
                let dir = crate::hosts::ensure_hosts_dir(state.path()).unwrap();
                let socket = crate::hosts::HostName::random().unwrap().socket_in(&dir);
                assert!(!socket.exists());
                let stage = if later == Later::TerminalStarting {
                    assert_eq!(starter.is_running(), Ok(true));
                    starter
                } else {
                    super::host_terminals::ended_starter()
                };
                write_terminal_launch_record(&state, &id, 2, &socket, stage);
            }
        }
        let before = store_row(&state, confirmed_direct_row(&id, &own)).await;

        let sup = restarted_supervisor(&state).await;
        let driven = sup.sessions.lock().await[&id].direct.clone();
        let row = sup.store.session(&id).await.unwrap().unwrap();
        match later {
            Later::NewestGone | Later::OtherKind => {
                let runtime = driven.as_ref().expect("a runtime");
                assert_eq!(runtime.socket().file_name(), first.file_name());
                assert_eq!(row.generation, 1);
                assert_confirmed_at(&sup, &id, &first).await;
            }
            Later::NewestStarting | Later::TerminalStarting => {
                assert!(driven.is_none());
                assert_eq!(row, before);
                assert_eq!(starter.is_running(), Ok(true));
            }
            Later::AllGone => {
                let runtime = driven.as_ref().expect("a runtime");
                assert_eq!(runtime.socket().file_name(), own.file_name(), "{later:?}");
                assert_eq!(row, before, "{later:?}");
            }
        }
        if let Some(runtime) = driven {
            until_caught_up(&runtime, "the adopted host").await;
            runtime.close();
        }
        for socket in [&own, &first] {
            assert!(agent_host_answers(socket).await, "{later:?}: left running");
            sup.end_agent_host(socket, &id).await.expect("end the host");
        }
    }
}

/// A later chat launch that runs but cannot be recorded is shown as one that
/// cannot be read, and the next start moves the row to it.
///
/// Why: as for a terminal session
/// (`a_later_terminal_launch_that_cannot_be_recorded_is_found_at_the_next_start`).
///
/// Specified: a row at launch 0 recorded as exited, launch 1's host running
/// with its record, and a database that refuses to change a row's launch
/// generation. The supervisor serves, the session has no runtime and
/// `assert_shows_unread_launch` holds. With the refusal lifted, a reload's
/// runtime drives launch 1's host, and the row is at launch 1.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_later_direct_launch_that_cannot_be_recorded_is_found_at_the_next_start() {
    use super::host_terminals::{assert_shows_unread_launch, store_row};
    use crate::direct_agent::runtime::tests::{agent_host_in, turn_checkpoint};

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(
        state.path(),
        &id,
        1,
        "exec cat >/dev/null",
        turn_checkpoint("active", None),
    )
    .await;
    write_agent_launch_record(&state, &id, 1, &socket);
    let mut row = confirmed_direct_row(&id, Path::new("/hosts/ABCDEFGH"));
    row.outcome = LastOutcome::Exited {
        exit_code: Some(0),
        annotation: None,
    };
    row.captured_conversation = Some("s1".into());
    let stored = store_row(&state, row).await;
    let db = || rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
    db().execute_batch(
        "CREATE TRIGGER refuse_generation BEFORE UPDATE OF generation ON sessions \
         BEGIN SELECT RAISE(ABORT, 'refused generation'); END;",
    )
    .unwrap();

    let sup = restarted_supervisor(&state).await;
    let served = serve_until_answering(&sup).await;
    assert!(sup.sessions.lock().await[&id].direct.is_none());
    assert_shows_unread_launch(
        &sup,
        &stored,
        "a refused write",
        "choose Restart again in the app to confirm",
    )
    .await;
    served.abort();

    db().execute_batch("DROP TRIGGER refuse_generation")
        .unwrap();
    let (sessions, _) = Supervisor::reload_sessions(state.path(), &sup.store, &sup.seams, true)
        .await
        .expect("reload");
    let runtime = sessions[&id].direct.clone().expect("a runtime");
    assert_eq!(runtime.socket().file_name(), socket.file_name());
    until(&runtime, "the later launch still working", |status| {
        status.session_status() == SessionStatus::Running
    })
    .await;
    assert_confirmed_at(&sup, &id, &socket).await;
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 1);
    runtime.close();
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// A chat agent the start could not read, after an older database was put back,
/// keeps its history when a later Restart can read it, even after a refused
/// attempt.
///
/// Why: the stored row still describes the launch before it, confirmed, which
/// once made Restart start with an empty history and end the only host that
/// held the conversation (R-BQ832, R-6EKEX). Its launch number is also the one
/// a new launch would take next, while its record has to stay until the new
/// agent runs.
///
/// Specified: a row at launch 0 with an address, and launch 1's host holding a
/// checkpoint with one prompt sent and one waiting, whose record names a first
/// stage that still runs and a socket nothing serves when the supervisor
/// starts. Once the record names the host, a Restart whose database write is
/// refused leaves the backup row unchanged, that host running and the session still standing
/// for a later launch. The next one works: it shows the sent prompt and the
/// agent's last words above the separator, names the waiting prompt as not
/// delivered, runs as launch 2 with the saved model and effort, and ends launch
/// 1's host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_restart_carries_a_later_launch_that_was_unread_at_the_start() {
    use crate::direct_agent::runtime::tests::{
        agent_host_answers, agent_host_ended, agent_host_in, last_words_agent, run_checkpoint,
        until_agent_host_has_output,
    };
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(
        state.path(),
        &id,
        1,
        &last_words_agent("last words"),
        run_checkpoint("sent", "waiting"),
    )
    .await;
    until_agent_host_has_output(&socket).await;
    let (_first_stage, starter) = running_first_stage();
    write_agent_launch_record_from(&state, &id, 1, &unserved_agent_socket(&state), starter);
    let mut row = confirmed_direct_row(&id, Path::new("/hosts/ABCDEFGH"));
    row.captured_conversation = Some("s1".to_string());
    let choices = crate::store::DirectConfigOverrides {
        model: Some("chosen model".to_string()),
        effort: Some("high".to_string()),
        accepted_at: 0,
    };
    plant_row(&state, row, None).await;
    let db = || rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
    db().execute(
        "UPDATE sessions SET direct_config_overrides = ?2 WHERE id = ?1",
        rusqlite::params![id, serde_json::to_string(&choices).unwrap()],
    )
    .unwrap();

    let programs = RestartPrograms::running(&state, &resuming_agent());
    let (sup, _) = restarting_supervisor(&state, programs, FaultHooks::default()).await;
    let unread = || async { sup.sessions.lock().await[&id].run.recovery.unreadable() };
    assert!(unread().await, "premise: the start could not read launch 1");

    let record = write_agent_launch_record(&state, &id, 1, &socket);
    // Allow a move to launch 1 so the test catches any such write before
    // the refused claim. The backup must still describe launch 0 afterward.
    let before = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(before.generation, 0);
    db().execute_batch(
        "CREATE TRIGGER refuse_generation BEFORE UPDATE OF generation ON sessions \
         WHEN NEW.generation > 1 BEGIN SELECT RAISE(ABORT, 'refused generation'); END;",
    )
    .unwrap();
    let error = sup
        .restart_session(&id, true, None, None)
        .await
        .expect_err("the launch cannot be recorded");
    assert!(
        format!("{error:#}").contains("refused generation"),
        "{error:#}"
    );
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap(), before);
    assert!(unread().await, "the session still stands for launch 1");
    assert!(agent_host_answers(&socket).await, "its host is left");
    assert!(record.exists(), "and so is its record");

    db().execute_batch("DROP TRIGGER refuse_generation")
        .unwrap();
    sup.restart_session(&id, true, None, None)
        .await
        .expect("the restart works");
    let restarted = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(restarted.generation, 2);
    let kept: String = db()
        .query_row(
            "SELECT direct_config_overrides FROM sessions WHERE id = ?1",
            [&id],
            |row| row.get(0),
        )
        .expect("the saved model and effort are still there");
    assert_eq!(
        serde_json::from_str::<crate::store::DirectConfigOverrides>(&kept).unwrap(),
        choices
    );
    let transcript = shown_after_restart(&sup, &id).await;
    let above = above_the_separator(&transcript);
    assert_eq!(prompts_in(above), 1, "{transcript:?}");
    assert_eq!(said(above), "last words", "{transcript:?}");
    // The refused Restart had already stopped the agent, so the carried part
    // names the waiting prompt too, as any run whose agent ended does.
    let named = undelivered(&transcript[above.len()..]);
    assert!(
        named.len() == 1 && named[0].contains("waiting"),
        "{transcript:?}"
    );
    assert!(agent_host_ended(&socket).await, "launch 1's host ended");
    assert!(!record.exists(), "and its record went");
}

/// A database restore can strand just one file from a later attempt.
/// Each suffix must independently advance the floor. A tab and another
/// session have their own numbering, even in the same directory.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_restart_skips_every_kind_of_launch_artifact() {
    let state = StateDir::new();
    let stored = stored_direct_session_shaped(
        &state,
        SH_AGENT,
        launch(None),
        Some("s1"),
        FaultHooks::default(),
        true,
        Some(RestartPrograms::running(&state, &resuming_agent())),
        || {},
    )
    .await;
    let id = &stored.id;
    let sup = &stored.sup;
    until_caught_up(&published_runtime(sup, id).await, "the first run").await;
    let dir = state.path().join("launch");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{id}.tab-90.host")), "").unwrap();
    std::fs::write(dir.join("other.80.json"), "").unwrap();
    for (number, suffix) in [
        (2, "json"),
        (3, "status"),
        (4, "waypoint"),
        (5, "codex-profile"),
    ] {
        std::fs::write(dir.join(format!("{id}.{number}.{suffix}")), "leftover").unwrap();
        assert_eq!(
            sup.launch_files_of(id).await.unwrap().highest,
            Some(number),
            "{suffix}"
        );
    }
    write_agent_launch_record(&state, id, 6, &unserved_agent_socket(&state));
    sup.restart_session(id, true, None, None)
        .await
        .expect("restart");
    assert_eq!(sup.store.session(id).await.unwrap().unwrap().generation, 7);
}

/// A definitive undo must keep the host holding the only copy of a chat
/// discoverable. Its launch is now below the claimed number, so treating
/// the backup's old address as confirmed would discard the transcript.
/// The error can still say that Restart stopped the recovered agent.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_chat_restart_after_undo_recovers_the_later_transcript_on_reload() {
    use crate::direct_agent::runtime::tests::{
        agent_host_in, agent_host_info, last_words_agent, run_checkpoint,
        until_agent_host_has_output,
    };
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(
        state.path(),
        &id,
        1,
        &last_words_agent("last words"),
        run_checkpoint("sent", "waiting"),
    )
    .await;
    until_agent_host_has_output(&socket).await;
    let (_first_stage, starter) = running_first_stage();
    write_agent_launch_record_from(&state, &id, 1, &unserved_agent_socket(&state), starter);
    let mut row = confirmed_direct_row(&id, Path::new("/hosts/ABCDEFGH"));
    row.captured_conversation = Some("s1".to_string());
    plant_row(&state, row, None).await;
    let broken = state.path().join("broken");
    let programs = || breakable_programs(&state, &broken);
    let (sup, _) = restarting_supervisor(&state, programs(), FaultHooks::default()).await;
    assert!(sup.sessions.lock().await[&id].run.recovery.unreadable());
    let record = write_agent_launch_record(&state, &id, 1, &socket);
    std::fs::write(&broken, "").unwrap();
    assert!(agent_host_info(&socket).await.child_exit.is_none());
    let error = sup
        .restart_session(&id, true, None, None)
        .await
        .expect_err("host refused");
    assert!(
        format!("{error:#}").contains("The old agent was stopped"),
        "{error:#}"
    );
    let undone = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(undone.generation, 2);
    assert_eq!(undone.outcome, LastOutcome::Launching);
    assert!(undone.terminal_address.is_empty() && record.exists());
    assert!(sup.sessions.lock().await[&id].run.recovery.unreadable());
    drop(sup);
    std::fs::remove_file(&broken).unwrap();
    let (sup, _) = restarting_supervisor(&state, programs(), FaultHooks::default()).await;
    sup.restart_session(&id, true, None, None)
        .await
        .expect("retry after reload");
    let transcript = shown_after_restart(&sup, &id).await;
    let above = above_the_separator(&transcript);
    assert_eq!(prompts_in(above), 1, "{transcript:?}");
    assert_eq!(said(above), "last words", "{transcript:?}");
}

/// A Restart whose new agent failed to start keeps the history of a session
/// the start could not judge, for the next Restart.
///
/// Why: such a session has no runtime, even when the newest host that still
/// runs is the stored row's own launch. Undoing the failed Restart puts that
/// launch's confirmed address back. Once taken as confirmed, the next Restart
/// started with an empty history and ended the only host that held the
/// conversation (R-BQ832, R-6EKEX).
///
/// Specified: a row at launch 0, confirmed, whose host holds a checkpoint with
/// one prompt sent and one waiting, and a launch 1 whose record names a first
/// stage that still runs when the supervisor starts. With that record gone, a
/// Restart whose agent host cannot start fails, puts the row's address back
/// under generation 1, and leaves launch 0's host running and the session
/// still marked. The next Restart shows the sent prompt and the agent's last
/// words above the separator, names the waiting prompt as not delivered, and
/// ends launch 0's host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_restart_keeps_the_history_of_a_session_the_start_could_not_judge() {
    use crate::direct_agent::runtime::tests::{last_words_agent, run_checkpoint};
    let transcript = retry_after_failed_start(
        &last_words_agent("last words"),
        run_checkpoint("sent", "waiting"),
        true,
    )
    .await;
    let above = above_the_separator(&transcript);
    assert_eq!(prompts_in(above), 1, "{transcript:?}");
    assert_eq!(said(above), "last words", "{transcript:?}");
    // The failed Restart had already stopped the agent, so the carried part
    // names the waiting prompt too, as any run whose agent ended does.
    let named = undelivered(&transcript[above.len()..]);
    assert!(
        named.len() == 1 && named[0].contains("waiting"),
        "{transcript:?}"
    );
}

/// With no runtime and no messages, ending the sole host before the new
/// launch succeeds would lose the interruption. A retry must still warn
/// when it resumes the conversation without the missing history.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_failed_restart_keeps_a_host_holding_only_an_interrupted_load() {
    use crate::direct_agent::runtime::tests::unanswered_load_checkpoint;
    let transcript =
        retry_after_failed_start("exec cat >/dev/null", unanswered_load_checkpoint(), false).await;
    assert!(transcript.iter().any(|event| matches!(event,
        DirectAgentOutput::Notice {kind: NoticeKind::Warning, text} if text.contains("interrupted")
    )), "{transcript:?}");
}

/// Make launch 0 the only source of recovery state. It must survive the
/// failed launch, then end once the retry publishes its replacement.
#[cfg(target_os = "linux")]
async fn retry_after_failed_start(
    script: &str,
    checkpoint: Vec<u8>,
    wait_for_output: bool,
) -> Vec<DirectAgentOutput> {
    use crate::direct_agent::runtime::tests::{
        agent_host_answers, agent_host_ended, agent_host_in, until_agent_host_has_output,
    };
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 0, script, checkpoint).await;
    if wait_for_output {
        until_agent_host_has_output(&socket).await;
    }
    let record = write_agent_launch_record(&state, &id, 0, &socket);
    let (_first_stage, starter) = running_first_stage();
    let later =
        write_agent_launch_record_from(&state, &id, 1, &unserved_agent_socket(&state), starter);
    let mut row = confirmed_direct_row(&id, &socket);
    row.captured_conversation = Some("s1".to_string());
    let address = row.terminal_address.clone();
    plant_row(&state, row, None).await;

    let broken = state.path().join("broken");
    std::fs::write(&broken, "").unwrap();
    let programs = breakable_programs(&state, &broken);
    let (sup, _) = restarting_supervisor(&state, programs, FaultHooks::default()).await;
    let unread = || async { sup.sessions.lock().await[&id].run.recovery.unreadable() };
    assert!(unread().await, "premise: the start could not judge it");

    std::fs::remove_file(&later).unwrap();
    let error = sup
        .restart_session(&id, true, None, None)
        .await
        .expect_err("the new agent host cannot start");
    assert!(
        format!("{error:#}").contains("starting the session's agent process"),
        "{error:#}"
    );
    let undone = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!(
        (undone.generation, undone.terminal_address),
        (1, address),
        "premise: the failure was definitive and undone"
    );
    assert!(unread().await, "the session is still marked");
    assert!(agent_host_answers(&socket).await, "launch 0's host is left");
    assert!(record.exists());

    std::fs::remove_file(&broken).unwrap();
    sup.restart_session(&id, true, None, None)
        .await
        .expect("the restart works");
    let transcript = shown_after_restart(&sup, &id).await;
    assert!(agent_host_ended(&socket).await, "launch 0's host ended");
    transcript
}

/// A retried create never takes an older launch's host for a chat session
/// whose newer launch cannot be read, nor starts its first launch again.
///
/// Why: a backup taken while a create was still being confirmed has the
/// session as a launch to recover, and the app can send that create again. The
/// session was restarted since, which only a created session can be, so the
/// create is settled. Adopting launch 0's host would show the user the run
/// they replaced while the newer one may still work, and launching again would
/// repeat the first prompt (R-1PMHJ, R-JBGB5).
///
/// Specified: a row launching at launch 0 with no address, under a pending
/// reservation, launch 0's host running with its record, and launch 1's record
/// naming a first stage that still runs. After the start the reservation is
/// settled as created. A retry with its key answers with the session, which
/// still has no runtime; the row is as it was, and launch 0's host still
/// answers.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retried_create_leaves_a_restarted_sessions_older_host_alone() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_in};

    let (_first_stage, starter) = running_first_stage();
    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let claim = create_claim("restarted-since-the-backup");
    let older = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 0, &older);
    write_agent_launch_record_from(&state, &id, 1, &unserved_agent_socket(&state), starter);
    plant_row(&state, direct_row(&id, 0), Some(claim.clone())).await;

    let sup = restarted_supervisor(&state).await;
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        crate::store::ReservationOutcome::Created
    );
    let answer = retry_create(&sup, &claim).await.expect("the session");
    assert_eq!(answer.id, id);
    assert_unadopted(&sup, &id).await;
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 0);
    assert!(agent_host_answers(&older).await);
    sup.end_agent_host(&older, &id).await.expect("end the host");
}

/// A restored reservation can still be pending when reload saw the Restart
/// but couldn't save that answer. Even a damaged record of launch 1 settles
/// the retry. Launch 0's agent must stay alive and unadopted (R-HQJ57).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retry_replays_a_damaged_later_launch_after_settlement_failed() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_in};
    use crate::store::ReservationOutcome;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let claim = create_claim("failed-settlement");
    let older = agent_host_in(state.path(), &id, 0, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 0, &older);
    let later = write_agent_launch_record(&state, &id, 1, &unserved_agent_socket(&state));
    std::fs::write(&later, [0xff]).unwrap();
    plant_row(&state, direct_row(&id, 0), Some(claim.clone())).await;
    let db = || rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
    db().execute_batch(
        "CREATE TRIGGER refuse_settlement BEFORE UPDATE OF state ON create_reservations \
         WHEN NEW.state = 'created' BEGIN SELECT RAISE(ABORT, 'refused settlement'); END;",
    )
    .unwrap();

    let sup = restarted_supervisor(&state).await;
    assert!(sup.sessions.lock().await[&id].run.recovery.unreadable());
    assert_eq!(std::fs::read(&later).unwrap(), [0xff]);
    assert!(agent_host_answers(&older).await);
    assert_unadopted(&sup, &id).await;
    // A successful probe of launch 0 would give the same answer. Make
    // that probe inconclusive so only the later record can settle this.
    set_agents_mode(&state, 0o755);
    assert!(matches!(
        sup.direct_launch_evidence(&id).await,
        LaunchEvidence::Unresolved(_)
    ));
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Pending
    );
    assert_eq!(retry_create(&sup, &claim).await.unwrap().id, id);
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Pending
    );
    assert_unadopted(&sup, &id).await;

    db().execute_batch("DROP TRIGGER refuse_settlement")
        .unwrap();
    set_agents_mode(&state, 0o700);
    assert_eq!(retry_create(&sup, &claim).await.unwrap().id, id);
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Created
    );
    assert_unadopted(&sup, &id).await;
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 0);
    assert!(agent_host_answers(&older).await);
    sup.end_agent_host(&older, &id).await.expect("end the host");
}

/// Keep lookup by name working so a retry can still check the first
/// launch's sentinel and host record. Denying those too would give the
/// same refusal even without the check for later launches.
#[cfg(target_os = "linux")]
fn deny_launch_listing(state: &StateDir) -> impl FnOnce() {
    use std::os::unix::fs::PermissionsExt;
    let dir = state.path().join("launch");
    let original = std::fs::metadata(&dir).unwrap().permissions();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o300)).unwrap();
    assert_eq!(
        std::fs::read_dir(&dir).unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied
    );
    move || std::fs::set_permissions(dir, original).unwrap()
}

/// With no trace of launch 0, overlooking a running launch 1 would let a
/// retry start two agents in the same chat. Leave the retry open until
/// the directory can be listed, then replay without adopting either launch.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retry_waits_for_the_listing_then_replays_the_later_launch() {
    use crate::direct_agent::runtime::tests::{agent_host_answers, agent_host_in};
    use crate::store::ReservationOutcome;

    let state = StateDir::new();
    let sup = restarted_supervisor(&state).await;
    let id = uuid::Uuid::new_v4().to_string();
    let claim = create_claim("hidden-restart");
    sup.store
        .insert_session(direct_row(&id, 0), Some(claim.clone()))
        .await
        .unwrap();
    let socket = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(None)).await;
    let later = write_agent_launch_record(&state, &id, 1, &socket);

    // Startup secures the directory. Reproduce the failure after that step.
    let repair = deny_launch_listing(&state);
    let (sessions, _) = Supervisor::reload_sessions(state.path(), &sup.store, &sup.seams, true)
        .await
        .unwrap();
    *sup.sessions.lock().await = sessions;
    assert!(sup.sessions.lock().await[&id].run.recovery.unreadable());
    assert!(later.is_file() && agent_host_answers(&socket).await);
    assert!(matches!(
        sup.direct_launch_evidence(&id).await,
        LaunchEvidence::Absent
    ));
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Pending
    );

    let error = retry_create(&sup, &claim).await.unwrap_err();
    let message = format!("{error:#}");
    assert!(
        message.contains("neither replayed nor retried")
            && message.contains("the launch records could not be listed"),
        "{message}"
    );
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Pending
    );
    assert_unadopted(&sup, &id).await;

    repair();
    assert_eq!(retry_create(&sup, &claim).await.unwrap().id, id);
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Created
    );
    assert_unadopted(&sup, &id).await;
    assert_eq!(sup.store.session(&id).await.unwrap().unwrap().generation, 0);
    assert!(agent_host_answers(&socket).await);
    sup.end_agent_host(&socket, &id)
        .await
        .expect("end the host");
}

/// Even if a retry saw no launch before validation, a later record at
/// cleanup time keeps the session. A failed listing protects it too,
/// without claiming to know that the session ran (R-DS43B).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn a_refused_retry_keeps_a_session_with_a_later_or_unlisted_launch() {
    use crate::store::ReservationOutcome;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let claim = create_claim("refused-retry");
    plant_row(&state, direct_row(&id, 0), Some(claim.clone())).await;
    let sup = restarted_supervisor(&state).await;
    let row = sup.store.session(&id).await.unwrap().unwrap();
    let entry = sup.sessions.lock().await[&id].clone();
    let reservation = sup
        .store
        .reservation(&claim.intent_key)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reservation.outcome, ReservationOutcome::Pending);
    assert!(matches!(
        sup.reserved_launch_evidence(&reservation).await,
        LaunchEvidence::Absent
    ));
    let later = write_agent_launch_record(&state, &id, 1, &unserved_agent_socket(&state));
    let record = std::fs::read(&later).unwrap();

    for listed in [true, false] {
        let repair = (!listed).then(|| deny_launch_listing(&state));
        let error = sup
            .record_refused_create(
                &Reserved::Retry(Box::new(reservation.clone())),
                anyhow::anyhow!("validation failed"),
            )
            .await
            .unwrap_err();
        let message = format!("{error:#}");
        assert!(
            message.contains("validation failed") && message.contains("NOT spent"),
            "{message}"
        );
        assert_eq!(
            message.contains("the session already ran"),
            listed,
            "{message}"
        );
        assert_eq!(
            message.contains("the launch records could not be listed"),
            !listed,
            "{message}"
        );
        assert_eq!(sup.store.session(&id).await.unwrap().as_ref(), Some(&row));
        assert!(Arc::ptr_eq(&entry, &sup.sessions.lock().await[&id]));
        assert_eq!(
            sup.store
                .reservation(&claim.intent_key)
                .await
                .unwrap()
                .as_ref(),
            Some(&reservation)
        );
        assert_eq!(std::fs::read(&later).unwrap(), record);
        if let Some(repair) = repair {
            repair();
        }
    }
}

/// An unconfirmed row alone can't settle the key. Its published runtime
/// can, even while the launch directory can't be listed (R-FHJE0).
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_retry_replays_a_published_chat_despite_an_incomplete_listing() {
    use crate::store::ReservationOutcome;

    let (state, sup, runtime, _host) = direct_fixture().await;
    let claim = create_claim("published");
    sup.store
        .insert_session(direct_row("s1", 0), Some(claim.clone()))
        .await
        .unwrap();
    let repair = deny_launch_listing(&state);
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Pending
    );
    assert_eq!(published_runtime(&sup, "s1").await, runtime);
    let row = sup.store.session("s1").await.unwrap().unwrap();
    assert_eq!(row.generation, 0);
    assert!(row.terminal_address.is_empty() && row.conversation_source.is_none());
    assert_eq!(row.outcome, LastOutcome::Launching);

    assert_eq!(retry_create(&sup, &claim).await.unwrap().id, "s1");
    assert_eq!(
        reservation_outcome(&sup, &claim).await,
        ReservationOutcome::Created
    );
    assert_eq!(published_runtime(&sup, "s1").await, runtime);
    repair();
}

/// Deleting a session moved to a later launch ends the processes it left even
/// though none of them ran in the scope the row now names.
///
/// Why: nothing left beside the database says whether the later launch had a
/// scope, so the row records one, as every launch of this build has on Linux.
/// An earlier release may have started it without one (R-CEY1Z), and what it
/// left can then only be found by its marker. A scope that is not seen alive
/// must therefore keep the whole process sweep (R-V41AF).
///
/// Specified: a row at launch 0 recorded as exited and unscoped, launch 1's
/// host running with its record, a scope manager that knows of no such scope,
/// and a process that carries the session's marker outside any scope. The
/// start moves the row to launch 1, recorded as scoped. An unconditional
/// Delete removes the session, and the marked process has ended.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_moved_sessions_unscoped_processes_are_swept() {
    use super::host_terminals::{control_reply_within, store_row};
    use crate::direct_agent::runtime::tests::agent_host_in;

    let state = StateDir::new();
    let id = uuid::Uuid::new_v4().to_string();
    let socket = agent_host_in(state.path(), &id, 1, SH_AGENT, launch(None)).await;
    write_agent_launch_record(&state, &id, 1, &socket);
    let mut row = confirmed_direct_row(&id, Path::new("/hosts/ABCDEFGH"));
    row.outcome = LastOutcome::Exited {
        exit_code: Some(0),
        annotation: None,
    };
    store_row(&state, row).await;
    let mut marked = KillOnDrop(crate::procs::sleeper::spawn(&[(
        crate::launch::SESSION_ID_ENV_VAR,
        id.as_str(),
    )]));
    let no_such_scope = crate::scope::ScopeManager::fake_vanishing(0, Arc::new(|_| {}));

    let sup = restarted_supervisor_with(&state, no_such_scope).await;
    let runtime = published_runtime(&sup, &id).await;
    until_caught_up(&runtime, "the later launch").await;
    let row = sup.store.session(&id).await.unwrap().unwrap();
    assert_eq!((row.generation, row.launch_scoped), (1, true));
    assert!(
        marked.0.try_wait().expect("look at the process").is_none(),
        "premise: the marked process runs"
    );

    let reply = control_reply_within(
        &sup,
        ControlMsg::DeleteSession {
            expected_agent_instance: None,
            force_damaged_records: false,
            req_id: 1,
            session_id: id.clone(),
            guard: farhelm_proto::DeleteGuard::Unconditional,
            refuse_if_agent_request_in_flight: false,
            bulk_replace: false,
        },
        Duration::from_secs(60),
    )
    .await;
    assert!(
        matches!(reply, ControlMsg::SessionDeleted { .. }),
        "{reply:?}"
    );
    assert!(
        marked.0.try_wait().expect("look at the process").is_some(),
        "the sweep ended the marked process"
    );
}

/// Even a client that already got consent cannot spend it on another
/// thread, edited launch, or bulk operation. Bulk can use only a verified
/// inactive goal. If the goal changes after inspection, a batch must
/// point to single-session Restart, where the user can grant consent.
/// A missing decision is distinct from inactivity.
#[farhelm_testtrace::test]
fn a_resume_decision_covers_one_thread_and_both_launches() {
    use super::super::resume_goal::Resume;
    use farhelm_proto::{ResumeGoal, ResumeGoalConsent};
    let stored = codex_direct_launch(None);
    let edited = codex_direct_launch(Some(true));
    assert_ne!(stored, edited);
    for goal in [
        ResumeGoal::Inactive,
        ResumeGoal::Active([1; 32]),
        ResumeGoal::Unknown,
    ] {
        let answer = ResumeGoalConsent {
            thread_id: "thread-one".into(),
            launch: edited.clone(),
            expected_launch: Some(stored.clone()),
            goal,
        };
        let mut resume = Resume {
            replacing: Some(("original", &stored)),
            named: false,
            launch: &edited,
            thread_id: "thread-one",
            cwd: "/project",
            bulk: false,
            consent: Some(&answer),
        };
        assert_eq!(resume.approved_goal().unwrap(), goal);
        resume.bulk = true;
        assert_eq!(resume.approved_goal().is_ok(), goal == ResumeGoal::Inactive);
        if goal == ResumeGoal::Inactive {
            let approved = resume.approved_goal().unwrap();
            resume.check_goal(approved, ResumeGoal::Inactive).unwrap();
            for changed in [ResumeGoal::Active([2; 32]), ResumeGoal::Unknown] {
                let error = resume.check_goal(approved, changed).unwrap_err();
                assert!(error.to_string().contains("Restart on this session alone"));
            }
        }
        resume.bulk = false;
        resume.thread_id = "thread-two";
        assert!(resume.approved_goal().is_err());
        resume.thread_id = "thread-one";
        resume.launch = &stored;
        assert!(resume.approved_goal().is_err());
        resume.launch = &edited;
        resume.replacing = Some(("original", &edited));
        assert!(resume.approved_goal().is_err());
        resume.replacing = None;
        assert!(resume.approved_goal().is_err());
        resume.replacing = Some(("original", &stored));
        resume.consent = None;
        assert!(resume.approved_goal().is_err());
    }
}

/// The candidate path must agree with readiness or Restart. Claude
/// separately rejects an alias at admission. Keep the original spelling
/// for terminal agents and ACP, which have no such probe.
#[farhelm_testtrace::test]
fn direct_agents_start_in_the_directory_their_probes_check() {
    let cwd = "/alias";
    let canonical = "/project";
    for (kind, expected) in [
        (AgentKind::CodexDirect, canonical),
        (AgentKind::ClaudeDirect, canonical),
        (AgentKind::Claude, cwd),
        (AgentKind::Codex, cwd),
        (AgentKind::AntigravityAcp, cwd),
    ] {
        assert_eq!(
            crate::direct_agent::create_launch_cwd(kind, cwd, Some(canonical)),
            expected
        );
        assert_eq!(crate::direct_agent::create_launch_cwd(kind, cwd, None), cwd);
    }
}

/// Inspection runs before Create, so it has to report the same bad folder
/// to the caller. In particular, resolving "." against the supervisor's
/// own directory could send the probe to an unrelated project.
#[farhelm_testtrace::test]
async fn named_goal_inspection_reports_invalid_create_folders() {
    let state = StateDir::new();
    let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
        .await
        .unwrap();
    let launch = codex_direct_launch(None);
    let named = farhelm_proto::NamedConversationStart {
        conversation: "root-one".into(),
        argv: launch.start_argv().unwrap(),
    };
    let missing = state.path().join("missing");
    let file = state.path().join("file");
    std::fs::write(&file, b"").unwrap();
    assert!(file.is_file());
    assert!(!missing.try_exists().unwrap());
    for cwd in [".", missing.to_str().unwrap(), file.to_str().unwrap()] {
        let expected = ensure_cwd_usable(cwd).await.unwrap_err();
        let error = sup
            .inspect_resume_goal(
                None,
                Some(cwd.into()),
                Some(named.clone()),
                Some(launch.clone()),
                false,
            )
            .await
            .unwrap_err();
        assert_eq!(error_kind(&error), ErrorKind::InvalidRequest);
        assert_eq!(error.to_string(), expected.to_string());
        assert!(error.to_string().contains(cwd));
    }
}

/// A named start can reuse another direct session's root in the same
/// folder. Neither a stale pre-clear ID nor a different agent establishes
/// a capture. Ordinary Restart must find the ID on its own row.
#[farhelm_testtrace::test]
fn named_resume_requires_a_current_direct_capture_in_the_same_folder() {
    use super::super::resume_goal::Resume;
    let launch = codex_direct_launch(None);
    let mut row = direct_row("source", 1);
    row.launch = launch.clone();
    row.canonical_cwd = Some("/project".into());
    row.captured_conversation = Some("root-one".into());
    let mut resume = Resume {
        replacing: Some(("other", &launch)),
        named: true,
        launch: &launch,
        thread_id: "root-one",
        cwd: "/project",
        bulk: false,
        consent: None,
    };
    assert!(resume.captures(&row));
    resume.named = false;
    assert!(!resume.captures(&row));
    resume.replacing = Some(("source", &launch));
    assert!(resume.captures(&row));
    resume.named = true;
    row.captured_conversation = None;
    assert!(!resume.captures(&row));
    row.captured_conversation = Some("root-two".into());
    assert!(!resume.captures(&row));
    resume.thread_id = "root-two";
    assert!(resume.captures(&row));
    resume.cwd = "/elsewhere";
    assert!(!resume.captures(&row));
    resume.cwd = "/project";
    row.launch = direct_row("source", 1).launch;
    assert!(!resume.captures(&row));
}

/// The terminal's hook names a runtime session first. A direct agent
/// must only be excluded by a verified persistent ID, even when it later
/// stops being safe to resume that terminal.
#[farhelm_testtrace::test]
fn terminal_thread_ownership_survives_a_failed_record_refresh() {
    use super::super::terminal_owns_thread;
    use crate::agent_kind::codex::CodexLocator;
    let mut locator = CodexLocator::reported(
        "runtime".into(),
        Some(serde_json::json!("/project/record")),
        Some(serde_json::json!("SessionStart")),
    )
    .unwrap();
    let pending = locator.encode().unwrap();
    assert!(!terminal_owns_thread(AgentKind::Codex, &pending, "runtime"));
    locator.thread_id = Some("persistent".into());
    for resumable in [true, false] {
        locator.resumable = resumable;
        let value = locator.encode().unwrap();
        assert!(terminal_owns_thread(AgentKind::Codex, &value, "persistent"));
        assert!(!terminal_owns_thread(AgentKind::Codex, &value, "runtime"));
        assert!(!terminal_owns_thread(
            AgentKind::Claude,
            &value,
            "persistent"
        ));
    }
}

/// Publish an interrupted session with a durable capture and a recognizable
/// wrapper so a probe can distinguish it from an edited launch. The shell stands
/// in for the entire probe, so the test controls which check fails without
/// relying on an installed Codex or the host's sign-in.
#[cfg(target_os = "linux")]
async fn captured_codex_session(
    state: &StateDir,
    script: &str,
) -> (Arc<Supervisor>, SessionLaunch, String) {
    let shell = executable(state, "record-probe", script);
    let sup = Supervisor::new_with_seams(
        state.path(),
        dummy_exe(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_shell: Some(shell.to_str().unwrap().into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let cwd = state
        .path()
        .canonicalize()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let launch = wrapped_codex_launch("saved-wrapper");
    let mut row = direct_row("original", 1);
    row.launch = launch.clone();
    row.cwd = cwd.clone();
    row.canonical_cwd = Some(cwd.clone());
    row.outcome = LastOutcome::Interrupted;
    row.captured_conversation = Some("root-one".into());
    sup.store.insert_session(row.clone(), None).await.unwrap();
    sup.publish_retained_stored_session(&row, false, None).await;
    (sup, launch, cwd)
}

/// The wrapper is present in both the stored choices and the command, as
/// it would be on a launch from the helm. The fixture shell records it.
#[cfg(target_os = "linux")]
fn wrapped_codex_launch(wrapper: &str) -> SessionLaunch {
    let mut launch = codex_direct_launch(None);
    let SessionLaunch::Agent {
        selection, start, ..
    } = &mut launch
    else {
        unreachable!()
    };
    selection.wrapper_prefix = Some(vec![wrapper.into()]);
    start.insert(0, wrapper.into());
    launch
}

/// A named Create can borrow a capture without permission to run its
/// wrapper. Check the command at the shell boundary. An agent Restart
/// must reject a changed command before reaching even that boundary.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn goal_inspection_runs_only_the_authorized_wrapper() {
    let state = StateDir::new();
    let script = r#"
        case "$4" in
            *saved-wrapper*) echo saved ;;
            *approved-wrapper*) echo approved ;;
            *) echo unexpected ;;
        esac >> probe-attempts
        exit 1
    "#;
    let (sup, saved, cwd) = captured_codex_session(&state, script).await;
    let attempts = state.path().join("probe-attempts");
    let approved = wrapped_codex_launch("approved-wrapper");
    let named = farhelm_proto::NamedConversationStart {
        conversation: "root-one".into(),
        argv: approved.start_argv().unwrap(),
    };
    assert_ne!(saved, approved);
    for authorized in [false, true] {
        let answer = sup
            .inspect_resume_goal(
                None,
                Some(cwd.clone()),
                Some(named.clone()),
                Some(approved.clone()),
                authorized,
            )
            .await
            .unwrap();
        assert_eq!(answer.launch, approved);
        assert_eq!(answer.expected_launch, None);
    }
    assert_eq!(
        std::fs::read_to_string(&attempts).unwrap(),
        "saved\napproved\n"
    );
    for stale in [None, Some(approved)] {
        let error = sup
            .inspect_resume_goal(Some("original".into()), None, None, stale, true)
            .await
            .unwrap_err();
        assert_eq!(error_kind(&error), ErrorKind::Conflict);
    }
    let answer = sup
        .inspect_resume_goal(
            Some("original".into()),
            None,
            None,
            Some(saved.clone()),
            true,
        )
        .await
        .unwrap();
    assert_eq!(answer.expected_launch, Some(saved));
    assert_eq!(
        std::fs::read_to_string(attempts).unwrap(),
        "saved\napproved\nsaved\n"
    );
}

/// Only an explicit refusal of the metadata read warrants a warning.
/// Answer initialization and the gateway check so the probe gets that far.
#[cfg(target_os = "linux")]
const REFUSE_THREAD_READ: &str = r#"
        printf '\000'
        read -r init || exit 1
        echo '{"id":1,"result":{"codexHome":"/home"}}'
        read -r initialized && read -r gateway || exit 1
        echo '{"id":2,"result":{"providerId":"openai","required":false,"status":null,"error":null}}'
        read -r request || exit 1
        echo '{"id":3,"error":{"code":-1,"message":"refused"}}'
    "#;

/// A disconnect after commit must still leave the warning visible and
/// send a hint. Another inspection would deduplicate the warning, so the
/// user can't rely on retrying Restart to make it appear.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn a_disconnect_during_inspection_keeps_the_thread_warning() {
    let state = StateDir::new();
    let (sup, _, _) = captured_codex_session(&state, REFUSE_THREAD_READ).await;
    let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
    hints
        .expect_hint("publishing the interrupted session")
        .await;
    let mut peer = DirectPeer::connect(&sup).await;
    let slots = sup.admission.available_permits();
    assert!(sup.published_notifications("original").await.is_empty());

    // The inspection can read the capture and commit the warning using
    // the store alone. Refreshing the listed row needs this lock.
    let sessions = sup.sessions.lock().await;
    peer.writer
        .write_control(&ControlMsg::InspectResumeGoal {
            req_id: 1,
            session_id: Some("original".into()),
            cwd: None,
            named_start: None,
            with: None,
            use_authorized_launch: false,
        })
        .await
        .unwrap();
    let notice = tokio::time::timeout(WAIT, async {
        loop {
            let mut stored = sup
                .store
                .session_notification_records("original")
                .await
                .unwrap();
            if let Some(record) = stored.pop() {
                assert_eq!(record.kind, "thread_read_refused");
                break record.notification;
            }
            // sleep-ok: poll the committed row while publication is blocked.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "no stored refusal, server finished: {}",
            peer.server.is_finished()
        )
    });

    // Let the connection exhaust its handler grace while publication is
    // still blocked. Pause only after the real probe process has exited.
    tokio::time::pause();
    peer.writer.shutdown().await.unwrap();
    tokio::time::timeout(WAIT * 2, &mut peer.server)
        .await
        .expect("connection did not finish shutdown")
        .expect("connection task panicked")
        .expect("connection failed");
    tokio::time::resume();
    assert_eq!(
        sup.admission.available_permits(),
        slots - 1,
        "the supervisor must retain admission through publication"
    );
    drop(sessions);

    hints
        .expect_hint("publishing the refused thread read")
        .await;
    let listing = crate::service::listing::list_all(&sup).await.unwrap();
    assert_eq!(listing.sessions[0].notifications, [notice]);
}

/// The capture pass sees the same Resume offer before and after Codex
/// refuses the read. It must leave the warning unresolved, or the first
/// listing a viewer gets could already say the problem was resolved.
/// Name the session's own ID first so a previous plain Restart cannot hide a missing warning.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn a_refused_thread_read_stays_visible_while_restart_is_offered() {
    use crate::service::status::entry_info;
    use farhelm_proto::{RestartOffer, ResumeGoal};
    let state = StateDir::new();
    let (sup, launch, _) = captured_codex_session(&state, REFUSE_THREAD_READ).await;
    let entry = sup.sessions.lock().await["original"].clone();
    assert_eq!(entry_info(&entry).restart_offer, RestartOffer::Resume);
    assert!(sup.published_notifications("original").await.is_empty());
    let mut first = None;
    let named = farhelm_proto::NamedConversationStart {
        conversation: "root-one".into(),
        argv: launch.start_argv().unwrap(),
    };
    for target in [Some(named), None, None] {
        let answer = sup
            .inspect_resume_goal(Some("original".into()), None, target, None, false)
            .await
            .unwrap();
        assert_eq!(answer.goal, ResumeGoal::Unknown);
        assert_eq!(answer.thread_id, "root-one");
        assert_eq!(entry_info(&entry).restart_offer, RestartOffer::Resume);
        sup.resolve_resumable_notifications(std::slice::from_ref(&entry))
            .await;
        let notices = sup.published_notifications("original").await;
        assert_eq!(notices.len(), 1);
        let notice = &notices[0];
        let stored = sup
            .store
            .session_notification_records("original")
            .await
            .unwrap();
        assert_eq!(stored[0].kind, "thread_read_refused");
        assert_eq!(stored[0].notification.seq, notice.seq);
        assert!(!notice.resolved);
        assert_eq!(notice.seq, *first.get_or_insert(notice.seq));
    }
}

/// The shell records each attempted probe and exits before reporting a
/// thread. Even explicit consent to an unknown goal cannot waive that
/// missing proof. An uncaptured target must not even reach the shell.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn unknown_goal_consent_still_requires_a_verified_captured_thread() {
    use super::super::resume_goal::Resume;
    use farhelm_proto::ResumeGoal;
    let state = StateDir::new();
    let (sup, launch, cwd) =
        captured_codex_session(&state, "echo attempted >> probe-attempts\nexit 1\n").await;
    let attempts = state.path().join("probe-attempts");

    let answer = sup
        .inspect_resume_goal(Some("original".into()), None, None, None, false)
        .await
        .unwrap();
    assert_eq!(answer.goal, ResumeGoal::Unknown);
    assert_eq!(answer.thread_id, "root-one");
    assert_eq!(answer.expected_launch.as_ref(), Some(&launch));
    assert!(sup.published_notifications("original").await.is_empty());
    assert_eq!(std::fs::read_to_string(&attempts).unwrap(), "attempted\n");
    let resume = Resume {
        replacing: Some(("original", &launch)),
        named: false,
        launch: &launch,
        thread_id: "root-one",
        cwd: &cwd,
        bulk: false,
        consent: Some(&answer),
    };
    assert!(sup.claim_resume(&resume).await.is_err());
    let twice = "attempted\nattempted\n";
    assert_eq!(std::fs::read_to_string(&attempts).unwrap(), twice);

    // The failed attempt released the claim. A concurrent attempt has to
    // observe the next holder before doing any remote work.
    let claim = sup.resume_locks.try_claim("root-one").unwrap();
    assert!(sup.claim_resume(&resume).await.is_err());
    drop(claim);
    let mut missing = answer.clone();
    missing.thread_id = "uncaptured".into();
    let other = Resume {
        named: true,
        thread_id: "uncaptured",
        consent: Some(&missing),
        ..resume
    };
    assert!(other.approved_goal().is_ok());
    assert!(sup.claim_resume(&other).await.is_err());
    assert_eq!(std::fs::read_to_string(&attempts).unwrap(), twice);
}

/// A confirmed live chat can be used without a launch listing. A row
/// pointing at a missing socket cannot exclude a newer launch and must
/// wait for repair. Neither operation should take over the other's host.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn launch_directory_recovery_keeps_a_live_chat_and_finds_a_later_one() {
    use super::host_terminals::hide_launch_folder;
    use crate::direct_agent::runtime::tests::agent_host_in;
    let state = StateDir::new();
    let kept = uuid::Uuid::new_v4().to_string();
    let lost = uuid::Uuid::new_v4().to_string();
    let own = agent_host_in(state.path(), &kept, 0, SH_AGENT, launch(None)).await;
    let later = agent_host_in(state.path(), &lost, 1, SH_AGENT, launch(None)).await;
    let sup = restarted_supervisor(&state).await;
    sup.store
        .insert_session(confirmed_direct_row(&kept, &own), None)
        .await
        .unwrap();
    sup.store
        .insert_session(
            confirmed_direct_row(&lost, &unserved_agent_socket(&state)),
            None,
        )
        .await
        .unwrap();
    write_agent_launch_record(&state, &kept, 0, &own);
    write_agent_launch_record(&state, &lost, 1, &later);
    let repair = hide_launch_folder(&state, &sup).await;
    let a = sup.sessions.lock().await[&kept].clone();
    let handle = a.direct.as_ref().expect("the running chat");
    until_caught_up(handle, "live during outage").await;
    let b = sup.sessions.lock().await[&lost].clone();
    assert!(b.direct.is_none() && crate::service::status::entry_info(&b).unknown_authoritative);
    repair();
    assert!(sup.recover_launch_directory().await);
    assert!(Arc::ptr_eq(&a, &sup.sessions.lock().await[&kept]));
    let b = sup.sessions.lock().await[&lost].clone();
    assert_eq!(b.generation, 1);
    let found = b.direct.as_ref().unwrap();
    until_caught_up(found, "recovered after repair").await;
    assert_confirmed_at(&sup, &lost, &later).await;
    handle.close();
    found.close();
    sup.end_agent_host(&own, &kept).await.unwrap();
    sup.end_agent_host(&later, &lost).await.unwrap();
}

/// A failed chat launch from a restored backup is not evidence of an
/// ended agent while later records are hidden. Once readable, the absence
/// of any launch host must count just as it does at startup.
#[cfg(target_os = "linux")]
#[farhelm_testtrace::test]
async fn unlisted_launch_records_hide_a_hostless_chat_error_until_repair() {
    let state = StateDir::new();
    let sup = restarted_supervisor(&state).await;
    let id = uuid::Uuid::new_v4().to_string();
    let mut row = direct_row(&id, 0);
    row.outcome = LastOutcome::Error {
        detail: "launch failed".into(),
    };
    assert!(!row.failed_before_host && row.terminal_address.is_empty());
    sup.store.insert_session(row, None).await.unwrap();
    let repair = super::host_terminals::hide_launch_folder(&state, &sup).await;
    let before = sup.sessions.lock().await[&id].clone();
    assert!(crate::service::status::entry_info(&before).unknown_authoritative);
    repair();
    assert!(sup.recover_launch_directory().await);
    let entry = sup.sessions.lock().await[&id].clone();
    assert!(matches!(
        crate::service::status::entry_info(&entry).status,
        SessionStatus::Error {
            agent_ended: true,
            ..
        }
    ));
}
