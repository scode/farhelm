//! Every harness completes a real turn. The agents that report a conversation also have to resume it, recall a code
//! word and accept a fresh hook report for the same identity.
//!
//! OpenCode has to run a tool command under the session that asked for it, even with another OpenCode already
//! running. The second session records its command's ancestry and Stop must end those processes and spare the first
//! session. A shared service started by the first session would put the command in the wrong tree.
//!
//! Codex also has to keep the shell commands it runs inside the session's process tree (R-RA9ED): a command handed to
//! Codex's shared background server would run outside the session, beyond Stop's and Delete's reach. What keeps it
//! there is `--no-daemon` (R-ZW5KV), and the base case checks that argument on its own, with nothing else in the
//! launch that could have the same effect. It starts a real shared server in a private `CODEX_HOME`, shows that
//! Farhelm's Codex launch with hooks off keeps a shell command in its own tree, and then that the same command line
//! without `--no-daemon` hands the command to that server (the negative control). Codex's hook reports are not probed
//! here: the supervisor already refuses a Codex report whose process ancestry does not reach the session's terminal,
//! and this case's tracked turns require committed reports.

use super::*;
use anyhow::Context as _;
use farhelm_proto::LaunchPermission;
use farhelm_supervisor::hosts::ProcessRoot;
use farhelm_supervisor::scope::ScopeManager;

/// OpenCode's second launch shares the base supervisor. Codex needs a separate supervisor with hooks off so the
/// only thing keeping it off the shared server is `--no-daemon`.
async fn execute(kind: LaunchHarness) -> DriftResult {
    // The drift runner's limit runs from about here (it starts when the test process does), so the private server's
    // scope limit is counted from here.
    let case_start = tokio::time::Instant::now();
    let profile = profile(kind).expect("a drift case must name a supported agent");
    base_session(kind, &profile).await?;
    if let Some(CommandProbe::Codex) = command_probe(kind) {
        codex_command_tree_probe(kind, case_start).await?;
    }
    Ok(())
}

/// Reuse the profile's model, effort and trust choices across both launches of a base case.
async fn base_session(kind: LaunchHarness, profile: &Harness) -> DriftResult {
    let selection = LaunchSelection {
        custom_agent: None,
        harness: kind,
        model: profile.model.map(str::to_owned),
        effort: profile.effort.map(Into::into),
        // Exercise OpenCode's YOLO flag here. The permission category skips agents with only that mode.
        permissions: profile
            .hook_witness
            .is_none()
            .then_some(LaunchPermission::Yolo),
        permission_flags: None,
        wrapper_prefix: None,
        container: None,
        // Codex's modal and Muse's startup redraw can lose input. Trust only the test workspace for this launch.
        workspace_trust: profile.trust_at_launch.then_some(true),
    };
    with_drift_supervisor(profile, selection, None, async |env, launch| {
        env.with_session(
            launch.clone(),
            farhelm_helm::CreateExtras::default(),
            async |id| check_base_session(&env, profile, id, launch).await,
        )
        .await
    })
    .await
}

