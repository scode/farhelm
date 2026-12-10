//! The original drift checks cover one ordinary launch per harness, each completing a real turn. The agents that
//! report a conversation also have to resume it, recall a code word and accept a fresh hook report for the same
//! identity; Cursor and OpenCode, which report none, stop after their one turn.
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
use farhelm_proto::{LaunchPermission, SessionStatus};
use farhelm_supervisor::hosts::ProcessRoot;
use farhelm_supervisor::scope::ScopeManager;
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};

/// Drive Start and, for agents that report a conversation, Stop and Restart through the same supervisor; then, for
/// Codex, the isolated `--no-daemon` probe in a second supervisor.
async fn execute(kind: LaunchHarness) -> DriftResult {
    let profile = profile(kind).expect("a drift case must name a supported agent");
    base_session(kind, &profile).await?;
    if probes_command_tree(kind) {
        command_tree_probe(kind).await?;
    }
    Ok(())
}

/// The ordinary base launch, with the profile's model, effort and trust choice.
async fn base_session(kind: LaunchHarness, profile: &Harness) -> DriftResult {
    let selection = LaunchSelection {
        custom_agent: None,
        harness: kind,
        model: profile.model.map(str::to_owned),
        effort: profile.effort.map(Into::into),
        // Exercise the two untracked agents' actual permission flags. YOLO also keeps their one turn from stopping
        // at a tool approval.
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
        env.with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
            check_base_session(&env, profile, id).await
        })
        .await
    })
    .await
}

