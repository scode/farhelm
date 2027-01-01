//! Creating a session's agent in a terminal host: what the
//! host and its child are given, how the create's launch identity holds
//! when the create is interrupted, races Delete or its host fails to start,
//! and that Stop's sweep spares the host. Restart of a created host agent is
//! in `host_relaunches.rs`.
//!
//! Every supervisor here is the e2e suite's in-process one with
//! `host_program` pointing at the built `farhelm`: the supervisor
//! runs inside this test binary, which has no `internal terminal-host`.
//! The host's own fork happens in that `farhelm` process, never in this
//! test process. Hosts live in the harness's state directory, whose drop
//! ends any a test leaves behind; tests that leave a host running end it
//! themselves once done, so that their own runtime's connection does not
//! fight the cleanup.
//!
//! Most tests turn the user manager off (`ScopeManager::disabled`): a
//! launch scope would answer a retried create's evidence before the hosts
//! are asked, and the sweep's marker fallback reaches every process these
//! tests start. The one test about the scope wrapper uses the real manager
//! and says `SKIPPED` without one. The container launch kind is tested in
//! `containerized_sessions.rs`, beside that suite's Podman fixtures.

use crate::harness::*;
use crate::host_terminals::{
    WAIT_SECS, host_process, listed_info, wait_for_liveness, wait_for_screen,
};
use farhelm_supervisor::hosts::{HostTerminal, Liveness, StopLimits};
use farhelm_supervisor::store::TerminalKind;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

// ---- Fixtures -------------------------------------------------------------------

/// Seams for an in-process supervisor whose hosts start from the built
/// `farhelm`, with no user manager.
pub(crate) fn host_seams() -> SupervisorSeams {
    SupervisorSeams {
        host_program: Some(farhelm_bin().into()),
        scopes: Arc::new(farhelm_supervisor::scope::ScopeManager::disabled()),
        ..scopeless_seams()
    }
}

/// A harness whose creates start their agents in hosts.
async fn host_harness() -> Harness {
    harness_with_seams(SupervisorTimeouts::default(), host_seams()).await
}

/// The published host runtime of `session_id`'s agent.
async fn agent_host(h: &Harness, session_id: &str) -> HostTerminal {
    h.sup
        .agent_host_for_test(session_id)
        .await
        .expect("the session's agent terminal is a host")
}

/// The session's durable row.
async fn stored_row(h: &Harness, session_id: &str) -> Option<StoredSession> {
    SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .expect("open the store")
        .session(session_id)
        .await
        .expect("read the row")
}

/// The sockets in the harness's host socket directory, by name.
fn host_sockets(h: &Harness) -> Vec<OsString> {
    let Ok(entries) = std::fs::read_dir(h.state.path().join("hosts")) else {
        return Vec::new();
    };
    let mut names: Vec<OsString> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            use std::os::unix::fs::FileTypeExt as _;
            entry
                .file_type()
                .ok()?
                .is_socket()
                .then(|| entry.file_name())
        })
        .collect();
    names.sort();
    names
}

/// Every process whose command line names a socket in the harness's host
/// socket directory after `--socket`: the hosts running there, found
/// without connecting to any (which would take one over).
fn host_processes(h: &Harness) -> Vec<u32> {
    host_processes_in(h.state.path())
}

/// [`host_processes`] for the state directory `state`.
pub(crate) fn host_processes_in(state: &Path) -> Vec<u32> {
    let dir = state.join("hosts");
    let dir = dir.as_os_str().as_encoded_bytes();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
        .filter(|pid| {
            std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|raw| {
                let args: Vec<&[u8]> = raw.split(|byte| *byte == 0).collect();
                args.windows(2).any(|pair| {
                    pair[0] == b"--socket"
                        && pair[1].starts_with(dir)
                        && pair[1].get(dir.len()) == Some(&b'/')
                })
            })
        })
        .filter(|pid| !process_is_gone(*pid))
        .collect()
}

/// A process's argv, as the kernel reports it.
fn cmdline(pid: u32) -> Vec<String> {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).expect("read the command line");
    raw.split(|byte| *byte == 0)
        .filter(|word| !word.is_empty())
        .map(|word| String::from_utf8_lossy(word).into_owned())
        .collect()
}

/// A process's initial environment, as the kernel reports it.
///
/// Linux reports it empty for a moment while the process is in an `exec`. An
/// agent whose environment a test reads as soon as its ready line shows must
/// therefore not `exec` anything after printing that line: end its script by
/// waiting in the shell's own `read`.
fn environ(pid: u32) -> BTreeMap<String, String> {
    let raw = std::fs::read(format!("/proc/{pid}/environ")).expect("read the environment");
    parse_env(&raw)
}

/// `NAME=value` entries separated by NUL bytes (`/proc/<pid>/environ`,
/// `env -0`), by name.
fn parse_env(raw: &[u8]) -> BTreeMap<String, String> {
    raw.split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .filter_map(|entry| {
            let entry = String::from_utf8_lossy(entry);
            let (name, value) = entry.split_once('=')?;
            Some((name.to_string(), value.to_string()))
        })
        .collect()
}

/// Wait until `path` exists and is not empty, and return its contents.
pub(crate) async fn wait_for_file(path: &Path, secs: u64) -> Vec<u8> {
    wait_for_file_with_diagnostics(path, secs, String::new).await
}

/// Collect fixture state only on timeout, while its processes and
/// temporary files are still available for inspection.
async fn wait_for_file_with_diagnostics(
    path: &Path,
    secs: u64,
    diagnostics: impl Fn() -> String,
) -> Vec<u8> {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        if let Ok(contents) = std::fs::read(path)
            && !contents.is_empty()
        {
            return contents;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "{} was not written within {secs}s{}",
            path.display(),
            diagnostics()
        );
        // sleep-ok: polling interval for a file the session's own program writes.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Write `body` as an executable `/bin/sh` script at `path`, and run it
/// once with `--warmup` (which it must answer by exiting 0) before
/// returning, as `hosts::spawn`'s tests do: exec'ing a file just written
/// races `ETXTBSY` against another thread's fork that still holds the
/// descriptor that wrote it.
pub(crate) fn script(path: &Path, body: &str) -> PathBuf {
    use std::io::Write as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o755)
        .open(path)
        .expect("write the fixture script");
    write!(
        file,
        "#!/bin/sh\ncase \"$1\" in --warmup) exit 0;; esac\n{body}\n"
    )
    .expect("write the fixture script");
    drop(file);
    for _ in 0..200 {
        match std::process::Command::new(path).arg("--warmup").output() {
            Ok(_) => return path.to_path_buf(),
            Err(error) if error.raw_os_error() == Some(libc::ETXTBSY) => {
                // sleep-ok: retry only ETXTBSY while an inherited writer closes; a successful exec is the fixture boundary.
                std::thread::sleep(Duration::from_millis(5))
            }
            Err(error) => panic!("fixture {} is not runnable: {error}", path.display()),
        }
    }
    panic!("fixture {} stayed busy", path.display());
}

/// End the host at `socket` the way the supervisor ends one it cannot use,
/// for a test that leaves one running, and require that it ended.
async fn end_host_at(socket: &Path) {
    let outcome = farhelm_supervisor::hosts::end_host_at(socket, StopLimits::default()).await;
    assert!(
        matches!(outcome, farhelm_supervisor::hosts::HostOutcome::Stopped(_)),
        "the test's host at {} ended: {outcome:?}",
        socket.display()
    );
}

/// End a published host through its runtime, so that the harness's cleanup
/// does not race the runtime for the host's connection, and require that
/// its process is gone.
pub(crate) async fn end_runtime(host: &HostTerminal, pid: u32) {
    let report = tokio::time::timeout(Duration::from_secs(WAIT_SECS), host.shutdown())
        .await
        .expect("the host's shutdown finishes in time")
        .expect("the runtime was still running the host");
    assert!(report.ended, "the host ended: {report:?}");
    wait_until_pid_gone(pid, WAIT_SECS).await;
}

// ---- Creates --------------------------------------------------------------------