/// Every base case answers a workspace trust question in its empty directory, if one appears, and completes a real
/// turn under Farhelm's terminal host. An agent that reports a conversation must then prove recall and fresh hook
/// evidence on the new generation. Keep the original launch for the second OpenCode session so both use the same
/// OpenRouter configuration and neither carries a model flag.
async fn check_base_session(
    env: &DriftEnv<'_>,
    profile: &Harness,
    id: &str,
    launch: farhelm_proto::SessionLaunch,
) -> DriftResult {
    let (sup, client, state) = (env.sup, env.client, env.state);
    let trust = TrustPolicy::AutoAnswer;
    let mut first = Terminal::attach(sup, client, id, false).await?;
    first.ready(profile, trust, false).await?;
    let Some(hook_witness) = profile.hook_witness else {
        // No turn has succeeded yet, so a login screen before the reply is still COULD NOT RUN.
        untracked_turn(&mut first, false).await?;
        // Only untracked agents take this path. If OpenCode gains tracking, move this probe to the
        // tracked path before Stop. Both sessions must be running when the second issues its command.
        if let Some(CommandProbe::OpenCode) = command_probe(env.harness) {
            // Keeping a second with_session future inline in the shared base case overflows
            // the test thread's stack in a debug build.
            Box::pin(opencode_command_tree_probe(env, profile, &first, launch)).await?;
        }
        return Ok(());
    };
    let random = uuid::Uuid::new_v4().simple().to_string();
    let code_word = format!("FH{}", random[..8].to_ascii_uppercase());
    // Both turns can be answered from the conversation. A tool approval would strand the terminal on a dialog
    // that has nothing to do with whether the agent remembered the word.
    //
    // The reply is the label itself, the conversation-rotation category's seed wording. The label sits early in a
    // prompt that `Terminal::type_text` keeps on one line, so its echo never opens a line with it
    // (`reply_on_screen`). A reply the model had to assemble was not reliable: Claude 2.1.341 on Haiku 5.5 at low
    // effort answered "Reply with O and K joined into one word" with "O K", and "Reply O then K, no space" with "O"
    // and "K" on separate lines (2026-12-09), failing turns that otherwise worked.
    let prompt = format!("Remember test label {code_word}. Reply with only that label. No tools.");
    send_prompt(&mut first, &prompt, &code_word, false).await?;
    let hook_log = state.join("hook-log").join(format!("{id}.log"));
    let captured = wait_for_turn(
        &mut first,
        sup,
        id,
        &hook_log,
        &TurnExpectation {
            reply: &code_word,
            acked_before: 0,
            original_argv: None,
            hook_witness,
        },
    )
    .await?;
    // The reply and its report can arrive before the vendor's turn ends. Stopping then interrupts the turn, and
    // Codex 0.175.0 resumed such a conversation as "Conversation interrupted" with no context segment in its footer,
    // which is the profile's readiness cue, so the resumed terminal never read as ready (2026-12-09). The session's
    // status is the only rest signal this case has needed: it types nothing into the session after this turn, so it
    // names none of the per-vendor busy markers the rotation category waits out before its slash command.
    wait_until_settled(&mut first, client, id, &[]).await?;

    // Listing observes the stopped row but does not apply reports. Drain them before taking the baseline
    // so Restart cannot acknowledge a pending Turn-1 callback and count it as a new-generation witness.
    client.stop_session(id).await?;
    client.list_sessions().await?;
    sup.reconcile_for_test().await;
    let hook_baseline = std::fs::read_to_string(&hook_log).map_err(anyhow::Error::from)?;
    let acked_before = acknowledged_reports(&hook_baseline).count();
    if acked_before == 0 {
        return Err(anyhow::anyhow!("the accepted Turn-1 hook disappeared before Restart").into());
    }
    client.restart_session(id, false).await?;
    let resumed = sup
        .session_snapshot(id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Restart lost the session"))?;
    if resumed.generation <= captured.generation {
        return Err(anyhow::anyhow!("Restart did not start a new generation").into());
    }
    let mut second = Terminal::attach(sup, client, id, true).await?;
    second.ready(profile, trust, true).await?;
    let expected = TurnExpectation {
        reply: &format!("RECALL-{code_word}"),
        acked_before,
        original_argv: Some(
            captured
                .resume_argv
                .as_deref()
                .expect("accepted Turn 1 has resume argv"),
        ),
        hook_witness: match hook_witness {
            HookWitness::CommittedIdentity { .. } => HookWitness::CommittedIdentity {
                resumed_generation: Some(resumed.generation),
            },
            HookWitness::Fresh | HookWitness::MatchingIdentity => hook_witness,
        },
    };
    send_prompt(&mut second, RECALL_PROMPT, expected.reply, true).await?;
    wait_for_turn(&mut second, sup, id, &hook_log, &expected).await?;
    Ok(())
}

// ---- Tool command ancestry ----------------------------------------------------------------------------------------

/// Which shared-server behavior the base case needs to rule out. The two probes differ in what a session leader
/// below the terminal means and whether we can safely start a real shared server as a control.
enum CommandProbe {
    Codex,
    OpenCode,
}

/// Only harnesses that can hand work to a shared server have a second check after the ordinary reply.
#[warn(clippy::wildcard_enum_match_arm)]
fn command_probe(kind: LaunchHarness) -> Option<CommandProbe> {
    use LaunchHarness::*;
    match kind {
        Codex => Some(CommandProbe::Codex),
        OpenCode => Some(CommandProbe::OpenCode),
        Claude | Antigravity | Goose | GrokBuild | Grok | Muse | Pi | Omp | Cursor | Bash | Zsh
        | Custom | AntigravityAcp => None,
    }
}

/// The script the agent is asked to run. It walks from its own shell up to pid 1, appending each process's raw
/// `/proc/<pid>/stat` line and taking the parent from `/proc/<pid>/status` (no `ps` needed), and renames the file
/// into place at the end so that the test never reads a half-written chain. A walk cut short (an ancestor that exited
/// mid-walk) leaves a chain that does not reach pid 1, which `chain_entries` refuses.
const RECORD_TREE: &str = r#"p=$$
: > tree.txt.tmp
while [ -n "$p" ] && [ "$p" -gt 0 ]; do
  cat "/proc/$p/stat" >> tree.txt.tmp || break
  [ "$p" -eq 1 ] && break
  p=$(awk '/^PPid:/ { print $2 }' "/proc/$p/status")
done
mv tree.txt.tmp tree.txt
"#;

/// Both probes judge the recording against the live child the terminal host pinned at adoption. A replacement
/// with the same pid but a different start time must fail the check too.
fn probe_root(terminal: &Terminal<'_>) -> anyhow::Result<ProcessRoot> {
    terminal
        .host
        .child_root()
        .ok_or_else(|| anyhow::anyhow!("the agent process is not live\n{}", terminal.diagnostics()))
}

/// Check again after a wait so an early exit cannot look like successful cleanup.
fn require_root(terminal: &Terminal<'_>, root: ProcessRoot) -> anyhow::Result<()> {
    anyhow::ensure!(
        terminal.host.child_root() == Some(root),
        "the agent process {root:?} changed or exited during the probe\n{}",
        terminal.diagnostics()
    );
    Ok(())
}

// ---- OpenCode's command process tree ------------------------------------------------------------------------------

/// If the first TUI started a shared service, its own tool command could look like an ordinary descendant.
/// Keep that TUI live and ask a second one to run the command. Starting a shared service on purpose as a control
/// could pull in unrelated OpenCode sessions on this account.
async fn opencode_command_tree_probe(
    env: &DriftEnv<'_>,
    profile: &Harness,
    first: &Terminal<'_>,
    launch: farhelm_proto::SessionLaunch,
) -> DriftResult {
    let first_root = probe_root(first)?;
    let work = env.work.join("second");
    std::fs::create_dir(&work).map_err(anyhow::Error::from)?;
    env.in_work(&work)
        .with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
            let mut second = Terminal::attach(env.sup, env.client, id, true).await?;
            second.ready(profile, TrustPolicy::AutoAnswer, true).await?;
            // The scope recorded at launch decides whether to require cgroup membership. Looking only at
            // the command's cgroup could mistake an escaped command for an unscoped launch.
            let unit = crate::session_lifecycle::stored_launch_scope(env.state, id).await;
            let root = probe_root(&second)?;
            require_root(first, first_root)?;
            // Keep the recording process itself alive through Stop. The exec preserves its pid and start time.
            // The limit also ends it if this probe fails and the command ran outside both sessions.
            std::fs::write(work.join("record-tree.sh"), format!("{RECORD_TREE}exec sleep 120\n"))
                .map_err(anyhow::Error::from)?;
            send_prompt(&mut second, "Run `sh ./record-tree.sh` and wait. Then reply OK.", "OK", true).await?;
            let chain = wait_for_chain(&mut second, &work.join("tree.txt"), root, TURN_LIMIT, true).await?;
            let path = path_to_agent(&chain, root)?.ok_or_else(|| {
                anyhow::anyhow!("OpenCode's tool command did not descend from the second session's {root:?}\n{chain}")
            })?;
            let require_live = |entry: &ChainEntry, before: &str| -> anyhow::Result<()> {
                let live = entry.is_live()
                    .with_context(|| format!("checking OpenCode's {entry:?} before {before}\n{chain}"))?;
                anyhow::ensure!(live, "OpenCode's {entry:?} exited before {before}\n{chain}");
                Ok(())
            };
            if let Some(unit) = &unit {
                // The cgroup path names only a pid. Check its start time here and again with the
                // rest of the command's ancestors before Stop, lest a reused pid pass the check.
                let command = &path[0];
                require_live(command, "the cgroup check")?;
                let cgroup = std::fs::read(format!("/proc/{}/cgroup", command.pid))
                    .with_context(|| format!("reading the cgroup of OpenCode's {command:?}\n{chain}"))?;
                if !in_unit(&cgroup, unit) {
                    return Err(anyhow::anyhow!("OpenCode's tool command ran outside {unit}\n{chain}").into());
                }
            }
            require_root(first, first_root)?;
            require_root(&second, root)?;
            for entry in &path {
                require_live(entry, "Stop")?;
            }
            // Leave the helpers' names in the private evidence, without relying on them for attribution.
            println!("OpenCode command and ancestors below {root:?}, scope {unit:?}");
            for line in chain.lines().take(path.len()) {
                println!("{line}");
            }
            env.client.stop_session(id).await?;
            wait_for_command_exit(&path).await?;
            require_root(first, first_root)?;
            println!("Stop ended the second OpenCode command and its helpers and spared the first session");
            Ok(())
        })
        .await
}

