use super::*;
use farhelm_proto::PersistentHookSetup;

/// Prepare a Grok Build generation up to the point where its host can start. The row lets the tests check the same
/// facts a supervisor would reload after an interruption, without running a vendor binary.
async fn prepare_grok(
    state: &StateDir,
    home: &Path,
    hook_policy: crate::agent_kind::AgentHooks,
    requested: bool,
    captured: Option<&str>,
) -> (Arc<Supervisor>, PreparedLaunch) {
    let command = "grok {farhelm_args}";
    prepare_grok_command(state, home, hook_policy, requested, captured, command).await
}

/// [`prepare_grok`] for a command other than the plain one the guide teaches.
async fn prepare_grok_command(
    state: &StateDir,
    home: &Path,
    hook_policy: crate::agent_kind::AgentHooks,
    requested: bool,
    captured: Option<&str>,
    command: &str,
) -> (Arc<Supervisor>, PreparedLaunch) {
    let contents = state.path().join("Farhelm.app/Contents");
    let sup = Supervisor::new_with_seams(
        state.path(),
        contents.join("Versions/9.9.9/farhelm"),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            agent_hooks: hook_policy,
            user_home: Some(home.to_path_buf()),
            ..SupervisorSeams::default()
        },
    )
    .await
    .expect("supervisor with isolated vendor home");
    let launch = SessionLaunch::Command(farhelm_proto::session_launch::CommandLaunch {
        custom_agent: None,
        command: command.into(),
        yolo: false,
        agent: Some(LaunchHarness::GrokBuild),
        resume: None,
    });
    launch.validate_new().expect("valid declared Grok command");
    let cwd = state.path().to_str().unwrap();
    sup.store
        .insert_session(
            StoredSession {
                id: "grok".into(),
                title: "grok".into(),
                created_at: now_unix(),
                last_activity_at: now_unix(),
                last_work_started_at: 0,
                creation_seq: 0,
                cwd: cwd.into(),
                launch: launch.clone(),
                terminal_address: String::new(),
                terminal_kind: crate::store::TerminalKind::Host,
                outcome: LastOutcome::Launching,
                canonical_cwd: Some(cwd.into()),
                captured_conversation: captured.map(str::to_owned),
                conversation_source: captured.map(|_| "hook".into()),
                capture_ownership_version: i64::from(captured.is_some()),
                generation: 0,
                agent_instance: None,
                launch_scoped: false,
                omp_reporter_asset: None,
                omp_launch_program: None,
                launch_hooked: false,
                handoff_marker_expected: false,
                launch_boot_ended: false,
                failed_before_host: false,
                tracking_skip: None,
                persistent_hook_setup: PersistentHookSetup::NotRequested,
                setup_persistent_hooks_on_create: requested,
            },
            None,
        )
        .await
        .unwrap();
    let row = sup.store.session("grok").await.unwrap().unwrap();
    assert_eq!(row.captured_conversation.as_deref(), captured);
    assert_eq!(sup.session_farhelm_exe, contents.join("MacOS/farhelm"));
    assert_ne!(sup.session_farhelm_exe, sup.farhelm_exe);
    let prepared = sup
        .prepare_launch(
            "grok",
            "credential",
            0,
            launch.start_argv().expect("parse the launch's command"),
            Some(ShellSource::Command(command)),
            &IntegrationSnapshot::of(&launch),
            FarhelmArgsMode::of(&launch, crate::agent_kind::LaunchPhase::Start),
            cwd,
            None,
            None,
            None,
            requested,
            None,
            None,
        )
        .await
        .expect("hook setup cannot prevent the host from starting the launch");
    (sup, prepared)
}

/// A declared Grok Build command needs the files before spawn. Its Farhelm argument slot expands to the private
/// backend option and no hook flags, and the shim must never probe the user's command, even when its program is
/// literally `grok`.
#[farhelm_testtrace::test]
async fn persistent_hook_install_arms_the_launch_before_spawn() {
    let state = StateDir::new();
    let home = state.path().join("isolated-home");
    let hook_file = home.join(".grok/hooks/farhelm.json");
    assert!(!hook_file.exists());
    let (sup, launch) = prepare_grok(
        &state,
        &home,
        crate::agent_kind::AgentHooks::All,
        true,
        None,
    )
    .await;
    assert!(launch.hooked);
    assert!(launch.hook_skip.is_none());
    assert_eq!(launch.persistent_hook_setup, PersistentHookSetup::Installed);
    let spec: crate::launch::LaunchSpec =
        serde_json::from_slice(&std::fs::read(launch.artifacts.spec()).unwrap()).unwrap();
    assert!(!spec.require_grok_build);
    let [shell, flag, source] = spec.argv.as_slice() else {
        panic!("expected a shell command, got {:?}", spec.argv);
    };
    assert_eq!([shell, flag], ["bash", "-c"]);
    assert_eq!(
        shell_words::split(source).unwrap(),
        [
            "grok",
            "--no-leader",
            "--rules",
            crate::agent_kind::INSTRUCTIONS_POINTER
        ]
    );
    let config: serde_json::Value =
        serde_json::from_slice(&std::fs::read(hook_file).unwrap()).unwrap();
    let command = config["hooks"]["SessionStart"][0]["hooks"][0]["command"]
        .as_str()
        .unwrap();
    // Only the stable forwarder exists. Checking the versioned binary would silently discard the report.
    use std::os::unix::fs::PermissionsExt as _;
    let forwarder = &sup.session_farhelm_exe;
    assert!(!sup.farhelm_exe.exists());
    std::fs::create_dir_all(forwarder.parent().unwrap()).unwrap();
    std::fs::write(forwarder, "#!/bin/sh\nprintf '%s\\n' \"$@\"\n").unwrap();
    std::fs::set_permissions(forwarder, std::fs::Permissions::from_mode(0o700)).unwrap();
    let output = std::process::Command::new("/bin/sh")
        .args(["-c", command])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"internal\nhook\n--vendor\ngrok\n");
    assert!(output.stderr.is_empty());
    let row = sup.store.session("grok").await.unwrap().unwrap();
    assert!(row.launch_hooked);
    assert!(row.setup_persistent_hooks_on_create);
    assert_eq!(row.persistent_hook_setup, launch.persistent_hook_setup);
}