/// A first-class Bash launch reaches a live interactive shell whose history
/// can be saved on Delete. Its private startup file and evaluated input
/// distinguish it from the shim.
#[farhelm_testtrace::test]
async fn a_structured_bash_session_takes_input_and_saves_history_on_delete() {
    let home = farhelm_teststate::tempdir().unwrap();
    let history = home.path().join("session-history");
    std::fs::write(
        home.path().join(".bashrc"),
        "unset HISTCONTROL HISTIGNORE PROMPT_COMMAND\n\
         HISTFILE=\"$HOME/session-history\"\nHISTSIZE=100\nHISTFILESIZE=100\n\
         set -o history\necho BASH-SESSION-READY\n",
    )
    .unwrap();
    let seams = crate::host_tabs::tab_seams(home.path());
    let h = harness_with_seams(SupervisorTimeouts::default(), seams).await;
    let selection = serde_json::from_str(r#"{"harness":"bash"}"#).unwrap();
    let launch = farhelm_helm::compile_agent_launch(selection).unwrap();
    let (client, cwd) = (&h.client, home.path().to_str().unwrap());
    let creating = client.create_session_with_extras(cwd, launch, None, 80, 24, Default::default());
    let id = creating.await.unwrap().id;
    let (channel, mut seen, mut rx) = client.attach_live(&id, 80, 24).await.unwrap();
    wait_for(&mut rx, &mut seen, "BASH-SESSION-READY", 15).await;
    let command = "echo BASH-ANSWER-$((40+2))";
    let input = format!("{command}\r").into_bytes();
    client.send_keys(channel, input).await;
    wait_for(&mut rx, &mut seen, "BASH-ANSWER-42", 15).await;
    assert!(!history.try_exists().unwrap(), "history is saved on exit");
    client.delete_session(&id).await.unwrap();
    let saved = std::fs::read_to_string(history).expect("Bash saved its history during Delete");
    assert!(saved.lines().any(|line| line == command), "{saved:?}");
}

/// A create starts its agent in a host and records it as a
/// host row, and Stop's sweep ends the agent but never the host.
///
/// Why: the row's kind and its `terminal_address` holding the socket's name are what a
/// restarted supervisor will read the session by (D-14), and a
/// host that Stop's marker sweep could reach would take the final screen
/// with it (D-17). Spec: a create of the fake agent returns; its row is a
/// host row whose `terminal_address` names the one socket in `<state>/hosts`, which the
/// published runtime serves; the host's screen shows the agent's ready marker and the session
/// lists as live. After Stop, the agent's process is gone, the host's
/// process still runs, the runtime reports the child's exit (not the
/// host's end) with the marker still on screen, and the session lists as
/// stopped by the user.
#[farhelm_testtrace::test]
async fn a_create_starts_its_agent_in_a_terminal_host() {
    let h = host_harness().await;
    let (session, _work) = basic_session_mid_launch(&h).await;
    let host = agent_host(&h, &session.id).await;
    wait_for_screen(&host, AGENT_READY_MARKER).await;

    let row = stored_row(&h, &session.id).await.expect("the row exists");
    assert_eq!(row.terminal_kind, TerminalKind::Host);
    assert_eq!(row.outcome, LastOutcome::Running);
    let socket_name = host.socket().file_name().expect("a socket name");
    assert_eq!(OsString::from(&row.terminal_address), socket_name);
    assert_eq!(host_sockets(&h), vec![socket_name.to_os_string()]);
    assert_eq!(
        host.socket(),
        h.state.path().join("hosts").join(socket_name)
    );
    assert!(listed_info(&h, &session.id).await.status.is_live());

    let host_pid = host_process(host.socket()).expect("the host's process serves its socket");
    let child = host.status().child_pid;
    assert!(!process_is_gone(child), "premise: the agent runs");
    h.client.stop_session(&session.id).await.expect("stop");
    wait_until_pid_gone(child, WAIT_SECS).await;
    wait_for_liveness(&host, "the host reporting the agent's exit", |liveness| {
        matches!(liveness, Liveness::Exited { .. })
    })
    .await;
    assert!(
        !process_is_gone(host_pid),
        "Stop's sweep left the host itself running"
    );
    assert!(
        host.screen_tail(4096).contains(AGENT_READY_MARKER),
        "the host keeps the final screen: {:?}",
        host.screen_tail(4096)
    );
    let info = listed_info(&h, &session.id).await;
    assert_eq!(info.annotation.as_deref(), Some("stopped by user"));
    end_runtime(&host, host_pid).await;
}

/// The host's own command line holds only its socket and its environment
/// is empty, while its child, the agent, carries the session's markers and
/// no `TMUX`/`TMUX_PANE`.
///
/// Why: the goal's "the child's environment never travels on the command
/// line" and "markers stay off the host": a host lives for weeks with a
/// command line and environment any same-user process can read, and a host
/// carrying the session's markers would be killed by Stop's sweep. Nothing
/// here needs a user manager, so it runs on every machine. Spec: a created
/// agent's host has the command line `farhelm internal terminal-host
/// --socket <socket>` and an empty environment, and its command line does
/// not hold the session's credential; the host's child has
/// `FARHELM_SESSION_ID` and `FARHELM_AGENT_ID` set to the session and no
/// `TMUX` or `TMUX_PANE`.
#[farhelm_testtrace::test]
async fn the_host_holds_no_credential_or_marker() {
    let h = host_harness().await;
    let (session, _work) = basic_session_mid_launch(&h).await;
    let host = agent_host(&h, &session.id).await;
    wait_for_screen(&host, AGENT_READY_MARKER).await;
    let token = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .expect("open the store")
        .session_token(&session.id)
        .await
        .expect("read the token")
        .expect("the session has a token");

    let host_pid = host_process(host.socket()).expect("the host's process serves its socket");
    assert_eq!(
        cmdline(host_pid),
        vec![
            farhelm_bin().to_string(),
            "internal".to_string(),
            "terminal-host".to_string(),
            "--socket".to_string(),
            host.socket().to_string_lossy().into_owned(),
        ]
    );
    let host_env = environ(host_pid);
    assert!(host_env.is_empty(), "the host's environment: {host_env:?}");
    let raw_cmdline = std::fs::read(format!("/proc/{host_pid}/cmdline")).unwrap();
    assert!(
        !String::from_utf8_lossy(&raw_cmdline).contains(&token),
        "the credential is on the host's command line"
    );

    let child = host.status().child_pid;
    let child_env = environ(child);
    assert_eq!(
        child_env.get("FARHELM_SESSION_ID"),
        Some(&session.id),
        "premise: the child is the agent, which carries the markers"
    );
    assert_eq!(child_env.get("FARHELM_AGENT_ID"), Some(&session.id));
    assert!(!child_env.contains_key("TMUX"), "{child_env:?}");
    assert!(!child_env.contains_key("TMUX_PANE"), "{child_env:?}");
    end_runtime(&host, host_pid).await;
}

/// An address-only shell override would send the managed token to the wrong
/// server. Change the file during startup to distinguish restoring this
/// spawn's pair from reading the next one. Restart must pick up the change,
/// including a tokenless selection and, finally, removal of the endpoint.
#[farhelm_testtrace::test]
async fn claude_endpoint_survives_shell_startup_and_refreshes_on_restart() {
    use farhelm_proto::{LaunchHarness, LaunchSelection, SessionLaunch};
    use farhelm_supervisor::agent_kind::AgentHooks;
    use farhelm_supervisor::recipe_credentials;

    const FIRST: &str = "https://first.example.invalid";
    const SECOND: &str = "https://second.example.invalid";
    const LEGACY: &str = "https://legacy.example.invalid";
    const CLEARED: &str = "https://cleared.example.invalid";
    const TOKEN: &str = "fictional-claude-token";
    const SHELL_URL: &str = "https://shell.example.invalid";
    const SHELL_TOKEN: &str = "fictional-shell-token";
    let owned = farhelm_teststate::tempdir().unwrap();
    let home = owned.path();
    // Run Bash with just this fixture's startup file. The login shell's
    // command still launches the real shim. Keep the stand-in agent at
    // read after its marker so /proc observes the same exec.
    let shell = script(
        &home.join("login-shell"),
        r#"[ "$1 $2 $3" = "-l -i -c" ] || exit 1
exec /bin/bash --noprofile --rcfile "$HOME/startup" -i -c "$4""#,
    );
    let agent = script(
        &home.join("claude"),
        "printf 'CLAUDE-READY-%s\\n' \"$STARTUP\"\nIFS= read -r _",
    );
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            agent_hooks: AgentHooks::None,
            launch_shell: Some(shell.to_string_lossy().into_owned()),
            launch_env: vec![
                ("HOME".into(), home.to_string_lossy().into_owned()),
                ("ANTHROPIC_BASE_URL".into(), "ambient".into()),
                ("ANTHROPIC_AUTH_TOKEN".into(), "ambient".into()),
            ],
            ..host_seams()
        },
    )
    .await;
    let path = recipe_credentials::host_file(h.state.path());
    let snapshot = |url: &str, token: &str| {
        serde_json::to_vec(&recipe_credentials::RecipeCredentials {
            env: [
                ("ANTHROPIC_BASE_URL".into(), url.into()),
                ("ANTHROPIC_AUTH_TOKEN".into(), token.into()),
            ]
            .into(),
            ..Default::default()
        })
        .unwrap()
    };
    std::fs::write(&path, snapshot(FIRST, TOKEN)).unwrap();
    std::fs::write(
        path.with_extension("next"),
        snapshot(SECOND, "farhelm-tokenless"),
    )
    .unwrap();
    // A host can still have the empty token written by an older helm
    // until the next successful delivery. An empty value is present.
    std::fs::write(path.with_extension("legacy"), snapshot(LEGACY, "")).unwrap();
    std::fs::write(path.with_extension("cleared"), snapshot(CLEARED, TOKEN)).unwrap();
    // Only one launch is in flight. Copy its spec before the shim consumes
    // it. Each startup marker also proves which URL arrived before the
    // override and that the corresponding file change succeeded.
    std::fs::write(
        home.join("startup"),
        format!(
            r#"state={state}
/bin/cp "$state"/launch/*.json "$HOME/spec" || exit 1
case "$ANTHROPIC_BASE_URL" in
    '{FIRST}')
        /bin/mv "$state/agent-credentials.next" "$state/agent-credentials" || exit 1
        export STARTUP=first ;;
    '{SECOND}')
        /bin/mv "$state/agent-credentials.legacy" "$state/agent-credentials" || exit 1
        export ANTHROPIC_AUTH_TOKEN='{SHELL_TOKEN}' STARTUP=second ;;
    '{LEGACY}')
        /bin/mv "$state/agent-credentials.cleared" "$state/agent-credentials" || exit 1
        export ANTHROPIC_AUTH_TOKEN='{SHELL_TOKEN}' STARTUP=legacy ;;
    '{CLEARED}')
        /bin/rm "$state/agent-credentials" || exit 1
        unset FARHELM_LAUNCH_CLAUDE_BASE_URL
        export STARTUP=cleared ;;
    ambient)
        export ANTHROPIC_AUTH_TOKEN='{SHELL_TOKEN}' STARTUP=none ;;
    *) exit 1 ;;
esac
export ANTHROPIC_BASE_URL='{SHELL_URL}'
"#,
            state = shell_words::quote(&h.state.path().to_string_lossy()),
        ),
    )
    .unwrap();
    let program = agent.to_string_lossy().into_owned();
    let launch = SessionLaunch::Agent {
        custom_reporting: None,
        selection: LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: None,
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        start: vec![program.clone(), "{farhelm_args}".into()],
        resume: Some(vec![
            program,
            "--resume".into(),
            "{conversation}".into(),
            "{farhelm_args}".into(),
        ]),
    };
    let session = h
        .client
        .create_session_with_extras(
            &home.to_string_lossy(),
            launch,
            None,
            80,
            24,
            Default::default(),
        )
        .await
        .unwrap();
    h.sup
        .record_conversation_for_test(&session.id, RESUMABLE_TEST_CONVERSATION)
        .await;
    for (startup, url, token) in [
        ("first", FIRST, Some(TOKEN)),
        ("second", SECOND, Some("farhelm-tokenless")),
        ("legacy", LEGACY, Some("")),
        // Clearing the private URL must neither prevent launch nor
        // forward the remaining token to the shell's URL.
        ("cleared", SHELL_URL, None),
        ("none", SHELL_URL, Some(SHELL_TOKEN)),
    ] {
        if startup != "first" {
            h.client.restart_session(&session.id, true).await.unwrap();
        }
        let host = agent_host(&h, &session.id).await;
        // The previous launch's marker can still be in the scrollback.
        wait_for_screen(&host, &format!("CLAUDE-READY-{startup}")).await;
        if startup == "cleared" {
            let screen = host.screen_tail(4096);
            assert!(screen.contains("Farhelm couldn't apply the selected Claude Code endpoint"));
            assert!(!screen.contains(TOKEN));
        }
        let child = host.status().child_pid;
        let env = environ(child);
        assert_eq!(env.get("ANTHROPIC_BASE_URL").map(String::as_str), Some(url));
        assert!(env.get("ANTHROPIC_AUTH_TOKEN").map(String::as_str) == token);
        assert!(
            !env.keys()
                .any(|key| key.starts_with("FARHELM_LAUNCH_CLAUDE_"))
        );
        let pid = host_process(host.socket()).unwrap();
        assert!(environ(pid).is_empty());
        assert!(
            !cmdline(pid)
                .iter()
                .chain(&cmdline(child))
                .any(|arg| arg.contains(TOKEN))
        );
        assert!(
            !std::fs::read_to_string(home.join("spec"))
                .unwrap()
                .contains(TOKEN)
        );
        if startup == "none" {
            end_runtime(&host, pid).await;
        }
    }
}

/// A named Codex session recomposes its endpoint when it resumes the same thread. The real host passes the bearer
/// through its child's environment without putting it in executable arguments, the shim's on-disk launch spec or the
/// per-launch profile that carries the provider (R-T7RS3), and the user's own `config.toml` beside that profile stays
/// byte-for-byte untouched.
#[farhelm_testtrace::test]
async fn codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer() {
    use farhelm_proto::{LaunchHarness, LaunchSelection, SessionLaunch};
    use farhelm_supervisor::agent_kind::AgentHooks;
    use farhelm_supervisor::launch::LaunchSpec;
    use farhelm_supervisor::recipe_credentials::{self, CODEX_ENDPOINT_TOKEN_ENV, CodexEndpoint};

    const STARTED: &str = "CODEX-RECIPE-STARTED";
    const RESUMED: &str = "CODEX-RECIPE-RESUMED";
    const FIRST: &str = "fictional-codex-bearer-first";
    const SECOND: &str = "fictional-codex-bearer-second";
    const THREAD: &str = "codex-fixture-thread";
    const RUNTIME: &str = "codex-fixture-runtime";
    let owned = farhelm_teststate::tempdir().unwrap();
    let spec_directory = owned.path().join("launch-directory");
    let spec_witness = owned.path().join("observed-launch-spec");
    let argv_witness = owned.path().join("observed-agent-argv");
    // Only one launch is active at a time. Copy its spec before the real shim consumes it, then run the real shim.
    let shell = script(
        &owned.path().join("login-shell"),
        &format!(
            "IFS= read -r launch_dir < {} || exit 1\n\
             set -- \"$@\" \"$launch_dir\"/*.json\n\
             [ \"$#\" = 5 ] && /bin/cp -- \"$5\" {} || exit 1\n\
             exec /bin/sh \"$1\" \"$2\" \"$3\" \"$4\"",
            shell_words::quote(&spec_directory.to_string_lossy()),
            shell_words::quote(&spec_witness.to_string_lossy()),
        ),
    );
    // Restart replays old terminal history. Only the new agent can emit the resume witness after writing its argv.
    // The endpoint gives every launch a profile, so the shim first runs this program as Codex's home probe
    // (`app-server --listen stdio://`, R-T7RS3). It answers that the way Codex does, with the home it was given, before
    // touching the argv witness, so the probe neither overwrites the witness nor sleeps out the probe's deadline.
    let agent = script(
        &owned.path().join("codex"),
        &format!(
            "if [ \"$1\" = app-server ]; then\n\
             IFS= read -r _\n\
             printf '{{\"id\":0,\"result\":{{\"codexHome\":\"%s\"}}}}\\n' \"$CODEX_HOME\"\n\
             exit 0\n\
             fi\n\
             printf '%s\\0' \"$@\" > {}\n\
             if [ \"$1\" = resume ]; then printf '%s\\n' '{RESUMED}'; else printf '%s\\n' '{STARTED}'; fi\n\
             IFS= read -r _",
            shell_words::quote(&argv_witness.to_string_lossy()),
        ),
    );
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            agent_hooks: AgentHooks::None,
            launch_shell: Some(shell.to_string_lossy().into_owned()),
            launch_env: vec![
                ("HOME".into(), owned.path().to_string_lossy().into_owned()),
                (
                    "CODEX_HOME".into(),
                    owned.path().join(".codex").to_string_lossy().into_owned(),
                ),
            ],
            ..host_seams()
        },
    )
    .await;
    std::fs::write(
        &spec_directory,
        format!("{}\n", h.state.path().join("launch").display()),
    )
    .unwrap();
    let config = owned.path().join(".codex/config.toml");
    let user_config = b"# User settings\nmodel = 'my-model'\n";
    std::fs::create_dir(config.parent().unwrap()).unwrap();
    std::fs::write(&config, user_config).unwrap();
    let path = recipe_credentials::host_file(h.state.path());
    let publish = |base_url: &str, token: &str| {
        let staged = path.with_extension("staged");
        std::fs::write(
            &staged,
            serde_json::to_vec(&recipe_credentials::RecipeCredentials {
                env: [(CODEX_ENDPOINT_TOKEN_ENV.into(), token.into())].into(),
                codex_endpoint: Some(CodexEndpoint {
                    base_url: base_url.into(),
                    has_token: true,
                }),
            })
            .unwrap(),
        )
        .unwrap();
        std::fs::rename(staged, &path).unwrap();
    };
    let check = |host: &HostTerminal,
                 base_url: &str,
                 token: &str,
                 resume: &[&str],
                 session_id: &str,
                 generation: i64| {
        let spec_bytes = std::fs::read(&spec_witness).unwrap();
        let spec: LaunchSpec =
            serde_json::from_slice(&spec_bytes).expect("parse the actual launch spec");
        assert_eq!(spec.argv[0], agent.to_string_lossy());
        assert_eq!(&spec.argv[1..1 + resume.len()], resume);
        let profile_name = format!("farhelm-{}-{generation}", session_id);
        assert_eq!(
            spec.argv[1 + resume.len()..],
            ["--no-daemon", "--profile", profile_name.as_str()]
        );
        let profile =
            std::fs::read_to_string(config.with_file_name(format!("{profile_name}.config.toml")))
                .expect("the shim wrote the launch's profile beside the user's config");
        assert!(
            profile.contains("model_provider = \"farhelm\""),
            "{profile}"
        );
        assert!(profile.contains(base_url), "expected endpoint in {profile}");
        assert!(profile.contains(&format!("env_key = \"{CODEX_ENDPOINT_TOKEN_ENV}\"")));
        let argv = std::fs::read_to_string(&argv_witness).unwrap();
        assert_eq!(
            argv.trim_end_matches('\0').split('\0').collect::<Vec<_>>(),
            spec.argv[1..],
            "the actual agent receives the spec's provider argv"
        );
        let json = String::from_utf8(spec_bytes).unwrap();
        for secret in [FIRST, SECOND] {
            assert!(
                !json.contains(secret),
                "the bearer leaked into the launch spec"
            );
            assert!(
                !profile.contains(secret),
                "the bearer leaked into the profile"
            );
            assert!(
                !argv.contains(secret),
                "the bearer leaked into the agent argv"
            );
        }
        assert_eq!(
            environ(host.status().child_pid)
                .get(CODEX_ENDPOINT_TOKEN_ENV)
                .map(String::as_str),
            Some(token)
        );
        let host_pid = host_process(host.socket()).expect("the terminal host is live");
        assert!(!environ(host_pid).contains_key(CODEX_ENDPOINT_TOKEN_ENV));
        assert_eq!(std::fs::read(&config).unwrap(), user_config);
    };

    let first_url = "https://first.example.invalid/v1";
    let second_url = "https://second.example.invalid/v1";
    publish(first_url, FIRST);
    let program = agent.to_string_lossy().into_owned();
    let launch = SessionLaunch::Agent {
        custom_reporting: None,
        selection: LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: None,
            effort: None,
            permissions: None,
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        start: vec![program.clone(), "{farhelm_args}".into()],
        resume: Some(vec![
            program,
            "resume".into(),
            "{conversation}".into(),
            "{farhelm_args}".into(),
        ]),
    };
    let session = h
        .client
        .create_session_with_extras(
            &owned.path().to_string_lossy(),
            launch,
            None,
            80,
            24,
            Default::default(),
        )
        .await
        .expect("create Codex session");
    let original = agent_host(&h, &session.id).await;
    // The agent's line on the screen also shows its home probe answered: a probe without an answer refuses the launch
    // before the agent starts.
    wait_for_screen(&original, STARTED).await;
    check(&original, first_url, FIRST, &[], &session.id, 0);

    // Supply the accepted conversation binding directly. Identity admission has separate tests; Restart still checks
    // the exact transcript before using its persistent ID.
    let transcript = owned.path().join("codex-thread.jsonl");
    let root = serde_json::json!({
        "timestamp": "2026-09-19T12:00:05Z",
        "type": "session_meta",
        "payload": { "source": "cli", "id": THREAD, "session_id": RUNTIME, "cwd": owned.path() }
    });
    std::fs::write(&transcript, format!("{root}\n")).unwrap();
    let locator = serde_json::json!({
        "version": 1, "runtime_session_id": RUNTIME, "session_file": transcript,
        "thread_id": THREAD, "resumable": true
    });
    h.sup
        .record_conversation_for_test(&session.id, &format!("codex:{locator}"))
        .await;
    publish(second_url, SECOND);
    check(&original, first_url, FIRST, &[], &session.id, 0);
    h.client
        .restart_session(&session.id, true)
        .await
        .expect("resume the same Codex thread");
    let restarted = agent_host(&h, &session.id).await;
    assert_ne!(restarted.socket(), original.socket());
    wait_for_screen(&restarted, RESUMED).await;
    check(
        &restarted,
        second_url,
        SECOND,
        &["resume", THREAD],
        &session.id,
        1,
    );
    assert!(
        !config
            .with_file_name(format!("farhelm-{}-0.config.toml", session.id))
            .exists(),
        "the Restart unlinks the profile of the launch it replaced"
    );
    let pid = host_process(restarted.socket()).unwrap();
    end_runtime(&restarted, pid).await;
}

/// Managed GitHub and recipe values must reach every later spawn,
/// including Restart, without becoming durable launch input or host argv.
/// The GitHub witness also covers the login shell. Existing agents keep
/// their environment and removing a file restores the ordinary values.
/// The agent and the tab also ask Git for its github.com login, which must be
/// the token of their own launch through settings that do not hold it (R-AJ5AV).
/// Invalid credentials refuse a spawn without leaving a host or launch record.
#[farhelm_testtrace::test]
async fn managed_github_token_is_fresh_for_agents_tabs_and_restart() {
    const FIRST: &str = "fictional-managed-github-first";
    const SECOND: &str = "fictional-managed-github-second";
    const AMBIENT: &str = "fictional-unmanaged-github";
    const RECIPE_FIRST: &str = "fictional-first-recipe-token";
    const RECIPE_SECOND: &str = "fictional-second-recipe-token";
    const RECIPE_AMBIENT: &str = "fictional-unmanaged-recipe-token";
    const RECIPE_KEY: &str = "ANTHROPIC_AUTH_TOKEN";
    const GIT_SETTINGS: &str = farhelm_supervisor::github_token::GIT_CONFIG_PARAMETERS;
    let owned = farhelm_teststate::tempdir().unwrap();
    let shell_witness = owned.path().join("shell-token");
    let agent_witness = owned.path().join("agent-token");
    let agent_login = owned.path().join("agent-login");
    // Writes the password Git finds for github.com to the file it is given.
    // Renamed into place, so a reader never sees it half written.
    let login = script(
        &owned.path().join("github-login"),
        "printf 'protocol=https\\nhost=github.com\\n\\n' \
         | GIT_CONFIG_NOSYSTEM=1 GIT_TERMINAL_PROMPT=0 git credential fill \
         | grep '^password=' > \"$1.part\"\nmv \"$1.part\" \"$1\"",
    );
    let login = shell_words::quote(&login.to_string_lossy()).into_owned();
    let shell = script(
        &owned.path().join("login-shell"),
        &format!(
            "printf '%s\\n' \"$GH_TOKEN\" >> {}\nexec /bin/sh \"$@\"",
            shell_words::quote(&shell_witness.to_string_lossy()),
        ),
    );
    let agent = script(
        &owned.path().join("agent"),
        &format!(
            "printf '%s\\n' \"$GH_TOKEN\" >> {}\n{login} {}\nprintf 'GITHUB-AGENT-READY\\n'\nIFS= read -r _",
            shell_words::quote(&agent_witness.to_string_lossy()),
            shell_words::quote(&agent_login.to_string_lossy()),
        ),
    );
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_shell: Some(shell.to_string_lossy().into_owned()),
            launch_env: vec![
                ("HOME".into(), owned.path().to_string_lossy().into_owned()),
                ("GH_TOKEN".into(), AMBIENT.into()),
                // A test run started from a Farhelm session can inherit these
                // settings, which would then arrive without this supervisor.
                (GIT_SETTINGS.into(), String::new()),
                (RECIPE_KEY.into(), RECIPE_AMBIENT.into()),
            ],
            ..host_seams()
        },
    )
    .await;
    let token_path = farhelm_supervisor::github_token::host_file(h.state.path());
    let recipe_path = farhelm_supervisor::recipe_credentials::host_file(h.state.path());
    let write_recipe = |token: &str| {
        // Match the uploader's atomic replacement so active terminals
        // cannot see data in the process of being written.
        let staged = recipe_path.with_extension("staged");
        std::fs::write(
            &staged,
            serde_json::to_vec(&farhelm_supervisor::recipe_credentials::RecipeCredentials {
                env: [(RECIPE_KEY.into(), token.into())].into(),
                ..farhelm_supervisor::recipe_credentials::RecipeCredentials::default()
            })
            .unwrap(),
        )
        .unwrap();
        std::fs::rename(staged, &recipe_path).unwrap();
    };
    let check_recipe = |host: &HostTerminal, expected: &str| {
        assert_eq!(
            environ(host.status().child_pid)
                .get(RECIPE_KEY)
                .map(String::as_str),
            Some(expected)
        );
    };
    // Git's settings are the same for every token and never contain one.
    let check_git = |host: &HostTerminal| {
        let settings = environ(host.status().child_pid)
            .remove(GIT_SETTINGS)
            .expect("the child has Git settings");
        assert!(settings.contains("credential.https://github.com.helper="));
        assert!(!settings.contains(FIRST) && !settings.contains(SECOND));
    };
    write_recipe(RECIPE_FIRST);
    std::fs::write(&token_path, format!(" {FIRST}\n")).unwrap();
    let session = create_resumable_session_on(
        &h.client,
        &h.sup,
        &owned.path().to_string_lossy(),
        &shell_words::quote(&agent.to_string_lossy()),
        80,
        24,
    )
    .await;
    let original = agent_host(&h, &session.id).await;
    wait_for_screen(&original, "GITHUB-AGENT-READY").await;
    check_recipe(&original, RECIPE_FIRST);
    assert_eq!(
        wait_for_file(&agent_witness, WAIT_SECS).await,
        format!("{FIRST}\n").as_bytes()
    );
    assert_eq!(
        std::fs::read_to_string(&shell_witness).unwrap(),
        format!("{FIRST}\n")
    );
    assert_eq!(
        environ(original.status().child_pid)
            .get("GH_TOKEN")
            .map(String::as_str),
        Some(FIRST)
    );
    check_git(&original);
    assert_eq!(
        std::fs::read_to_string(&agent_login).unwrap(),
        format!("password={FIRST}\n")
    );
    let original_pid = host_process(original.socket()).unwrap();
    assert!(environ(original_pid).is_empty());
    assert_eq!(
        cmdline(original_pid).len(),
        5,
        "only the host command and its socket"
    );

    let replacement = owned.path().join("replacement");
    std::fs::write(&replacement, SECOND).unwrap();
    std::fs::rename(&replacement, &token_path).unwrap();
    write_recipe(RECIPE_SECOND);
    let tab = h.client.open_tab(&session.id).await.unwrap();
    let tab_host = h.sup.tab_host_for_test(&session.id, &tab.id).await.unwrap();
    wait_for_liveness(&tab_host, "the GitHub tab's live shell", |liveness| {
        matches!(liveness, Liveness::Running { child: Some(_) })
    })
    .await;
    crate::host_restarts::type_line(&tab_host, "printf 'GITHUB-TAB-%s\\n' READY").await;
    wait_for_screen(&tab_host, "GITHUB-TAB-READY").await;
    check_recipe(&tab_host, RECIPE_SECOND);
    check_git(&tab_host);
    let tab_login = owned.path().join("tab-login");
    crate::host_restarts::type_line(
        &tab_host,
        &format!(
            "{login} {}",
            shell_words::quote(&tab_login.to_string_lossy())
        ),
    )
    .await;
    assert_eq!(
        wait_for_file(&tab_login, WAIT_SECS).await,
        format!("password={SECOND}\n").as_bytes()
    );
    check_recipe(&original, RECIPE_FIRST);
    assert_eq!(
        environ(tab_host.status().child_pid)
            .get("GH_TOKEN")
            .map(String::as_str),
        Some(SECOND)
    );
    assert_eq!(
        environ(original.status().child_pid)
            .get("GH_TOKEN")
            .map(String::as_str),
        Some(FIRST)
    );
    assert_eq!(
        std::fs::read_to_string(&shell_witness).unwrap(),
        format!("{FIRST}\n{SECOND}\n")
    );
    h.client.restart_session(&session.id, true).await.unwrap();
    let restarted = agent_host(&h, &session.id).await;
    assert_ne!(restarted.socket(), original.socket());
    wait_for_screen(&restarted, "GITHUB-AGENT-READY").await;
    check_recipe(&restarted, RECIPE_SECOND);
    check_git(&restarted);
    assert_eq!(
        std::fs::read_to_string(&agent_login).unwrap(),
        format!("password={SECOND}\n")
    );
    assert_eq!(
        std::fs::read_to_string(&agent_witness).unwrap(),
        format!("{FIRST}\n{SECOND}\n")
    );
    assert_eq!(
        environ(restarted.status().child_pid)
            .get("GH_TOKEN")
            .map(String::as_str),
        Some(SECOND)
    );

    std::fs::remove_file(&token_path).unwrap();
    std::fs::remove_file(&recipe_path).unwrap();
    let unmanaged = h.client.open_tab(&session.id).await.unwrap();
    let unmanaged_host = h
        .sup
        .tab_host_for_test(&session.id, &unmanaged.id)
        .await
        .unwrap();
    check_recipe(&unmanaged_host, RECIPE_AMBIENT);
    assert_eq!(
        environ(unmanaged_host.status().child_pid)
            .get("GH_TOKEN")
            .map(String::as_str),
        Some(AMBIENT)
    );
    assert_eq!(
        environ(unmanaged_host.status().child_pid)
            .get(GIT_SETTINGS)
            .map(String::as_str),
        Some(""),
        "without a token file Farhelm adds no Git settings of its own"
    );
    let before = host_sockets(&h);
    let records = std::fs::read_dir(h.state.path().join("launch"))
        .unwrap()
        .count();
    for (path, bytes, reason, marker) in [
        (
            &token_path,
            format!("{SECOND}\0bad"),
            "GitHub token file contains NUL",
            SECOND,
        ),
        (
            &recipe_path,
            format!(r#"{{"env":{{"{RECIPE_KEY}":"{RECIPE_SECOND}"}}"#),
            "recipe credentials file is invalid",
            RECIPE_SECOND,
        ),
    ] {
        // The healthy file is absent so only the file under test can
        // explain the refusal. Neither attempt may leave launch evidence.
        std::fs::write(path, bytes).unwrap();
        let tab = h.client.open_tab(&session.id).await.unwrap_err();
        assert!(tab.to_string().contains(reason), "{tab}");
        assert!(!tab.to_string().contains(marker));
        assert_eq!(host_sockets(&h), before, "no tab host started");
        assert_eq!(
            std::fs::read_dir(h.state.path().join("launch"))
                .unwrap()
                .count(),
            records
        );
        let create = h
            .client
            .create_session(
                &owned.path().to_string_lossy(),
                "/bin/sleep 600",
                None,
                80,
                24,
            )
            .await
            .unwrap_err();
        assert!(create.to_string().contains(reason), "{create}");
        assert!(!create.to_string().contains(marker));
        assert_eq!(host_sockets(&h), before, "no agent host started");
        assert_eq!(
            std::fs::read_dir(h.state.path().join("launch"))
                .unwrap()
                .count(),
            records
        );
        std::fs::remove_file(path).unwrap();
    }
    let stored = stored_row(&h, &session.id).await.unwrap();
    let persisted = serde_json::to_string(&stored.launch).unwrap();
    // The Git settings hold no secret, but a launch that persisted them would
    // keep applying them after the token is gone.
    for marker in [FIRST, SECOND, RECIPE_FIRST, RECIPE_SECOND, GIT_SETTINGS] {
        assert!(
            !persisted.contains(marker),
            "the launch must not persist {marker}"
        );
        for entry in std::fs::read_dir(h.state.path().join("launch")).unwrap() {
            assert!(
                !std::fs::read(entry.unwrap().path())
                    .unwrap()
                    .windows(marker.len())
                    .any(|part| part == marker.as_bytes())
            );
        }
        for host in [&restarted, &tab_host, &unmanaged_host] {
            let pid =
                host_process(host.socket()).expect("each owned host is alive before inspection");
            assert!(environ(pid).is_empty());
            assert!(!cmdline(pid).join(" ").contains(marker));
            assert!(!cmdline(host.status().child_pid).join(" ").contains(marker));
        }
    }
    h.client.delete_session(&session.id).await.unwrap();
}

/// The agent in a host runs in its launch's scope, and the host in none.
///
/// Why: the scope wrapper must stay around the agent (Stop and Delete kill
/// the scope), and a host must get no scope of its own: it lives in the
/// supervisor's control group, so that Stop's kill of the scope leaves the
/// host and its final screen. Spec: with the real user manager (else `SKIPPED`), a
/// created agent's process is in the launch's scope unit and its host is
/// not; Stop ends the agent and leaves the host running.
#[farhelm_testtrace::test]
async fn the_agent_in_a_host_keeps_its_launch_scope() {
    let Some(scopes) = probed_scope_manager("the_agent_in_a_host_keeps_its_launch_scope").await
    else {
        return;
    };
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            scopes,
            ..host_seams()
        },
    )
    .await;
    let (session, _work) = basic_session_mid_launch(&h).await;
    let host = agent_host(&h, &session.id).await;
    wait_for_screen(&host, AGENT_READY_MARKER).await;
    let host_pid = host_process(host.socket()).expect("the host's process serves its socket");
    let child = host.status().child_pid;
    let unit = farhelm_supervisor::scope::unit_name(&session.id, 0).expect("a scope unit name");
    let in_unit = |pid: u32| {
        std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
            .expect("read the cgroup")
            .lines()
            .any(|line| line.trim_end_matches('/').ends_with(&format!("/{unit}")))
    };
    assert!(in_unit(child), "the agent runs in its launch scope {unit}");
    assert!(!in_unit(host_pid), "the host is outside the launch scope");
    h.client.stop_session(&session.id).await.expect("stop");
    wait_until_pid_gone(child, WAIT_SECS).await;
    assert!(!process_is_gone(host_pid), "the stop left the host running");
    end_runtime(&host, host_pid).await;
}

/// The agent's login shell starts in Farhelm's own terminal: the
/// supervisor's environment with `TERM_PROGRAM=farhelm` and Farhelm's
/// version, and no `TMUX` at any point, so a startup file's tmux autostart
/// runs as it would in any terminal outside tmux.
///
/// Why: a terminal must not claim to be tmux (no `TERM_PROGRAM=tmux`, no
/// tmux version, no stand-in `TMUX`), since agents adapt to what these
/// variables say, and R-06JRG's "as if the user had SSHed in" contract
/// needs the supervisor's own environment to reach the login shell. The
/// autostart is the accepted cost of not faking `TMUX` (R-YSYHS). Spec: a
/// supervisor runs a command through a login shell stand-in that records
/// its environment and then runs Bash with a fixture home whose
/// `.bash_profile` records `TMUX` and marks an autostart when `TMUX` is
/// unset. Every recording is written to a temporary name and renamed into
/// place, so it is read only once whole. The login shell gets
/// `TERM=xterm-256color`, `COLORTERM=truecolor`, `TERM_PROGRAM=farhelm`,
/// `TERM_PROGRAM_VERSION` equal to this build's version, `PATH` equal to
/// the supervisor's (this test process's), `HOME` from the launch
/// environment, a `SHELL` that is not the stand-in, and neither `TMUX` nor
/// `TMUX_PANE`; the profile saw `TMUX` unset and marked the autostart; the
/// agent's own environment has `TERM_PROGRAM=farhelm` and neither `TMUX`
/// nor `TMUX_PANE`.
#[farhelm_testtrace::test]
async fn the_login_shell_starts_in_farhelms_terminal_with_no_tmux() {
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let home = fixture.path().join("home");
    std::fs::create_dir(&home).unwrap();
    std::fs::write(
        home.join(".bash_profile"),
        "printf '%s' \"${TMUX-}\" > \"$HOME/tmux-during-startup\"\n\
         if [ -z \"$TMUX\" ]; then\n  : > \"$HOME/tmux-autostarted\"\nfi\n",
    )
    .unwrap();
    let work = farhelm_teststate::tempdir().expect("workdir");
    let bash = ["/bin/bash", "/usr/bin/bash"]
        .into_iter()
        .find(|path| Path::new(path).is_file())
        .expect("premise: Bash is installed");
    let dump = fixture.path().join("shell.env");
    let shell = script(
        &fixture.path().join("login-shell"),
        &format!(
            "/usr/bin/env -0 > {partial} && /bin/mv {partial} {dump} || exit 1\nexec {bash} \"$@\"",
            partial = shell_words::quote(&format!("{}.partial", dump.to_string_lossy())),
            dump = shell_words::quote(&dump.to_string_lossy()),
        ),
    );
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_shell: Some(shell.to_string_lossy().into_owned()),
            launch_env: vec![("HOME".into(), home.to_string_lossy().into_owned())],
            ..host_seams()
        },
    )
    .await;
    let agent_dump = work.path().join("agent.env");
    h.client
        .create_session(
            &work.path().to_string_lossy(),
            &format!(
                "env -0 > {partial} && mv {partial} {dump} && exec sleep 600",
                partial = shell_words::quote(&format!("{}.partial", agent_dump.to_string_lossy())),
                dump = shell_words::quote(&agent_dump.to_string_lossy())
            ),
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let shell_env = parse_env(&wait_for_file(&dump, WAIT_SECS).await);
    let agent_env = parse_env(&wait_for_file(&agent_dump, WAIT_SECS).await);

    let get = |name: &str| shell_env.get(name).map(String::as_str);
    assert_eq!(get("TERM"), Some("xterm-256color"));
    assert_eq!(get("COLORTERM"), Some("truecolor"));
    assert_eq!(get("TERM_PROGRAM"), Some("farhelm"));
    assert_eq!(
        get("TERM_PROGRAM_VERSION"),
        Some(farhelm_proto::BUILD_VERSION)
    );
    assert_eq!(
        get("PATH"),
        std::env::var("PATH").ok().as_deref(),
        "the supervisor's PATH reaches the login shell"
    );
    assert_eq!(get("HOME"), Some(home.to_str().unwrap()));
    assert!(
        get("SHELL").is_some_and(|value| Some(value) != shell.to_str()),
        "SHELL is missing or names the stand-in: {:?}",
        get("SHELL")
    );
    for name in ["TMUX", "TMUX_PANE"] {
        assert!(
            !shell_env.contains_key(name),
            "the login shell got {name}: {shell_env:?}"
        );
        assert!(
            !agent_env.contains_key(name),
            "the agent got {name}: {agent_env:?}"
        );
    }
    assert_eq!(
        agent_env.get("TERM_PROGRAM").map(String::as_str),
        Some("farhelm")
    );
    let during_startup =
        std::fs::read_to_string(home.join("tmux-during-startup")).expect("the profile ran");
    assert_eq!(during_startup, "", "startup files saw a TMUX");
    assert!(
        home.join("tmux-autostarted").exists(),
        "a startup file's tmux autostart did not run"
    );

    // A host is ended through its runtime before the harness goes, so that
    // the runtime does not fight the state directory's cleanup for the
    // host's connection.
    let session = &h.client.list_sessions().await.expect("list").sessions[0];
    let host = agent_host(&h, &session.id).await;
    let pid = host_process(host.socket()).expect("the host's process serves its socket");
    end_runtime(&host, pid).await;
}

/// A wrapper launch's wrapper runs inside the host, around the agent, as it
/// does in any terminal.
///
/// Why: a wrapper prefix is raw shell the launch evaluates before the
/// agent; a host launch that composed the command differently would run
/// the agent without its wrapper. Spec: an agent launch of a fake Claude
/// with a wrapper prefix (a resident `sh -c` script that records that it
/// ran and then runs the agent) starts in a host; the wrapper's record
/// appears and the agent's ready marker is on the host's screen.
#[farhelm_testtrace::test]
async fn a_wrapper_launch_runs_its_wrapper_in_the_host() {
    let fixture = crate::structured_launches::fake_harness();
    let shell = fixture.bash_shell().to_string_lossy().into_owned();
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_env: vec![(
                "HOME".to_string(),
                fixture
                    .login_home_with_fake_path()
                    .to_string_lossy()
                    .into_owned(),
            )],
            launch_shell: Some(shell),
            ..host_seams()
        },
    )
    .await;
    let selection = farhelm_proto::LaunchSelection {
        custom_agent: None,
        guarded_reviewer: None,
        permission_flags: None,
        harness: farhelm_proto::LaunchHarness::Claude,
        model: None,
        effort: None,
        permissions: Some(farhelm_proto::LaunchPermission::Guarded),
        wrapper_prefix: Some(vec![
            "sh".to_string(),
            "-c".to_string(),
            farhelm_proto::text::shell_quote(
                r#"printf 'wrapped\n' > wrapper-ran || exit 1; "$@"; exit $?"#,
            ),
            "wrapper".to_string(),
        ]),
        container: None,
        workspace_trust: None,
    };
    let launch = farhelm_helm::compile_agent_launch(selection).expect("compile the launch");
    let session = h
        .client
        .create_session_with_extras(
            &fixture.work().to_string_lossy(),
            launch,
            None,
            200,
            40,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect("create a wrapper session");
    let host = agent_host(&h, &session.id).await;
    wait_for_screen(&host, AGENT_READY_MARKER).await;
    assert_eq!(
        wait_for_file(&fixture.work().join("wrapper-ran"), WAIT_SECS).await,
        b"wrapped\n"
    );
    let host_pid = host_process(host.socket()).expect("the host's process serves its socket");
    end_runtime(&host, host_pid).await;
}

// ---- Launch identity -------------------------------------------------------------

/// A command that records each start of the agent in `runs` and then
/// waits: a way to count how many agents a create started.
pub(crate) fn counted_agent(runs: &Path) -> String {
    format!(
        "printf 'run\\n' >> {} && exec sleep 600",
        shell_words::quote(&runs.to_string_lossy())
    )
}

/// A keyed create interrupted after its host started and before the launch
/// was confirmed is retried without starting a second agent.
///
/// Why: the inventory's top risk 4. The interrupted attempt's row records
/// no socket, so a retry that could not find the host by its tag would
/// read the launch as never started and relaunch beside a running agent,
/// the duplicate R-VQ08N forbids. Spec: with the create-lifecycle seam
/// failing the first attempt at `DuringLaunch` (after the host started),
/// the create fails; the row is a launching host row with no `terminal_address`, one
/// host runs and its agent has started once. A retry with the same key
/// returns the same session; the reservation is settled as created; still
/// one host socket and one host process, the same one, and the agent has
/// still started once.
#[farhelm_testtrace::test]
async fn an_interrupted_create_is_retried_without_a_second_agent() {
    let interrupted = Arc::new(AtomicBool::new(false));
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            faults: FaultHooks {
                create_crash: Some({
                    let interrupted = Arc::clone(&interrupted);
                    Arc::new(move |stage| {
                        if stage == CreateStage::DuringLaunch
                            && !interrupted.swap(true, Ordering::SeqCst)
                        {
                            anyhow::bail!("interrupted before the launch was confirmed");
                        }
                        Ok(())
                    })
                }),
                ..FaultHooks::default()
            },
            ..host_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let runs = work.path().join("runs");
    let command = counted_agent(&runs);
    let create = || {
        h.client.create_session_with_key(
            work.path().to_str().unwrap(),
            &command,
            None,
            80,
            24,
            Some("host-intent".to_string()),
        )
    };
    create()
        .await
        .expect_err("the interrupted attempt fails the create");
    assert!(
        interrupted.load(Ordering::SeqCst),
        "premise: the seam fired"
    );
    let rows = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .load_all()
        .await
        .unwrap();
    let [row] = rows.as_slice() else {
        panic!("one launching row: {rows:?}");
    };
    assert_eq!(row.outcome, LastOutcome::Launching);
    assert_eq!(row.terminal_kind, TerminalKind::Host);
    assert!(
        row.terminal_address.is_empty(),
        "nothing confirmed the launch"
    );
    assert_eq!(wait_for_file(&runs, WAIT_SECS).await, b"run\n");
    let sockets = host_sockets(&h);
    let hosts = host_processes(&h);
    assert_eq!(
        (sockets.len(), hosts.len()),
        (1, 1),
        "premise: one host runs"
    );

    let retried = create().await.expect("the retry answers");
    assert_eq!(retried.id, row.id, "the retry is the same session");
    let reservation = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .reservation("host-intent")
        .await
        .unwrap()
        .expect("the reservation");
    assert_eq!(reservation.outcome, ReservationOutcome::Created);
    assert_eq!(host_sockets(&h), sockets, "no second host was started");
    assert_eq!(host_processes(&h), hosts, "the first host still runs");
    assert_eq!(
        std::fs::read(&runs).unwrap(),
        b"run\n",
        "the agent started once"
    );
    end_host_at(&h.state.path().join("hosts").join(&sockets[0])).await;
}

/// A create that loses to Delete between its host's start and its
/// confirmation ends the host as well as the agent.
///
/// Why: once Delete has removed the row, nothing would ever find the host
/// again; a create that only swept the agent's processes would leave a host
/// (and the final screen of an agent nobody can list) running for good.
/// Spec: with the create-lifecycle seam deleting the session's row at
/// `DuringLaunch`, once the agent has started, the create fails as a
/// conflict that says the session was deleted while it was being created;
/// afterwards the agent's process is gone, no host process runs in the
/// state directory, no host socket is left, and no row exists.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn a_create_that_loses_to_delete_ends_its_host() {
    let work = farhelm_teststate::tempdir().expect("workdir");
    let pid_file = work.path().join("agent.pid");
    let deleted = Arc::new(AtomicBool::new(false));
    let state = farhelm_teststate::tempdir().expect("state");
    let db = state.path().join("supervisor.db");
    let seam: CreateCrashSeam = {
        let deleted = Arc::clone(&deleted);
        let pid_file = pid_file.clone();
        Arc::new(move |stage| {
            if stage != CreateStage::DuringLaunch || deleted.load(Ordering::SeqCst) {
                return Ok(());
            }
            let db = db.clone();
            let pid_file = pid_file.clone();
            tokio::task::block_in_place(move || {
                tokio::runtime::Handle::current().block_on(async move {
                    // The agent has started, so the sweep has a tree to end.
                    wait_for_pid_file(&pid_file, WAIT_SECS).await;
                    let store = SessionStore::open(&db, false).await?;
                    for row in store.load_all().await? {
                        store.delete_session_settling_reservations(&row.id).await?;
                    }
                    anyhow::Ok(())
                })
            })?;
            deleted.store(true, Ordering::SeqCst);
            Ok(())
        })
    };
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            faults: FaultHooks {
                create_crash: Some(seam),
                ..FaultHooks::default()
            },
            ..host_seams()
        },
    )
    .await
    .expect("supervisor");
    let client = connect_client(&sup).await;
    let error = client
        .create_session(
            work.path().to_str().unwrap(),
            &format!(
                "echo $$ > {} && exec sleep 600",
                shell_words::quote(&pid_file.to_string_lossy())
            ),
            None,
            80,
            24,
        )
        .await
        .expect_err("a create whose session was deleted mid-launch fails");
    assert!(
        deleted.load(Ordering::SeqCst),
        "premise: the delete happened"
    );
    assert!(
        format!("{error:#}").contains("deleted while it was being created"),
        "{error:#}"
    );
    let agent = wait_for_pid_file(&pid_file, WAIT_SECS).await;
    wait_until_pid_gone(agent, WAIT_SECS).await;
    let hosts_dir = state.path().join("hosts");
    let left: Vec<_> = std::fs::read_dir(&hosts_dir)
        .map(|entries| entries.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    assert!(left.is_empty(), "host sockets left: {left:?}");
    assert!(
        SessionStore::open(&state.path().join("supervisor.db"), false)
            .await
            .unwrap()
            .load_all()
            .await
            .unwrap()
            .is_empty()
    );
    let running: Vec<u32> = std::fs::read_dir("/proc")
        .unwrap()
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
        .filter(|pid| {
            !process_is_gone(*pid)
                && std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|raw| {
                    String::from_utf8_lossy(&raw).contains(&*hosts_dir.to_string_lossy())
                })
        })
        .collect();
    assert!(running.is_empty(), "host processes left: {running:?}");
}

/// A host start whose first stage dies after the host reported ready is
/// rolled back with nothing left running.
///
/// Why: the inventory's top risk 5 (create half). A first stage killed by
/// a signal is an ambiguous start (the host may have reported ready just
/// before), and a create that took it for a refusal would drop the row of
/// a running agent; one that kept the row of a host the spawn already
/// ended would show a session that never ran. Spec: with the host program
/// a stand-in that runs the real first stage and then kills itself with
/// SIGKILL once that stage reported ready, the create fails; no row exists;
/// no host socket is left and no host process runs in the state directory;
/// the agent, which may have started, is not running.
#[farhelm_testtrace::test]
async fn a_start_that_dies_after_readiness_leaves_nothing() {
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let program = script(
        &fixture.path().join("farhelm"),
        &format!(
            "{} \"$@\" || exit $?\nkill -9 $$",
            shell_words::quote(farhelm_bin())
        ),
    );
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            host_program: Some(program),
            ..host_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let pid_file = work.path().join("agent.pid");
    let error = h
        .client
        .create_session(
            work.path().to_str().unwrap(),
            &format!(
                "echo $$ > {} && exec sleep 600",
                shell_words::quote(&pid_file.to_string_lossy())
            ),
            None,
            80,
            24,
        )
        .await
        .expect_err("the start did not finish");
    assert!(format!("{error:#}").contains("signal 9"), "{error:#}");
    assert!(
        SessionStore::open(&h.state.path().join("supervisor.db"), false)
            .await
            .unwrap()
            .load_all()
            .await
            .unwrap()
            .is_empty(),
        "the create was rolled back"
    );
    assert!(host_sockets(&h).is_empty(), "{:?}", host_sockets(&h));
    assert!(host_processes(&h).is_empty(), "{:?}", host_processes(&h));
    if let Ok(pid) = std::fs::read_to_string(&pid_file) {
        let pid: u32 = pid.trim().parse().expect("a pid");
        wait_until_pid_gone(pid, WAIT_SECS).await;
    }
}

/// A host program stand-in whose "host" binds the socket and never
/// answers, as a wedged or incompatible host: the first stage exits 0 once
/// the listener is bound, and the listener writes its pid to `pid_file`.
/// With `signallable`, the listener's command line ends with `--socket
/// <socket>`, as a host's does, so the verified signal may end it;
/// otherwise one more argument follows, so it never will. With
/// `first_stage_dies`, the first stage kills itself with SIGKILL once the
/// listener is bound instead of exiting 0: a start that did not finish,
/// whose socket the spawn's own cleanup cannot end (the listener never
/// answers its `Shutdown`), so the spawn reports that a host may remain.
pub(crate) fn silent_host_program(
    dir: &Path,
    pid_file: &Path,
    signallable: bool,
    first_stage_dies: bool,
) -> PathBuf {
    let tail = if signallable { "" } else { " not-a-host" };
    let end = if first_stage_dies {
        "kill -9 $$"
    } else {
        "exit 0"
    };
    // The listener's arguments after `-c` are `--socket <socket> [tail]`,
    // so its socket is `sys.argv[2]`. It never accepts: a connection waits
    // in its backlog, unanswered, until the client's deadline.
    let listener = "import socket, sys, time\n\
                    s = socket.socket(socket.AF_UNIX)\n\
                    s.bind(sys.argv[2])\n\
                    s.listen(16)\n\
                    time.sleep(3600)";
    script(
        &dir.join("farhelm"),
        &format!(
            "/bin/cat > /dev/null\n\
             /usr/bin/python3 -c {listener} --socket \"$4\"{tail} < /dev/null > /dev/null 2>&1 &\n\
             echo $! > {pid}\n\
             while [ ! -S \"$4\" ]; do /bin/sleep 0.05; done\n\
             {end}",
            listener = shell_words::quote(listener),
            pid = shell_words::quote(&pid_file.to_string_lossy()),
        ),
    )
}

/// A host that started but cannot be used is ended by the verified signal,
/// and the create is rolled back.
///
/// Why: a host the supervisor cannot use (wedged, or speaking another
/// protocol) after a ready start is still this launch's own; a failed
/// create must leave nothing running, and only the verified SIGTERM can
/// end a host the protocol cannot. Spec: with a stand-in host program
/// whose listener never answers and whose command line ends with
/// `--socket <socket>`, the create fails saying it could not connect to
/// the new host; no row exists; the listener's process is gone.
#[farhelm_testtrace::test]
async fn an_unusable_new_host_is_ended_and_the_create_rolled_back() {
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let pid_file = fixture.path().join("listener.pid");
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            host_program: Some(silent_host_program(fixture.path(), &pid_file, true, false)),
            ..host_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let error = h
        .client
        .create_session(
            work.path().to_str().unwrap(),
            "exec sleep 600",
            None,
            80,
            24,
        )
        .await
        .expect_err("the host cannot be used");
    assert!(
        format!("{error:#}").contains("connecting to the session's new terminal host"),
        "{error:#}"
    );
    let listener = wait_for_pid_file(&pid_file, WAIT_SECS).await;
    wait_until_pid_gone(listener, WAIT_SECS).await;
    assert!(
        SessionStore::open(&h.state.path().join("supervisor.db"), false)
            .await
            .unwrap()
            .load_all()
            .await
            .unwrap()
            .is_empty(),
        "the create was rolled back"
    );
}

/// A host that started but can be neither used nor confirmed ended keeps
/// the create's launching record.
///
/// Why: removing the row is removing the last handle on whatever the
/// launch started; a host that may still run (and that the verified signal
/// refuses to touch, since its command line does not prove it is the host)
/// must stay reachable. Spec: with a stand-in host program whose listener never answers
/// and whose command line does not end with its socket, the create fails
/// saying a terminal host may still be running at that socket and the
/// session is kept as a launching record; the row exists as a launching
/// host row and remains listed for cleanup. Its create intent stays pending
/// because replay has yet to establish whether the launch completed.
#[farhelm_testtrace::test]
async fn an_unusable_host_that_cannot_be_ended_keeps_the_launching_record() {
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let pid_file = fixture.path().join("listener.pid");
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            host_program: Some(silent_host_program(fixture.path(), &pid_file, false, false)),
            ..host_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let key = "unconfirmed-host";
    let error = h
        .client
        .create_session_with_key(
            work.path().to_str().unwrap(),
            "exec sleep 600",
            None,
            80,
            24,
            Some(key.to_owned()),
        )
        .await
        .expect_err("the host cannot be used");
    let listener = wait_for_pid_file(&pid_file, WAIT_SECS).await;
    let _cleanup = PidKillGuard::arm(listener);
    let message = format!("{error:#}");
    assert!(
        message.contains("may still be running at") && message.contains("launching record"),
        "{message}"
    );
    // The client must keep its retry key while the supervisor retains the launch.
    assert!(
        !message.contains("the create was durably refused without retaining a session"),
        "{message}"
    );
    assert!(!process_is_gone(listener), "the listener was left alone");
    let store = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap();
    let rows = store.load_all().await.unwrap();
    let [row] = rows.as_slice() else {
        panic!("the launching row is kept: {rows:?}");
    };
    assert_eq!(row.outcome, LastOutcome::Launching);
    assert_eq!(row.terminal_kind, TerminalKind::Host);
    assert!(
        h.client
            .list_sessions()
            .await
            .unwrap()
            .sessions
            .iter()
            .any(|info| info.id == row.id)
    );
    let reservation = store
        .reservation(key)
        .await
        .unwrap()
        .expect("the original reservation");
    assert_eq!(reservation.session_id, row.id);
    assert_eq!(
        reservation.outcome,
        farhelm_supervisor::store::ReservationOutcome::Pending
    );
    // SAFETY: ending the test's own stand-in listener.
    unsafe { libc::kill(listener as libc::pid_t, libc::SIGKILL) };
    wait_until_pid_gone(listener, WAIT_SECS).await;
}

/// A start whose first stage dies after binding a socket the spawn cannot
/// end is reported as possibly left, and the create ends that host itself
/// before rolling back.
///
/// Why: when the spawn cannot confirm that an unfinished start left
/// nothing, only the supervisor can still end the host (with the verified
/// signal, since the protocol does not answer); rolling the row back
/// without that would drop the last record of a host that may run.
/// `a_start_that_dies_after_readiness_leaves_nothing` covers the other
/// branch, where the spawn's own cleanup ends the host. Spec: with a
/// stand-in first stage that binds a never-answering listener whose command
/// line ends with `--socket <socket>` and then kills itself with SIGKILL,
/// the create fails saying something may be left at the socket; the
/// listener's process is gone, its socket file is removed, and no row
/// exists.
#[farhelm_testtrace::test]
async fn a_host_the_spawn_may_have_left_is_ended_by_the_create() {
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let pid_file = fixture.path().join("listener.pid");
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            host_program: Some(silent_host_program(fixture.path(), &pid_file, true, true)),
            ..host_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let error = h
        .client
        .create_session(
            work.path().to_str().unwrap(),
            "exec sleep 600",
            None,
            80,
            24,
        )
        .await
        .expect_err("the start did not finish");
    assert!(
        format!("{error:#}").contains("something may be left at"),
        "the spawn reported a host that may remain: {error:#}"
    );
    let listener = wait_for_pid_file(&pid_file, WAIT_SECS).await;
    wait_until_pid_gone(listener, WAIT_SECS).await;
    assert!(host_sockets(&h).is_empty(), "{:?}", host_sockets(&h));
    assert!(
        SessionStore::open(&h.state.path().join("supervisor.db"), false)
            .await
            .unwrap()
            .load_all()
            .await
            .unwrap()
            .is_empty(),
        "the create was rolled back"
    );
}

/// A host program stand-in whose first run is held at the point a crashed
/// supervisor would leave a first stage: it takes the whole spec, then
/// waits for `gate` before running the real first stage on it (as the same
/// process, so the recorded identity stays its own). Later runs start at
/// once.
fn gated_host_program(dir: &Path, gate: &Path) -> PathBuf {
    script(
        &dir.join("farhelm"),
        &format!(
            "spec={spec}.$$\n\
             /bin/cat > \"$spec\"\n\
             if /bin/mkdir {held} 2>/dev/null; then\n\
             \x20 while [ ! -e {gate} ]; do /bin/sleep 0.05; done\n\
             fi\n\
             exec {farhelm} \"$@\" < \"$spec\"",
            spec = shell_words::quote(&dir.join("spec").to_string_lossy()),
            held = shell_words::quote(&dir.join("held").to_string_lossy()),
            gate = shell_words::quote(&gate.to_string_lossy()),
            farhelm = shell_words::quote(farhelm_bin()),
        ),
    )
}

/// The first stage recorded in a launch's host record, by pid.
fn recorded_starter(h: &Harness, session_id: &str) -> u32 {
    let record = std::fs::read_to_string(crate::host_relaunches::record_path(
        h.state.path(),
        session_id,
        0,
    ))
    .expect("the launch's host record");
    record
        .lines()
        .find_map(|line| line.strip_prefix("starter "))
        .and_then(|rest| rest.split(' ').next())
        .and_then(|pid| pid.parse().ok())
        .expect("the record names its first stage")
}

/// Seams for a create whose first host start is interrupted as a crash
/// would interrupt it, with `gate`'s stand-in as the host program.
pub(crate) fn interrupted_seams(
    dir: &Path,
    gate: &Path,
    waiting: Option<Arc<dyn Fn() + Send + Sync>>,
) -> SupervisorSeams {
    let interrupted = Arc::new(AtomicBool::new(false));
    SupervisorSeams {
        host_program: Some(gated_host_program(dir, gate)),
        faults: FaultHooks {
            host_start_interrupt: Some(Arc::new(move || {
                if !interrupted.swap(true, Ordering::SeqCst) {
                    anyhow::bail!("interrupted with the first stage holding its spec");
                }
                Ok(())
            })),
            launch_starter_waiting: waiting,
            ..FaultHooks::default()
        },
        ..host_seams()
    }
}

/// A retried create waits for a first stage that outlived the interrupted
/// attempt, and finds the host it starts instead of starting another.
///
/// Why: the sol review's P1. A supervisor that dies after its host's first
/// stage has the spec leaves a first stage that can still start the host,
/// with the socket not yet bound; a retry that judged the launch absent
/// from the socket alone would start a second host and agent beside it.
/// The launch's host record is what fences that first stage. Spec: with the
/// first start interrupted after its first stage took the spec (and held
/// there), the create fails; the row is a launching host row with no
/// `terminal_address`, its host record names a first stage that runs, and no socket
/// exists. A retry with the same key waits for that first stage (the test
/// releases it from the wait's own hook) and then returns the same session;
/// the reservation is created; exactly one host socket and one host
/// process exist; the agent started once.
#[farhelm_testtrace::test]
async fn a_retry_waits_for_an_interrupted_first_stage_and_finds_its_host() {
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let gate = fixture.path().join("gate");
    let released = gate.clone();
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        interrupted_seams(
            fixture.path(),
            &gate,
            Some(Arc::new(move || {
                std::fs::write(&released, b"").expect("release the first stage");
            })),
        ),
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let runs = work.path().join("runs");
    let command = counted_agent(&runs);
    let create = || {
        h.client.create_session_with_key(
            work.path().to_str().unwrap(),
            &command,
            None,
            80,
            24,
            Some("held-start".to_string()),
        )
    };
    create().await.expect_err("the interrupted attempt fails");
    let rows = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .load_all()
        .await
        .unwrap();
    let [row] = rows.as_slice() else {
        panic!("one launching row: {rows:?}");
    };
    assert_eq!(
        (
            row.outcome.clone(),
            row.terminal_kind,
            row.terminal_address.as_str()
        ),
        (LastOutcome::Launching, TerminalKind::Host, "")
    );
    let starter = recorded_starter(&h, &row.id);
    assert!(
        !process_is_gone(starter),
        "premise: the first stage is held"
    );
    assert!(host_sockets(&h).is_empty(), "premise: no socket yet");
    assert!(!gate.exists(), "premise: not released yet");

    let retried = create().await.expect("the retry answers");
    assert!(gate.exists(), "the retry waited for the first stage");
    assert_eq!(retried.id, row.id);
    let reservation = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .reservation("held-start")
        .await
        .unwrap()
        .expect("the reservation");
    assert_eq!(reservation.outcome, ReservationOutcome::Created);
    assert_eq!(wait_for_file(&runs, WAIT_SECS).await, b"run\n");
    let sockets = host_sockets(&h);
    assert_eq!(sockets.len(), 1, "{sockets:?}");
    assert_eq!(host_processes(&h).len(), 1, "one host runs");
    assert_eq!(std::fs::read(&runs).unwrap(), b"run\n", "one agent started");
    end_host_at(&h.state.path().join("hosts").join(&sockets[0])).await;
}

/// A retried create ends a first stage that outlived the interrupted
/// attempt and does not finish, and then relaunches with nothing beside it.
///
/// Why: the other half of the fence. A first stage that never finishes
/// must not hold the create forever, and must not be able to start its
/// host after the retry relaunched. Spec: with the first start interrupted
/// after its first stage took the spec (held, and never released), a
/// retry with the same key returns the same session; the recorded first
/// stage is gone (ended by the verified signal); exactly one host socket
/// and one host process exist (the retry's) and the agent started once.
#[farhelm_testtrace::test]
async fn a_retry_ends_an_interrupted_first_stage_that_does_not_finish() {
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let gate = fixture.path().join("gate");
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        interrupted_seams(fixture.path(), &gate, None),
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let runs = work.path().join("runs");
    let command = counted_agent(&runs);
    let create = || {
        h.client.create_session_with_key(
            work.path().to_str().unwrap(),
            &command,
            None,
            80,
            24,
            Some("stuck-start".to_string()),
        )
    };
    create().await.expect_err("the interrupted attempt fails");
    let id = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .load_all()
        .await
        .unwrap()
        .pop()
        .expect("the launching row")
        .id;
    let starter = recorded_starter(&h, &id);
    assert!(
        !process_is_gone(starter),
        "premise: the first stage is held"
    );

    let retried = create().await.expect("the retry relaunches");
    assert_eq!(retried.id, id);
    assert!(process_is_gone(starter), "the held first stage was ended");
    assert_eq!(wait_for_file(&runs, WAIT_SECS).await, b"run\n");
    let sockets = host_sockets(&h);
    assert_eq!(sockets.len(), 1, "{sockets:?}");
    assert_eq!(host_processes(&h).len(), 1, "one host runs");
    assert_eq!(std::fs::read(&runs).unwrap(), b"run\n", "one agent started");
    let host = agent_host(&h, &id).await;
    let pid = host_process(host.socket()).expect("the host's process serves its socket");
    end_runtime(&host, pid).await;
}

/// An unconditional Delete of a session whose interrupted create left a
/// first stage holding its spec, not yet bound, fences that first stage
/// before it reports the session deleted.
///
/// Why: a supervisor that dies after its host's first stage has the spec
/// leaves a first stage that can still start the host and agent on its
/// own, with no socket bound yet. A Delete that looked only for sockets
/// would find nothing, delete the session, and let that first stage start
/// an agent nothing lists. The session's launch record names it, and Delete
/// fences it as a retried create does. Spec: with a create interrupted after
/// its first stage took the spec (held, and never released), and the
/// supervisor restarted on the same state (premises: the recorded first
/// stage runs and no socket exists), an unconditional delete succeeds; when
/// it returns the first stage is gone, no host socket exists, no host
/// process runs, and the agent never started.
#[farhelm_testtrace::test]
async fn deleting_a_session_fences_its_unbound_recorded_start() {
    let state = farhelm_teststate::tempdir().expect("state");
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let gate = fixture.path().join("gate");
    let work = farhelm_teststate::tempdir().expect("workdir");
    let runs = work.path().join("runs");
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        interrupted_seams(fixture.path(), &gate, None),
    )
    .await
    .expect("supervisor");
    let client = connect_client(&sup).await;
    client
        .create_session_with_key(
            work.path().to_str().unwrap(),
            &counted_agent(&runs),
            None,
            80,
            24,
            Some("deleted-start".to_string()),
        )
        .await
        .expect_err("the interrupted attempt fails");
    let id = SessionStore::open(&state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .load_all()
        .await
        .unwrap()
        .pop()
        .expect("the launching row")
        .id;
    let record = std::fs::read_to_string(crate::host_relaunches::record_path(state.path(), &id, 0))
        .expect("the launch's host record");
    let starter: u32 = record
        .lines()
        .find_map(|line| line.strip_prefix("starter "))
        .and_then(|rest| rest.split(' ').next())
        .and_then(|pid| pid.parse().ok())
        .expect("the record names its first stage");
    let sup = crate::create_idempotency::handoff_to_new_supervisor_with_seams(
        state.path(),
        sup,
        client,
        host_seams(),
    )
    .await;
    assert!(
        !process_is_gone(starter),
        "premise: the first stage is held"
    );
    let socket_count = || {
        std::fs::read_dir(state.path().join("hosts"))
            .map(|entries| entries.count())
            .unwrap_or(0)
    };
    assert_eq!(socket_count(), 0, "premise: no socket yet");

    connect_client(&sup)
        .await
        .delete_session(&id)
        .await
        .expect("delete");
    assert!(process_is_gone(starter), "the held first stage was ended");
    assert!(
        host_processes_in(state.path()).is_empty(),
        "nothing that names a host socket runs after the delete"
    );
    assert_eq!(socket_count(), 0, "no host socket exists");
    assert!(!runs.exists(), "the agent never started");
}

/// Stop refuses a session whose create was interrupted before its launch was
/// confirmed and that has no main terminal, even when the caller asks without
/// the ended-agent guard, and leaves the launch for Delete to settle.
///
/// Why: such a session may still be starting an agent, but with no terminal
/// for Stop to probe, it cannot tell what it would be stopping. Stop used to
/// record an exit it never observed and report success, leaving the recorded
/// first stage free to start an agent its session shows as stopped. Spec:
/// with a create interrupted after its
/// first stage took the spec (held, never released) and the supervisor
/// restarted on the same state (premises: the row is launching with no
/// terminal, no host socket exists, the recorded first stage runs, the launch
/// record exists), an unguarded Stop fails with a conflict that says the
/// latest launch was never confirmed and nothing was stopped, and names
/// Delete. A Delete requiring an ended agent must ask for confirmation
/// without settling the record (that alone would end its first stage).
/// Only unconditional Delete ends the first stage. The agent never starts.
#[farhelm_testtrace::test]
async fn stop_refuses_an_unconfirmed_start_and_leaves_it_for_delete() {
    let state = farhelm_teststate::tempdir().expect("state");
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let gate = fixture.path().join("gate");
    let work = farhelm_teststate::tempdir().expect("workdir");
    let runs = work.path().join("runs");
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        interrupted_seams(fixture.path(), &gate, None),
    )
    .await
    .expect("supervisor");
    let client = connect_client(&sup).await;
    client
        .create_session_with_key(
            work.path().to_str().unwrap(),
            &counted_agent(&runs),
            None,
            80,
            24,
            Some("stopped-start".to_string()),
        )
        .await
        .expect_err("the interrupted attempt fails");
    let db = state.path().join("supervisor.db");
    let id = SessionStore::open(&db, false)
        .await
        .unwrap()
        .load_all()
        .await
        .unwrap()
        .pop()
        .expect("the launching row")
        .id;
    let record_path = crate::host_relaunches::record_path(state.path(), &id, 0);
    let record = std::fs::read_to_string(&record_path).expect("the launch's host record");
    let starter: u32 = record
        .lines()
        .find_map(|line| line.strip_prefix("starter "))
        .and_then(|rest| rest.split(' ').next())
        .and_then(|pid| pid.parse().ok())
        .expect("the record names its first stage");
    let sup = crate::create_idempotency::handoff_to_new_supervisor_with_seams(
        state.path(),
        sup,
        client,
        host_seams(),
    )
    .await;
    let client = connect_client(&sup).await;
    // The row's outcome, and whether it names no confirmed terminal.
    let launching = |rows: Vec<farhelm_supervisor::store::StoredSession>| {
        rows.into_iter()
            .find(|row| row.id == id)
            .map(|row| (row.outcome, row.terminal_address.is_empty()))
    };
    assert_eq!(
        launching(
            SessionStore::open(&db, false)
                .await
                .unwrap()
                .load_all()
                .await
                .unwrap()
        ),
        Some((LastOutcome::Launching, true)),
        "premise: an unconfirmed launch with no terminal"
    );
    assert!(
        !process_is_gone(starter),
        "premise: the first stage is held"
    );
    let host_sockets = std::fs::read_dir(state.path().join("hosts"))
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(host_sockets, 0, "premise: no host, so no terminal to stop");

    let error = client
        .stop_session_guarded(&id, false, false, None)
        .await
        .expect_err("Stop refuses the unconfirmed start");
    let message = format!("{error:#}");
    assert!(
        message.contains("latest launch was never confirmed")
            && message.contains("nothing was stopped")
            && message.contains("Delete removes the session and its Farhelm history.")
            && message.contains("try deleting the session"),
        "{message}"
    );
    assert_eq!(
        launching(
            SessionStore::open(&db, false)
                .await
                .unwrap()
                .load_all()
                .await
                .unwrap()
        ),
        Some((LastOutcome::Launching, true)),
        "Stop recorded nothing"
    );
    assert!(record_path.exists(), "the launch record is kept");
    assert!(!process_is_gone(starter), "nothing was stopped");

    let error = client
        .delete_session_with(&id, farhelm_proto::DeleteGuard::AgentEnded)
        .await
        .expect_err("the unconfirmed start needs explicit consent");
    assert_eq!(
        error
            .downcast_ref::<SupervisorError>()
            .map(SupervisorError::kind),
        Some(ErrorKind::DeleteNeedsUnconditional)
    );
    let message = format!("{error:#}");
    assert!(
        message.contains("never confirmed")
            && message.contains("on its own in the Farhelm app")
            && message.contains("from Hosts")
            && !message.contains("try again"),
        "{message}"
    );
    assert!(
        record_path.exists() && !process_is_gone(starter),
        "the refusal must not settle the first stage"
    );

    client.delete_session(&id).await.expect("delete");
    assert!(
        process_is_gone(starter),
        "Delete ended the held first stage"
    );
    assert!(!runs.exists(), "the agent never started");
}

/// An agent launch that the shim cannot execute: a missing program, below
/// any shell, so the shim writes its failure sentinel (as in
/// `launch_sentinel_error_status.rs`).
fn unexecutable_agent(program: &Path) -> farhelm_proto::SessionLaunch {
    farhelm_proto::SessionLaunch::Agent {
        custom_reporting: None,
        selection: farhelm_proto::LaunchSelection {
            custom_agent: None,
            harness: farhelm_proto::LaunchHarness::Goose,
            model: None,
            effort: None,
            permissions: None,
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        start: vec![
            program.to_string_lossy().into_owned(),
            "{farhelm_args}".to_string(),
        ],
        resume: None,
    }
}

/// A launch whose agent failed to start, interrupted before its host was
/// confirmed, keeps its host record through the error cleanup a later
/// supervisor runs, while the host still runs.
///
/// Why: the sol review's round-2 P1. The host of a failed agent stays up
/// with the final screen, and while the row's `terminal_address` is empty the launch's
/// host record is the only thing naming its socket; an error cleanup that
/// removed it would leave a live host nothing can attribute. Spec: a create
/// interrupted at `DuringLaunch` (its host started, its launch not
/// confirmed) of a missing program leaves the shim's failure sentinel and a
/// running host; after a restart, the replacement supervisor's reload
/// records the error and runs the launch's error cleanup (the sentinel is
/// removed, its premise); the row is an error, and the host record still
/// exists and names a socket a live host process serves.
#[farhelm_testtrace::test]
async fn a_launch_error_keeps_the_host_record_of_a_live_host() {
    let slot = SLOTS.acquire().await.expect("semaphore is never closed");
    let state = farhelm_teststate::tempdir().expect("state");
    let work = farhelm_teststate::tempdir().expect("workdir");
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            faults: FaultHooks {
                create_crash: Some(crate::boot_id_durable_outcome::crash_at(
                    CreateStage::DuringLaunch,
                )),
                ..FaultHooks::default()
            },
            ..host_seams()
        },
    )
    .await
    .expect("supervisor");
    let client = connect_client(&sup).await;
    client
        .create_session_with_extras(
            work.path().to_str().unwrap(),
            unexecutable_agent(&work.path().join("no-such-agent")),
            None,
            80,
            24,
            farhelm_helm::CreateExtras::default(),
        )
        .await
        .expect_err("the create is interrupted before its confirmation");
    let id = SessionStore::open(&state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .load_all()
        .await
        .unwrap()
        .pop()
        .expect("the launching row")
        .id;
    let launch = state.path().join("launch");
    let record = crate::host_relaunches::record_path(state.path(), &id, 0);
    let sentinel = launch.join(format!("{id}.0.status"));
    wait_for_file(&sentinel, WAIT_SECS).await;
    let hosts = host_processes_in(state.path());
    assert_eq!(hosts.len(), 1, "premise: the failed agent's host runs");

    let sup = crate::create_idempotency::handoff_to_new_supervisor_with_seams(
        state.path(),
        sup,
        client,
        host_seams(),
    )
    .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(WAIT_SECS);
    while sentinel.exists() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "premise: the error cleanup never ran"
        );
        sup.reconcile_for_test().await;
        // sleep-ok: polling interval for the supervisor's own cleanup pass.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let row = SessionStore::open(&state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .session(&id)
        .await
        .unwrap()
        .expect("the row");
    assert!(
        matches!(row.outcome, LastOutcome::Error { .. }),
        "{:?}",
        row.outcome
    );
    let text = std::fs::read_to_string(&record).expect("the host record is kept");
    let name = text
        .lines()
        .find_map(|line| line.strip_prefix("socket "))
        .expect("the record names its socket");
    let socket = state.path().join("hosts").join(name);
    assert_eq!(
        host_process(&socket),
        Some(hosts[0]),
        "the recorded socket is the live host's"
    );
    end_host_at(&socket).await;
    drop(sup);
    drop(slot);
}

/// A host program stand-in whose first run stands for a first stage that
/// forked its second stage and then ended: it takes the spec, starts a
/// stand-in second stage (a process whose command line names the socket,
/// as a forked second stage's does, and that waits for `gate`), and exits.
/// The stand-in writes its pid to `ready` beside `gate` after exec.
/// Later runs exec the real first stage.
fn forked_host_program(dir: &Path, gate: &Path) -> PathBuf {
    // The shell can exit during its child's exec, when Linux can briefly
    // report an empty command line. Wait for Python before looking for
    // the socket argument. A panic can remove the directory before the
    // gate opens, in which case the stand-in must exit on its own.
    let stray = "import os, sys, time\n\
                 with open(os.path.join(os.path.dirname(sys.argv[1]), 'ready'), 'w') as f:\n    f.write(str(os.getpid()))\n\
                 while os.path.isdir(os.path.dirname(sys.argv[1])) and not os.path.exists(sys.argv[1]):\n    time.sleep(0.05)";
    script(
        &dir.join("farhelm"),
        &format!(
            "if /bin/mkdir {forked} 2>/dev/null; then\n\
             \x20 /bin/cat > /dev/null\n\
             \x20 /usr/bin/python3 -c {stray} {gate} --socket \"$4\" < /dev/null > /dev/null 2>{errors} &\n\
             \x20 exit 0\n\
             fi\n\
             exec {farhelm} \"$@\"",
            forked = shell_words::quote(&dir.join("forked").to_string_lossy()),
            stray = shell_words::quote(stray),
            errors = shell_words::quote(&dir.join("errors").to_string_lossy()),
            gate = shell_words::quote(&gate.to_string_lossy()),
            farhelm = shell_words::quote(farhelm_bin()),
        ),
    )
}

/// Check the process visible to the retry is the one that signalled readiness.
async fn ready_second_stage(h: &Harness, dir: &Path) -> u32 {
    let ready = wait_for_file_with_diagnostics(&dir.join("ready"), WAIT_SECS, || {
        format!(
            ", processes {:?}, stderr {:?}",
            host_processes(h),
            std::fs::read_to_string(dir.join("errors"))
        )
    })
    .await;
    let strays = host_processes(h);
    assert_eq!(strays.len(), 1, "premise: the stand-in second stage runs");
    assert_eq!(ready, strays[0].to_string().as_bytes());
    strays[0]
}

/// Seams for a create whose first host start is interrupted (as a crash
/// would interrupt it) with [`forked_host_program`]'s stand-ins as the host
/// program, and `waiting` called when a retry starts waiting for the
/// stand-in second stage.
fn forked_seams(
    dir: &Path,
    gate: &Path,
    waiting: Option<Arc<dyn Fn() + Send + Sync>>,
) -> SupervisorSeams {
    let interrupted = Arc::new(AtomicBool::new(false));
    SupervisorSeams {
        host_program: Some(forked_host_program(dir, gate)),
        faults: FaultHooks {
            host_start_interrupt: Some(Arc::new(move || {
                if !interrupted.swap(true, Ordering::SeqCst) {
                    anyhow::bail!("interrupted with the first stage holding its spec");
                }
                Ok(())
            })),
            launch_stray_waiting: waiting,
            ..FaultHooks::default()
        },
        ..host_seams()
    }
}

/// A retry does not read the launch as absent while a process forked by
/// the interrupted first stage still names the socket, and gives up as
/// unresolved when that process does not go.
///
/// Why: a second stage the first stage forked before it ended still binds
/// the socket and starts the child before it finds its first stage gone,
/// so an empty socket path is not yet absence; a retry that read it as
/// absence could relaunch beside the host that second stage is about to
/// start. The real second stage cannot be held at that point from a test
/// (it is the host crate's own fork, between its `fork` and its `bind`), so
/// a stand-in process with the same command line stands for it. Spec: with the first start interrupted after its first
/// stage took the spec, and that stand-in first stage ended (exited) leaving
/// a stand-in second stage that names the socket and waits, a retry with
/// the same key fails as unresolved, saying a process may yet start the
/// host, and starts nothing (no agent run, no socket); once the stand-in
/// second stage is released and gone, a second retry relaunches the same
/// session, with one host and one agent.
#[farhelm_testtrace::test]
async fn a_retry_waits_out_a_forked_second_stage_before_relaunching() {
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let gate = fixture.path().join("gate");
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        forked_seams(fixture.path(), &gate, None),
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let runs = work.path().join("runs");
    let command = counted_agent(&runs);
    let create = || {
        h.client.create_session_with_key(
            work.path().to_str().unwrap(),
            &command,
            None,
            80,
            24,
            Some("forked-start".to_string()),
        )
    };
    create().await.expect_err("the interrupted attempt fails");
    let id = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .load_all()
        .await
        .unwrap()
        .pop()
        .expect("the launching row")
        .id;
    let starter = recorded_starter(&h, &id);
    wait_until_pid_gone(starter, WAIT_SECS).await;
    let stray = ready_second_stage(&h, fixture.path()).await;

    let refused = create()
        .await
        .expect_err("a process may yet start the host");
    assert!(
        format!("{refused:#}").contains("may yet start"),
        "{refused:#}"
    );
    assert!(!runs.exists(), "nothing was relaunched");
    assert!(host_sockets(&h).is_empty(), "{:?}", host_sockets(&h));

    std::fs::write(&gate, b"").expect("release the stand-in second stage");
    wait_until_pid_gone(stray, WAIT_SECS).await;
    let retried = create().await.expect("the retry relaunches");
    assert_eq!(retried.id, id);
    assert_eq!(wait_for_file(&runs, WAIT_SECS).await, b"run\n");
    assert_eq!(host_sockets(&h).len(), 1);
    let host = agent_host(&h, &id).await;
    let pid = host_process(host.socket()).expect("the host's process serves its socket");
    end_runtime(&host, pid).await;
}

/// Ending a create's host while its runtime is held by a snapshot encode
/// falls back to ending the host by its socket, within the runtime's bound.
///
/// Why: the sol review's P2. A runtime takes up a shutdown only between its
/// other work, and a snapshot encode at full scrollback holds it for
/// seconds; a cleanup that waited on it without a bound would hold the
/// create (and directory admission with it) for as long as the encode.
/// Spec: with every encode of the new host's runtime held at an encode gate
/// and a checkpoint due after any output, and the create-lifecycle seam
/// deleting the row at `DuringLaunch` once an encode has reached the gate,
/// the create fails as having lost to Delete without saying the host could
/// not be ended, and it does so without waiting for the encode: the gate
/// has let no encode past but by its cancel (it neither was opened nor ran
/// out, which would show a cleanup that waited for the encode, as one
/// without the bound would; stopping the runtime for the fallback cancels
/// the encode it holds); it took at least the runtime's 15 s bound (so the
/// fallback ran);
/// no host process remains in the state directory. Only then is the gate
/// opened, and it never ran out.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn ending_a_host_whose_runtime_is_encoding_falls_back_in_bounded_time() {
    use farhelm_supervisor::hosts::terminal::EncodeGate;
    let gate = EncodeGate::closed();
    let state = farhelm_teststate::tempdir().expect("state");
    let db = state.path().join("supervisor.db");
    let work = farhelm_teststate::tempdir().expect("workdir");
    let encoding = gate.clone();
    let held = gate.clone();
    let seam: CreateCrashSeam = Arc::new(move |stage| {
        if stage != CreateStage::DuringLaunch {
            return Ok(());
        }
        let db = db.clone();
        let encoding = encoding.clone();
        tokio::task::block_in_place(move || {
            anyhow::ensure!(
                encoding.wait_entered(Duration::from_secs(WAIT_SECS)),
                "premise: no encode reached the gate"
            );
            tokio::runtime::Handle::current().block_on(async move {
                let store = SessionStore::open(&db, false).await?;
                for row in store.load_all().await? {
                    store.delete_session_settling_reservations(&row.id).await?;
                }
                anyhow::Ok(())
            })
        })
    });
    let sup = crate::harness::new_supervisor(
        state.path(),
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        SupervisorSeams {
            faults: FaultHooks {
                create_crash: Some(seam),
                host_terminal_options: Some(Arc::new(move |options| {
                    options.encode_gate = Some(held.clone());
                    options.checkpoints = farhelm_supervisor::hosts::CheckpointPolicy {
                        min_bytes: 1,
                        max_bytes: 1,
                        ..Default::default()
                    };
                })),
                ..FaultHooks::default()
            },
            ..host_seams()
        },
    )
    .await
    .expect("supervisor");
    let client = connect_client(&sup).await;
    let started = tokio::time::Instant::now();
    let error = client
        .create_session(
            work.path().to_str().unwrap(),
            "printf 'output for a checkpoint\\n' && exec sleep 600",
            None,
            80,
            24,
        )
        .await
        .expect_err("the create lost to Delete");
    let took = started.elapsed();
    // Unopened, the gate lets an encode past only when it runs out, which a
    // cleanup that waited for the encode would show, or when the encode is
    // cancelled, which stopping the runtime for the fallback does.
    assert!(
        !gate.passed() || gate.cancelled(),
        "the cleanup finished only after the held encode went on (expired: {}), after {took:?}",
        gate.expired()
    );
    assert!(
        !gate.expired(),
        "the held encode's gate ran out, after {took:?}"
    );
    let message = format!("{error:#}");
    assert!(
        message.contains("deleted while it was being created"),
        "{message}"
    );
    assert!(
        !message.contains("could not be ended"),
        "the host was ended: {message}"
    );
    assert!(
        took >= Duration::from_secs(15),
        "the runtime's bound did not run out, so the fallback was not shown: {took:?}"
    );
    assert!(
        host_processes_in(state.path()).is_empty(),
        "{:?}",
        host_processes_in(state.path())
    );
    gate.open();
    assert!(!gate.expired(), "the held encode's gate ran out");
}

/// Delete of a session whose agent's runtime is held in a snapshot encode
/// ends the host that runtime adopted by its process, after another host
/// was renamed over its socket before the runtime could notice, and
/// neither shuts down nor signals that other host.
///
/// Why: both reviews' finding on round 3. A runtime held in an encode takes
/// up no shutdown, so Delete's end falls back after the runtime's 15 s
/// bound; a fallback that connected to the socket again would shut down
/// whatever answers there (the renamed-over host, someone else's terminal)
/// and report the session's own host ended while it still runs. The
/// fallback goes by the process the runtime adopted, which a rename cannot
/// change. Spec: with every encode of a new host's runtime
/// held at an encode gate and a checkpoint due after any output, a created
/// session whose runtime has an encode at the gate (premise), and another
/// session's host started and its socket renamed over the agent host's
/// while both run (premise), an unconditional delete succeeds; when it
/// returns the agent's host is gone, the other host still runs and answers
/// at that socket with its own tag, and the session is no longer listed;
/// and it does so without waiting for the encode (the gate has let no
/// encode past but by its cancel, which stopping the runtime for the
/// fallback sends; a Delete that waited for the encode would show the gate
/// opened or run out) and only after the runtime's 15 s bound ran out (so
/// the fallback ran). The
/// gate is opened at the end.
#[farhelm_testtrace::test(flavor = "multi_thread")]
async fn delete_ends_an_encoding_runtimes_host_by_its_process_after_a_rename() {
    use farhelm_supervisor::hosts::terminal::EncodeGate;
    let gate = EncodeGate::closed();
    let held = gate.clone();
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            faults: FaultHooks {
                host_terminal_options: Some(Arc::new(move |options| {
                    options.encode_gate = Some(held.clone());
                    options.checkpoints = farhelm_supervisor::hosts::CheckpointPolicy {
                        min_bytes: 1,
                        max_bytes: 1,
                        ..Default::default()
                    };
                })),
                ..FaultHooks::default()
            },
            ..host_seams()
        },
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let session = h
        .client
        .create_session(
            work.path().to_str().unwrap(),
            "printf 'output for a checkpoint\\n' && exec sleep 600",
            None,
            80,
            24,
        )
        .await
        .expect("create");
    let encoding = gate.clone();
    assert!(
        tokio::task::block_in_place(move || encoding.wait_entered(Duration::from_secs(WAIT_SECS))),
        "premise: an encode of the agent's runtime is at the gate"
    );
    let socket = agent_host(&h, &session.id).await.socket().to_path_buf();
    let adopted = host_process(&socket).expect("the agent's host serves its socket");
    let _adopted_guard = PidKillGuard::arm(adopted);
    let other_session = uuid::Uuid::new_v4().to_string();
    let other = farhelm_supervisor::hosts::spawn_host(
        Path::new(farhelm_bin()),
        h.state.path(),
        farhelm_supervisor::hosts::ChildSpec {
            argv: vec!["/bin/sh".into(), "-c".into(), "sleep 1000".into()],
            cwd: "/".into(),
            env: vec![("PATH".into(), "/usr/bin:/bin".into())],
            size: terminal_host::protocol::Size { cols: 80, rows: 24 },
            journal_cap: 1024 * 1024,
            initial_snapshot: None,
        },
        &farhelm_supervisor::hosts::HostTag {
            session_id: other_session.clone(),
            created_ns: farhelm_supervisor::hosts::tag::creation_stamp(),
            role: farhelm_supervisor::hosts::HostRole::Agent {
                generation: 0,
                agent_instance: None,
            },
        },
    )
    .await
    .expect("the other host starts");
    let other_pid = host_process(&other.socket).expect("the other host serves its socket");
    let _other_guard = PidKillGuard::arm(other_pid);
    std::fs::rename(&other.socket, &socket).expect("rename the other host's socket over");
    assert!(
        !process_is_gone(adopted) && !process_is_gone(other_pid),
        "premise: both hosts run"
    );

    let started = tokio::time::Instant::now();
    h.client.delete_session(&session.id).await.expect("delete");
    let took = started.elapsed();
    // Unopened, the gate lets an encode past only when it runs out, which a
    // Delete that waited for the encode would show, or when the encode is
    // cancelled, which stopping the runtime for the fallback does.
    assert!(
        !gate.passed() || gate.cancelled(),
        "the Delete finished only after the held encode went on (expired: {}), after {took:?}",
        gate.expired()
    );
    assert!(
        !gate.expired(),
        "the held encode's gate ran out, after {took:?}"
    );
    assert!(
        took >= Duration::from_secs(15),
        "the runtime's bound did not run out, so the fallback was not shown: {took:?}"
    );
    assert!(
        process_is_gone(adopted),
        "the agent's host is gone when Delete returns"
    );
    assert!(
        !process_is_gone(other_pid),
        "the other host was neither shut down nor signalled"
    );
    let mut connection = farhelm_supervisor::hosts::HostConnection::connect(&socket)
        .await
        .expect("the other host still answers at the socket");
    let info = connection.info().await.expect("it reports its state");
    let tag = farhelm_supervisor::hosts::HostTag::decode(&info.tag).expect("its tag reads");
    assert_eq!(
        tag.session_id, other_session,
        "it is the other session's host"
    );
    connection
        .shutdown()
        .await
        .expect("the other host takes Shutdown");
    wait_until_pid_gone(other_pid, WAIT_SECS).await;
    assert!(
        h.client
            .list_sessions()
            .await
            .expect("list")
            .sessions
            .iter()
            .all(|info| info.id != session.id),
        "the session is deleted"
    );
    gate.open();
}

/// A forked second stage that goes while a retry waits for it lets that
/// same retry relaunch.
///
/// Why: this is what the retry's wait is for. A second stage that finds its
/// first stage gone ends itself shortly after (it ends the child and
/// removes the socket), and a retry that answered unresolved at the first
/// sight of it would fail a create that could simply go on. Spec: with the
/// first start interrupted after its first stage took the spec, and that
/// stand-in first stage ended leaving a stand-in second stage that names
/// the socket, a retry with the same key starts waiting for it (the test
/// releases the stand-in from the wait's own hook, so it ends while that
/// retry waits) and returns the same session, relaunched: the stand-in is
/// gone, one host socket and one host process exist, and the agent started
/// once.
#[farhelm_testtrace::test]
async fn a_forked_second_stage_that_ends_during_the_retry_lets_it_relaunch() {
    let fixture = farhelm_teststate::tempdir().expect("fixture directory");
    let gate = fixture.path().join("gate");
    let released = gate.clone();
    let h = harness_with_seams(
        SupervisorTimeouts::default(),
        forked_seams(
            fixture.path(),
            &gate,
            Some(Arc::new(move || {
                std::fs::write(&released, b"").expect("release the stand-in second stage");
            })),
        ),
    )
    .await;
    let work = farhelm_teststate::tempdir().expect("workdir");
    let runs = work.path().join("runs");
    let command = counted_agent(&runs);
    let create = || {
        h.client.create_session_with_key(
            work.path().to_str().unwrap(),
            &command,
            None,
            80,
            24,
            Some("forked-then-gone".to_string()),
        )
    };
    create().await.expect_err("the interrupted attempt fails");
    let id = SessionStore::open(&h.state.path().join("supervisor.db"), false)
        .await
        .unwrap()
        .load_all()
        .await
        .unwrap()
        .pop()
        .expect("the launching row")
        .id;
    wait_until_pid_gone(recorded_starter(&h, &id), WAIT_SECS).await;
    let stray = ready_second_stage(&h, fixture.path()).await;
    assert!(!gate.exists(), "premise: not released yet");

    let retried = create().await.expect("the same retry relaunches");
    assert!(
        gate.exists(),
        "the retry waited for the stand-in second stage"
    );
    assert_eq!(retried.id, id);
    assert!(process_is_gone(stray), "the stand-in second stage is gone");
    assert_eq!(wait_for_file(&runs, WAIT_SECS).await, b"run\n");
    assert_eq!(host_sockets(&h).len(), 1);
    assert_eq!(host_processes(&h).len(), 1, "one host runs");
    assert_eq!(std::fs::read(&runs).unwrap(), b"run\n", "one agent started");
    let host = agent_host(&h, &id).await;
    let pid = host_process(host.socket()).expect("the host's process serves its socket");
    end_runtime(&host, pid).await;
}