/// Every base case answers a workspace trust question in its empty directory, if one appears, and completes a real
/// turn under Farhelm's terminal host. An agent that reports a conversation must then prove recall and fresh hook
/// evidence on the new generation; one that reports none (Cursor, OpenCode) ends after its turn's reply is on screen.
async fn check_base_session(env: &DriftEnv<'_>, profile: &Harness, id: &str) -> DriftResult {
    let (sup, client, state) = (env.sup, env.client, env.state);
    let trust = TrustPolicy::AutoAnswer;
    let mut first = Terminal::attach(sup, client, id, false).await?;
    first.ready(profile, trust, false).await?;
    let Some(hook_witness) = profile.hook_witness else {
        // No turn has succeeded yet, so a login screen before the reply is still COULD NOT RUN.
        return untracked_turn(&mut first, false).await;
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
    // which is the profile's readiness cue, so the resumed terminal never read as ready (2026-12-09).
    wait_until_settled(&mut first, client, id).await?;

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

/// Wait until Farhelm's own status detection reads the session as at rest (idle, or waiting on its user), so that
/// Stop lands between turns rather than inside one. This is the status half of the conversation-rotation category's
/// `wait_until_at_rest`; the base case sends no slash command afterwards, so it needs none of that category's
/// per-vendor busy markers. Refusals and an ended agent still end the wait with their own reason.
async fn wait_until_settled(
    terminal: &mut Terminal<'_>,
    client: &SupervisorClient,
    id: &str,
) -> DriftResult {
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    loop {
        let screen = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
        terminal.check(&screen, true).await?;
        let status = client
            .list_sessions()
            .await?
            .sessions
            .into_iter()
            .find(|session| session.id == id)
            .ok_or_else(|| anyhow::anyhow!("the base session vanished"))?
            .status;
        if matches!(status, SessionStatus::Idle | SessionStatus::Waiting) {
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "the agent never came to rest after its first turn (status {status:?})\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

// ---- Codex's command process tree --------------------------------------------------------------------------------

/// Whether the base case also proves that a shell command the agent runs stays inside the session's process tree.
/// Only Codex needs it: it can hand commands to a shared background server outside the session, which Farhelm's
/// launch keeps it from doing.
#[warn(clippy::wildcard_enum_match_arm)]
fn probes_command_tree(kind: LaunchHarness) -> bool {
    use LaunchHarness::*;
    match kind {
        Codex => true,
        Claude | Antigravity | Goose | Grok | Muse | Pi | Omp | Cursor | OpenCode | Bash | Zsh
        | Custom => false,
    }
}

/// The script the agent is asked to run. It walks from its own shell up to pid 1, appending each process's raw
/// `/proc/<pid>/stat` line and taking the parent from `/proc/<pid>/status` (no `ps` needed), and renames the file
/// into place at the end so that the test never reads a half-written chain. A walk cut short (an ancestor that exited
/// mid-walk) leaves a chain that does not reach pid 1, which `chain_verdict` refuses rather than misjudges.
const RECORD_TREE: &str = r#"p=$$
: > tree.txt.tmp
while [ -n "$p" ] && [ "$p" -gt 0 ]; do
  cat "/proc/$p/stat" >> tree.txt.tmp || break
  [ "$p" -eq 1 ] && break
  p=$(awk '/^PPid:/ { print $2 }' "/proc/$p/status")
done
mv tree.txt.tmp tree.txt
"#;

/// Codex's own daemon settings file under `CODEX_HOME`, with its updater turned off. Left on, the private shared
/// server downloads the newest Codex and swaps its app server for it within minutes (0.172.0 fetched and ran 0.175.0
/// in December 2026), so the negative control would exercise a Codex other than the one under test, and the updater
/// process outlives `codex app-server daemon stop`. The key is read by `codex-rs/app-server-daemon/src/settings.rs`
/// (`rust-v0.172.0`); a Codex that stopped reading it shows up as the version check in `daemon_answers` failing.
const DAEMON_SETTINGS: (&str, &str) = (
    "app-server-daemon/settings.json",
    r#"{"updater":{"autoUpdateEnabled":false}}"#,
);

/// How long one `codex app-server daemon` command may take. A first start copies the CLI into the private home before
/// the server answers, which took a few seconds with 0.172.0.
const DAEMON_LIMIT: Duration = Duration::from_secs(60);

/// How long the scope may take to disappear once its processes were asked or told to end.
const SCOPE_GONE_LIMIT: Duration = Duration::from_secs(10);

/// The most the private server's scope may live, as systemd's `RuntimeMaxSec=`. Teardown runs on return, error and
/// panic, but not when the drift runner's per-case limit (720 seconds, `scripts/run-harness-drift.py`) or a Ctrl-C ends
/// the test process: the server has `setsid()`ed out of its process group, so nothing else would ever stop it. The
/// whole case cannot outlive that limit, so neither may the server.
const DAEMON_SCOPE_MAX: &str = "--property=RuntimeMaxSec=720";

/// What the probes wait for once Codex's trust dialog is answered: its composer's input hint. Not the profile's
/// footer cue, which the private home never shows: with only the dummy API key, its footer read "GPT-6.2-Sol default ·
/// <dir>" on 0.172.0, with no context segment. The hint can paint before the trust dialog appears, so it only counts
/// once the dialog was seen (`codex_probe_ready`).
const PROBE_COMPOSER: &[&str] = &["ask codex to do anything"];

/// Show that `--no-daemon` alone keeps Codex's shell commands in the session's process tree, against a live shared
/// server Codex would otherwise use.
///
/// One supervisor, with Farhelm's hooks off, runs two sessions in fresh git workspaces, both pointed at a private
/// `CODEX_HOME` whose shared server is running:
///
/// - the check, Farhelm's own Codex launch with no model, effort, permission or trust choice, so that no `-c` override
///   or hook-trust bypass is in it. Its `!` command must run inside the session's tree. The launch is not bare: an
///   omitted permission is filled with Codex's guarded mode (R-MH24P), so every structured Codex launch Farhelm
///   compiles carries permission flags, which is why the control below copies them rather than starting a bare
///   `codex`.
/// - the negative control, a command session running exactly the check's command line with `--no-daemon` taken out.
///   Its `!` command must run under the private server: outside the session's tree, and below a process of the
///   server's scope. This proves the fixture (a shared server is there, Codex uses it unless told otherwise, and shell
///   mode goes through it) and pins the cause: the two command lines differ only by `--no-daemon`, so nothing else in
///   the check's command line kept it off the server. Their environments are not compared beyond `CODEX_HOME`; both
///   are sessions of the same supervisor in sibling workspaces, and no other variable is known to steer Codex's
///   choice of server.
///
/// The private home holds a dummy API key, so the probes need no vendor login and spend no turn, and the probes' Codex
/// processes and the private server never read or write the real `~/.codex`, beyond what R-J8PDG requires: both
/// sessions set `CODEX_HOME` to the private home, overriding whatever the supervisor's environment would give them.
async fn command_tree_probe(kind: LaunchHarness) -> DriftResult {
    let profile = profile(kind).expect("the probe runs only for a supported agent");
    // The home must outlive the server, which runs from a copy of the CLI inside it.
    let home = farhelm_teststate::tempdir().map_err(anyhow::Error::from)?;
    prepare_private_codex_home(home.path())?;
    let home_entry = codex_home_entry(home.path())?;
    let selection = LaunchSelection {
        custom_agent: None,
        harness: kind,
        model: None,
        effort: None,
        permissions: None,
        permission_flags: None,
        wrapper_prefix: Some(codex_home_prefix(&home_entry)),
        container: None,
        workspace_trust: None,
    };
    with_drift_supervisor_hooks(
        &profile,
        selection,
        None,
        AgentHooks::None,
        async |env, launch| {
            let positive = env.work.join("positive");
            let negative = env.work.join("negative");
            for work in [&positive, &negative] {
                git_init(work).await?;
            }
            with_private_codex_daemon(profile.binary, home.path(), async |daemon| {
                daemon_answers(profile.binary, home.path()).await?;
                let checked_argv = env
                    .in_work(&positive)
                    .with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
                        let mut terminal = Terminal::attach(env.sup, env.client, id, false).await?;
                        codex_probe_ready(&mut terminal, &profile).await?;
                        check_child_words(&terminal, "cmdline", &["--no-daemon"])?;
                        check_child_lacks_words(&terminal, &["-c", "--dangerously-bypass-hook-trust"])?;
                        check_child_words(&terminal, "environ", &[&home_entry])?;
                        let argv = child_argv(&terminal)?;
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
                        Ok(argv)
                    })
                    .await?;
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

/// Fill a fresh private `CODEX_HOME`: a dummy API key (mode 0600, as Codex keeps its own), an empty `config.toml` and
/// the daemon settings that keep its updater off (`DAEMON_SETTINGS`). The key only has to let Codex reach its composer;
/// nothing here sends a prompt.
fn prepare_private_codex_home(home: &Path) -> anyhow::Result<()> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(home.join("auth.json"))?
        .write_all(br#"{"OPENAI_API_KEY":"sk-farhelm-probe"}"#)?;
    std::fs::write(home.join("config.toml"), "")?;
    let (settings, contents) = DAEMON_SETTINGS;
    let settings = home.join(settings);
    let state = settings
        .parent()
        .expect("the daemon settings file sits in a directory");
    // Codex keeps its daemon state private, so the directory starts that way.
    std::fs::DirBuilder::new().mode(0o700).create(state)?;
    std::fs::write(settings, contents)?;
    Ok(())
}

/// The `CODEX_HOME=<home>` environment entry both sessions give Codex. A home that is not UTF-8 is refused rather than
/// converted lossily (R-039HR): a replaced character would name another directory, possibly none, and Codex would then
/// fall back to a home of its own choosing.
fn codex_home_entry(home: &Path) -> anyhow::Result<String> {
    let home = home
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("the private CODEX_HOME path is not UTF-8"))?;
    Ok(format!("CODEX_HOME={home}"))
}

/// The launch prefix that gives Farhelm's Codex launch the private home: `env` and the `CODEX_HOME=<home>` entry,
/// quoted as one raw shell word (R-NQHRB), so a path with spaces or `$` cannot split or expand.
fn codex_home_prefix(home_entry: &str) -> Vec<String> {
    vec!["env".into(), shell_words::quote(home_entry).into_owned()]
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

/// Make `work` a new, empty git repository: a fresh workspace Codex has never seen, which it asks about trusting.
async fn git_init(work: &Path) -> DriftResult {
    std::fs::create_dir(work).map_err(anyhow::Error::from)?;
    let status = tokio::process::Command::new("git")
        .args(["init", "-q"])
        .arg(work)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .status()
        .await
        .map_err(|error| anyhow::Error::new(error).context("could not run git init"))?;
    if !status.success() {
        return Err(anyhow::anyhow!("git init exited {status}").into());
    }
    Ok(())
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

/// The owned Codex process's whole command line, program first: for the native binary, the CLI and its arguments;
/// for an npm install, the interpreter and script come first, which the negative control copies just the same. An
/// argument that is not UTF-8 is refused (R-039HR) rather than replaced, since the
/// negative control has to pass the very same words back to Codex.
fn child_argv(term: &Terminal<'_>) -> anyhow::Result<Vec<String>> {
    let bytes = read_child_proc(term, "cmdline")?;
    split_cmdline(&bytes)
}

/// Split a NUL-terminated `/proc/<pid>/cmdline` into its arguments.
fn split_cmdline(bytes: &[u8]) -> anyhow::Result<Vec<String>> {
    let body = bytes.strip_suffix(b"\0").unwrap_or(bytes);
    if body.is_empty() {
        return Ok(Vec::new());
    }
    body.split(|byte| *byte == 0)
        .map(|arg| {
            String::from_utf8(arg.to_vec())
                .map_err(|_| anyhow::anyhow!("an argument of the owned CLI child is not UTF-8"))
        })
        .collect()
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
    let root = terminal
        .host
        .child_root()
        .ok_or_else(|| anyhow::anyhow!("the agent process is not live"))?;
    std::fs::write(work.join("record-tree.sh"), RECORD_TREE).map_err(anyhow::Error::from)?;
    // `exec`, so that the recording shell is the very process Codex spawned (`chain_verdict` relies on it): Codex
    // starts a `!` command in a login shell that leads its own session, and a shell that did not replace itself would
    // leave that session leader between the script and the agent.
    run_in_shell_mode(terminal, "exec sh ./record-tree.sh").await?;
    let chain = wait_for_chain(terminal, &work.join("tree.txt")).await?;
    if terminal.host.child_root() != Some(root) {
        return Err(anyhow::anyhow!("the agent process changed during the probe").into());
    }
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
            let same = std::fs::read_to_string(format!("/proc/{}/stat", entry.pid))
                .ok()
                .and_then(|stat| parse_stat_line(&stat))
                .is_some_and(|now| now.start == entry.start);
            same && std::fs::read_to_string(format!("/proc/{}/cgroup", entry.pid))
                .is_ok_and(|cgroup| cgroup.lines().any(|line| line.ends_with(&suffix)))
        }))
    }
}

/// Run `body` with a private Codex shared server started in `home`, inside a transient user scope named for this run
/// (`farhelm-<uuid>-codex-daemon.scope`), and end it afterwards whatever `body` did, a panic included (R-NVVVC). The
/// server `setsid()`s away from its starter, so the scope is the only handle that is sure to reach everything it
/// leaves running. Without a systemd user manager to make one, the probe COULD NOT RUN: a server outside any scope
/// could outlive the test.
async fn with_private_codex_daemon(
    binary: &str,
    home: &Path,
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
    prefix.insert(options_end, DAEMON_SCOPE_MAX.into());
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

/// Run `command` through Codex's shell mode (`!` in its composer) without a model turn: no vendor turn is spent, and
/// no model can decline it. That matters on a machine whose user instructions tell the model to do something else
/// first; Codex once refused to run the script when such a step failed. A `!` command is executed by Codex's app
/// server, the same process that runs the model's tool calls, embedded or shared, so where it runs is where Codex's
/// own commands run; it skips the sandbox and approval those take (Codex 0.163.0's source).
///
/// The `!` is sent alone and the footer's "Shell mode" awaited before the command is typed, because a `!` and the
/// command sent together left the command unsubmitted; the cue must be absent beforehand, or the wait could end at
/// once and bring that race back.
async fn run_in_shell_mode(terminal: &mut Terminal<'_>, command: &str) -> DriftResult {
    if terminal
        .host
        .screen_tail(SCREEN_BYTES)
        .to_lowercase()
        .contains("shell mode")
    {
        return Err(anyhow::anyhow!(
            "\"shell mode\" was on screen before the `!`\n{}",
            terminal.diagnostics()
        )
        .into());
    }
    terminal
        .client
        .send_keys(terminal.channel, b"!".to_vec())
        .await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    loop {
        let text = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
        terminal.check(&text, false).await?;
        if text.contains("shell mode") {
            break;
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "Codex did not enter its shell mode\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
    terminal.type_text(command, false).await?;
    terminal
        .client
        .send_keys(terminal.channel, b"\r".to_vec())
        .await;
    Ok(())
}

/// How long Codex may take to run the recording script once its shell-mode command is submitted. No model turn is
/// involved, so this is far below `TURN_LIMIT`: the script runs in well under a second, and anything near this long
/// means Codex never ran it.
const CHAIN_LIMIT: Duration = Duration::from_secs(30);

/// Wait up to `CHAIN_LIMIT` for Codex to write the recorded chain, checking the screen for refusals and an ended
/// agent on every pass.
async fn wait_for_chain(terminal: &mut Terminal<'_>, path: &Path) -> Result<String, DriftError> {
    let waited = tokio::time::timeout(CHAIN_LIMIT, async {
        loop {
            terminal
                .check(
                    &terminal.host.screen_tail(SCREEN_BYTES).to_lowercase(),
                    false,
                )
                .await?;
            match std::fs::read_to_string(path) {
                Ok(chain) => return Ok(chain),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(anyhow::Error::from(error).into()),
            }
            pace().await;
        }
    })
    .await;
    waited.unwrap_or_else(|_| {
        Err(anyhow::anyhow!(
            "the agent did not record its command's process tree\n{}",
            terminal.diagnostics()
        )
        .into())
    })
}

/// One process in a recorded chain: its pid, parent, session and kernel start time (`/proc/<pid>/stat` fields 1, 4,
/// 6 and 22). Pid and start time are the pair a `ProcessRoot` pins.
#[derive(Debug, PartialEq, Eq)]
struct ChainEntry {
    pid: u32,
    ppid: u32,
    session: u32,
    start: u64,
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
        ppid: fields.get(1)?.parse().ok()?,
        session: fields.get(3)?.parse().ok()?,
        start: fields.get(19)?.parse().ok()?,
    })
}

/// Parse a recorded chain into its processes, command's shell first, refusing one that cannot be trusted: a line that
/// does not parse (it could have been the one that mattered), or a walk that does not link each process to the next as
/// its parent and end at pid 1 (an ancestor exited mid-walk). Both verdicts, inside the session and under the private
/// server, read the chain through this, so neither can rest on a partial walk.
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

/// Whether the recorded chain shows the command inside the session: it reaches `root` (by pid and start time), and
/// no process strictly between the command's shell and `root` leads its own session. Codex starts its shared server
/// with `setsid()`, so a server it started itself would still descend from the agent; the session leader in between
/// is what tells it apart. The shell itself may lead a session, since Codex starts its commands that way.
///
/// A chain that cannot be trusted gives no verdict: a line that does not parse (it could have been the root's), or a
/// walk that does not link each process to the next as its parent and end at pid 1 is an error, never "outside".
fn chain_verdict(chain: &str, root: ProcessRoot) -> anyhow::Result<bool> {
    let entries = chain_entries(chain)?;
    let Some(at) = entries
        .iter()
        .position(|entry| entry.pid == root.pid && entry.start == root.start)
    else {
        return Ok(false);
    };
    anyhow::ensure!(
        at > 0,
        "the recorded chain starts at the agent process, not at a command it ran"
    );
    Ok(entries[1..at]
        .iter()
        .all(|entry| entry.session != entry.pid))
}

drift_cases! {
    execute;
    drift_claude => Claude,
    drift_codex => Codex,
    drift_antigravity => Antigravity,
    drift_goose => Goose,
    drift_grok => Grok,
    drift_muse => Muse,
    drift_pi => Pi,
    drift_omp => Omp,
    drift_cursor => Cursor,
    drift_opencode => OpenCode,
}

/// The base category is the default, so every built-in agent must have a case there.
#[farhelm_testtrace::test]
fn base_covers_all_builtin_agent_harnesses() {
    let mut kinds = HARNESSES.to_vec();
    kinds.extend([LaunchHarness::Bash, LaunchHarness::Zsh]);
    assert!(LaunchHarness::is_ordering_of_built_ins(&kinds));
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
/// parent, session and field 22; a line with too few fields or a non-numeric pid does not parse.
#[farhelm_testtrace::test]
fn a_stat_line_parses_to_its_pid_parent_session_and_start_time_whatever_the_name() {
    assert_eq!(
        parse_stat_line(&stat_line(4242, "codex) (x y", 1, 4200, 987_654)),
        Some(ChainEntry {
            pid: 4242,
            ppid: 1,
            session: 4200,
            start: 987_654
        })
    );
    assert_eq!(parse_stat_line("4242 (sh) S 1 4242"), None);
    let line = stat_line(4242, "sh", 1, 4242, 5);
    assert_eq!(parse_stat_line(&line.replacen("4242", "pid", 1)), None);
}

/// A command counts as inside the session only when its ancestry holds the agent's process itself, directly rather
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

/// Both probe sessions reach the private home only through the `CODEX_HOME` entry, passed as a raw shell word. A home
/// that splits, expands or loses a character would point Codex at another home, where the shared server under test is
/// not running. Specified: the entry names the path exactly; Farhelm's launch prefix is `env` and the entry as one
/// shell word, even with spaces and `$`; a non-UTF-8 home is refused. The negative control's own quoting is specified
/// with the control (`the_negative_control_is_the_checked_launch_without_no_daemon`).
#[farhelm_testtrace::test]
fn the_private_codex_home_reaches_codex_as_one_exact_word() {
    use std::os::unix::ffi::OsStrExt as _;
    let home = Path::new("/tmp/fh-it.x/a home $HOME");
    let entry = codex_home_entry(home).unwrap();
    assert_eq!(entry, "CODEX_HOME=/tmp/fh-it.x/a home $HOME");
    assert_eq!(
        shell_words::split(&codex_home_prefix(&entry).join(" ")).unwrap(),
        ["env", entry.as_str()]
    );
    let not_utf8 = Path::new(std::ffi::OsStr::from_bytes(b"/tmp/fh-it.x/\xff"));
    assert!(codex_home_entry(not_utf8).is_err());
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