/// Check the whole recorded path below the terminal, including any private server and pty daemon. Waiting only
/// for the command to end would miss a surviving helper. Give all the processes one shared deadline.
async fn wait_for_command_exit(path: &[ChainEntry]) -> anyhow::Result<()> {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    for entry in path {
        while entry.is_live()? {
            anyhow::ensure!(
                tokio::time::Instant::now() < deadline,
                "{entry:?} survived Stop"
            );
            pace().await;
        }
    }
    Ok(())
}

// ---- Codex's command process tree --------------------------------------------------------------------------------

/// How long one `codex app-server daemon` command may take. A first start copies the CLI into the private home before
/// the server answers, which took a few seconds with 0.172.0.
const DAEMON_LIMIT: Duration = Duration::from_secs(60);

/// How long the scope may take to disappear once its processes were asked or told to end.
const SCOPE_GONE_LIMIT: Duration = Duration::from_secs(10);

/// The drift runner's limit for the whole Codex base case (`CASE_BUDGETS` in `scripts/run-harness-drift.py`, which its
/// tests hold equal to this).
///
/// Teardown of the private server runs on return, error and panic, but not when this limit or a Ctrl-C ends the test
/// process: the server has `setsid()`ed out of its process group, so nothing else would ever stop it. Its scope gets
/// what is left of this budget as systemd's `RuntimeMaxSec=` ([`scope_runtime_max`]). systemd counts that from the
/// scope's own start, which comes only after the base session, so a fresh full budget would let the server outlive a
/// killed case by however long the base session took.
const CASE_BUDGET: Duration = Duration::from_secs(1800);

/// The least the scope is given when the case is already at or past [`CASE_BUDGET`]. A zero limit is not "no limit":
/// systemd treats it as already expired and ends the scope, and the server with it, the moment it starts. The floor
/// lets a probe that started late still start the server and fail on its own step limits.
const SCOPE_FLOOR: Duration = Duration::from_secs(30);

/// The scope's `RuntimeMaxSec=` property once the case has run for `elapsed`: what remains of [`CASE_BUDGET`], rounded
/// up to whole seconds, and at least [`SCOPE_FLOOR`].
fn scope_runtime_max(elapsed: Duration) -> String {
    let remaining = CASE_BUDGET.saturating_sub(elapsed).max(SCOPE_FLOOR);
    let seconds = remaining.as_secs() + u64::from(remaining.subsec_nanos() > 0);
    format!("--property=RuntimeMaxSec={seconds}")
}

/// What the probes wait for once Codex's trust dialog is answered: its composer's input hint. Not the profile's
/// footer cue, which the private home never shows: with only the dummy API key, its footer read "GPT-6.2-Sol default ·
/// <dir>" on 0.172.0, with no context segment. The hint can paint before the trust dialog appears, so it only counts
/// once the dialog was seen (`codex_probe_ready`).
const PROBE_COMPOSER: &[&str] = &["ask codex to do anything"];

/// The check's launch choice: Farhelm's own launch of `kind` with every choice left out, so the compiled launch is
/// whatever an omitted permission defaults to (Guarded, R-MH24P) and nothing else. Shared with
/// `the_codex_probe_compiles_to_the_guarded_launch_its_checks_expect`, which pins what that compiles to without a
/// vendor CLI, because the live probe only learns of a changed launch shape when its child's command line fails a
/// check, and it runs only when someone opts into the drift tests.
fn codex_probe_selection(kind: LaunchHarness) -> LaunchSelection {
    LaunchSelection {
        custom_agent: None,
        harness: kind,
        model: None,
        effort: None,
        permissions: None,
        permission_flags: None,
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
    }
}

/// The words the check refuses on its child's command line: the check's launch is meant to carry no `-c` override and
/// no hook flag (see the probe's doc comment below), so that only Farhelm's Guarded words and `--no-daemon` are in it.
/// Shared with `the_codex_probe_compiles_to_the_guarded_launch_its_checks_expect`, so the live check and the unit test
/// cannot drift apart.
const PROBE_REFUSED_WORDS: &[&str] = &["-c", "--dangerously-bypass-hook-trust", "--enable"];