/// Grok exits at once when it gets both backend options, and without the private one the session can't restart. So
/// Farhelm adds its own exactly when the command's Grok has neither. Bash decides which words are that Grok's: reading
/// the text word by word misses `--leader;` and mistakes the next line's `--leader` for one of Grok's options.
///
/// A wrapper's value can be named `grok` too. Taking it for the program must never hide the real Grok's `--leader`,
/// which would keep a working command from starting. Reading the wrapper's own `--leader` as Grok's only leaves the
/// session without Restart, and is accepted.
///
/// Grok also keeps only the last `--rules`, so Farhelm's instructions stay out of a command whose Grok has rules.
///
/// Spec: the published Bash source is the user's own, with `--no-leader` or nothing in the slot, and then Farhelm's
/// `--rules` unless that Grok is given `--rules` or `--append-system-prompt` already.
#[farhelm_testtrace::test]
async fn a_declared_grok_command_gets_a_private_backend_unless_it_picks_one() {
    for (command, added, told) in [
        ("grok {farhelm_args} --resume id", true, true),
        ("grok {farhelm_args}\necho --leader --rules", true, true),
        ("echo --leader --rules x; grok {farhelm_args}", true, true),
        ("wrap --leader --rules x grok {farhelm_args}", true, true),
        ("grok {farhelm_args} -- --leader --rules", true, true),
        ("my-agent --leader {farhelm_args}", true, true),
        ("grok {farhelm_args} --leader; :", false, true),
        ("grok --leader {farhelm_args}", false, true),
        (
            "env -- /opt/bin/grok {farhelm_args} --leader=socket",
            false,
            true,
        ),
        ("grok --no-leader {farhelm_args}", false, true),
        (
            "grok --rules 'Be brief; really.' {farhelm_args}",
            true,
            false,
        ),
        // A rules value can itself end in a path named grok. It isn't the program.
        (
            "grok --rules 'Follow the policy in /docs/grok' {farhelm_args}",
            true,
            false,
        ),
        ("grok {farhelm_args} --rules=\"$RULES\"", true, false),
        (
            "grok --leader --append-system-prompt x {farhelm_args}",
            false,
            false,
        ),
        ("grok $'--leader' {farhelm_args}", false, true),
        ("grok --leader --rules grok {farhelm_args}", false, false),
        (
            "env -- grok --leader --rules grok {farhelm_args}",
            false,
            false,
        ),
        // The second `grok` is a word of the prompt, where neither option may go.
        ("env -- grok -- grok {farhelm_args}", false, false),
        ("env grok -- grok {farhelm_args}", false, false),
        ("env A=1 grok {farhelm_args}", true, true),
        ("nice -n 5 grok {farhelm_args}", true, true),
        ("wrap -C /work/grok -- grok {farhelm_args}", true, true),
        // The folder is env's or the wrapper's own, and the real Grok comes after the `--`.
        ("env -C /work/grok -- grok {farhelm_args}", true, true),
        (
            "env -C /work/grok -- grok --leader {farhelm_args}",
            false,
            true,
        ),
        (
            "env -C /work/grok -- grok --rules x {farhelm_args}",
            true,
            false,
        ),
        (
            "env -C /work/grok grok --leader {farhelm_args}",
            false,
            true,
        ),
        (
            "wrap --cd /work/grok -- grok --leader {farhelm_args}",
            false,
            true,
        ),
        // Here `--leader` is the wrapper's. Farhelm can't know that and leaves the command alone.
        (
            "wrap --label grok --leader grok {farhelm_args}",
            false,
            true,
        ),
    ] {
        let state = StateDir::new();
        let (_sup, launch) = prepare_grok_command(
            &state,
            &state.path().join("isolated-home"),
            crate::agent_kind::AgentHooks::None,
            false,
            None,
            command,
        )
        .await;
        let spec: crate::launch::LaunchSpec =
            serde_json::from_slice(&std::fs::read(launch.artifacts.spec()).unwrap()).unwrap();
        let rules = format!("'--rules' '{}'", crate::agent_kind::INSTRUCTIONS_POINTER);
        let option = [(added, "'--no-leader'"), (told, rules.as_str())]
            .into_iter()
            .filter_map(|(given, words)| given.then_some(words))
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(
            spec.argv,
            ["bash", "-c", &command.replace("{farhelm_args}", &option)],
            "{command:?}"
        );
    }
}

