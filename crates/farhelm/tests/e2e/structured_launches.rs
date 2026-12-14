//! Structured launch forwarding at the process and durable-lifecycle boundary.
//!
//! Compiler tests establish the release catalog's argv vocabulary. This module
//! supplies the complementary evidence that a real owned supervisor launches
//! a fake executable with those literal arguments, keeps the declarative
//! selection in its create/list/store projections, and starts a later process
//! generation from the same frozen bundle when Restart is available. The
//! OpenCode fake also checks its environment. The fake programs are shell
//! wrappers around the shipped multi-call test binary. Their private Bash
//! login home and explicitly pinned child shell keep vendor executables and
//! the test runner's configuration outside the proof.

use crate::agent_relay::{SessionPeer, credential_for};
use crate::harness::*;
use farhelm_helm::CreateExtras;
use farhelm_proto::{ControlMsg, LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection};

/// An owned named executable plus the working directory it must outlive.
///
/// Each wrapper stands in for one vendor executable. The launch declares
/// the harness, and the fake agent gives the test a deterministic post-exec
/// readiness and argv witness.
pub(crate) struct FakeHarness {
    bin: farhelm_teststate::TestDir,
    home: farhelm_teststate::TestDir,
    work: farhelm_teststate::TestDir,
    bash: std::path::PathBuf,
}

impl FakeHarness {
    /// Working directory retained for every process generation in this fixture.
    pub(crate) fn work(&self) -> &std::path::Path {
        self.work.path()
    }