/// Show that `--no-daemon` alone keeps Codex's shell commands in the session's process tree, against a live shared
/// server Codex would otherwise use.
///
/// One supervisor, with Farhelm's hooks off, runs two sessions in fresh git workspaces, both pointed at a private
/// `CODEX_HOME` whose shared server is running:
///
/// - the check, Farhelm's own Codex launch with no model, effort, permission or trust choice, so that no `-c` override
///   or hook-trust bypass is in it. Its `!` command must run inside the session's tree. The launch is not bare: an
///   omitted permission is filled with Codex's Guarded mode (R-MH24P), so every structured Codex launch Farhelm
///   compiles carries `--approve-for-me` and names a per-session `--profile` holding Guarded's three settings and,
///   with hooks off, nothing else (R-ANTM3, R-T7RS3). That is why the control below copies the command line, and the
///   profile, rather than starting a bare `codex`.
/// - the negative control, a command session running exactly the check's command line with `--no-daemon` taken out,
///   against the same profile: the check's session Deletes its own copy when it ends, so the case writes the same
///   bytes back under the same name before the control starts. Its `!` command must run under the private server:
///   outside the session's tree, and below a process of the server's scope. This proves the fixture (a shared server
///   is there, Codex uses it unless told otherwise, and shell mode goes through it) and pins the cause: the two command
///   lines differ only by `--no-daemon` and read the same profile, so nothing else in the check's launch kept it off
///   the server. Their environments are not compared beyond `CODEX_HOME`; both are sessions of the same supervisor in
///   sibling workspaces, and no other variable is known to steer Codex's choice of server.
///
/// The private home holds a dummy API key, so the probes need no vendor login and spend no turn, and the probes' Codex
/// processes and the private server never read or write the real `~/.codex`, beyond what R-J8PDG requires: the
/// supervisor's launch environment gives every session `CODEX_HOME` set to the private home, ahead of the login
/// shell (`codex_home_launch_env`), and the control's own command names it again.
async fn codex_command_tree_probe(
    kind: LaunchHarness,
    case_start: tokio::time::Instant,
) -> DriftResult {
    let profile = profile(kind).expect("the probe runs only for a supported agent");
    // The home must outlive the server, which runs from a copy of the CLI inside it.
    let home = farhelm_teststate::tempdir().map_err(anyhow::Error::from)?;
    prepare_private_codex_home(home.path())?;
    let home_entry = codex_home_entry(home.path())?;
    let selection = codex_probe_selection(kind);
    let seams = SupervisorSeams {
        agent_hooks: AgentHooks::None,
        launch_env: vec![codex_home_launch_env(home.path())?],
        ..SupervisorSeams::default()
    };
    with_drift_supervisor_using(
        &profile,
        selection,
        None,
        seams,
        async |env, launch| {
            let positive = env.work.join("positive");
            let negative = env.work.join("negative");
            for work in [&positive, &negative] {
                git_init(work).await?;
            }
            with_private_codex_daemon(profile.binary, home.path(), case_start, async |daemon| {
                daemon_answers(profile.binary, home.path()).await?;
                let checked = env
                    .in_work(&positive)
                    .with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
                        let mut terminal = Terminal::attach(env.sup, env.client, id, false).await?;
                        codex_probe_ready(&mut terminal, &profile).await?;
                        check_child_words(&terminal, "cmdline", &["--no-daemon"])?;
                        check_child_words(&terminal, "cmdline", &["--approve-for-me"])?;
                        check_child_lacks_words(&terminal, PROBE_REFUSED_WORDS)?;
                        check_child_words(&terminal, "environ", &[&home_entry])?;
                        let argv = child_argv(&terminal)?;
                        let guarded = guarded_profile(&argv, home.path())?;
                        let tree = probe_shell_tree(&mut terminal, &positive).await?;
                        if !tree.inside {
                            return Err(anyhow::anyhow!(
                                "with --no-daemon, the command ran outside the session's process tree: its ancestry \
                                 does not reach the agent process, or reaches it through a process that leads its \
                                 own session\n{}",
                                tree.chain
                            )
                            .into());
                        }
                        println!("with --no-daemon, the shell command ran inside the session's process tree");
                        Ok((argv, guarded))
                    })
                    .await?;
                let (checked_argv, (profile_path, profile_text)) = checked;
                std::fs::write(&profile_path, profile_text).map_err(anyhow::Error::from)?;
                let control_argv = without_no_daemon(&checked_argv)?;
                let control = negative_control_command(&home_entry, &control_argv);
                env.in_work(&negative)
                    .with_plain_session(control, async |id| {
                        let mut terminal = Terminal::attach(env.sup, env.client, id, false).await?;
                        codex_probe_ready(&mut terminal, &profile).await?;
                        // Compared whole, values included, and never printed: a launch can carry a credential.
                        if child_argv(&terminal)? != control_argv {
                            return Err(anyhow::anyhow!(
                                "the negative control's command line is not the checked launch's without --no-daemon"
                            )
                            .into());
                        }
                        check_child_words(&terminal, "environ", &[&home_entry])?;
                        let tree = probe_shell_tree(&mut terminal, &negative).await?;
                        if tree.inside {
                            return Err(anyhow::anyhow!(
                                "without --no-daemon, the command still ran inside the session's process tree, so \
                                 Codex did not use the private shared server\n{}",
                                tree.chain
                            )
                            .into());
                        }
                        if !daemon.ran(&tree.chain)? {
                            return Err(anyhow::anyhow!(
                                "without --no-daemon, the command ran outside the session, but under no process of \
                                 the private shared server's scope\n{}",
                                tree.chain
                            )
                            .into());
                        }
                        println!("without --no-daemon, the same launch ran its shell command in the private shared server");
                        Ok(())
                    })
                    .await?;
                // The server must have stayed up throughout, or the check's verdict would not be about declining it.
                daemon_answers(profile.binary, home.path()).await
            })
            .await
        },
    )
    .await
}

/// Guarded's settings, the only ones the `base` check's per-session profile may carry (beside its header comment):
/// the launch has hooks off and no effort, trust or endpoint, and Guarded is the permission Farhelm fills in. Spelled
/// out here as the supervisor writes them (`agent_kind::codex`'s `GUARDED_LINES`), so a change on either side is seen.
const GUARDED_PROFILE_LINES: [&str; 3] = [
    "approval_policy = \"on-request\"",
    "sandbox_mode = \"workspace-write\"",
    "approvals_reviewer = \"auto_review\"",
];

/// The per-session profile the `base` check's Codex was launched with: its path in the private home and its text,
/// after checking that `argv` names exactly one `--profile` and that the file holds Guarded's settings and nothing
/// else ([`GUARDED_PROFILE_LINES`]).
///
/// Found in the private home because that is where the shim must have put it: the launch environment gives the login
/// shell, the home probe and Codex the same `CODEX_HOME` (`codex_home_launch_env`), so a profile anywhere else would be
/// a profile this Codex never reads. The text is returned so the negative control can run against the same file after
/// the check's own Delete has removed it.
fn guarded_profile(argv: &[String], home: &Path) -> anyhow::Result<(std::path::PathBuf, String)> {
    let mut names = argv
        .windows(2)
        .filter(|pair| pair[0] == "--profile")
        .map(|pair| pair[1].as_str());
    let name = names
        .next()
        .context("the Guarded Codex launch named no per-session --profile")?;
    anyhow::ensure!(
        names.next().is_none(),
        "the Codex launch named more than one --profile"
    );
    let path = home.join(format!("{name}.config.toml"));
    let text = std::fs::read_to_string(&path).with_context(|| {
        format!("read the per-session profile {name} in the private CODEX_HOME")
    })?;
    let settings: Vec<&str> = text
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    anyhow::ensure!(
        settings == GUARDED_PROFILE_LINES,
        "the per-session profile holds {settings:?}, not exactly Guarded's settings"
    );
    Ok((path, text))
}

/// The checked launch's command line with `--no-daemon` taken out: the negative control's argv. Exactly one
/// `--no-daemon` must be there, since the control is only meaningful as that launch minus that one argument.
fn without_no_daemon(argv: &[String]) -> anyhow::Result<Vec<String>> {
    let found = argv.iter().filter(|arg| *arg == "--no-daemon").count();
    anyhow::ensure!(
        found == 1,
        "the checked launch carried --no-daemon {found} times, not once"
    );
    Ok(argv
        .iter()
        .filter(|arg| *arg != "--no-daemon")
        .cloned()
        .collect())
}

/// The negative control's shell command: `argv` run in the private home, each word quoted so it reaches Codex as the
/// same argument. `exec`s make the session's own process Codex, so the checks of its argv and environment and the
/// chain's root are about Codex rather than a shell in front of it.
fn negative_control_command(home_entry: &str, argv: &[String]) -> String {
    let words = std::iter::once(home_entry)
        .chain(argv.iter().map(String::as_str))
        .map(|word| shell_words::quote(word).into_owned());
    format!("exec env {}", words.collect::<Vec<_>>().join(" "))
}