/// Specified: a composed Grok Build launch tells the shim to record Grok's trust when the switch is on or the user's own
/// Custom flags trust the folder. It doesn't otherwise, nor for another agent's trust.
///
/// Why: the shim's own tests set the field themselves. Without this one, a launch that never set it would leave Grok's
/// trust behind and every test would still pass.
#[farhelm_testtrace::test]
async fn a_launch_that_trusts_grok_asks_for_the_record() {
    for (harness, switch, flag, recorded) in [
        (LaunchHarness::GrokBuild, Some(true), None, true),
        (LaunchHarness::GrokBuild, None, Some("--trust"), true),
        (LaunchHarness::GrokBuild, None, Some("--trust-folder"), true),
        (LaunchHarness::GrokBuild, None, Some("--verbose"), false),
        (LaunchHarness::GrokBuild, None, None, false),
        (LaunchHarness::Claude, Some(true), None, false),
    ] {
        let state = StateDir::new();
        let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
            .await
            .unwrap();
        let mut launch = named_test_launch();
        let SessionLaunch::Agent { selection, .. } = &mut launch else {
            unreachable!()
        };
        selection.harness = harness;
        selection.workspace_trust = switch;
        if let Some(flag) = flag {
            selection.permissions = Some(farhelm_proto::LaunchPermission::Custom);
            selection.permission_flags = Some(vec![flag.into()]);
        }
        let selection = selection.clone();
        let prepared = sup
            .prepare_launch(
                "grok",
                "credential",
                0,
                launch.start_argv().unwrap(),
                Some(ShellSource::Agent(&selection)),
                &IntegrationSnapshot::of(&launch),
                FarhelmArgsMode::of(&launch, crate::agent_kind::LaunchPhase::Start),
                state.path().to_str().unwrap(),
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
        assert_eq!(
            spec.records_grok_trust, recorded,
            "{harness:?} {switch:?} {flag:?}"
        );
    }
}

/// Failure leaves a reason for Restart and the existing setup warning while the launch spec remains usable.
#[farhelm_testtrace::test]
async fn persistent_hook_install_failure_preserves_the_launch() {
    let state = StateDir::new();
    let home = state.path().join("isolated-home");
    std::fs::create_dir(&home).unwrap();
    let blocked = home.join(".grok");
    std::fs::write(&blocked, "regular file blocks directory creation").unwrap();
    assert!(blocked.is_file());
    let (sup, launch) = prepare_grok(
        &state,
        &home,
        crate::agent_kind::AgentHooks::All,
        true,
        Some("earlier-conversation"),
    )
    .await;
    assert!(launch.artifacts.spec().is_file());
    assert!(!launch.hooked);
    let PersistentHookSetup::Failed { reason } = &launch.persistent_hook_setup else {
        panic!("expected failure, got {:?}", launch.persistent_hook_setup);
    };
    assert!(reason.contains(".grok/hooks"), "{reason}");
    let Some(crate::service::notifications::HookSkip::PersistentSetup(warning)) = &launch.hook_skip
    else {
        panic!("hook setup failure should reach the launch notification");
    };
    assert_eq!(warning, reason);
    let row = sup.store.session("grok").await.unwrap().unwrap();
    assert!(!row.launch_hooked);
    assert_eq!(row.persistent_hook_setup, launch.persistent_hook_setup);
    sup.notify_hook_skip("grok", 0, launch.hook_skip.unwrap())
        .await;
    let notifications = sup.store.session_notifications("grok").await.unwrap();
    assert_eq!(notifications.len(), 1);
    assert!(notifications[0].text.contains(reason));
}

/// Both the helm's consent and the host's policy are required before Farhelm writes to the agent's home.
#[farhelm_testtrace::test]
async fn persistent_hook_install_respects_consent_and_host_opt_out() {
    for (policy, requested, expected) in [
        (
            crate::agent_kind::AgentHooks::All,
            false,
            PersistentHookSetup::NotRequested,
        ),
        (
            crate::agent_kind::parse_agent_hooks("claude,antigravity"),
            true,
            PersistentHookSetup::Failed {
                reason: crate::agent_kind::HOOKS_DISABLED_REASON.reason().into(),
            },
        ),
    ] {
        let state = StateDir::new();
        let home = state.path().join("isolated-home");
        assert!(!home.exists());
        let (sup, launch) = prepare_grok(&state, &home, policy, requested, None).await;
        assert!(!home.exists());
        assert!(!launch.hooked);
        assert!(launch.hook_skip.is_none());
        assert_eq!(launch.persistent_hook_setup, expected);
        let row = sup.store.session("grok").await.unwrap().unwrap();
        assert!(!row.launch_hooked);
        assert_eq!(row.persistent_hook_setup, expected);
    }
}