    /// A real helm compiles the bare name. Give both login and noninteractive
    /// Bash the private profile in case the system login profile resets HOME.
    /// Farhelm prepends its own directory, so check that one separately.
    pub(crate) fn grok_environment(&self) -> [(&'static str, std::ffi::OsString); 4] {
        assert!(
            !std::path::Path::new(farhelm_bin())
                .with_file_name("grok")
                .try_exists()
                .unwrap()
        );
        [
            ("HOME", self.login_home_with_setup("unset BASH_ENV")),
            ("SHELL", self.bash_shell()),
            (
                "BASH_ENV",
                self.home.path().join(".bash_profile").into_os_string(),
            ),
            ("GROK_HOME", self.home.path().join(".grok").into_os_string()),
        ]
    }

    /// An absolute path also works on a supervisor with no private PATH.
    pub(crate) fn grok_program(&self) -> std::path::PathBuf {
        self.bin.path().join("grok")
    }

    /// The fixture's own `cursor-agent`, by absolute path. A command that names
    /// it this way cannot start an installed Cursor, whatever PATH the
    /// session's shell ends up with.
    pub(crate) fn cursor_program(&self) -> std::path::PathBuf {
        self.bin.path().join("cursor-agent")
    }

    /// Replace the executable while its previous child is answering input.
    /// Only a probe of this replacement leaves the returned marker, so an
    /// unrelated refusal can't satisfy a pre-stop compatibility check.
    pub(crate) fn downgrade_grok(&self) -> std::path::PathBuf {
        let marker = self.bin.path().join("downgrade-probed");
        assert!(!marker.try_exists().unwrap());
        std::fs::write(
            self.grok_program(),
            format!(
                r#"#!/bin/sh
[ "$#" = 1 ] && [ "$1" = --version ] || exit 91
: > {} || exit 92
printf '%s\n' 'grok 1.0.106'
"#,
                shell_words::quote(marker.to_str().unwrap()),
            ),
        )
        .unwrap();
        marker
    }

    /// How many times the fake `codex` has been run as Codex's home probe
    /// (`app-server …`), answered or not.
    pub(crate) fn codex_home_probes(&self) -> usize {
        match std::fs::read_to_string(self.bin.path().join(CODEX_HOME_PROBES)) {
            Ok(lines) => lines.lines().count(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
            Err(error) => panic!("read the fake Codex's probe log: {error}"),
        }
    }

    /// Configure the fixture-owned login home to find these fake harnesses.
    ///
    /// The production launcher deliberately uses a login shell, which may
    /// rebuild `PATH` and discard a supervisor child's inherited value.
    /// A private profile exercises that real shell behavior while keeping
    /// the fake names out of the test process and the operator's home.
    pub(crate) fn login_home_with_fake_path(&self) -> std::ffi::OsString {
        self.login_home_with_setup("")
    }

    /// `seams` with sessions launched through this fixture's login shell: its
    /// verified Bash, as both the supervisor's launch shell and the session's
    /// `SHELL`, and its private login home, whose `PATH` finds the fake
    /// executables by name ([`Self::login_home_with_fake_path`]).
    ///
    /// Any test that starts a Codex session with Farhelm's per-session
    /// profile (hooks on, the default, are enough) needs this or its own
    /// equivalent, even when its agent is not one of this fixture's fakes.
    /// Before such a launch the shim asks Codex where its home is, and a
    /// custom command's question goes to plain `codex` on the login shell's
    /// `PATH` (R-3E2NR). Without a fixture login shell that question reaches
    /// whatever `codex` the developer's own login shell finds, real Codex
    /// included, or none at all, and a question nobody answers fails the
    /// launch. This fixture's fake `codex` answers it the way Codex does
    /// ([`CODEX_HOME_PROBE_ANSWER`]) and logs it
    /// ([`Self::codex_home_probes`]), so a test can also show that the
    /// question reached the fake.
    pub(crate) fn login_shell_seams(&self, mut seams: SupervisorSeams) -> SupervisorSeams {
        assert!(
            !seams
                .launch_env
                .iter()
                .any(|(name, _)| name == "HOME" || name == "SHELL"),
            "premise: the test has not chosen its own login shell: {:?}",
            seams.launch_env
        );
        let shell = self.bash_shell().to_string_lossy().into_owned();
        seams.launch_env.extend([
            (
                "HOME".to_string(),
                self.login_home_with_fake_path()
                    .to_string_lossy()
                    .into_owned(),
            ),
            ("SHELL".to_string(), shell.clone()),
        ]);
        seams.launch_shell = Some(shell);
        seams
    }

    /// Set up the target environment after the system login profile has run.
    /// Only fixture-owned shell source belongs here.
    fn login_home_with_setup(&self, setup: &str) -> std::ffi::OsString {
        std::fs::write(
            self.home.path().join(".bash_profile"),
            format!(
                "export PATH={}:$PATH\n{setup}\n",
                shell_words::quote(&self.bin.path().to_string_lossy())
            ),
        )
        .expect("write fixture login profile");
        self.home.path().as_os_str().to_os_string()
    }

    /// Return the fixture's verified Bash executable for the supervisor child.
    ///
    /// The production launcher intentionally respects `SHELL`. Pinning the
    /// discovered executable here makes `.bash_profile` a fixture premise,
    /// rather than accidentally relying on whichever interactive shell ran
    /// the test process.
    pub(crate) fn bash_shell(&self) -> std::ffi::OsString {
        self.bash.as_os_str().to_os_string()
    }

    /// Build a literal argv for one fake vendor entry point.
    ///
    /// The option tail follows the fake-agent script because the multi-call
    /// fixture reserves its leading word for `fake-agent`; the
    /// captured process still receives every option as a distinct argv value.
    pub(crate) fn invocation(&self, selection: &LaunchSelection) -> String {
        self.invocation_with_script(selection, "claude-record")
    }

    /// Build a launch with an explicitly selected fixture script.
    ///
    /// Keeping the script as an argv value avoids rewriting a shell-quoted
    /// invocation when a test needs the report-driven fixture variant.
    fn invocation_with_script(&self, selection: &LaunchSelection, script: &str) -> String {
        let mut argv = vec![
            self.bin
                .path()
                .join(match selection.harness {
                    LaunchHarness::Codex => "codex",
                    LaunchHarness::Claude => "claude",
                    LaunchHarness::Muse => "muse",
                    LaunchHarness::Goose => "goose",
                    LaunchHarness::Pi => "pi",
                    LaunchHarness::Omp => "omp",
                    LaunchHarness::OpenCode => "opencode",
                    LaunchHarness::GrokBuild => "grok",
                    LaunchHarness::Antigravity => "agy",
                    LaunchHarness::Cursor
                    | LaunchHarness::Grok
                    | LaunchHarness::Bash
                    | LaunchHarness::Zsh
                    | LaunchHarness::Custom
                    | LaunchHarness::AntigravityAcp => {
                        unreachable!("the vendor fixture covers built-in agent executables")
                    }
                })
                .to_string_lossy()
                .into_owned(),
            "fake-agent".to_string(),
            "--script".to_string(),
            // Fixture scripts emit ARGV_MARKER. Their private home keeps any
            // incidental record write owned by this fixture and outside real
            // agent state.
            script.to_string(),
            "--record-home".to_string(),
            self.home.path().to_string_lossy().into_owned(),
        ];
        if selection.harness.is_grok_build() {
            // The compiler owns exact ordering; this process fixture pins the
            // ownership flag's survival through the supervisor boundary.
            argv.push("--no-leader".to_string());
        }
        if let Some(model) = &selection.model {
            match selection.harness {
                LaunchHarness::Codex => argv.extend(["-m".to_string(), model.clone()]),
                LaunchHarness::Claude
                | LaunchHarness::Muse
                | LaunchHarness::Goose
                | LaunchHarness::Pi
                | LaunchHarness::Antigravity => argv.extend(["--model".to_string(), model.clone()]),
                // OMP compiles the provider-qualified form its CLI's
                // resolver documents; the fixture mirrors that shape so a
                // forwarded argv reads like a real compiled launch.
                LaunchHarness::Omp => argv.extend([
                    "--provider".to_string(),
                    "openrouter".to_string(),
                    "--model".to_string(),
                    model.clone(),
                ]),
                LaunchHarness::Cursor
                | LaunchHarness::OpenCode
                | LaunchHarness::Grok
                | LaunchHarness::GrokBuild
                | LaunchHarness::Bash
                | LaunchHarness::Zsh
                | LaunchHarness::Custom
                | LaunchHarness::AntigravityAcp => {
                    unreachable!("the fixture has no model flag for this launch type")
                }
            }
        }
        if let Some(effort) = &selection.effort {
            match selection.harness {
                LaunchHarness::Codex => argv.extend([
                    "-c".to_string(),
                    format!("model_reasoning_effort={}", effort.as_cli_arg()),
                ]),
                LaunchHarness::Claude | LaunchHarness::Antigravity => {
                    argv.extend(["--effort".to_string(), effort.as_cli_arg().to_string()])
                }
                LaunchHarness::Muse => argv.extend([
                    "--reasoning-effort".to_string(),
                    effort.as_cli_arg().to_string(),
                ]),
                // Goose carries effort in `GOOSE_THINKING_EFFORT`, outside
                // the executable argv this fixture records.
                LaunchHarness::Goose => {}
                LaunchHarness::Pi | LaunchHarness::Omp => {
                    argv.extend(["--thinking".to_string(), effort.as_cli_arg().to_string()])
                }
                LaunchHarness::OpenCode => unreachable!("OpenCode has no supported effort"),
                LaunchHarness::Cursor => unreachable!("Cursor has no supported effort"),
                LaunchHarness::Grok
                | LaunchHarness::GrokBuild
                | LaunchHarness::Bash
                | LaunchHarness::Zsh
                | LaunchHarness::Custom
                | LaunchHarness::AntigravityAcp => {
                    unreachable!("the fixture has no effort flag for this launch type")
                }
            }
        }
        if selection.permissions == Some(LaunchPermission::Yolo) {
            let flag = match selection.harness {
                LaunchHarness::Codex | LaunchHarness::Muse => Some("--yolo"),
                LaunchHarness::Claude | LaunchHarness::Antigravity => {
                    Some("--dangerously-skip-permissions")
                }
                LaunchHarness::OpenCode => Some("--auto"),
                LaunchHarness::GrokBuild => Some("--always-approve"),
                LaunchHarness::Cursor
                | LaunchHarness::Grok
                | LaunchHarness::Goose
                | LaunchHarness::Pi
                | LaunchHarness::Omp
                | LaunchHarness::Bash
                | LaunchHarness::Zsh
                | LaunchHarness::Custom
                | LaunchHarness::AntigravityAcp => None,
            };
            if let Some(flag) = flag {
                argv.push(flag.to_string());
            }
        }
        // OMP carries its permission as one explicit approval-mode flag; the
        // omitted default is YOLO. This fixture builds supervisor inputs, not
        // helm requests; compiler tests separately prove helm normalization.
        if selection.harness == LaunchHarness::Omp {
            match selection.permissions {
                Some(LaunchPermission::Yolo) | None => {
                    argv.extend(["--approval-mode".to_string(), "yolo".to_string()])
                }
                Some(LaunchPermission::Approve) => {
                    argv.extend(["--approval-mode".to_string(), "always-ask".to_string()])
                }
                _ => {}
            }
        }
        shell_words::join(argv)
    }

    /// Build the same launch while selecting the hook-reporting fixture.
    ///
    /// The report-driven restart tests need the fixture's explicit
    /// `report <id>` command. Keeping this as a variant of the ordinary
    /// invocation preserves the exact structured argv while changing only the
    /// fixture script used to exercise identity admission.
    pub(crate) fn hook_invocation(&self, selection: &LaunchSelection) -> String {
        self.invocation_with_script(selection, "hook-report")
    }
}

/// The fake `codex`'s answer to Codex's home probe: the one JSON-RPC line
/// `codex app-server --listen stdio://` sends back for `initialize`, naming
/// the home Codex itself would resolve from its environment. A wrapper that
/// changes `CODEX_HOME` before running the fake therefore changes the answer,
/// exactly as it would for the real program.
const CODEX_HOME_PROBE_ANSWER: &str =
    r#"printf '{"id":0,"result":{"codexHome":"%s"}}\n' "${CODEX_HOME:-$HOME/.codex}""#;

/// The file in the fixture's executable directory where the fake `codex`
/// logs one line per home probe.
const CODEX_HOME_PROBES: &str = "codex.home-probes";

/// Create the named fixture entry points without changing PATH.
///
/// Each wrapper emits a monotonic, per-harness generation before handing its
/// original argv to the shipped fake-agent binary. A restart can retain old
/// terminal scrollback, so a plain readiness marker would let a predecessor
/// satisfy a successor assertion. The wrapper's counter makes that mistake
/// observable without changing the test process environment.
pub(crate) fn fake_harness() -> FakeHarness {
    fake_harness_with_script("claude-record")
}

/// Select the same fake behavior for direct creates and compiled vendor names.
///
/// A restart-with launch uses the vendor wrapper without the fixture's leading
/// subcommand. Report-driven tests therefore need that wrapper to select the
/// report script too, rather than silently reverting to the record script.
pub(crate) fn fake_harness_with_script(script: &str) -> FakeHarness {
    let bin = farhelm_teststate::tempdir().expect("fixture executable directory");
    let home = farhelm_teststate::tempdir().expect("structured launch agent home");
    // Count even a failed check as an invocation. A conflict must stop the
    // launch before the fake sees anything. Keep both values off the terminal.
    let check_opencode = r#"
if [ "${EXPECTED_OPENCODE_CONFIG?missing test expectation}" != "${OPENCODE_CONFIG_CONTENT?missing inline setting}" ]; then
  echo 'unexpected OpenCode configuration' >&2
  exit 1
fi"#;
    for (name, check) in [
        ("codex", ""),
        ("claude", ""),
        ("muse", ""),
        ("opencode", check_opencode),
        // The same-protocol payload below and ordinary user commands can
        // still run this name. Keep both on the fixture's own executable.
        ("cursor-agent", ""),
        ("grok", ""),
        ("agy", ""),
    ] {
        let executable = bin.path().join(name);
        let counter = bin.path().join(format!("{name}.generation"));
        // A version probe precedes the first real invocation. Counting it
        // as a launch would hide both missing and duplicate generations.
        // Codex's is the home probe a launch with a per-launch profile runs
        // first (`app-server --listen stdio://`, R-T7RS3): answered the way
        // Codex answers it, with the home Codex would resolve, so it neither
        // counts as a launch nor holds the probe until its deadline. Each
        // probe also leaves a line in `codex.home-probes`
        // ([`FakeHarness::codex_home_probes`]), so a test can tell a probe
        // that answered from one that never ran.
        let probe = match name {
            "grok" => r#"if [ "$#" = 1 ] && [ "$1" = --version ]; then
  printf '%s\n' 'grok 2.0.15 (f5c6f2a85b5a, public 1.0.106) [unified]'
  exit 0
fi"#
            .to_string(),
            "codex" => format!(
                r#"if [ "$1" = app-server ]; then
  printf 'probe\n' >> {}
  IFS= read -r _
  {answer}
  exit 0
fi"#,
                shell_words::quote(&bin.path().join(CODEX_HOME_PROBES).to_string_lossy()),
                answer = CODEX_HOME_PROBE_ANSWER,
            ),
            _ => String::new(),
        };
        std::fs::write(
            &executable,
            format!(
                r#"#!/bin/sh
{probe}
counter={}
generation=0
if [ -f "$counter" ]; then
  IFS= read -r generation < "$counter"
fi
generation=$((generation + 1))
printf '%s\n' "$generation" > "$counter"
{check}
printf 'STRUCTURED-LAUNCH-GENERATION:%s\n' "$generation"
printf 'STRUCTURED-LAUNCH-ARGV-HEX:'
printf '%s\0' "$@" | od -An -tx1 | tr -d ' \n'
printf '\n'
if [ "$1" = fake-agent ]; then
  exec {} "$@"
fi
exec {} fake-agent --script {} --record-home {} "$@"
"#,
                shell_words::quote(&counter.to_string_lossy()),
                shell_words::quote(fixtures_bin()),
                shell_words::quote(fixtures_bin()),
                shell_words::quote(script),
                shell_words::quote(&home.path().to_string_lossy()),
            ),
        )
        .expect("write structured fake executable");
        let mut permissions = std::fs::metadata(&executable)
            .expect("read structured fake executable permissions")
            .permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
        std::fs::set_permissions(&executable, permissions)
            .expect("make structured fake executable runnable");
    }
    let bash = std::process::Command::new("bash")
        .env_remove("BASH_ENV")
        .args(["-c", "command -v bash"])
        .output()
        .expect("discover Bash for the owned login-shell fixture");
    assert!(bash.status.success(), "Bash discovery must succeed");
    let bash = std::path::PathBuf::from(
        String::from_utf8(bash.stdout)
            .expect("Bash path is UTF-8")
            .trim(),
    );
    assert!(
        bash.is_absolute() && bash.is_file(),
        "discovered Bash must be an executable path: {bash:?}"
    );
    assert!(
        std::os::unix::fs::PermissionsExt::mode(
            &std::fs::metadata(&bash)
                .expect("read discovered Bash metadata")
                .permissions()
        ) & 0o111
            != 0,
        "discovered Bash must be executable: {bash:?}"
    );
    FakeHarness {
        bin,
        home,
        work: farhelm_teststate::tempdir().expect("structured launch workdir"),
        bash,
    }
}

/// An agent launch of `selection` whose commands run `invocation` (a fake
/// vendor entry point) where the helm would run the vendor's program: the
/// start command is `invocation` then `{farhelm_args}`, and the resume
/// command adds the agent type's resume selector before `{farhelm_args}`,
/// exactly the shape the helm's compiler composes (its own tests pin that
/// table) around a program this fixture controls.
pub(crate) fn fake_agent_launch(
    invocation: &str,
    selection: LaunchSelection,
) -> farhelm_proto::SessionLaunch {
    let argv = shell_words::split(invocation).expect("a fixture invocation splits");
    let suffix: Option<&[&str]> = match selection.harness {
        LaunchHarness::Claude => Some(&["--resume"]),
        LaunchHarness::Codex | LaunchHarness::Muse => Some(&["resume"]),
        LaunchHarness::Goose => Some(&["--resume", "--session-id"]),
        LaunchHarness::Pi => Some(&["--session"]),
        LaunchHarness::Omp | LaunchHarness::Grok | LaunchHarness::GrokBuild => Some(&["--resume"]),
        LaunchHarness::Antigravity => Some(&["--conversation"]),
        LaunchHarness::Cursor
        | LaunchHarness::OpenCode
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom
        | LaunchHarness::AntigravityAcp => None,
    };
    let resume = suffix.map(|suffix| {
        let mut resume = argv.clone();
        resume.extend(suffix.iter().map(|element| element.to_string()));
        resume.push("{conversation}".to_string());
        resume.push("{farhelm_args}".to_string());
        resume
    });
    let mut start = argv;
    start.push("{farhelm_args}".to_string());
    farhelm_proto::SessionLaunch::Agent {
        custom_reporting: None,
        selection,
        start,
        resume,
    }
}

/// Launch one frozen structured bundle in a real terminal host.
async fn launch(
    h: &Harness,
    fixture: &FakeHarness,
    selection: LaunchSelection,
) -> farhelm_proto::SessionInfo {
    h.client
        .create_session_with_extras(
            &fixture.work.path().to_string_lossy(),
            fake_agent_launch(&fixture.invocation(&selection), selection),
            None,
            WIDE_COLS,
            ROWS,
            CreateExtras::default(),
        )
        .await
        .expect("structured create")
}

/// A requested generation's decoder outcome.
///
/// An attach may cut across a wrapper's output, so incomplete terminal text is
/// pending rather than an assertion failure to catch in a polling loop.
#[derive(Debug)]
enum GenerationArgv {
    Pending,
    Ready(String),
    Error(String),
}

/// Wait for a complete wrapper/fake-agent successor boundary on one attachment.
///
/// Replay remains context, but a predecessor READY cannot satisfy this wait:
/// the requested generation must contain its own wrapper argv, fake argv, and
/// post-exec READY before the decoder accepts it. The buffer is attach
/// replay followed by live bytes, and the replay carries terminal rows:
/// positioning escapes, width padding, and — when the snapshot lands
/// mid-render — a payload-less argv prefix row ahead of the live complete
/// witness. The decoder normalizes rows to text first, then resolves to
/// the most recent witness, joins its payload across the replay's
/// not-yet-rendered rows, and treats an empty decode as a payload still
/// in flight rather than a bare launch.
async fn wait_for_generation_argv(
    stream: &mut TermStream,
    observed: &mut Vec<u8>,
    session: &str,
    generation: u32,
) -> String {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    loop {
        match decode_generation_argv(observed, session, generation) {
            GenerationArgv::Ready(argv) => return argv,
            GenerationArgv::Error(error) => panic!("{error}"),
            GenerationArgv::Pending => {}
        }
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        match tokio::time::timeout(remaining, stream.recv()).await {
            Ok(Some(TermEvent::Data(bytes))) => {
                append_transcript(stream.is_grid(), observed, &bytes)
            }
            Ok(Some(TermEvent::ReplayComplete)) => {}
            Ok(Some(TermEvent::Detached(reason))) => panic!(
                "session {session}'s generation {generation} detached ({reason}) before its complete post-exec boundary; transcript:\n{}",
                String::from_utf8_lossy(observed)
            ),
            Ok(None) => panic!(
                "session {session}'s generation {generation} closed before its complete post-exec boundary; transcript:\n{}",
                String::from_utf8_lossy(observed)
            ),
            Err(_) => panic!(
                "session {session}'s generation {generation} never reached its complete post-exec boundary; transcript:\n{}",
                String::from_utf8_lossy(observed)
            ),
        }
    }
}

/// Read one specified generation's argv only after that generation is ready.
pub(crate) async fn observed_argv(h: &Harness, session: &str, generation: u32) -> String {
    let (channel, replay, mut stream) = h
        .client
        .attach_live(session, WIDE_COLS, ROWS)
        .await
        .expect("attach an owned post-replay observer");
    let mut observed = replay;
    let argv = wait_for_generation_argv(&mut stream, &mut observed, session, generation).await;
    assert_live_exchange(&h.client, channel, &mut stream, session).await;
    argv
}

/// Read an argv witness from either in-process or real-stack owned state.
///
/// Both fixtures read the session through the supervisor's own socket, so
/// keeping the generation boundary here prevents their process evidence
/// from drifting.
pub(crate) async fn observed_argv_in_state(
    state: &std::path::Path,
    session: &str,
    generation: u32,
) -> String {
    let transport = farhelm_supervisor::service::connect(state)
        .await
        .expect("dial the real supervisor for the owned successor attachment");
    let (reader, writer) = tokio::io::split(transport);
    let client = SupervisorClient::start(reader, writer)
        .await
        .expect("handshake the owned successor attachment");
    assert_live_before(&client, session, "before attaching the observer").await;
    let (channel, replay, mut stream) = client
        .attach_live(session, WIDE_COLS, ROWS)
        .await
        .expect("attach an owned post-replay successor observer");
    let mut observed = replay;
    let argv = wait_for_generation_argv(&mut stream, &mut observed, session, generation).await;
    assert_live_exchange(&client, channel, &mut stream, session).await;
    argv
}

/// Prove that the attached fake process still handles input after replay.
///
/// A fresh token prevents an earlier observer's response from satisfying this
/// exchange. Require the fake process's colored response, rather than terminal
/// line-discipline echo, and inspect liveness while the fixture still owns it.
pub(crate) async fn assert_live_exchange(
    client: &SupervisorClient,
    channel: u32,
    stream: &mut TermStream,
    session: &str,
) {
    assert_live_before(client, session, "before the live exchange").await;
    static PROBE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sequence = PROBE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let token = format!("live-{}-{sequence}", std::process::id());
    client
        .send_keys(channel, format!("{token}\r").into_bytes())
        .await;
    let mut live_bytes = Vec::new();
    let response = agent_echo(&token);
    let observed = tokio::time::timeout(
        Duration::from_secs(20),
        wait_for(stream, &mut live_bytes, &response, 30),
    )
    .await;
    assert_live_before(client, session, "after the live exchange").await;
    assert!(
        observed.is_ok(),
        "session {session} did not answer its fresh live probe: {}",
        String::from_utf8_lossy(&live_bytes)
    );
}

/// Fail unless the session's agent lists as live: the supervisor's own
/// reading of its terminal, bounded by the listing
/// request's own timeout.
async fn assert_live_before(client: &SupervisorClient, session: &str, phase: &str) {
    let listing = tokio::time::timeout(Duration::from_secs(30), client.list_sessions())
        .await
        .unwrap_or_else(|_| panic!("the listing {phase} for session {session} timed out"))
        .unwrap_or_else(|error| {
            panic!("the listing {phase} for session {session} failed: {error:#}")
        });
    let status = listing
        .sessions
        .iter()
        .find(|info| info.id == session)
        .map(|info| info.status.clone());
    assert!(
        status.as_ref().is_some_and(|status| status.is_live()),
        "session {session}'s peer was not live {phase}: {status:?}"
    );
}

/// Decode exactly one complete successor boundary without panicking for pending text.
///
/// The buffer mixes attach replay with live bytes, and the replay carries
/// terminal rows rather than the wrapper's byte stream: rows arrive with
/// cursor-positioning escapes, width padding, and carriage returns, and a
/// replay taken mid-render holds a payload-less argv prefix row ahead of
/// the live payload. Normalizing first (via the harness's own pane-text
/// normalizer) strips the escapes and padding so the witness join below
/// reads the text the launch actually printed.
fn decode_generation_argv(observed: &[u8], session: &str, generation: u32) -> GenerationArgv {
    let transcript = normalize_pane_text(observed);
    let marker = format!("STRUCTURED-LAUNCH-GENERATION:{generation}");
    let Some(start) = transcript.rfind(&marker) else {
        return GenerationArgv::Pending;
    };
    let generation_bytes = &transcript[start..];
    if !generation_bytes.contains(ARGV_MARKER) || !generation_bytes.contains(AGENT_READY_MARKER) {
        return GenerationArgv::Pending;
    }
    // Decode the most recent argv witness, not the first: the wrapper prints
    // its `STRUCTURED-LAUNCH-ARGV-HEX:` prefix in one write and the `od`
    // pipeline's payload in a later one, so an attach replay taken between
    // the two holds a payload-less prefix row. That stale row sorts before
    // the live complete witness in this buffer; decoding the first
    // candidate accepts the stale empty row as the generation's argv.
    // This matches how the generation marker itself resolves to its last
    // occurrence: within one generation the witnesses are ordered, oldest
    // first, and the counter makes a repeated generation number observable.
    let hex_prefix = "STRUCTURED-LAUNCH-ARGV-HEX:";
    let Some(hex_start) = generation_bytes.rfind(hex_prefix) else {
        return GenerationArgv::Error(format!(
            "session {session}'s generation {generation} never printed an unambiguous wrapper argv"
        ));
    };
    let mut lines = generation_bytes[hex_start..].lines();
    let first_line = lines
        .next()
        .and_then(|line| line.strip_prefix(hex_prefix))
        .unwrap_or("");
    // Attachment replay contains terminal rows, not the wrapper's
    // original byte stream. A narrow pane can fold this deliberately
    // unambiguous hex witness across physical lines; join only
    // wholly hexadecimal continuation rows, stopping before the
    // fake process's ordinary human-readable output. Blank rows are
    // filtered throughout the run, not just ahead of it: a replay
    // taken while the pipeline still fills the pane holds the prefix
    // row — and any already-rendered payload rows — followed by
    // not-yet-rendered rows, with the live remainder arriving after
    // them textually. Rows below the render point are always blank
    // here — these panes run no cursor-addressing programs, and the
    // launch output never fills the pane — so skipping blanks cannot
    // skip real content, and the hex run past them is this launch's
    // payload. Stopping at the first blank instead would decode a
    // snapshot cut mid-payload as the whole argv.
    let encoded = std::iter::once(first_line.trim())
        .chain(
            lines
                .by_ref()
                .filter(|line| !line.trim().is_empty())
                .take_while(|line| line.trim().bytes().all(|byte| byte.is_ascii_hexdigit()))
                .map(str::trim),
        )
        .collect::<String>();
    // An empty decode is a payload still in flight, never a bare launch:
    // every fixture launch execs with arguments, so only a non-empty
    // witness can complete this generation's boundary.
    if encoded.is_empty() {
        return GenerationArgv::Pending;
    }
    if encoded.len() % 2 != 0 {
        return GenerationArgv::Error("wrapper argv hex has partial bytes".to_string());
    }
    let bytes = (0..encoded.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&encoded[index..index + 2], 16))
        .collect::<Result<Vec<_>, _>>();
    let bytes = match bytes {
        Ok(bytes) => bytes,
        Err(_) => return GenerationArgv::Error("wrapper argv hex is invalid".to_string()),
    };
    // The wrapper NUL-terminates every argument (`printf '%s\0'`), so a
    // complete witness always ends in NUL. A join cut short of the
    // terminator is a truncated snapshot cut, not the generation's argv:
    // staying pending distinguishes the two where the even/odd length
    // check cannot.
    if bytes.last() != Some(&0) {
        return GenerationArgv::Pending;
    }
    let words = bytes
        .split(|byte| *byte == 0)
        .filter(|word| !word.is_empty())
        .map(std::str::from_utf8)
        .collect::<Result<Vec<_>, _>>();
    match words {
        Ok(words) => GenerationArgv::Ready(shell_words::join(words)),
        Err(_) => GenerationArgv::Error("wrapper argv is not UTF-8".to_string()),
    }
}

/// Assert the captured executable argv preserves every explicit choice.
///
/// This intentionally reads the fake process rather than reusing the
/// compiler's expected string. It is the process-boundary witness; compiler
/// unit tests own the exact vendor flag spellings and quoting grammar.
fn assert_forwarded(argv: &str, selection: &LaunchSelection) {
    let words = shell_words::split(argv).expect("fake executable printed shell-safe argv");
    if selection.harness.is_grok_build() {
        assert!(
            words.iter().any(|word| word == "--no-leader"),
            "Grok's tracked ownership flag must reach the executable: {words:?}"
        );
    }
    if let Some(model) = &selection.model {
        let model_flag = match selection.harness {
            LaunchHarness::Codex => "-m",
            LaunchHarness::Claude
            | LaunchHarness::Muse
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Antigravity => "--model",
            LaunchHarness::OpenCode
            | LaunchHarness::Cursor
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom
            | LaunchHarness::AntigravityAcp => {
                unreachable!("the fixture has no model flag for this launch type")
            }
        };
        assert!(
            words.windows(2).any(|pair| pair == [model_flag, model]),
            "model must remain one argv element: {words:?}"
        );
        // OMP's provider intent is explicit in every compiled launch; the
        // fixture mirrors it, so the forwarded argv carries the same pair.
        if selection.harness == LaunchHarness::Omp {
            assert!(
                words
                    .windows(2)
                    .any(|pair| pair == ["--provider", "openrouter"]),
                "OMP's provider qualification must reach the fake executable: {words:?}"
            );
        }
    }
    if let Some(effort) = &selection.effort {
        let expected = match selection.harness {
            LaunchHarness::Codex => format!("model_reasoning_effort={}", effort.as_cli_arg()),
            LaunchHarness::Claude | LaunchHarness::Antigravity => effort.as_cli_arg().to_string(),
            LaunchHarness::Muse => effort.as_cli_arg().to_string(),
            LaunchHarness::Goose => return,
            LaunchHarness::Pi | LaunchHarness::Omp => effort.as_cli_arg().to_string(),
            LaunchHarness::OpenCode => unreachable!("OpenCode has no supported effort"),
            LaunchHarness::Cursor => unreachable!("Cursor has no supported effort"),
            LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom
            | LaunchHarness::AntigravityAcp => {
                unreachable!("the fixture has no effort flag for this launch type")
            }
        };
        let flag = match selection.harness {
            LaunchHarness::Codex => "-c",
            LaunchHarness::Claude | LaunchHarness::Antigravity => "--effort",
            LaunchHarness::Muse => "--reasoning-effort",
            LaunchHarness::Goose => return,
            LaunchHarness::Pi | LaunchHarness::Omp => "--thinking",
            LaunchHarness::OpenCode => unreachable!("OpenCode has no supported effort"),
            LaunchHarness::Cursor => unreachable!("Cursor has no supported effort"),
            LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom
            | LaunchHarness::AntigravityAcp => {
                unreachable!("the fixture has no effort flag for this launch type")
            }
        };
        assert!(
            words
                .windows(2)
                .any(|pair| pair == [flag, expected.as_str()]),
            "effort must reach the fake executable: {words:?}"
        );
    }
    // OMP's permission rides `--approval-mode` with a VALUE, so the pair —
    // not a bare flag — is the process-boundary witness; `always-ask` must
    // never be misread as yolo by a bare-flag check. An omitted permission
    // requires an explicit yolo pair too, independent of compiler output.
    if selection.harness == LaunchHarness::Omp {
        let expected = match selection.permissions {
            Some(LaunchPermission::Yolo) | None => Some("yolo"),
            Some(LaunchPermission::Approve) => Some("always-ask"),
            _ => None,
        };
        let modes: Vec<&str> = words
            .windows(2)
            .filter(|pair| pair[0] == "--approval-mode")
            .map(|pair| pair[1].as_str())
            .collect();
        match expected {
            Some(value) => {
                assert_eq!(
                    modes,
                    vec![value],
                    "OMP's approval-mode pair must match the selection exactly: {words:?}"
                );
            }
            None => {
                assert!(
                    modes.is_empty(),
                    "an unsupported OMP permission must add no approval-mode option: {words:?}"
                );
            }
        }
    }
    if selection.permissions == Some(LaunchPermission::Yolo) {
        let flag = match selection.harness {
            LaunchHarness::Codex | LaunchHarness::Muse => "--yolo",
            LaunchHarness::Claude | LaunchHarness::Antigravity => "--dangerously-skip-permissions",
            LaunchHarness::OpenCode => "--auto",
            LaunchHarness::GrokBuild => "--always-approve",
            LaunchHarness::Cursor
            | LaunchHarness::Grok
            | LaunchHarness::Goose
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom
            | LaunchHarness::AntigravityAcp => return,
        };
        assert!(
            words.iter().any(|word| word == flag),
            "missing YOLO: {words:?}"
        );
    }
}

/// Send the already compiled launch an older helm on this protocol could send.
///
/// The supervisor must still accept it. Only the executable path is private to
/// this test. The named start and prompt must reach the process once and stay
/// out of the reusable command, even when the saved selection omits permission.
/// The caller restarts the supervisor on the resulting database.
pub(crate) async fn launch_saved_cursor(h: &Harness, fixture: &FakeHarness) -> SessionInfo {
    let program = fixture.cursor_program();
    let launch: farhelm_proto::SessionLaunch = serde_json::from_value(serde_json::json!({
        "kind": "agent",
        "selection": {"harness": "cursor", "model": "composer-2.5", "wrapper_prefix": ["env"]},
        "start": ["env", program, "--model", "composer-2.5", "--force", "{farhelm_args}"],
        "resume": null
    }))
    .unwrap();
    let named_start = farhelm_proto::NamedConversationStart {
        conversation: "old-chat".into(),
        argv: vec![
            "env".into(),
            program.to_str().unwrap().into(),
            "--model".into(),
            "composer-2.5".into(),
            "--force".into(),
            "--resume".into(),
            "old-chat".into(),
            "{farhelm_args}".into(),
        ],
    };
    let created = h
        .client
        .create_session_with_extras(
            fixture.work().to_str().unwrap(),
            launch.clone(),
            Some("saved agent".into()),
            WIDE_COLS,
            ROWS,
            CreateExtras {
                prompt: Some("--old prompt".into()),
                named_start: Some(named_start),
                ..Default::default()
            },
        )
        .await
        .expect("a supervisor still runs a compatible helm's compiled Cursor launch");
    assert_eq!(created.launch, launch);
    assert_eq!(created.launch.yolo(), Some(true));
    let argv = observed_argv(h, &created.id, 1).await;
    assert_eq!(
        shell_words::split(&argv).unwrap(),
        [
            "--model",
            "composer-2.5",
            "--force",
            "--resume",
            "old-chat",
            "--",
            "--old prompt"
        ],
    );
    assert_restart_refused(h, &created.id).await;
    created
}

/// A structured choice remains one intent across process generations.
///
/// The executable must see the flags for explicit choices and no flags
/// for omitted ones. The quote, semicolon, and dollar sign in the Codex
/// model ID distinguish literal argv from a shell-interpolated command.
/// The separate OpenCode cases need a real compiled launch to exercise
/// the model guard and the expansion of the argument slot at execution.
/// `launch_saved_cursor` checks that the same slot still expands to
/// nothing for an older launch with the same generic integration.
#[farhelm_testtrace::test]
async fn structured_launches_forward_to_ready_processes_and_survive_a_fresh_generation() {
    let h = harness().await;
    let fixture = fake_harness();
    let defaults = [
        LaunchHarness::Codex,
        LaunchHarness::Claude,
        LaunchHarness::Muse,
        LaunchHarness::GrokBuild,
        LaunchHarness::Antigravity,
    ];

    for harness in defaults {
        let selection = LaunchSelection {
            custom_agent: None,
            permission_flags: None,
            harness,
            model: None,
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let created = launch(&h, &fixture, selection.clone()).await;
        assert_eq!(created.launch.agent_selection(), Some(&selection.clone()));
        let argv = observed_argv(&h, &created.id, 1).await;
        let words = shell_words::split(&argv).expect("default fake argv");
        assert!(
            !words.iter().any(|word| {
                matches!(
                    word.as_str(),
                    "--model" | "--effort" | "--yolo" | "--force" | "--always-approve"
                ) || word.starts_with("model_reasoning_effort=")
            }),
            "default selections must omit structured flags: {words:?}"
        );
    }

    let explicit = [
        LaunchSelection {
            custom_agent: None,
            permission_flags: None,
            harness: LaunchHarness::GrokBuild,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        LaunchSelection {
            custom_agent: None,
            permission_flags: None,
            harness: LaunchHarness::Antigravity,
            model: Some("gemini-4-neon".into()),
            effort: Some(LaunchEffort::Xhigh.into()),
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        LaunchSelection {
            custom_agent: None,
            permission_flags: None,
            harness: LaunchHarness::Codex,
            model: Some("release/candidate'42;$literal".to_string()),
            effort: Some(LaunchEffort::High.into()),
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        LaunchSelection {
            custom_agent: None,
            permission_flags: None,
            harness: LaunchHarness::Claude,
            model: Some("claude-fable-5".to_string()),
            effort: Some(LaunchEffort::High.into()),
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
        LaunchSelection {
            custom_agent: None,
            permission_flags: None,
            harness: LaunchHarness::Muse,
            model: Some("muse-spark-1.3-contributor".to_string()),
            effort: Some(LaunchEffort::Xhigh.into()),
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        },
    ];

    let mut explicit_muse_id = None;
    for selection in explicit {
        let created = launch(&h, &fixture, selection.clone()).await;
        assert_eq!(created.launch.agent_selection(), Some(&selection.clone()));
        // Each explicit case follows a default launch of the same harness.
        let argv = observed_argv(&h, &created.id, 2).await;
        assert_forwarded(&argv, &selection);

        let live = wait_for_live_status(&h.client, &created.id, 30).await;
        assert_eq!(live.launch.agent_selection(), Some(&selection.clone()));
        let stored = SessionStore::open(&h.state.path().join("supervisor.db"), false)
            .await
            .expect("reopen durable store")
            .session(&created.id)
            .await
            .expect("read durable session")
            .expect("created session remains stored");
        assert_eq!(stored.launch.agent_selection(), Some(&selection.clone()));

        // The Grok and Antigravity fixtures have a resume command but
        // have not reported an identity.
        if created.launch.agent_kind().offers_persistent_hooks() {
            assert_eq!(live.restart_offer, farhelm_proto::RestartOffer::NotCaptured);
            assert_restart_refused(&h, &created.id).await;
        }

        if selection.harness == LaunchHarness::Muse {
            explicit_muse_id = Some(created.id.clone());
            // This forwarding fixture supplies the helm's resume shape but
            // never runs Muse's report callback. Tracking must wait for a
            // report rather than treating that saved command as an identity.
            assert_eq!(live.launch.agent_kind(), farhelm_proto::AgentKind::Muse);
            assert!(matches!(
                &live.launch,
                farhelm_proto::SessionLaunch::Agent {
                    resume: Some(_),
                    ..
                }
            ));
            assert_eq!(
                live.restart_offer,
                farhelm_proto::RestartOffer::NotCaptured,
                "Muse supports resume, but this fixture has not reported a conversation"
            );
        }
    }

    let explicit_muse_id = explicit_muse_id.expect("the explicit Muse case was created");
    let muse = h
        .client
        .list_sessions()
        .await
        .expect("list explicit sessions")
        .sessions
        .into_iter()
        .find(|session| session.id == explicit_muse_id)
        .expect("the explicitly created Muse session is listed");
    assert_eq!(muse.id, explicit_muse_id);
    assert_restart_refused(&h, &muse.id).await;
}

/// A crash between reservation and launch must not move hook consent in
/// either direction. Retrying with the opposite setting makes the original
/// decision observable in both the installed file and the stored outcome.
#[farhelm_testtrace::test]
async fn grok_build_retries_use_the_hook_consent_accepted_before_the_crash() {
    use farhelm_proto::PersistentHookSetup;

    for granted in [false, true] {
        let fixture = fake_harness();
        let home = fixture.home.path();
        let grok = home.join("private-grok");
        let hooks = grok.join("hooks/farhelm.json");
        let seams = || SupervisorSeams {
            user_home: Some(home.to_owned()),
            grok_home: Some(grok.clone()),
            ..scopeless_seams()
        };
        let h = harness_with_seams(
            SupervisorTimeouts::default(),
            SupervisorSeams {
                faults: FaultHooks {
                    create_crash: Some(crate::boot_id_durable_outcome::crash_at(
                        CreateStage::AfterRecord,
                    )),
                    ..Default::default()
                },
                ..seams()
            },
        )
        .await;
        let launch = declared_command(
            &format!(
                "{} --no-leader {{farhelm_args}}",
                shell_words::quote(fixture.grok_program().to_str().unwrap())
            ),
            LaunchHarness::GrokBuild,
            None,
        );
        let extras = |consent| CreateExtras {
            intent_key: Some("setup-retry".into()),
            setup_persistent_hooks: consent,
            ..Default::default()
        };
        let cwd = fixture.work().to_str().unwrap();
        h.client
            .create_session_with_extras(cwd, launch.clone(), None, WIDE_COLS, ROWS, extras(granted))
            .await
            .expect_err("crash before hook setup");
        let store = SessionStore::open(&h.state.path().join("supervisor.db"), false)
            .await
            .unwrap();
        let claim = store.reservation("setup-retry").await.unwrap().unwrap();
        assert_eq!(claim.outcome, ReservationOutcome::Pending);
        let row = store.session(&claim.session_id).await.unwrap().unwrap();
        assert_eq!(row.outcome, LastOutcome::Launching);
        assert_eq!(row.setup_persistent_hooks_on_create, granted);
        assert!(!hooks.try_exists().unwrap());
        drop(store);

        let h = h
            .restart_supervisor(|state| async move {
                crate::harness::new_supervisor(
                    &state,
                    farhelm_bin().into(),
                    SupervisorTimeouts::default(),
                    seams(),
                )
                .await
                .unwrap()
            })
            .await;
        let retry = h
            .client
            .create_session_with_extras(
                cwd,
                launch.clone(),
                None,
                WIDE_COLS,
                ROWS,
                extras(!granted),
            )
            .await
            .unwrap();
        assert_eq!(retry.id, claim.session_id);
        assert_eq!(retry.launch, launch);
        assert_eq!(observed_argv(&h, &retry.id, 1).await, "--no-leader");
        let stored = crate::host_restarts::stored_row(h.state.path(), &retry.id).await;
        assert_eq!(stored.launch_hooked, granted);
        assert_eq!(stored.setup_persistent_hooks_on_create, granted);
        if granted {
            assert_eq!(stored.persistent_hook_setup, PersistentHookSetup::Installed);
            let config: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&hooks).unwrap()).unwrap();
            let command = config["hooks"]["SessionStart"][0]["hooks"][0]["command"]
                .as_str()
                .unwrap();
            assert!(
                command.ends_with("internal hook --vendor grok"),
                "{command}"
            );
        } else {
            assert_eq!(
                stored.persistent_hook_setup,
                PersistentHookSetup::NotRequested
            );
            assert!(!hooks.try_exists().unwrap());
        }
    }
}

/// A private login shell with no inherited inline setting. The wrapper
/// can supply one, and the fake checks the exact value after the guard.
/// With no expected value, hide all vendor executables to test a missing
/// OpenCode on a machine that may well have it installed.
async fn opencode_harness(fixture: &FakeHarness, expected: Option<&str>) -> Harness {
    // The launch shim puts Farhelm's own directory ahead of the login PATH.
    let beside_farhelm = std::path::Path::new(farhelm_bin()).with_file_name("opencode");
    assert!(!beside_farhelm.try_exists().unwrap());
    // Supply the same private profile as BASH_ENV in case a system profile
    // resets HOME. It unsets BASH_ENV so the wrapper cannot run it again.
    let profile = fixture.home.path().join(".bash_profile");
    let mut setup = String::from("unset OPENCODE_CONFIG_CONTENT BASH_ENV");
    if expected.is_none() {
        assert!(!fixture.home.path().join("opencode").try_exists().unwrap());
        setup.push_str("\nexport PATH=");
        setup.push_str(&shell_words::quote(&fixture.home.path().to_string_lossy()));
    }
    let home = fixture.login_home_with_setup(&setup);
    let shell = fixture.bash_shell().to_string_lossy().into_owned();
    harness_with_seams(
        SupervisorTimeouts::default(),
        SupervisorSeams {
            launch_env: vec![
                ("HOME".into(), home.to_string_lossy().into_owned()),
                ("SHELL".into(), shell.clone()),
                ("BASH_ENV".into(), profile.to_string_lossy().into_owned()),
                ("OPENCODE_CONFIG_CONTENT".into(), String::new()),
                (
                    "EXPECTED_OPENCODE_CONFIG".into(),
                    expected.unwrap_or_default().into(),
                ),
            ],
            launch_shell: Some(shell),
            ..scopeless_seams()
        },
    )
    .await
}

const OPENCODE_SELECTOR: &str = "ses_$HOME;$(false)*";
const OPENCODE_PROMPT: &str = "ask '$HOME' \"$(false)\" *\n{farhelm_args}";

/// Compile the reusable launch and any one-time inputs the way the helm
/// does. A hand-built fake invocation would bypass the very command that
/// has to survive wrapper quoting and the supervisor's argument expansion.
async fn launch_opencode(
    h: &Harness,
    fixture: &FakeHarness,
    model: Option<&str>,
    wrapper_prefix: Option<Vec<String>>,
    named: bool,
) -> SessionInfo {
    let selection = LaunchSelection {
        custom_agent: None,
        permission_flags: None,
        harness: LaunchHarness::OpenCode,
        model: model.map(str::to_owned),
        effort: None,
        permissions: Some(LaunchPermission::Yolo),
        wrapper_prefix,
        container: None,
        workspace_trust: None,
    };
    let launch = farhelm_helm::compile_agent_launch(selection.clone()).expect("compile OpenCode");
    let mut extras = CreateExtras::default();
    if named {
        extras.named_start = Some(
            farhelm_helm::compile_named_start(&launch, OPENCODE_SELECTOR.into())
                .expect("compile a named OpenCode start"),
        );
        extras.prompt = Some(OPENCODE_PROMPT.into());
    }
    let created = h
        .client
        .create_session_with_extras(
            &fixture.work().to_string_lossy(),
            launch.clone(),
            None,
            WIDE_COLS,
            ROWS,
            extras,
        )
        .await
        .expect("create an OpenCode session");
    assert_eq!(created.launch.agent_selection(), Some(&selection));
    assert_eq!(created.launch, launch);
    created
}

/// OpenCode reads the model from its environment. Both shell boundaries
/// must preserve it and the literal selector and prompt. Only the running
/// process gets the one-time arguments and the standalone flag. Even a
/// named start gives Farhelm no captured conversation to restart.
#[farhelm_testtrace::test]
async fn opencode_forwards_the_selected_model_and_named_start() {
    let fixture = fake_harness();
    let model = r#"zen'"\$HOME;$(false)*"#;
    let expected = r#"{"model":"opencode/zen'\"\\$HOME;$(false)*"}"#;
    let h = opencode_harness(&fixture, Some(expected)).await;
    let wrapper = vec!["env".into(), "-u".into(), "OPENCODE_CONFIG_CONTENT".into()];
    for (generation, prefix, named) in [(1, None, false), (2, None, true), (3, Some(wrapper), true)]
    {
        let created = launch_opencode(&h, &fixture, Some(model), prefix, named).await;
        let argv = shell_words::split(&observed_argv(&h, &created.id, generation).await).unwrap();
        if named {
            assert_eq!(
                argv,
                [
                    "--auto",
                    "--session",
                    OPENCODE_SELECTOR,
                    "--standalone",
                    &format!("--prompt={OPENCODE_PROMPT}")
                ]
            );
        } else {
            assert_eq!(argv, ["--auto", "--standalone"]);
        }

        let live = wait_for_live_status(&h.client, &created.id, 30).await;
        let stored = crate::host_restarts::stored_row(h.state.path(), &created.id).await;
        assert_eq!(live.launch, created.launch);
        assert_eq!(stored.launch, created.launch);
        let start = stored.launch.start_argv().expect("stored start command");
        assert_eq!(start.last().map(String::as_str), Some("{farhelm_args}"));
        assert!(!start.iter().any(|word| word == "--standalone"));
        assert_eq!(live.launch.agent_kind(), farhelm_proto::AgentKind::Generic);
        assert_eq!(stored.captured_conversation, None);
        assert_eq!(
            live.restart_offer,
            farhelm_proto::RestartOffer::NoConversationReporting
        );
        assert_restart_refused(&h, &created.id).await;
    }
}

/// The create reply says nothing about exec. Wait for the host's exit
/// record and let the supervisor classify any shim failure before reading
/// the final status and the diagnostic left on the session's terminal.
/// Shared by the OpenCode refusals and the Codex home probe's.
async fn failed_launch(h: &Harness, id: &str) -> (SessionStatus, String) {
    wait_for_dead_agent(&h.sup, h.state.path(), id).await;
    h.sup.reconcile_for_test().await;
    let ended = wait_for_non_live_status(&h.client, id, 30).await;
    let (_, replay, _) = h
        .client
        .attach_live(id, WIDE_COLS, ROWS)
        .await
        .expect("failed launch keeps its terminal");
    (ended.status, normalize_pane_text(&replay))
}

/// A wrapper can supply denials even on an auto-approving launch. Leaving
/// Model blank must pass those settings through. Choosing a model must
/// stop before OpenCode runs, even for an empty setting, without showing
/// the setting's contents on screen.
#[farhelm_testtrace::test]
async fn opencode_leaves_existing_configuration_to_an_omitted_model() {
    let fixture = fake_harness();
    let expected = r#"{"permission":"deny","marker":"synthetic-secret"}"#;
    let h = opencode_harness(&fixture, Some(expected)).await;
    let configured = vec![
        "env".into(),
        r#"OPENCODE_CONFIG_CONTENT="$EXPECTED_OPENCODE_CONFIG""#.into(),
    ];
    let omitted = launch_opencode(&h, &fixture, None, Some(configured.clone()), false).await;
    let argv = observed_argv(&h, &omitted.id, 1).await;
    assert_eq!(
        shell_words::split(&argv).unwrap(),
        ["--auto", "--standalone"]
    );

    let counter = fixture.bin.path().join("opencode.generation");
    assert_eq!(std::fs::read_to_string(&counter).unwrap(), "1\n");
    let empty = vec!["env".into(), "OPENCODE_CONFIG_CONTENT=".into()];
    for prefix in [configured, empty] {
        let created = launch_opencode(&h, &fixture, Some("grok-4.6"), Some(prefix), false).await;
        let (status, text) = failed_launch(&h, &created.id).await;
        assert!(
            !text.contains("synthetic-secret"),
            "the terminal disclosed the setting"
        );
        assert_eq!(status, SessionStatus::Exited { exit_code: Some(1) });
        assert!(text.contains("OPENCODE_CONFIG_CONTENT is already set"));
        assert!(text.contains("Leave Model blank"));
        assert_eq!(std::fs::read_to_string(&counter).unwrap(), "1\n");
    }
}

/// A missing bare executable is a shim failure. With a model the shim
/// has successfully started the guard, so the user sees the shell's exit
/// and diagnostic instead. Neither case may find a real OpenCode.
#[farhelm_testtrace::test]
async fn missing_opencode_only_exits_once_the_model_guard_runs() {
    let fixture = fake_harness();
    let h = opencode_harness(&fixture, None).await;
    let bare = launch_opencode(&h, &fixture, None, None, false).await;
    let (status, _) = failed_launch(&h, &bare.id).await;
    let SessionStatus::Error { detail, .. } = status else {
        panic!("expected a shim exec failure, got {status:?}");
    };
    assert!(
        detail.contains("exec_failed argv0=opencode errno=2:"),
        "{detail}"
    );

    let guarded = launch_opencode(&h, &fixture, Some("grok-4.6"), None, false).await;
    let (status, text) = failed_launch(&h, &guarded.id).await;
    assert_eq!(
        status,
        SessionStatus::Exited {
            exit_code: Some(127)
        }
    );
    // The shell supplies its own wording and line number. Look for the
    // program name separately from the guard's argv[0] (farhelm-opencode).
    assert!(text.contains(" opencode:"), "{text}");
}

/// Restart of a session that cannot resume is refused as a `Conflict`, and
/// launches nothing: the durable generation does not move.
async fn assert_restart_refused(h: &Harness, id: &str) {
    let before = snapshot_of(h, id).await.generation;
    let error = h
        .client
        .restart_session(id, true)
        .await
        .expect_err("a session that cannot resume must not restart");
    assert_eq!(
        error
            .downcast_ref::<SupervisorError>()
            .expect("the refusal carries its classification")
            .kind(),
        ErrorKind::Conflict
    );
    assert_eq!(
        snapshot_of(h, id).await.generation,
        before,
        "a refused restart opens no relaunch generation"
    );
}

/// Spec: `farhelm spawn --inherit-agent`, relayed from a structured parent
/// session, reaches the helm carrying the parent's own stored launch, filled
/// in by the supervisor in place of whatever the session sent.
///
/// Why: inheritance now goes through the helm so the user is asked (R-RS4TZ),
/// and the card and the agent YOLO rule judge the launch the supervisor puts
/// here. This drives the real relay hop at the process boundary, through a
/// scripted owning helm, rather than trusting a request body built in a test.
#[farhelm_testtrace::test]
async fn explicit_spawn_inheritance_relays_the_parents_stored_launch() {
    use farhelm_proto::launcher::{TemplateDestination, TemplateFields};
    use farhelm_proto::{AgentOutcome, AgentReply, AgentSession, AgentVerb, SpawnPlacement};
    let h = harness().await;
    let fixture = fake_harness();
    let selection = LaunchSelection {
        custom_agent: None,
        permission_flags: None,
        harness: LaunchHarness::Codex,
        model: Some("gpt-6-astra".to_string()),
        effort: Some(LaunchEffort::High.into()),
        permissions: Some(LaunchPermission::Yolo),
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
    };
    let parent = launch(&h, &fixture, selection.clone()).await;
    assert_forwarded(&observed_argv(&h, &parent.id, 1).await, &selection);
    let cwd = fixture.work.path().to_string_lossy().into_owned();

    let handler = crate::agent_relay::ScriptedHandler::answering(AgentReply::Created {
        session: AgentSession {
            id: "relayed-child".to_string(),
            host_id: "1".to_string(),
            host: None,
            title: "structured child".to_string(),
            cwd: cwd.clone(),
            agent: "codex".to_string(),
            status: String::new(),
            current: false,
            restart_offer: Default::default(),
            stale: false,
        },
    });
    let _helm = crate::agent_relay::connect_helm(&h.sup, handler.clone()).await;
    let token = credential_for(&h, &parent.id).await;
    let mut peer = SessionPeer::connect(&h.sup, &parent.id, &token).await;
    let reply = peer
        .ask(
            &parent.id,
            AgentVerb::Create {
                conversation: None,
                host: None,
                templates: Vec::new(),
                edits: TemplateFields {
                    destination: Some(TemplateDestination::Folder(cwd)),
                    name: Some("structured child".to_string()),
                    ..Default::default()
                },
                intent_key: None,
                confirm_yolo: false,
                spawn: Some(SpawnPlacement {
                    parent: Some(parent.id.clone()),
                    inherit_agent: true,
                    inherited_launch: Some(Box::new(farhelm_proto::SessionLaunch::plain_command(
                        "forged-by-the-session",
                    ))),
                }),
            },
        )
        .await;
    assert!(
        matches!(
            &reply,
            ControlMsg::AgentResponse {
                outcome: AgentOutcome::Ok { .. },
                ..
            }
        ),
        "the scripted helm's answer reaches the session: {reply:?}"
    );
    let asked = handler.asked.lock().unwrap().clone();
    let [
        (
            asking,
            AgentVerb::Create {
                spawn: Some(placement),
                ..
            },
        ),
    ] = asked.as_slice()
    else {
        panic!("exactly one relayed spawn: {asked:?}");
    };
    assert_eq!(asking, &parent.id);
    assert!(placement.inherit_agent);
    assert_eq!(
        placement.inherited_launch.as_deref(),
        Some(&parent.launch),
        "the supervisor's own stored launch, not the session's"
    );
    assert_eq!(
        placement
            .inherited_launch
            .as_ref()
            .and_then(|launch| launch.agent_selection()),
        Some(&selection)
    );
}

/// Spec: a session-authenticated `CreateSession`, whatever it carries, is
/// refused at the process boundary as unauthorized and leaves no child.
///
/// Why: a session's spawns all go through the helm, which asks the user. A
/// create a session could still have its own supervisor answer would be a
/// spawn nobody was asked about (R-RS4TZ).
#[farhelm_testtrace::test]
async fn restricted_raw_data_is_refused() {
    let h = harness().await;
    let fixture = fake_harness();
    let selection = LaunchSelection {
        custom_agent: None,
        permission_flags: None,
        harness: LaunchHarness::Codex,
        model: Some("gpt-6-astra".to_string()),
        effort: Some(LaunchEffort::High.into()),
        permissions: Some(LaunchPermission::Yolo),
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
    };
    let parent = launch(&h, &fixture, selection.clone()).await;
    assert_forwarded(&observed_argv(&h, &parent.id, 1).await, &selection);
    let token = credential_for(&h, &parent.id).await;
    let mut peer = SessionPeer::connect(&h.sup, &parent.id, &token).await;

    for (launch, inherit_agent) in [
        (
            Some(fake_agent_launch(
                &fixture.invocation(&selection),
                selection.clone(),
            )),
            false,
        ),
        (None, true),
    ] {
        let raw_reply = peer
            .control(ControlMsg::CreateSession {
                bulk_replace: None,
                extra_instructions: None,
                setup_persistent_hooks: false,
                prompt: None,
                named_start: None,
                req_id: 1,
                parent: Some(parent.id.clone()),
                cwd: fixture.work.path().to_string_lossy().into_owned(),
                launch,
                inherit_agent,
                title: Some("raw override".to_string()),
                cols: WIDE_COLS,
                rows: ROWS,
                intent_key: Some("structured-parent-raw-override".to_string()),
                confirm_yolo: false,
                github_checkout: None,
                key_lives_with_session: false,
                request_fingerprint: None,
            })
            .await;
        let ControlMsg::Error {
            req_id: 1,
            kind: farhelm_proto::ErrorKind::Unauthorized,
            message,
            ..
        } = raw_reply
        else {
            panic!("a restricted create must be refused: {raw_reply:?}");
        };
        assert!(message.contains("asks the user"), "{message}");
    }
    let sessions = h
        .client
        .list_sessions()
        .await
        .expect("list after raw refusal")
        .sessions;
    assert_eq!(sessions.len(), 1, "a refused raw request creates no child");
    assert_eq!(sessions[0].id, parent.id);
}

/// Spec: a stored session whose launch is a directly integrated agent's
/// (Antigravity (ACP)) loads through an ordinary supervisor restart, and a
/// plain Restart of it, with no conversation ever reported, is refused as a
/// conflict saying the session cannot be restarted (R-H4XZZ); the session
/// stays listed with its launch unchanged and can be deleted. An `Attach` of
/// its agent terminal that asks for the grid stream is refused as an invalid
/// request naming the terminal's own stream, `direct_agent` (R-HJEGZ).
///
/// Why: a direct agent resumes over its protocol, so its Restart is offered
/// exactly when its protocol reported a conversation. Plain Restart reads
/// the launch from the stored row rather than from the request, so the
/// refusal must come from the stored launch's own offer, before anything is
/// stopped or a generation is opened. The row is seeded by rewriting a
/// created session's stored launch, which also gives it a terminal agent's
/// host row: the offer is decided by the launch, not by the host the row
/// records. The same row reaches the attach handler's stream-mismatch
/// branch, which a client never reaches on its own because it only asks
/// for the stream its session's kind has. The fake-ACP suite
/// (`direct_agents.rs`) covers the Restarts that succeed.
#[farhelm_testtrace::test]
async fn a_stored_direct_agent_session_without_a_conversation_refuses_a_plain_restart() {
    let h = harness_with_seams(SupervisorTimeouts::default(), scopeless_seams()).await;
    let cwd = farhelm_teststate::tempdir().expect("workdir");
    let session = h
        .client
        .create_session(cwd.path().to_str().unwrap(), "true", None, WIDE_COLS, ROWS)
        .await
        .expect("create the session whose row is rewritten");
    let direct = farhelm_proto::SessionLaunch::Agent {
        custom_reporting: None,
        selection: LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::AntigravityAcp,
            model: None,
            effort: None,
            permissions: None,
            permission_flags: None,
            wrapper_prefix: None,
            workspace_trust: None,
            container: None,
        },
        start: vec!["agy".into(), "acp".into()],
        resume: None,
    };
    // The rewrite happens between the old supervisor's retirement and the new
    // one's start, so no running supervisor holds the store while it changes
    // and the new one reads the row only as stored.
    let rewritten = (serde_json::to_string(&direct).unwrap(), session.id.clone());
    let h = h
        .restart_supervisor(|state| async move {
            let conn = farhelm_supervisor::db::open_private_existing(
                &state.join("supervisor.db"),
                "direct agent fixture",
            )
            .expect("open the stopped supervisor's store");
            assert_eq!(
                conn.execute(
                    "UPDATE sessions SET session_launch = ?1 WHERE id = ?2",
                    [rewritten.0, rewritten.1],
                )
                .expect("rewrite the stored launch"),
                1
            );
            drop(conn);
            crate::harness::new_supervisor(
                &state,
                farhelm_bin().into(),
                SupervisorTimeouts::default(),
                scopeless_seams(),
            )
            .await
            .expect("the restarted supervisor loads the rewritten row")
        })
        .await;
    let stored_launch = |listed: farhelm_helm::SessionListing| {
        listed
            .sessions
            .into_iter()
            .find(|row| row.id == session.id)
            .expect("the session is still listed")
            .launch
    };
    assert_eq!(
        stored_launch(h.client.list_sessions().await.expect("list")),
        direct,
        "premise: the direct agent launch loaded through restart"
    );

    let error = h
        .client
        .restart_session(&session.id, true)
        .await
        .expect_err("a plain Restart of a direct agent session must be refused");
    assert!(
        error.to_string().contains("cannot be restarted"),
        "{error:#}"
    );
    assert_eq!(
        error
            .downcast_ref::<SupervisorError>()
            .expect("a refusal carries a SupervisorError")
            .kind(),
        farhelm_proto::ErrorKind::Conflict
    );
    assert_eq!(
        stored_launch(h.client.list_sessions().await.expect("list")),
        direct,
        "a refused Restart leaves the stored launch as it was"
    );

    // A raw peer, because the client only ever asks for the stream the
    // session's kind has; this asks for the other one.
    let mut peer = RawPeer::connect(&h.sup).await;
    peer.control(&ControlMsg::Attach {
        req_id: 1,
        session_id: session.id.clone(),
        channel: 7,
        cols: 80,
        rows: 24,
        terminal: TerminalSelector::Agent,
        lease: "grid-lease".to_string(),
        if_unowned: false,
        stream: farhelm_proto::StreamKind::Grid,
    })
    .await;
    let reply = peer.next_control(15).await;
    let ControlMsg::Error {
        req_id: 1,
        kind: ErrorKind::InvalidRequest,
        message,
        ..
    } = reply
    else {
        panic!(
            "a grid attach of a direct agent terminal must be refused as a bad request: {reply:?}"
        );
    };
    assert!(
        message.contains("streams as direct_agent, not grid"),
        "the mismatch branch names the terminal's own stream: {message}"
    );

    h.client
        .delete_session(&session.id)
        .await
        .expect("a refused session can still be deleted");
}

#[cfg(test)]
mod decoder_tests {
    use super::*;

    /// Encode argv words the way the fixture wrapper's `od` pipeline does,
    /// including its trailing NUL: the wrapper prints `printf '%s\0' "$@"`,
    /// so every argument — including the last — is NUL-terminated, and the
    /// decoder requires that terminator as its completeness witness.
    ///
    /// Building the witness from words instead of pasting hex keeps the
    /// regression transcripts readable and proves the expectation against the
    /// same NUL-joined grammar the decoder parses.
    fn hex_of(words: &[&str]) -> String {
        let mut joined = words.join("\0");
        joined.push('\0');
        joined.bytes().map(|byte| format!("{byte:02x}")).collect()
    }

    /// A stale payload-less prefix row must not satisfy the generation wait.
    ///
    /// The wrapper prints its `STRUCTURED-LAUNCH-ARGV-HEX:` prefix in one
    /// write and the pipeline's hex payload in a later one, so an attach
    /// replay taken between the two holds a bare prefix row followed by
    /// stale rows. Once the live stream delivers the fake's argv and ready
    /// markers, the decoder's presence gates pass; accepting the stale row
    /// then returns an empty argv for a launch that actually forwarded its
    /// model. This is the `agent_listing_real_stack` structured-successor
    /// flake: the wait must stay pending until the payload arrives.
    #[test]
    fn a_bare_prefix_row_is_pending_until_its_payload_arrives() {
        let transcript = b"shell-prompt$ \nSTRUCTURED-LAUNCH-GENERATION:1\nSTRUCTURED-LAUNCH-ARGV-HEX:\nFAKE-AGENT ARGV:/bin/fake\nFAKE-AGENT READY\n";
        assert!(matches!(
            decode_generation_argv(transcript, "session", 1),
            GenerationArgv::Pending
        ));
    }

    /// A stale prefix row must not shadow the live complete witness.
    ///
    /// The observation buffer is attach replay followed by live bytes, so a
    /// mid-render replay's bare prefix row sorts before the live stream's
    /// complete witness for the same generation. Decoding the first
    /// candidate accepts the stale empty row even though the complete argv
    /// is already in the buffer; the generation's argv is its most recent
    /// witness, matching how the generation marker itself resolves to its
    /// last occurrence.
    #[test]
    fn a_stale_prefix_row_does_not_shadow_the_complete_witness() {
        let words = ["codex", "fake-agent", "-m", "gpt-6-astra"];
        let transcript = format!(
            "shell-prompt$ \nSTRUCTURED-LAUNCH-GENERATION:1\nSTRUCTURED-LAUNCH-ARGV-HEX:\nshell-prompt$ \nSTRUCTURED-LAUNCH-ARGV-HEX:{}\nfake-agent starting\nFAKE-AGENT ARGV:/bin/fake -m gpt-6-astra\nFAKE-AGENT READY\n",
            hex_of(&words)
        );
        match decode_generation_argv(transcript.as_bytes(), "session", 1) {
            GenerationArgv::Ready(argv) => assert_eq!(argv, shell_words::join(words)),
            other => panic!("stale prefix row must not win: {other:?}"),
        }
    }

    /// A payload past not-yet-rendered rows still joins its prefix.
    ///
    /// When the replay catches the pane between the wrapper's prefix write
    /// and its pipeline's payload, the prefix row is followed by blank
    /// rows the render point has not reached, with the live payload
    /// arriving after them textually. Stopping the join at the first
    /// blank row strands the payload in the buffer: the wait then sits
    /// pending until its deadline even though the launch completed long
    /// ago. The join must cross those blank rows to the payload.
    #[test]
    fn a_payload_across_blank_rows_still_joins_its_prefix() {
        let words = ["codex", "fake-agent", "-m", "gpt-6-astra"];
        let transcript = format!(
            "STRUCTURED-LAUNCH-GENERATION:2\nSTRUCTURED-LAUNCH-ARGV-HEX:  \n\n\n\n{}\nfake-agent starting\nFAKE-AGENT ARGV:/bin/fake -m gpt-6-astra\nFAKE-AGENT READY\n",
            hex_of(&words)
        );
        match decode_generation_argv(transcript.as_bytes(), "session", 2) {
            GenerationArgv::Ready(argv) => assert_eq!(argv, shell_words::join(words)),
            other => panic!("payload across blank rows must decode: {other:?}"),
        }
    }

    /// A witness row wearing terminal escapes still decodes.
    ///
    /// Snapshot rows serialize with cursor-positioning escapes, width
    /// padding, and carriage returns, and the fake colors its own output:
    /// the observed buffer can hold `\x1b[2;28H` ahead of the hex payload
    /// and color sequences inside the fake's startup lines. The hex join
    /// must read through those sequences — a payload the join cannot see
    /// strands the wait until its deadline even though the launch is
    /// complete. This is the retained generation-2 timeout shape: the
    /// failure transcript carries the full boundary, escapes included.
    #[test]
    fn a_witness_row_with_terminal_escapes_still_decodes() {
        let words = ["codex", "fake-agent", "-m", "gpt-6-astra"];
        let transcript = format!(
            "STRUCTURED-LAUNCH-GENERATION:2  \r\nSTRUCTURED-LAUNCH-ARGV-HEX:{pad}  \r\n\r\n\r\n\x1b[2;28H{hex}\r\n\x1b[?2004h\x1b[1;32mfake-agent\x1b[0m starting (script=record)\r\r\nFAKE-AGENT ARGV:/bin/fake -m gpt-6-astra\r\r\nFAKE-AGENT READY\r\r\n> ",
            pad = "                                                                                               ",
            hex = hex_of(&words)
        );
        match decode_generation_argv(transcript.as_bytes(), "session", 2) {
            GenerationArgv::Ready(argv) => assert_eq!(argv, shell_words::join(words)),
            other => panic!("escaped witness row must decode: {other:?}"),
        }
    }

    /// A snapshot cut mid-payload joins through blank rows to the live rest.
    ///
    /// The blank filter must apply throughout the hex run, not just ahead
    /// of it: a replay taken halfway through the payload holds rendered
    /// payload rows, then blank not-yet-rendered rows, then the live
    /// remainder. Stopping the join at the first blank decodes the
    /// retained cut as the whole argv — `Ready("in")` for an `internal`
    /// launch — or errors on an odd cut. The full argv, terminator
    /// included, is the only acceptable decode.
    #[test]
    fn a_snapshot_cut_mid_payload_joins_through_blank_rows() {
        let words = ["codex", "fake-agent"];
        let full = hex_of(&words);
        let (cut, rest) = full.split_at(6);
        let (first, second) = cut.split_at(4);
        let transcript = format!(
            "STRUCTURED-LAUNCH-GENERATION:1\nSTRUCTURED-LAUNCH-ARGV-HEX:{first}\n{second}\n\n\n{rest}\nfake-agent starting\nFAKE-AGENT ARGV:/bin/fake internal\nFAKE-AGENT READY\n"
        );
        match decode_generation_argv(transcript.as_bytes(), "session", 1) {
            GenerationArgv::Ready(argv) => assert_eq!(argv, shell_words::join(words)),
            other => panic!("cut payload must join to the full argv: {other:?}"),
        }
    }

    /// A witness without its NUL terminator is still in flight.
    ///
    /// The wrapper NUL-terminates every argument, so a decoded payload
    /// that does not end in NUL is a truncated snapshot cut even when
    /// its length is even. Accepting it would return a silently
    /// shortened argv; staying pending waits for the remainder (or
    /// fails loudly at the wait's deadline with the transcript).
    #[test]
    fn a_witness_missing_its_terminator_stays_pending() {
        let transcript = b"STRUCTURED-LAUNCH-GENERATION:1\nSTRUCTURED-LAUNCH-ARGV-HEX:666f6f\nFAKE-AGENT ARGV:/bin/fake\nFAKE-AGENT READY\n";
        assert!(matches!(
            decode_generation_argv(transcript, "session", 1),
            GenerationArgv::Pending
        ));
    }

    /// A corrupted witness stays an error, not a guess.
    ///
    /// Pins the defensive arm: an odd-length hex run cannot split into
    /// bytes, so the decoder must say so rather than pending forever or
    /// decoding a prefix of it.
    #[test]
    fn an_odd_length_witness_is_an_error() {
        let transcript = b"STRUCTURED-LAUNCH-GENERATION:1\nSTRUCTURED-LAUNCH-ARGV-HEX:2d6\nFAKE-AGENT ARGV:/bin/fake\nFAKE-AGENT READY\n";
        assert!(matches!(
            decode_generation_argv(transcript, "session", 1),
            GenerationArgv::Error(_)
        ));
    }

    /// Each fake-side marker gate is necessary on its own.
    ///
    /// The generation wait requires both the fake's argv line and its
    /// ready line; pin that neither gate alone suffices, so losing
    /// either requirement in the disjunction fails loudly here instead
    /// of silently weakening the boundary.
    #[test]
    fn each_fake_marker_gate_is_necessary() {
        let words = ["codex", "fake-agent"];
        let hex = hex_of(&words);
        let without_ready = format!(
            "STRUCTURED-LAUNCH-GENERATION:1\nSTRUCTURED-LAUNCH-ARGV-HEX:{hex}\nFAKE-AGENT ARGV:/bin/fake\n"
        );
        assert!(matches!(
            decode_generation_argv(without_ready.as_bytes(), "session", 1),
            GenerationArgv::Pending
        ));
        let without_argv = format!(
            "STRUCTURED-LAUNCH-GENERATION:1\nSTRUCTURED-LAUNCH-ARGV-HEX:{hex}\nFAKE-AGENT READY\n"
        );
        assert!(matches!(
            decode_generation_argv(without_argv.as_bytes(), "session", 1),
            GenerationArgv::Pending
        ));
    }

    /// A hex witness folded across terminal rows still decodes as one argv.
    ///
    /// The attach replay carries terminal rows rather than the wrapper's
    /// byte stream, so a narrow pane folds the long hex line across
    /// physical rows. Switching the decoder to the most recent witness
    /// must preserve that join: the continuation rows are part of the
    /// same boundary, not a second candidate.
    #[test]
    fn a_wrapped_hex_witness_still_joins_across_rows() {
        let words = ["codex", "fake-agent", "-m", "gpt-6-astra"];
        let hex = hex_of(&words);
        let (first, second) = hex.split_at(hex.len() / 2);
        let transcript = format!(
            "STRUCTURED-LAUNCH-GENERATION:1\nSTRUCTURED-LAUNCH-ARGV-HEX:{first}\n{second}\nfake-agent starting\nFAKE-AGENT ARGV:/bin/fake -m gpt-6-astra\nFAKE-AGENT READY\n"
        );
        match decode_generation_argv(transcript.as_bytes(), "session", 1) {
            GenerationArgv::Ready(argv) => assert_eq!(argv, shell_words::join(words)),
            other => panic!("wrapped witness must decode: {other:?}"),
        }
    }

    /// The presence gates stay pending until the full boundary arrives.
    ///
    /// Pinning the incomplete shapes guards the fix against collapsing
    /// them into errors: a missing generation, or a generation without
    /// the fake's argv and ready markers yet, is a launch still in
    /// flight, not a broken witness.
    #[test]
    fn an_incomplete_boundary_stays_pending() {
        assert!(matches!(
            decode_generation_argv(b"shell-prompt$ \n", "session", 1),
            GenerationArgv::Pending
        ));
        assert!(matches!(
            decode_generation_argv(
                b"STRUCTURED-LAUNCH-GENERATION:1\nSTRUCTURED-LAUNCH-ARGV-HEX:2d6d\n",
                "session",
                1
            ),
            GenerationArgv::Pending
        ));
    }
    /// The OMP approval-mode witness must reject every wrong shape, not only
    /// accept the right one (review finding 1): an omitted permission means
    /// one explicit yolo pair, an explicit mode means exactly one
    /// pair with the selection's value, and a conflicting second pair is a
    /// failure even when a correct pair is also present.
    #[test]
    fn omp_approval_mode_witness_rejects_wrong_shapes() {
        let base = LaunchSelection {
            custom_agent: None,
            permission_flags: None,
            harness: LaunchHarness::Omp,
            model: Some("z-ai/glm-5.3".to_string()),
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };

        // Omitted permission: exactly the default yolo pair.
        assert_forwarded(
            "omp --provider openrouter --model z-ai/glm-5.3 --approval-mode yolo",
            &base,
        );

        // Approve: exactly the always-ask pair.
        let approve = LaunchSelection {
            permissions: Some(LaunchPermission::Approve),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
            ..base.clone()
        };
        assert_forwarded(
            "omp --provider openrouter --model z-ai/glm-5.3 --approval-mode always-ask",
            &approve,
        );

        // YOLO: exactly the yolo pair.
        let yolo = LaunchSelection {
            permissions: Some(LaunchPermission::Yolo),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
            ..base.clone()
        };
        assert_forwarded(
            "omp --provider openrouter --model z-ai/glm-5.3 --approval-mode yolo",
            &yolo,
        );

        // A deliberately wrong mode must fail the Approve selection.
        let wrong = "omp --provider openrouter --model z-ai/glm-5.3 --approval-mode yolo";
        let panicked = std::panic::catch_unwind(|| assert_forwarded(wrong, &approve));
        assert!(
            panicked.is_err(),
            "a yolo pair must not satisfy an Approve selection"
        );

        // An explicit nondefault mode must fail the omitted case.
        let unexpected =
            "omp --provider openrouter --model z-ai/glm-5.3 --approval-mode always-ask";
        let panicked = std::panic::catch_unwind(|| assert_forwarded(unexpected, &base));
        assert!(
            panicked.is_err(),
            "an omitted permission must reject a non-YOLO approval mode"
        );

        // A conflicting second pair must fail even with a correct pair present.
        let conflicting = "omp --provider openrouter --model z-ai/glm-5.3 --approval-mode always-ask --approval-mode yolo";
        let panicked = std::panic::catch_unwind(|| assert_forwarded(conflicting, &approve));
        assert!(
            panicked.is_err(),
            "conflicting approval-mode pairs must fail"
        );
    }
}