/// Wait for a probe's Codex to be ready for input. Both probes start in a fresh workspace with a fresh private home, so
/// Codex must ask whether to trust the folder; the question is required here before anything counts as ready, since
/// the composer's hint can paint before it. Once it was seen, `Terminal::ready` answers it and waits for the hint.
async fn codex_probe_ready(terminal: &mut Terminal<'_>, profile: &Harness) -> DriftResult {
    let deadline = tokio::time::Instant::now() + START_LIMIT;
    loop {
        let text = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
        terminal.check(&text, false).await?;
        if trust_prompt(&text) {
            break;
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "Codex did not ask whether to trust its fresh workspace\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
    let probe = Harness {
        composer: PROBE_COMPOSER,
        ..*profile
    };
    terminal.ready(&probe, TrustPolicy::AutoAnswer, false).await
}

/// What one run of `RECORD_TREE` showed: the recorded ancestry, and whether it puts the command inside the session's
/// process tree (`chain_verdict`).
struct ShellTree {
    chain: String,
    inside: bool,
}

/// Run `RECORD_TREE` in `work` through Codex's shell mode and judge the ancestry it records against the session's
/// pinned agent process, which must stay the same throughout so that the verdict is about the process the caller
/// checked.
async fn probe_shell_tree(
    terminal: &mut Terminal<'_>,
    work: &Path,
) -> Result<ShellTree, DriftError> {
    let root = probe_root(terminal)?;
    std::fs::write(work.join("record-tree.sh"), RECORD_TREE).map_err(anyhow::Error::from)?;
    // `exec`, so that the recording shell is the very process Codex spawned (`chain_verdict` relies on it): Codex
    // starts a `!` command in a login shell that leads its own session, and a shell that did not replace itself would
    // leave that session leader between the script and the agent.
    run_in_codex_shell_mode(terminal, "exec sh ./record-tree.sh", false).await?;
    let chain = wait_for_chain(terminal, &work.join("tree.txt"), root, CHAIN_LIMIT, false).await?;
    let inside = chain_verdict(&chain, root)?;
    Ok(ShellTree { chain, inside })
}

/// Check that the private shared server answers and runs the Codex under test. `daemon version` reports the server's
/// version beside the CLI's; a server that updated itself (`DAEMON_SETTINGS`) or is not running fails here rather than
/// leaving the probes to test something else.
async fn daemon_answers(binary: &str, home: &Path) -> DriftResult {
    let output = daemon_command(&[], binary, home, "version").await?;
    let report = last_json_line(&output)?;
    let field = |name: &str| report.get(name).and_then(serde_json::Value::as_str);
    // Both versions must be there: a report that lost them would otherwise compare equal and pass.
    let versions = field("appServerVersion").zip(field("cliVersion"));
    if field("status") != Some("running") || !versions.is_some_and(|(server, cli)| server == cli) {
        return Err(anyhow::anyhow!(
            "the private Codex shared server is not running the CLI's version: {report}"
        )
        .into());
    }
    Ok(())
}

/// The last line of a `codex app-server daemon` command's output, which is its JSON result; earlier lines are its
/// progress events.
fn last_json_line(output: &str) -> anyhow::Result<serde_json::Value> {
    let line = output
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .ok_or_else(|| anyhow::anyhow!("codex app-server daemon printed nothing"))?;
    serde_json::from_str(line).map_err(|error| {
        anyhow::Error::new(error).context(format!("unexpected daemon output: {line}"))
    })
}

/// Run `codex app-server daemon <verb>` against the private home, behind `prefix` (empty, or a scope's launch prefix),
/// and return its standard output. Only the child gets `CODEX_HOME`; the test process's own environment is untouched.
///
/// The output is collected to the end, so `start` returns only once every process holding its pipes has let go: the
/// server it leaves running must not keep them (Codex 0.172.0 and 0.175.0 do not). One that did would show up as
/// `start` timing out after `DAEMON_LIMIT` with the server in fact running.
async fn daemon_command(
    prefix: &[String],
    binary: &str,
    home: &Path,
    verb: &str,
) -> anyhow::Result<String> {
    let mut argv = prefix
        .iter()
        .map(String::as_str)
        .chain([binary, "app-server", "daemon", verb]);
    let mut command =
        tokio::process::Command::new(argv.next().expect("the argv holds at least the binary"));
    command
        .args(argv)
        .env("CODEX_HOME", home)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    let output = tokio::time::timeout(DAEMON_LIMIT, command.output())
        .await
        .map_err(|_| anyhow::anyhow!("codex app-server daemon {verb} timed out"))?
        .map_err(|error| {
            anyhow::Error::new(error)
                .context(format!("could not run codex app-server daemon {verb}"))
        })?;
    anyhow::ensure!(
        output.status.success(),
        "codex app-server daemon {verb} exited {}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).map_err(anyhow::Error::from)
}

/// A private Codex shared server, contained in a transient user scope of the test's own.
struct PrivateDaemon {
    unit: String,
}

impl PrivateDaemon {
    /// Whether a recorded chain passes through a process of this server's scope above the command's own shell: the
    /// shared server that ran the command. Each candidate must still be running with the recorded kernel start time, so
    /// a pid reused since the recording cannot count, and its cgroup must be the scope's.
    fn ran(&self, chain: &str) -> anyhow::Result<bool> {
        let suffix = format!("/{}", self.unit);
        Ok(chain_entries(chain)?.iter().skip(1).any(|entry| {
            entry.is_live().unwrap_or(false)
                && std::fs::read_to_string(format!("/proc/{}/cgroup", entry.pid))
                    .is_ok_and(|cgroup| cgroup.lines().any(|line| line.ends_with(&suffix)))
        }))
    }
}

/// Run `body` with a private Codex shared server started in `home`, inside a transient user scope named for this run
/// (`farhelm-<uuid>-codex-daemon.scope`), and end it afterwards whatever `body` did, a panic included (R-NVVVC). The
/// server `setsid()`s away from its starter, so the scope is the only handle that is sure to reach everything it
/// leaves running, and the scope ends itself when the case's budget, counted from `case_start`, runs out. Without a
/// systemd user manager to make one, the probe COULD NOT RUN: a server outside any scope could outlive the test.
async fn with_private_codex_daemon(
    binary: &str,
    home: &Path,
    case_start: tokio::time::Instant,
    body: impl AsyncFnOnce(&PrivateDaemon) -> DriftResult,
) -> DriftResult {
    let scopes = ScopeManager::systemd();
    let daemon = PrivateDaemon {
        unit: format!("farhelm-{}-codex-daemon.scope", uuid::Uuid::new_v4()),
    };
    let Some(mut prefix) = scopes.launch_prefix(&daemon.unit).await else {
        return Err(DriftError::CouldNotRun(
            "no systemd user manager to contain a private Codex shared server in a scope".into(),
        ));
    };
    // The property goes among systemd-run's own options, before the `--` that ends them.
    let options_end = prefix
        .iter()
        .rposition(|arg| arg == "--")
        .ok_or_else(|| anyhow::anyhow!("the scope launch prefix has no `--`: {prefix:?}"))?;
    prefix.insert(options_end, scope_runtime_max(case_start.elapsed()));
    // From here the scope may exist whatever the start reports, so the teardown always runs.
    let result = AssertUnwindSafe(async {
        let started = daemon_command(&prefix, binary, home, "start").await?;
        let status = last_json_line(&started)?;
        if status.get("status").and_then(serde_json::Value::as_str) != Some("started") {
            return Err(anyhow::anyhow!(
                "the private Codex shared server did not start fresh\n{started}"
            )
            .into());
        }
        if !scopes.exists(&daemon.unit).await? {
            return Err(anyhow::anyhow!(
                "the private Codex shared server's scope {} is gone after its start",
                daemon.unit
            )
            .into());
        }
        body(&daemon).await
    })
    .catch_unwind()
    .await;
    let stopped = stop_private_daemon(&scopes, &daemon.unit, binary, home).await;
    finish_case(result, |result| after_cleanup(result, stopped))
}

/// End the private server: ask Codex to stop it, so it shuts down the way it expects, then make sure through the
/// scope, signalling it with SIGTERM and SIGKILL until systemd no longer knows the unit (its launch prefix has
/// `--collect`, so an emptied scope is removed). A failed `daemon stop`, or a failed query of the unit before a
/// signal, is only reported when the scope then stays: neither may keep the signals from being sent.
async fn stop_private_daemon(
    scopes: &ScopeManager,
    unit: &str,
    binary: &str,
    home: &Path,
) -> anyhow::Result<()> {
    let stop = daemon_command(&[], binary, home, "stop").await;
    for signal in ["SIGTERM", "SIGKILL"] {
        match scope_gone(scopes, unit).await {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(error) => eprintln!("drift: could not query {unit} before {signal}: {error:#}"),
        }
        // A kill's exit status is a report, not the outcome; the scope's disappearance decides.
        if let Err(error) = scopes.kill(unit, signal).await {
            eprintln!("drift: {signal} to {unit}: {error:#}");
        }
    }
    if scope_gone(scopes, unit).await? {
        return Ok(());
    }
    let stop = stop
        .err()
        .map_or_else(String::new, |error| format!("; daemon stop: {error:#}"));
    Err(anyhow::anyhow!(
        "the private Codex shared server's scope {unit} survived SIGKILL{stop}"
    ))
}

/// Whether systemd stops knowing `unit` within `SCOPE_GONE_LIMIT`.
async fn scope_gone(scopes: &ScopeManager, unit: &str) -> anyhow::Result<bool> {
    let deadline = tokio::time::Instant::now() + SCOPE_GONE_LIMIT;
    loop {
        if !scopes.exists(unit).await? {
            return Ok(true);
        }
        if tokio::time::Instant::now() >= deadline {
            return Ok(false);
        }
        pace().await;
    }
}

// ---- Reading the command's evidence -------------------------------------------------------------------------------

/// How long Codex may take to run the recording script once its shell-mode command is submitted. No model turn is
/// involved, so this is far below `TURN_LIMIT`: the script runs in well under a second, and anything near this long
/// means Codex never ran it.
const CHAIN_LIMIT: Duration = Duration::from_secs(30);

/// Wait for the recording in this probe's fresh workspace. OpenCode needs a model turn, while Codex's shell
/// mode has a shorter deadline. A chain only counts while the original agent is still running.
async fn wait_for_chain(
    terminal: &mut Terminal<'_>,
    path: &Path,
    root: ProcessRoot,
    limit: Duration,
    turned: bool,
) -> Result<String, DriftError> {
    let waited = tokio::time::timeout(limit, async {
        loop {
            terminal
                .check(
                    &terminal.host.screen_tail(SCREEN_BYTES).to_lowercase(),
                    turned,
                )
                .await?;
            match std::fs::read_to_string(path) {
                Ok(chain) => {
                    require_root(terminal, root)?;
                    return Ok(chain);
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(anyhow::Error::from(error).into()),
            }
            pace().await;
        }
    })
    .await;
    waited.unwrap_or_else(|_| {
        Err(anyhow::anyhow!(
            "the agent did not record its command's process tree (expected {root:?}, now {:?})\n{}",
            terminal.host.child_root(),
            terminal.diagnostics()
        )
        .into())
    })
}

/// One process in a recorded chain, from `/proc/<pid>/stat` fields 1, 3, 4, 6 and 22.
/// Pid and start time are the pair a `ProcessRoot` pins.
#[derive(Debug, PartialEq, Eq)]
struct ChainEntry {
    pid: u32,
    state: char,
    ppid: u32,
    session: u32,
    start: u64,
}

impl ChainEntry {
    /// A zombie has exited even if its new parent has yet to reap it. A recycled pid also means this process
    /// exited. A read or parse failure must not pass as successful cleanup.
    fn is_live(&self) -> anyhow::Result<bool> {
        let stat = match std::fs::read_to_string(format!("/proc/{}/stat", self.pid)) {
            Ok(stat) => stat,
            // Linux can return ESRCH if the process exits between opening and reading the file.
            Err(error)
                if error.kind() == std::io::ErrorKind::NotFound
                    || error.raw_os_error() == Some(libc::ESRCH) =>
            {
                return Ok(false);
            }
            Err(error) => return Err(error.into()),
        };
        let now = parse_stat_line(&stat)
            .ok_or_else(|| anyhow::anyhow!("could not read the current identity of {self:?}"))?;
        Ok(now.start == self.start && now.state != 'Z')
    }
}

/// Parse one raw `/proc/<pid>/stat` line. The process name sits in parentheses and may itself hold spaces or `)`,
/// so the fields after it are found from the last `)`, and the pid is what comes before the first ` (`.
fn parse_stat_line(line: &str) -> Option<ChainEntry> {
    let (head, rest) = line.rsplit_once(')')?;
    let pid = head.split_once(" (")?.0.trim().parse().ok()?;
    // `rest` starts with the state, field 3: the parent is its 2nd token, the session its 4th, field 22 its 20th.
    let fields: Vec<&str> = rest.split_whitespace().collect();
    Some(ChainEntry {
        pid,
        state: fields.first()?.parse().ok()?,
        ppid: fields.get(1)?.parse().ok()?,
        session: fields.get(3)?.parse().ok()?,
        start: fields.get(19)?.parse().ok()?,
    })
}

/// Parse a recorded chain into its processes, command's shell first, refusing one that cannot be trusted: a line that
/// does not parse (it could have been the one that mattered), or a walk that does not link each process to the next as
/// its parent and end at pid 1 (an ancestor exited mid-walk). This applies to the Codex negative control too.
fn chain_entries(chain: &str) -> anyhow::Result<Vec<ChainEntry>> {
    let entries = chain
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            parse_stat_line(line).ok_or_else(|| {
                anyhow::anyhow!("unparseable /proc stat line in the recorded chain: {line}")
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    let linked = entries.windows(2).all(|pair| pair[0].ppid == pair[1].pid);
    anyhow::ensure!(
        linked && entries.last().is_some_and(|last| last.pid == 1),
        "the recorded chain is incomplete: it does not link each process to its parent up to pid 1"
    );
    Ok(entries)
}

/// The nonempty path from the command up to but excluding the pinned root, or `None` for a different tree.
/// OpenCode's private server and pty daemon can each lead a Unix session. That changes neither parentage nor
/// scope membership. A partial chain is an error even for the negative control.
fn path_to_agent(chain: &str, root: ProcessRoot) -> anyhow::Result<Option<Vec<ChainEntry>>> {
    let mut entries = chain_entries(chain)?;
    let Some(at) = entries
        .iter()
        .position(|entry| entry.pid == root.pid && entry.start == root.start)
    else {
        return Ok(None);
    };
    anyhow::ensure!(
        at > 0,
        "the recorded chain starts at the agent process, not at a command it ran"
    );
    entries.truncate(at);
    Ok(Some(entries))
}

/// Codex starts its shared server with `setsid()`. Even if the server descends from this agent, that session
/// leader in between must fail the positive check. The shell itself may lead a session, as Codex starts it that way.
fn chain_verdict(chain: &str, root: ProcessRoot) -> anyhow::Result<bool> {
    Ok(path_to_agent(chain, root)?
        .is_some_and(|path| path[1..].iter().all(|entry| entry.session != entry.pid)))
}

drift_cases! {
    execute;
    drift_claude => Claude,
    drift_codex => Codex,
    drift_antigravity => Antigravity,
    drift_goose => Goose,
    drift_grok => GrokBuild,
    drift_muse => Muse,
    drift_pi => Pi,
    drift_omp => Omp,
    drift_opencode => OpenCode,
}

/// The base category is the default, so every built-in agent this suite can drive in a terminal must have a case there.
/// The shells and the directly integrated agents ([`drifts_in_a_terminal`]) are the exemptions, and neither may have a
/// case: the suite has no way to start a direct agent.
#[farhelm_testtrace::test]
fn base_covers_all_builtin_agent_harnesses() {
    let mut kinds = HARNESSES.to_vec();
    kinds.extend([LaunchHarness::Bash, LaunchHarness::Zsh]);
    for &harness in LaunchHarness::BUILT_INS {
        if !drifts_in_a_terminal(harness) {
            assert!(!HARNESSES.contains(&harness), "{harness:?}");
            kinds.push(harness);
        }
    }
    assert!(LaunchHarness::is_ordering_of_built_ins(&kinds));
    // A stored identity can still have a screen reader long after the launcher stops offering it.
    // Only the agents in the base matrix may have a vendor binary for the suite to start.
    for &harness in LaunchHarness::ALL {
        assert_eq!(
            profile(harness).is_some(),
            HARNESSES.contains(&harness),
            "{harness:?}"
        );
    }
}

/// Builds a `/proc/<pid>/stat` line with the given name, parent, session and start time, the other fields filled in.
#[cfg(test)]
fn stat_line(pid: u32, comm: &str, ppid: u32, session: u32, start: u64) -> String {
    format!(
        "{pid} ({comm}) S {ppid} {pid} {session} 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 {start} 1000 100"
    )
}

/// The probe's verdict rests on reading the agent's pinned process, its parent links and session leaders from the
/// recorded ancestry, whatever the process names hold. Specified: a name with spaces and `)` parses to its pid,
/// state, parent, session and field 22. A line with too few fields or a non-numeric pid does not parse.
#[farhelm_testtrace::test]
fn a_stat_line_parses_to_its_pid_parent_session_and_start_time_whatever_the_name() {
    assert_eq!(
        parse_stat_line(&stat_line(4242, "codex) (x y", 1, 4200, 987_654)),
        Some(ChainEntry {
            pid: 4242,
            state: 'S',
            ppid: 1,
            session: 4200,
            start: 987_654
        })
    );
    assert_eq!(parse_stat_line("4242 (sh) S 1 4242"), None);
    let line = stat_line(4242, "sh", 1, 4242, 5);
    assert_eq!(parse_stat_line(&line.replacen("4242", "pid", 1)), None);
}

/// A Codex command counts as inside the session only when its ancestry holds the agent's process itself, directly rather
/// than through a server that detached into its own session, and a chain that cannot be trusted gives no verdict.
/// Premise these chains share with the probe: the first line is the process Codex spawned for the command (the probe
/// `exec`s the script so it is), which may lead its own session.
/// Specified: a chain through the root, with the shell leading its own session as Codex starts it, is inside; the
/// same pid with another start time is not; a chain that climbs from a detached server straight to pid 1 is not; a
/// server Codex started under itself with `setsid()` is not; an unparseable line, a broken parent link, a walk that
/// stops short of pid 1 and a chain that starts at the agent itself are errors.
#[farhelm_testtrace::test]
fn a_command_is_inside_only_through_the_root_and_no_session_leader() {
    let root = ProcessRoot {
        pid: 300,
        start: 5_000,
    };
    let agent = stat_line(300, "codex", 200, 300, 5_000);
    let above = [
        stat_line(200, "farhelm", 1, 200, 4_900),
        stat_line(1, "systemd", 0, 1, 1),
    ];
    let chain = |below: &[String], agent: &str| {
        let mut lines = below.to_vec();
        lines.push(agent.to_owned());
        lines.extend(above.iter().cloned());
        lines.join("\n")
    };
    let shell = stat_line(320, "sh", 300, 320, 5_200);
    assert!(chain_verdict(&chain(std::slice::from_ref(&shell), &agent), root).unwrap());
    let reused = stat_line(300, "codex", 200, 300, 9_999);
    assert!(!chain_verdict(&chain(std::slice::from_ref(&shell), &reused), root).unwrap());
    let detached = [
        stat_line(820, "sh", 810, 820, 6_200),
        stat_line(810, "codex app-server", 1, 810, 6_100),
        stat_line(1, "systemd", 0, 1, 1),
    ]
    .join("\n");
    assert!(!chain_verdict(&detached, root).unwrap());
    let own_server = [
        stat_line(420, "sh", 410, 420, 5_400),
        stat_line(410, "codex app-server", 300, 410, 5_300),
    ];
    assert!(!chain_verdict(&chain(&own_server, &agent), root).unwrap());
    let inside = chain(std::slice::from_ref(&shell), &agent);
    assert!(chain_verdict(&format!("{inside}\nnot a stat line"), root).is_err());
    let broken = chain(&[stat_line(320, "sh", 999, 320, 5_200)], &agent);
    assert!(chain_verdict(&broken, root).is_err());
    let short = [shell, agent.clone()].join("\n");
    assert!(chain_verdict(&short, root).is_err());
    assert!(chain_verdict(&chain(&[], &agent), root).is_err());
}

/// OpenCode's private helpers can each lead a Unix session, a shape Codex must reject to detect its shared server.
/// The path must reach the asking TUI and include every process below it that Stop has to end. A different TUI
/// cannot claim the command.
#[farhelm_testtrace::test]
fn opencode_requires_its_own_root_but_allows_nested_session_leaders() {
    let second = ProcessRoot {
        pid: 300,
        start: 500,
    };
    let first = ProcessRoot {
        pid: 200,
        start: 400,
    };
    let chain = [
        stat_line(330, "sh", 320, 330, 530),
        stat_line(320, "opencode-pty", 310, 320, 520),
        stat_line(310, "opencode serve", 300, 310, 510),
        stat_line(300, "opencode", 100, 300, 500),
        stat_line(100, "farhelm", 1, 100, 300),
        stat_line(1, "systemd", 0, 1, 1),
    ]
    .join("\n");
    let path = path_to_agent(&chain, second).unwrap().unwrap();
    assert_eq!(
        path.iter().map(|entry| entry.pid).collect::<Vec<_>>(),
        [330, 320, 310]
    );
    assert!(path_to_agent(&chain, first).unwrap().is_none());
    assert!(!chain_verdict(&chain, second).unwrap());
}

/// The probes count Codex as ready only after its trust dialog, and then on the composer hint instead of the profile's
/// footer cue, which the private home's footer never shows. Both choices are only safe if the dialog cannot pass for a
/// ready composer and is answered as `Terminal::ready` expects. Specified, on the lines Codex 0.172.0 drew in a fresh
/// workspace (lowercased, as the probes read them): the "Folder access" dialog is a trust prompt, answered with Enter
/// on its selected "Trust and continue"; neither the probes' cue nor the profile's appears in it; the hint that can
/// paint before the dialog does hold the probes' cue, which is why the dialog has to be seen first.
#[farhelm_testtrace::test]
fn codex_probes_see_the_folder_access_dialog_before_its_composer_hint() {
    let dialog = "folder access\n  /tmp/fh-it.x/d/positive\n\ntrust this folder?\n\n› 1. trust and continue\n  \
                  2. back to agent command center";
    assert!(trust_prompt(dialog));
    assert_eq!(trust_answer(dialog), Some(&b"\r"[..]));
    let footer = profile(LaunchHarness::Codex).unwrap().composer;
    for cue in PROBE_COMPOSER.iter().chain(footer) {
        assert!(!dialog.contains(cue), "{cue:?} is in the dialog");
    }
    assert!(!composer_after_answered_prompt(dialog, PROBE_COMPOSER));
    let early_hint = "› ask codex to do anything\n? for shortcuts";
    assert!(PROBE_COMPOSER.iter().any(|cue| early_hint.contains(cue)));
    assert!(!trust_prompt(early_hint));
}

/// The negative control is only evidence about `--no-daemon` if it runs exactly the checked launch's command line
/// without that one argument, so that nothing else could explain the difference. Specified: a command line splits
/// into its NUL-separated arguments, empty ones included, with the trailing NUL ending the last; a non-UTF-8 argument
/// is refused; `--no-daemon` is taken out when present once, keeping every other argument and its order, and present
/// zero or two times is an error; the control's shell command hands Codex the same words, even with spaces, quotes
/// and `$`.
#[farhelm_testtrace::test]
fn the_negative_control_is_the_checked_launch_without_no_daemon() {
    let argv = split_cmdline(b"codex\0-a\0on-request\0\0--no-daemon\0it's $HOME\0").unwrap();
    assert_eq!(
        argv,
        ["codex", "-a", "on-request", "", "--no-daemon", "it's $HOME"]
    );
    assert!(split_cmdline(b"").unwrap().is_empty());
    assert!(split_cmdline(b"codex\0\xff\0").is_err());
    let control = without_no_daemon(&argv).unwrap();
    assert_eq!(control, ["codex", "-a", "on-request", "", "it's $HOME"]);
    assert!(without_no_daemon(&control).is_err());
    let twice: Vec<String> = ["codex", "--no-daemon", "--no-daemon"]
        .map(String::from)
        .into();
    assert!(without_no_daemon(&twice).is_err());
    let entry = "CODEX_HOME=/tmp/fh-it.x/a home";
    let command = negative_control_command(entry, &control);
    let mut expected = vec!["exec".to_owned(), "env".into(), entry.into()];
    expected.extend(control);
    assert_eq!(shell_words::split(&command).unwrap(), expected);
}

/// A killed Codex base case must not leave its private server running past the case's own limit, and the scope's
/// limit must never be zero, which would end the server at once. Specified: the property is what remains of the case
/// budget, rounded up to whole seconds, and never less than the floor, including once the budget is spent.
#[farhelm_testtrace::test]
fn the_server_scope_gets_what_remains_of_the_case_budget() {
    assert_eq!(
        scope_runtime_max(Duration::ZERO),
        format!("--property=RuntimeMaxSec={}", CASE_BUDGET.as_secs())
    );
    assert_eq!(
        scope_runtime_max(Duration::from_secs(1000)),
        format!("--property=RuntimeMaxSec={}", CASE_BUDGET.as_secs() - 1000)
    );
    assert_eq!(
        scope_runtime_max(Duration::from_millis(1000 * 1000 + 500)),
        format!("--property=RuntimeMaxSec={}", CASE_BUDGET.as_secs() - 1000)
    );
    for spent in [
        CASE_BUDGET - Duration::from_secs(1),
        CASE_BUDGET,
        CASE_BUDGET * 2,
    ] {
        assert_eq!(
            scope_runtime_max(spent),
            format!("--property=RuntimeMaxSec={}", SCOPE_FLOOR.as_secs())
        );
    }
}

/// The Codex probe isolates `--no-daemon` by checking its child's command line for the Guarded launch and for none of
/// `PROBE_REFUSED_WORDS`, then copying that command line into the negative control. If Farhelm's default Codex launch
/// ever gains one of those words (as Guarded did once, a `-c` carrying an `approvals_reviewer` override), the live
/// probe rejects a correct launch before it measures anything, and nobody finds out until someone opts into the drift
/// tests. Specified: the probe's choice compiles to an agent launch whose permission is Guarded, whose start carries
/// `--approve-for-me` and Farhelm's argument slot, and which holds none of the refused words. The per-session profile
/// the supervisor writes for Guarded is not compiled here, so a change to its lines is still caught only live.
#[farhelm_testtrace::test]
fn the_codex_probe_compiles_to_the_guarded_launch_its_checks_expect() {
    let launch =
        farhelm_helm::compile_agent_launch(codex_probe_selection(LaunchHarness::Codex)).unwrap();
    let farhelm_proto::SessionLaunch::Agent {
        selection, start, ..
    } = launch
    else {
        panic!("the probe's choice must compile to an agent launch");
    };
    assert_eq!(selection.permissions, Some(LaunchPermission::Guarded));
    for word in [
        "--approve-for-me",
        farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER,
    ] {
        assert!(start.iter().any(|w| w == word), "{start:?} lacks {word}");
    }
    for &word in PROBE_REFUSED_WORDS {
        assert!(!start.iter().any(|w| w == word), "{start:?} holds {word}");
    }
}
