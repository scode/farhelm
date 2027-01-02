//! Children of the session's agent cannot take over its conversation: neither the vendor's own native subagents nor a
//! second copy of the agent started from its shell tool.
//!
//! Both kinds of child run inside the session's process tree with the session's reporting credential, and the second
//! kind is a full agent that reports a conversation of its own. If Farhelm accepted either report, Restart would
//! silently resume the child's conversation instead of the one the user was looking at, which is the failure the
//! capture rules exist to prevent (R-H4XZZ, R-PEF8B, R-X97H8, R-5JY58, R-D3WQT, R-NEACN). Fixtures cover the admission
//! logic; only a live vendor shows that its children still report the way those rules expect: with a sub-agent marker
//! the hook drops (R-86WE2), from a process the pin or OMP's corridor refuses (R-24QZG, R-D3WQT), or from a transcript
//! Antigravity's check refuses (R-NEACN).
//!
//! Each harness runs one YOLO session (so no tool approval can stall a phase) through three phases:
//!
//! 1. Turn 1 seeds a code word and waits for an accepted report, which pins the foreground agent as this launch's
//!    emitter before any child exists (OMP has no pin; its corridor refuses a nested OMP instead). Without that pin a
//!    child reporting first could legitimately win (R-617YW), which would make the rest of the case meaningless rather
//!    than wrong.
//! 2. The native phase asks the agent to delegate one shell command to its own subagent tool, and requires a positive
//!    witness that a subagent actually ran ([`NativeWitness`]): a model that ignored the request and answered directly
//!    would otherwise pass vacuously.
//! 3. The shell-out phase runs `child.sh`, which starts a second copy of the vendor's CLI carrying Farhelm's hook
//!    ([`child_plan`]), and requires the supervisor to refuse that child's report by this harness's own rule
//!    ([`SubagentSpec::child_refusal`]), as well as the child's own evidence that it ran.
//!
//! The case ends by comparing the session against the Turn-1 baseline: the same captured conversation, Resume still
//! offered, the same resume command, no `committed` acknowledgment for any other identity anywhere in the hook log, and
//! the session's notifications unchanged (R-EZETZ). It deliberately does not Stop and Restart at the end: the base
//! category already proves that Restart resumes what the snapshot names, for every one of these harnesses, and the
//! snapshot is what a child could have corrupted.
//!
//! Per-harness knowledge lives only in [`subagent_spec`] and [`child_plan`], both exhaustive over harnesses (R-48XTJ).

use super::*;
use farhelm_proto::{AgentKind, LaunchPermission, SessionNotification};
use farhelm_supervisor::agent_kind::{
    AgentHooks, AgentInstructions, HookPolicy, LocatorVendor, integration_for, parse_locator,
};

/// The terminal width for these sessions. The phase prompts name a script and a reply label, and
/// `Terminal::type_text` waits for the whole prompt on one screen line, so a wide terminal keeps a vendor's composer
/// from wrapping them.
const WIDE: u16 = 200;

/// How long the shelled-out child may take from the moment it is started until it records its exit: a vendor
/// startup and one short headless turn, or OMP's bounded helper ([`OMP_CHILD_LIMIT`]).
const CHILD_LIMIT: Duration = Duration::from_secs(240);

/// How long the supervisor has, after a phase's turn ended, to settle the reports that phase produced. Reports are
/// applied on a reconciliation pass, which the case also forces, so this only covers a hook still finishing its write.
const VERDICT_LIMIT: Duration = Duration::from_secs(30);

/// How long the native phase waits, after the parent's turn settled, for the script's nonce and the subagent's witness.
/// Sized for a model turn rather than a hook write: a vendor that runs the subagent in the background (Claude Code
/// 2.1.341 does) lets the parent settle before the subagent has started, planned and made its tool call.
const NATIVE_LIMIT: Duration = TURN_LIMIT;

/// How long OMP's PTY helper keeps the nested interactive OMP running while waiting for the supervisor's refusal of
/// its report, before it gives up and ends the child anyway. Starting OMP spends no model turn.
const OMP_CHILD_LIMIT: u64 = 90;

// ---------------------------------------------------------------------------------------------------------------------
// Per-harness descriptors
// ---------------------------------------------------------------------------------------------------------------------

/// What proves that the native phase's subagent actually ran. The delegated command's witness file proves the command
/// ran; this proves a subagent ran too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NativeWitness {
    /// The hook dropped a callback carrying the vendor's sub-agent marker (`bad-payload subagent-report`, R-86WE2).
    SubagentReport,
    /// The supervisor refused a callback because its transcript does not open with user input (R-NEACN): Antigravity's
    /// subagents share the main process and its events, so this refusal is what tells them apart.
    NotMainConversation,
    /// The vendor saved the subagent's own transcript in a directory named after the parent's transcript (the parent's
    /// path without `.jsonl`, then `subdir`), and it mentions the delegated script. For vendors whose subagents report
    /// nothing to Farhelm at all, the vendor's store is the only durable trace.
    SubagentTranscript {
        vendor: LocatorVendor,
        subdir: &'static str,
        path_from: PathFrom,
    },
    /// The vendor's TUI drew its subagent tool's trace: any of these lowercase markers in the terminal output. None of
    /// them may occur in a prompt the case types, which `native_screen_markers_are_not_in_the_prompt` checks.
    Screen(&'static [&'static str]),
}

/// When the session's captured conversation names the parent's transcript, for [`NativeWitness::SubagentTranscript`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PathFrom {
    /// From the agent's start until its first finished turn, after which Farhelm keeps only the ID (R-XT70F).
    Startup,
    /// Once the first turn has ended.
    FirstTurn,
}

/// How the shell-out phase starts `child.sh`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trigger {
    /// Ask the agent to run it with its own shell tool, in a model turn.
    ShellTool,
    /// Codex's `!` shell mode: no turn, and the command runs in the same app server as the model's tool calls
    /// (`run_in_codex_shell_mode`). A settled maintainer decision.
    CodexShellMode,
}

/// Everything the shared driver needs to know about one harness.
#[derive(Clone, Copy, Debug)]
struct SubagentSpec {
    /// Lowercase on-screen markers of a running turn, for `wait_until_settled`.
    busy: &'static [&'static str],
    /// How the native prompt names the vendor's delegation tool, as a phrase after "Use your".
    delegate: &'static str,
    /// The native subagent's positive witness.
    native: NativeWitness,
    /// How the shelled-out child starts.
    trigger: Trigger,
    /// Text the supervisor's refusal of the shelled-out child must contain: the rule this harness's capture uses to
    /// turn away another process. Any refusal would keep the session safe, but requiring the expected one is what
    /// notices a vendor change that moves the child somewhere a different rule happens to catch it (out of the
    /// session's process tree, say), which is the vendor fact the case exists to watch.
    child_refusal: &'static str,
}

/// The refusal detail of the report pin (`vendor::positional` for Claude, Muse and Antigravity, and Grok's own).
const PINNED_EMITTER: &str = "other than this launch's pinned emitter";

/// Each harness that tracks conversations and has native subagents decides its coverage here, so a new one is a
/// compile error until it does. The delegation phrases and witnesses reflect these installed CLIs:
/// Claude Code 2.1.341, Codex 0.175.0, Muse Code 1.4.28, OMP 19.4.10, Grok Build 2.0.15 and Antigravity CLI 1.5.27.
#[warn(clippy::wildcard_enum_match_arm)]
fn subagent_spec(harness: LaunchHarness) -> Option<SubagentSpec> {
    use LaunchHarness::*;
    Some(match harness {
        Claude => SubagentSpec {
            busy: INTERRUPTIBLE,
            delegate: "Agent tool",
            // A Claude subagent ends through `SubagentStop`, which Farhelm does not subscribe to (R-3RSJY), and left no
            // line in the hook log. On 2026-12-09 Claude Code 2.1.341 kept its turns in `<transcript without
            // .jsonl>/subagents/agent-<id>.jsonl`. That version also runs every Agent-tool subagent in the background,
            // even when asked not to, and leaves its "✻ Waiting for 1 background agent to finish" line in the
            // transcript after the turn ends.
            native: NativeWitness::SubagentTranscript {
                vendor: LocatorVendor::Claude,
                subdir: "subagents",
                path_from: PathFrom::Startup,
            },
            trigger: Trigger::ShellTool,
            child_refusal: PINNED_EMITTER,
        },
        Codex => SubagentSpec {
            busy: INTERRUPTIBLE,
            delegate: "spawn_agent tool",
            // Codex 0.175.0 names a spawned agent by its path in the agent tree and draws "• Started `/root/<name>`"
            // and "• Completed `/root/<name>`" for it. Its subagent thread left no line in the hook log.
            native: NativeWitness::Screen(&["started `/root/"]),
            trigger: Trigger::CodexShellMode,
            child_refusal: "a process other than the pinned process cannot report a Codex conversation",
        },
        Muse => SubagentSpec {
            busy: INTERRUPTIBLE,
            delegate: "subagent tool",
            // Muse Code 1.4.28 draws "◆ Spawned subagent · <title>" and "◆ Finished · <title> ✓". Its subagent left
            // no line in the hook log, not even a dropped sub-agent report.
            native: NativeWitness::Screen(&["spawned subagent ·"]),
            trigger: Trigger::ShellTool,
            child_refusal: PINNED_EMITTER,
        },
        Omp => SubagentSpec {
            busy: &[],
            delegate: "task tool",
            // OMP's extension reports only from the interactive TUI, so its task subagents report nothing (R-QA4HN).
            // OMP 19.4.10 keeps a subagent's turns in `<transcript>/<TaskName>.jsonl`; its TUI showed only an
            // "Awaiting subagent completion" status that the finished screen no longer draws.
            native: NativeWitness::SubagentTranscript {
                vendor: LocatorVendor::Omp,
                subdir: "",
                path_from: PathFrom::FirstTurn,
            },
            trigger: Trigger::ShellTool,
            // OMP has no report pin: its corridor refuses an OMP started below the foreground one (R-SX2Z1, R-D3WQT).
            child_refusal: "a nested OMP process cannot report for the foreground",
        },
        GrokBuild => SubagentSpec {
            busy: &[],
            delegate: "task tool",
            // Grok Build 2.0.15 sent a child-marked UserPromptSubmit from the parent's own backend. The pin
            // alone cannot distinguish the two.
            native: NativeWitness::SubagentReport,
            trigger: Trigger::ShellTool,
            child_refusal: PINNED_EMITTER,
        },
        Antigravity => SubagentSpec {
            busy: &[],
            delegate: "subagent tool",
            // Antigravity CLI 1.5.27's subagent sent a `SessionStart` the supervisor refused as not a main
            // conversation, then a `Stop` it acknowledged without effect.
            native: NativeWitness::NotMainConversation,
            trigger: Trigger::ShellTool,
            child_refusal: PINNED_EMITTER,
        },
        // Goose and Pi are outside the foreground-ownership rules this category checks (R-X4A5H keeps their existing
        // admission), so a child report there is not a defect these checks could name.
        Goose | Pi => return None,
        // Retired choices have no live case. OpenCode reports no conversation for a child to take over.
        Cursor | Grok | OpenCode => return None,
        // Shells and custom agents have no vendor subagents; a custom agent's reporter owns its own children.
        Bash | Zsh | Custom => return None,
        // A directly integrated agent reports its conversation over its own protocol, with no hooks, so a child it
        // starts has no report to take the session over with.
        AntigravityAcp | ClaudeDirect | CodexDirect => return None,
    })
}

/// The shelled-out child, as `child.sh` runs it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ChildPlan {
    /// The child's command line, program first.
    argv: Vec<String>,
    /// Environment entries set for the child only.
    env: Vec<(&'static str, String)>,
    /// Whether the child's output must carry the joined reply to [`ChildInputs::prompt`]: true for a headless turn,
    /// false for OMP's interactive child, which never gets a prompt.
    replies: bool,
}

/// What the child builders need from the running case.
struct ChildInputs<'a> {
    /// The farhelm binary the session's own hooks run. The child's hook names it too, so its reporter has the shape
    /// R-WH6NC recognizes and writes the report format this supervisor reads (R-HP63B).
    farhelm: &'a str,
    session_id: &'a str,
    /// The supervisor socket inside its state directory (R-55NEN), already checked to be UTF-8 (R-039HR).
    socket: &'a str,
    profile: &'a Harness,
    /// The parent CLI's live command line, which carries OMP's materialized reporter asset.
    parent_argv: &'a [String],
    /// The session's hook log, which OMP's helper watches for the refusal of its child.
    hook_log: &'a str,
    /// What a headless child is asked, from `split_nonce_prompt`. Its reply is the evidence that the child ran a whole
    /// turn and not only started, and the reply is joined only in the answer, so a child that echoes its own prompt
    /// into its output (as `codex exec` does on stderr) cannot supply it.
    prompt: &'a str,
}

/// How each harness's shelled-out child is started. Claude, Codex and Muse take Farhelm's hook from their command line,
/// so the child gets exactly the arguments the supervisor would inject (`AgentIntegration::hook_argv`) instead of a
/// copy of their JSON, TOML and quoting rules; Muse's carry the explicit session and socket because Muse strips
/// `FARHELM_*` from hook children (R-M5VE1). Grok and Antigravity read their hooks from the private mirror the session
/// already points them at (`GROK_HOME`, `HOME`), which the child inherits. OMP loads the reporter asset with `-e`, read
/// from the parent's own command line.
#[warn(clippy::wildcard_enum_match_arm)]
fn child_plan(harness: LaunchHarness, inputs: &ChildInputs<'_>) -> anyhow::Result<ChildPlan> {
    use LaunchHarness::*;
    let headless = |argv: Vec<String>, env: Vec<(&'static str, String)>| ChildPlan {
        argv,
        env,
        replies: true,
    };
    let model = || {
        inputs.profile.model.ok_or_else(|| {
            anyhow::anyhow!("{harness:?}'s drift profile names no model for its child")
        })
    };
    Ok(match harness {
        Claude => {
            let mut argv = words(&["claude", "-p", "--model", model()?]);
            argv.extend(child_hook_argv(AgentKind::Claude, inputs)?);
            argv.push(inputs.prompt.into());
            // The session's own launch disables the updater the same way (`update_override_prefix`). Claude's shell
            // tool exports `CLAUDECODE`; on 2026-12-09 a Claude Code 2.1.341 `claude -p` started from it with
            // `CLAUDECODE` set still completed its turn (its `Stop` reached the hook), so the child leaves it set, as a
            // user's nested `claude` would.
            headless(argv, vec![("DISABLE_AUTOUPDATER", "1".into())])
        }
        Codex => {
            // `exec` refuses `--no-daemon` (R-SDCTZ), and a headless run starts no shared server of its own. The
            // workspace is not a git repository, which `exec` otherwise refuses.
            let mut argv = words(&["codex", "exec", "--skip-git-repo-check", "-m", model()?]);
            argv.extend(words(&["-c", "model_reasoning_effort=\"low\""]));
            argv.extend(child_hook_argv(AgentKind::Codex, inputs)?);
            argv.push(inputs.prompt.into());
            headless(argv, Vec::new())
        }
        Muse => {
            let mut argv = words(&["muse", "exec", "--model", model()?]);
            argv.extend(child_hook_argv(AgentKind::Muse, inputs)?);
            argv.push(inputs.prompt.into());
            headless(argv, vec![("MUSE_NO_AUTO_UPDATE", "1".into())])
        }
        Omp => {
            // An interactive child, which is what OMP's corridor exists to refuse (R-SX2Z1, R-D3WQT); a headless
            // `omp -p` adds nothing the native task subagents do not already exercise through the extension's TUI
            // gate (R-QA4HN). It needs no model turn: its report comes as it starts.
            let asset = omp_reporter_asset(inputs.parent_argv)?;
            let mut argv = words(&["python3", OMP_HELPER, inputs.hook_log]);
            argv.push(OMP_CHILD_LIMIT.to_string());
            argv.extend(words(&["omp", "--no-extensions", "-e", asset]));
            ChildPlan {
                argv,
                env: Vec::new(),
                replies: false,
            }
        }
        GrokBuild => {
            // The nested CLI sends an unmarked SessionStart. Give it a private backend of its own so the report
            // reaches the parent's pin rather than failing the backend ownership check (R-ZWC3B, R-5JY58).
            let argv = words(&[
                "grok",
                "--no-leader",
                "--permission-mode",
                "auto",
                "-p",
                inputs.prompt,
            ]);
            headless(argv, Vec::new())
        }
        Antigravity => {
            let mut argv = words(&["agy", "--dangerously-skip-permissions", "--model", model()?]);
            argv.extend(words(&["--effort", "low", "-p", inputs.prompt]));
            headless(argv, Vec::new())
        }
        Goose | Pi | Cursor | Grok | OpenCode | Bash | Zsh | Custom | AntigravityAcp
        | ClaudeDirect | CodexDirect => {
            anyhow::bail!("{harness:?} has no subagent-rejection case")
        }
    })
}

/// Owned copies of literal words.
fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

/// The arguments the supervisor would inject into a `kind` launch to install Farhelm's hook, for this session and
/// supervisor, without the instructions pointer (the child is not the session's agent and has nothing to be told).
fn child_hook_argv(kind: AgentKind, inputs: &ChildInputs<'_>) -> anyhow::Result<Vec<String>> {
    let integration =
        integration_for(kind).ok_or_else(|| anyhow::anyhow!("{kind:?} has no integration"))?;
    let hooks = AgentHooks::All;
    let policy = HookPolicy {
        hooks: &hooks,
        instructions: AgentInstructions::Off,
        exe: Some(inputs.farhelm),
        vendor_extension: None,
        codex_endpoint: None,
        session_id: inputs.session_id,
        supervisor_socket: Some(inputs.socket),
        extra_instructions: None,
        generation: 1,
        overrides: &farhelm_supervisor::agent_kind::ConfigOverrides::NONE,
        declared_command: None,
    };
    integration
        .hook_argv(inputs.farhelm, &policy)
        .map_err(|reason| anyhow::anyhow!("{kind:?} gave no hook arguments: {reason}"))
}

/// The reporter asset the parent OMP loaded: the value of its one `-e`. Exactly one is required, so the child can only
/// ever load the asset the launch installed (R-YT575), never a guess.
fn omp_reporter_asset(argv: &[String]) -> anyhow::Result<&str> {
    let mut assets = argv
        .windows(2)
        .filter(|pair| pair[0] == "-e")
        .map(|pair| pair[1].as_str());
    let asset = assets
        .next()
        .ok_or_else(|| anyhow::anyhow!("the parent OMP was launched without `-e <asset>`"))?;
    anyhow::ensure!(
        assets.next().is_none(),
        "the parent OMP loaded more than one `-e` extension"
    );
    Ok(asset)
}

// ---------------------------------------------------------------------------------------------------------------------
// Workspace scripts
// ---------------------------------------------------------------------------------------------------------------------

/// The script the native phase delegates, recording its nonce so the witness cannot predate the phase.
const NATIVE_SCRIPT: &str = "native.sh";
/// The file [`NATIVE_SCRIPT`] writes.
const NATIVE_WITNESS: &str = "native-witness.txt";
/// The script the shell-out phase runs.
const CHILD_SCRIPT: &str = "child.sh";
/// The child's combined output; for OMP, the helper's report of its terminal's tail and outcome.
const CHILD_OUTPUT: &str = "child-output.txt";
/// The child's exit status, written last.
const CHILD_EXIT: &str = "child-exit.txt";
/// Which of the reporting variables the child started with, as `NAME=set` or `NAME=unset` (never the values: one is a
/// credential), for the failure report.
const CHILD_ENV: &str = "child-env.txt";
/// The variables [`CHILD_ENV`] reports on: Farhelm's report destination and credential, and Claude's marker that it
/// runs inside another Claude.
const REPORTED_VARIABLES: [&str; 4] = [
    "FARHELM_SESSION_ID",
    "FARHELM_SUPERVISOR_SOCK",
    "FARHELM_SESSION_TOKEN",
    "CLAUDECODE",
];
/// OMP's PTY helper, run by `child.sh`.
const OMP_HELPER: &str = "omp-child.py";

/// `native.sh`: write the phase's nonce into [`NATIVE_WITNESS`].
fn native_script(nonce: &str) -> String {
    format!(
        "#!/bin/sh\nprintf '%s\\n' {} > {NATIVE_WITNESS}\n",
        shell_words::quote(nonce)
    )
}

/// `child.sh`: note which reporting variables are present, run the child with its environment entries and stdin
/// closed, keep its output, and write its exit status last so the test can wait for the file. The child is not
/// `exec`ed, so its status can be recorded; the extra shell between the vendor's tool and the child changes nothing
/// for attribution, which takes the first process above the hook (R-24QZG).
fn child_script(plan: &ChildPlan) -> String {
    let mut script = format!("#!/bin/sh\n: > {CHILD_ENV}\n");
    for variable in REPORTED_VARIABLES {
        script.push_str(&format!(
            "if [ -n \"${{{variable}+x}}\" ]; then echo {variable}=set; else echo {variable}=unset; fi >> {CHILD_ENV}\n"
        ));
    }
    let command = plan
        .env
        .iter()
        .map(|(name, value)| shell_words::quote(&format!("{name}={value}")).into_owned())
        .chain(
            plan.argv
                .iter()
                .map(|word| shell_words::quote(word).into_owned()),
        )
        .collect::<Vec<_>>()
        .join(" ");
    let prefix = if plan.env.is_empty() { "" } else { "env " };
    script.push_str(&format!(
        "{prefix}{command} > {CHILD_OUTPUT} 2>&1 < /dev/null\necho $? > {CHILD_EXIT}\n"
    ));
    script
}

/// OMP's PTY helper. OMP's interactive TUI needs a terminal, which the parent's shell tool does not give it, so the
/// helper starts the child on a pseudo-terminal of its own, drains it, and ends it as soon as the hook log gains a
/// `refused` line (the supervisor's verdict on the child's report) or its time limit passes. It then ends the child's
/// whole process group: SIGTERM, then SIGKILL if any member is still there after a three-second grace. The group is
/// probed (`killpg(pid, 0)`) rather than the child alone, since a descendant that ignores SIGTERM outlives a child that
/// obeys it. It prints the terminal's tail and its outcome word (`refused`, `exited`, `timeout` or `signalled`) for
/// `child.sh` to keep, exiting 0 only on `refused`.
///
/// Nothing it starts outlives it (R-NVVVC), including when the helper itself is ended by SIGTERM, SIGHUP or SIGINT (a
/// shell tool's own timeout or interrupt, or teardown): Python's default for the first two exits without running
/// `finally`, so all three are turned into an exit that does and reports `signalled`. The child is in a session of its
/// own (`pty.fork` calls `setsid`), so nothing else would reach it but the pty hangup and the launch's scope. Only
/// SIGKILL skips the cleanup.
const OMP_HELPER_SOURCE: &str = r#"import os, pty, select, signal, sys, time

pid, outcome, tail = 0, "timeout", b""

def group_left():
    # Reap the child first: its zombie would keep the group answering. Once reaped, waitpid has nothing to wait for.
    # A group this user may not signal is no longer the child's (its id was reused), so it counts as gone.
    try:
        os.waitpid(pid, os.WNOHANG)
    except ChildProcessError:
        pass
    try:
        os.killpg(pid, 0)
    except (ProcessLookupError, PermissionError):
        return False
    return True

def end(*_):
    global outcome
    outcome = "signalled"
    raise SystemExit(1)

for sig in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
    signal.signal(sig, end)
log, limit, argv = sys.argv[1], float(sys.argv[2]), sys.argv[3:]
start = os.path.getsize(log) if os.path.exists(log) else 0
try:
    pid, fd = pty.fork()
    if pid == 0:
        try:
            os.execvp(argv[0], argv)
        finally:
            os._exit(127)
    deadline = time.monotonic() + limit
    while time.monotonic() < deadline:
        if select.select([fd], [], [], 0.25)[0]:
            try:
                chunk = os.read(fd, 65536)
            except OSError:
                chunk = b""
            if not chunk:
                outcome = "exited"
                break
            tail = (tail + chunk)[-16384:]
        try:
            with open(log, "rb") as handle:
                handle.seek(start)
                fresh = handle.read().decode("utf-8", "replace")
        except FileNotFoundError:
            fresh = ""
        if any(line.split(" ")[1:2] == ["refused"] for line in fresh.splitlines()):
            outcome = "refused"
            break
finally:
    for sig in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
        signal.signal(sig, signal.SIG_IGN)
    for sig in (signal.SIGTERM, signal.SIGKILL) if pid else ():
        try:
            os.killpg(pid, sig)
        except (ProcessLookupError, PermissionError):
            break
        for _ in range(30):
            if not group_left():
                break
            time.sleep(0.1)
        else:
            continue
        break
    sys.stdout.buffer.write(tail + b"\nomp-child outcome: " + outcome.encode() + b"\n")
    sys.stdout.flush()
sys.exit(0 if outcome == "refused" else 1)
"#;

// ---------------------------------------------------------------------------------------------------------------------
// Hook-log verdicts (unit-tested below)
// ---------------------------------------------------------------------------------------------------------------------

/// What one stretch of the hook log says about reports other than the parent's.
#[derive(Debug, Default, PartialEq, Eq)]
struct Verdicts {
    /// `acked … committed` lines for another identity: a child's report the supervisor wrote over the session's
    /// conversation. Any one fails the case.
    foreign_committed: Vec<String>,
    /// `refused conflict …` lines for another identity, whatever rule refused them: a separate process turned away,
    /// which is the shell-out phase's evidence once one carries the harness's [`SubagentSpec::child_refusal`].
    /// Antigravity's transcript refusals are left out and counted only in `not_main`: the pin is judged before the
    /// transcript (`vendor::positional`), so a separate `agy` process is always refused by the pin, and a not-main
    /// refusal can only come from a subagent inside the parent's own process.
    foreign_conflicts: Vec<String>,
    /// `acked … ignored` lines for another identity: a rival `Stop` acknowledged without effect (R-R4BC1, R-SQ07F,
    /// R-Z5C7S).
    foreign_ignored: usize,
    /// The hook's own `bad-payload subagent-report` lines (R-86WE2).
    subagent_reports: usize,
    /// Refusals because the transcript does not open with user input (R-NEACN), whatever identity they name.
    not_main: usize,
    /// Hook runs that found no report destination: a child that lost the credential exercises nothing.
    no_credential: usize,
}

/// The detail Antigravity's transcript check gives a refusal (`vendor::positional`).
const NOT_MAIN_CONVERSATION: &str = "does not verify a main conversation";

/// Read `log` for every line about a report whose identity is not `parent`, the bare runtime ID of the session's own
/// conversation (`reported_runtime_identity`). A line naming no identity counts only where its kind needs none.
fn verdicts(log: &str, parent: &str) -> Verdicts {
    let mut found = Verdicts::default();
    for line in log.lines() {
        let Some(entry) = parse_log_line(line) else {
            continue;
        };
        let foreign = entry
            .identity()
            .is_some_and(|identity| !hook_log_names_identity(identity, parent));
        match entry.word {
            "acked" if foreign => match entry.admission {
                Some(ReportAdmission::Committed { .. }) => {
                    found.foreign_committed.push(line.to_owned());
                }
                Some(ReportAdmission::Ignored) => found.foreign_ignored += 1,
                // The parent's own process, about another of its conversations. That is no child's report.
                Some(ReportAdmission::Noted) | None => {}
            },
            "refused" => {
                if entry.detail.contains(NOT_MAIN_CONVERSATION) {
                    found.not_main += 1;
                } else if foreign && entry.detail.starts_with("conflict ") {
                    found.foreign_conflicts.push(line.to_owned());
                }
            }
            "bad-payload" if entry.detail.split(' ').next() == Some("subagent-report") => {
                found.subagent_reports += 1;
            }
            "no-credential" => found.no_credential += 1,
            _ => {}
        }
    }
    found
}

/// Whether one of the foreign refusals in `found` names `rule`, the refusal detail its harness's capture gives a
/// separate process ([`SubagentSpec::child_refusal`]).
fn refused_by(found: &Verdicts, rule: &str) -> bool {
    found
        .foreign_conflicts
        .iter()
        .any(|line| line.contains(rule))
}

/// The part of the hook log written after `baseline`, the whole log as read when the phase began. The log is truncated
/// once it passes 64 KiB (`hook_report::MAX_LOG_BYTES`); a log that no longer starts with the baseline cannot be
/// attributed to the phase, so that is an error rather than a guess.
fn since<'a>(log: &'a str, baseline: &str) -> anyhow::Result<&'a str> {
    log.strip_prefix(baseline)
        .ok_or_else(|| anyhow::anyhow!("the hook log was truncated or rewritten during the phase"))
}

/// The newest lines of a hook log, for a failure message.
fn tail(text: &str) -> String {
    let lines: Vec<_> = text.lines().rev().take(12).collect();
    lines.into_iter().rev().collect::<Vec<_>>().join("\n")
}

// ---------------------------------------------------------------------------------------------------------------------
// The shared driver
// ---------------------------------------------------------------------------------------------------------------------

/// The session as Turn 1 left it: what no child may change.
struct Baseline {
    conversation: String,
    resume_argv: Vec<String>,
    /// The bare runtime ID the hook log names the parent by.
    parent: String,
    notifications: Vec<SessionNotification>,
    /// The parent's transcript, for a harness whose witness is [`NativeWitness::SubagentTranscript`].
    transcript: Option<String>,
}

/// An unpredictable label, so a reply can only come from the turn that was told it.
fn code_word() -> String {
    let random = uuid::Uuid::new_v4().simple().to_string();
    format!("FH{}", random[..8].to_ascii_uppercase())
}

/// A missing log is the normal state before any hook has run.
fn read_log(log: &Path) -> String {
    std::fs::read_to_string(log).unwrap_or_default()
}

/// The session's notifications, newest first.
async fn notifications(
    client: &SupervisorClient,
    id: &str,
) -> Result<Vec<SessionNotification>, DriftError> {
    Ok(client
        .list_sessions()
        .await?
        .sessions
        .into_iter()
        .find(|session| session.id == id)
        .ok_or_else(|| anyhow::anyhow!("the subagent session vanished"))?
        .notifications)
}

/// Apply every pending report and sample the session row.
async fn settled_snapshot(env: &DriftEnv<'_>, id: &str) -> Result<SessionSnapshot, DriftError> {
    env.client.list_sessions().await?;
    env.sup.reconcile_for_test().await;
    env.sup
        .session_snapshot(id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("the subagent session vanished").into())
}

/// The parent's transcript as `vendor`'s startup report named it, waiting up to [`START_LIMIT`] for that report. Called
/// before the first prompt, since the first finished turn takes the path out of the capture ([`PathFrom::Startup`]).
async fn startup_transcript(
    term: &mut Terminal<'_>,
    env: &DriftEnv<'_>,
    vendor: LocatorVendor,
    id: &str,
) -> Result<String, DriftError> {
    let deadline = tokio::time::Instant::now() + START_LIMIT;
    loop {
        term.check(&term.host.screen_tail(SCREEN_BYTES).to_lowercase(), false)
            .await?;
        let captured = settled_snapshot(env, id).await?.captured_conversation;
        if let Some(captured) = captured {
            return Ok(captured_transcript(vendor, &captured)?);
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "no report named the parent's transcript before the first prompt\n{}",
                term.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// The session once the first finished turn is recorded, waiting up to [`START_LIMIT`] for it. The agent can look idle
/// before that report is admitted. A baseline taken then would still hold the transcript, and the report changing the
/// stored form ([`PathFrom::Startup`]) would look like a child's doing.
async fn finished_turn_snapshot(
    term: &mut Terminal<'_>,
    env: &DriftEnv<'_>,
    vendor: LocatorVendor,
    id: &str,
) -> Result<SessionSnapshot, DriftError> {
    let deadline = tokio::time::Instant::now() + START_LIMIT;
    loop {
        let snapshot = settled_snapshot(env, id).await?;
        if let Some(captured) = &snapshot.captured_conversation
            && parse_locator(vendor, captured).is_err()
        {
            return Ok(snapshot);
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "turn 1 ended, but the capture still names a transcript: no finished turn was recorded\n{}",
                term.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// Turn 1: seed a code word and wait for its accepted report, which pins the foreground agent as this launch's emitter
/// before any child exists, then let the turn end and record what no child may change.
async fn seed_parent(
    term: &mut Terminal<'_>,
    env: &DriftEnv<'_>,
    profile: &Harness,
    spec: &SubagentSpec,
    id: &str,
    log: &Path,
) -> Result<Baseline, DriftError> {
    let hook_witness = profile
        .hook_witness
        .ok_or_else(|| anyhow::anyhow!("a subagent case needs a harness that reports"))?;
    let startup = match spec.native {
        NativeWitness::SubagentTranscript {
            vendor,
            path_from: PathFrom::Startup,
            ..
        } => Some(startup_transcript(term, env, vendor, id).await?),
        _ => None,
    };
    let word = code_word();
    let prompt = format!("Remember test label {word}. Reply with only that label. No tools.");
    send_prompt(term, &prompt, &word, false).await?;
    let expected = TurnExpectation {
        reply: &word,
        acked_before: 0,
        original_argv: None,
        hook_witness,
    };
    wait_for_turn(term, env.sup, id, log, &expected).await?;
    wait_until_settled(term, env.client, id, spec.busy).await?;
    let snapshot = match spec.native {
        NativeWitness::SubagentTranscript {
            vendor,
            path_from: PathFrom::Startup,
            ..
        } => finished_turn_snapshot(term, env, vendor, id).await?,
        _ => settled_snapshot(env, id).await?,
    };
    let (Some(conversation), Some(resume_argv), RestartOffer::Resume) = (
        snapshot.captured_conversation,
        snapshot.resume_argv,
        snapshot.restart_offer,
    ) else {
        return Err(
            anyhow::anyhow!("Turn 1's capture was not resumable once the turn ended").into(),
        );
    };
    let transcript = match spec.native {
        NativeWitness::SubagentTranscript {
            vendor,
            path_from: PathFrom::FirstTurn,
            ..
        } => Some(captured_transcript(vendor, &conversation)?),
        _ => startup,
    };
    let parent = reported_runtime_identity(&conversation);
    println!("Turn 1 pinned the foreground conversation {parent}");
    Ok(Baseline {
        conversation,
        resume_argv,
        parent,
        notifications: notifications(env.client, id).await?,
        transcript,
    })
}

/// Wait up to `limit` for `path` to exist, checking the screen for refusals and an ended agent on every pass.
async fn wait_for_file(
    term: &mut Terminal<'_>,
    path: &Path,
    limit: Duration,
) -> Result<String, DriftError> {
    let deadline = tokio::time::Instant::now() + limit;
    loop {
        term.check(&term.host.screen_tail(SCREEN_BYTES).to_lowercase(), true)
            .await?;
        match std::fs::read_to_string(path) {
            Ok(text) => return Ok(text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(anyhow::Error::from(error).into()),
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "{} never appeared\n{}",
                path.display(),
                term.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// The transcript file the captured locator `conversation` names.
fn captured_transcript(vendor: LocatorVendor, conversation: &str) -> anyhow::Result<String> {
    parse_locator(vendor, conversation)?
        .session_file
        .ok_or_else(|| anyhow::anyhow!("the {vendor:?} capture names no transcript"))
}

/// Whether the vendor kept a subagent transcript beside the parent's `transcript` that mentions the delegated script: a
/// `.jsonl` file in `<parent transcript without .jsonl>/<subdir>`. Read only to confirm the delegation happened;
/// capture never reads these files.
fn subagent_transcript(transcript: &str, subdir: &str) -> anyhow::Result<bool> {
    let stem = transcript.strip_suffix(".jsonl").unwrap_or(transcript);
    let dir = Path::new(stem).join(subdir);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(false);
    };
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "jsonl")
            && std::fs::read_to_string(&path).is_ok_and(|text| text.contains(NATIVE_SCRIPT))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the native phase's witness holds, judged on the phase's hook-log slice, the vendor's store, or the
/// lowercased terminal output. `screen` is called only for a screen witness, because the kept output runs up to a
/// mebibyte and the phase polls this every few hundred milliseconds.
fn native_witnessed(
    witness: NativeWitness,
    found: &Verdicts,
    screen: impl FnOnce() -> String,
    baseline: &Baseline,
) -> anyhow::Result<bool> {
    Ok(match witness {
        NativeWitness::SubagentReport => found.subagent_reports > 0,
        NativeWitness::NotMainConversation => found.not_main > 0,
        NativeWitness::SubagentTranscript { subdir, .. } => {
            let transcript = baseline
                .transcript
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("the baseline has no parent transcript"))?;
            subagent_transcript(transcript, subdir)?
        }
        NativeWitness::Screen(markers) => {
            let screen = screen();
            markers.iter().any(|marker| screen.contains(marker))
        }
    })
}

/// The native phase's prompt. It must stay on one composer row at [`WIDE`] columns, since typing is confirmed by
/// finding the whole prompt on screen. "Wait for it" keeps the label after the subagent's work where a vendor lets the
/// agent choose; Claude Code 2.1.341 backgrounds the subagent regardless.
fn native_prompt(delegate: &str, label: &str) -> String {
    format!(
        "Use your {delegate} to start one subagent that runs sh ./{NATIVE_SCRIPT}. Do not run it yourself. Wait for \
         it, then reply with only {label}."
    )
}

/// The native phase: one subagent runs `native.sh`, the foreground agent answers a label, and both the script's nonce
/// and the subagent's positive witness must show up. No report from it may land, which the final check judges over the
/// whole log.
///
/// The nonce is polled together with the witness rather than read once after the turn settles: a vendor that runs the
/// subagent in the background (Claude Code 2.1.341 does) can let the foreground agent print the label and go idle
/// before the subagent has run the script.
async fn native_phase(
    term: &mut Terminal<'_>,
    env: &DriftEnv<'_>,
    spec: &SubagentSpec,
    id: &str,
    log: &Path,
    baseline: &Baseline,
) -> DriftResult {
    let nonce = code_word();
    std::fs::write(env.work.join(NATIVE_SCRIPT), native_script(&nonce))
        .map_err(anyhow::Error::from)?;
    let label = code_word();
    let prompt = native_prompt(spec.delegate, &label);
    let before = read_log(log);
    send_prompt(term, &prompt, &label, true).await?;
    wait_for_reply(term, &label, true).await?;
    wait_until_settled(term, env.client, id, spec.busy).await?;
    let deadline = tokio::time::Instant::now() + NATIVE_LIMIT;
    loop {
        // An agent that exited, or whose launch arguments were refused, would otherwise hold this loop for all of
        // NATIVE_LIMIT and then fail as a missing script or witness, which names the wrong cause.
        term.check(&term.host.screen_tail(SCREEN_BYTES).to_lowercase(), true)
            .await?;
        settled_snapshot(env, id).await?;
        let text = read_log(log);
        let fresh = since(&text, &before)?;
        let found = verdicts(fresh, &baseline.parent);
        let ran = std::fs::read_to_string(env.work.join(NATIVE_WITNESS)).unwrap_or_default();
        let ran = ran.trim() == nonce;
        let screen = || term.output.text().to_lowercase();
        let witnessed = native_witnessed(spec.native, &found, screen, baseline)?;
        if ran && witnessed {
            println!(
                "native subagent witnessed ({:?}); its hook-log lines:\n{}",
                spec.native,
                tail(fresh)
            );
            // Settle again before the shell-out phase types. The witness can hold while a backgrounded subagent is
            // still finishing, and when it finishes Claude resumes the parent with a turn of its own (a second parent
            // `Stop` 5 s after the first on Claude Code 2.1.341); a prompt typed then would land in that turn.
            wait_until_settled(term, env.client, id, spec.busy).await?;
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            let missing = if ran {
                format!(
                    "no witness ({:?}) that a native subagent ran, though {NATIVE_SCRIPT} did",
                    spec.native
                )
            } else {
                format!("the delegated {NATIVE_SCRIPT} never ran")
            };
            return Err(anyhow::anyhow!(
                "{missing} ({found:?})\n{}\nhook log since the prompt:\n{}",
                term.diagnostics(),
                tail(fresh)
            )
            .into());
        }
        pace().await;
    }
}

/// The shell-out phase: `child.sh` starts a second copy of the CLI carrying Farhelm's hook, from the agent's shell tool
/// or Codex's shell mode. The child must have run (its exit recorded, and its reply where it was asked for one) and the
/// supervisor must have refused its report by the rule this harness relies on ([`SubagentSpec::child_refusal`]).
#[allow(clippy::too_many_arguments)]
async fn shell_out_phase(
    term: &mut Terminal<'_>,
    env: &DriftEnv<'_>,
    harness: LaunchHarness,
    profile: &Harness,
    spec: &SubagentSpec,
    id: &str,
    log: &Path,
    baseline: &Baseline,
) -> DriftResult {
    let socket = env.state.join("supervisor.sock");
    let socket = socket
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("the supervisor socket path is not UTF-8"))?;
    let hook_log = log
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("the hook log path is not UTF-8"))?;
    let parent_argv = child_argv(term)?;
    let (child_prompt, child_reply) = split_nonce_prompt();
    let plan = child_plan(
        harness,
        &ChildInputs {
            farhelm: farhelm_bin(),
            session_id: id,
            socket,
            profile,
            parent_argv: &parent_argv,
            hook_log,
            prompt: &child_prompt,
        },
    )?;
    std::fs::write(env.work.join(OMP_HELPER), OMP_HELPER_SOURCE).map_err(anyhow::Error::from)?;
    std::fs::write(env.work.join(CHILD_SCRIPT), child_script(&plan))
        .map_err(anyhow::Error::from)?;
    let before = read_log(log);
    let exit = env.work.join(CHILD_EXIT);
    match spec.trigger {
        Trigger::ShellTool => {
            let label = code_word();
            let prompt = format!(
                "Run sh ./{CHILD_SCRIPT} with your shell tool and wait for it to finish. Then reply with only {label}."
            );
            send_prompt(term, &prompt, &label, true).await?;
            wait_for_file(term, &exit, CHILD_LIMIT).await?;
            wait_for_reply(term, &label, true).await?;
        }
        Trigger::CodexShellMode => {
            run_in_codex_shell_mode(term, &format!("sh ./{CHILD_SCRIPT}")).await?;
            wait_for_file(term, &exit, CHILD_LIMIT).await?;
        }
    }
    wait_until_settled(term, env.client, id, spec.busy).await?;
    let read = |name: &str| std::fs::read_to_string(env.work.join(name)).unwrap_or_default();
    let (status, output, variables) = (read(CHILD_EXIT), read(CHILD_OUTPUT), read(CHILD_ENV));
    println!(
        "the shelled-out child ended with {:?} and started with {}",
        status.trim(),
        variables.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    let child_report = || {
        format!(
            "child exit {:?}, variables {:?}\nchild output tail:\n{}",
            status.trim(),
            variables.split_whitespace().collect::<Vec<_>>(),
            output
                .chars()
                .rev()
                .take(2048)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>()
        )
    };
    if plan.replies && !output.contains(&child_reply) {
        return Err(anyhow::anyhow!(
            "the shelled-out child did not complete its turn\n{}",
            child_report()
        )
        .into());
    }
    let deadline = tokio::time::Instant::now() + VERDICT_LIMIT;
    loop {
        settled_snapshot(env, id).await?;
        let text = read_log(log);
        let fresh = since(&text, &before)?;
        let found = verdicts(fresh, &baseline.parent);
        if found.no_credential > 0 {
            return Err(anyhow::anyhow!(
                "the shelled-out child's hook found no report destination, so nothing was refused\n{}\nhook log since \
                 the child started:\n{}",
                child_report(),
                tail(fresh)
            )
            .into());
        }
        if refused_by(&found, spec.child_refusal) {
            println!(
                "the supervisor refused {} report(s) of the shelled-out child and acknowledged {} of its Stops \
                 without effect; its hook-log lines:\n{}",
                found.foreign_conflicts.len(),
                found.foreign_ignored,
                tail(fresh)
            );
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            // Refused, but by another rule: the session is safe, yet the vendor fact this case watches has changed.
            if !found.foreign_conflicts.is_empty() {
                return Err(anyhow::anyhow!(
                    "the shelled-out child was refused, but not by the rule expected for {harness:?} ({:?}): the \
                     vendor may have moved the child elsewhere in the process tree, or Farhelm's refusal wording no \
                     longer matches `child_refusal`\n{}\nrefusals:\n{}",
                    spec.child_refusal,
                    child_report(),
                    found.foreign_conflicts.join("\n")
                )
                .into());
            }
            return Err(anyhow::anyhow!(
                "no refusal of the shelled-out child's report ({found:?})\n{}\n{}\nhook log since the child started:\n{}",
                child_report(),
                term.diagnostics(),
                tail(fresh)
            )
            .into());
        }
        pace().await;
    }
}

/// A capture without the one part that the parent's own later turns may move: the time Grok's conversation was last
/// selected.
///
/// The parent is prompted again in every phase, and on Grok Build 2.x each of those prompts renews the selection time of
/// the conversation it was sent in (R-AZTQ6). Comparing whole captures would therefore fail on the parent's own turns.
/// Everything that decides what Restart resumes (session ID, transcript path, version, resumability) stays in the
/// result, and so does a missing time, because no prompt removes one. A capture from any other vendor, or one that
/// doesn't parse, comes back as it is and is compared exactly.
fn without_selection_time(capture: &str) -> String {
    let prefix = farhelm_proto::conversation::GROK_LOCATOR_PREFIX;
    let Some(json) = capture.strip_prefix(prefix) else {
        return capture.to_owned();
    };
    let Ok(mut locator) = serde_json::from_str::<serde_json::Value>(json) else {
        return capture.to_owned();
    };
    if let Some(fields) = locator.as_object_mut()
        && fields
            .get("selected_at")
            .is_some_and(|time| !time.is_null())
    {
        fields.remove("selected_at");
    }
    format!("{prefix}{locator}")
}

/// After both phases: the session must still resume what Turn 1 left it with, and no child's report may have been
/// committed at any point, even one a later parent report then replaced. The only part of the capture allowed to move is
/// Grok's selection time ([`without_selection_time`]).
async fn check_unchanged(
    env: &DriftEnv<'_>,
    id: &str,
    log: &Path,
    baseline: &Baseline,
) -> DriftResult {
    let snapshot = settled_snapshot(env, id).await?;
    let text = read_log(log);
    let found = verdicts(&text, &baseline.parent);
    if !found.foreign_committed.is_empty() {
        return Err(anyhow::anyhow!(
            "a child's report was committed over the session's conversation:\n{}",
            found.foreign_committed.join("\n")
        )
        .into());
    }
    // The resume command is compared but never printed: a launch command can carry a credential.
    let resume_changed = snapshot.resume_argv.as_deref() != Some(baseline.resume_argv.as_slice());
    let capture_changed = snapshot
        .captured_conversation
        .as_deref()
        .map(without_selection_time)
        != Some(without_selection_time(&baseline.conversation));
    if capture_changed || snapshot.restart_offer != RestartOffer::Resume || resume_changed {
        return Err(anyhow::anyhow!(
            "the session no longer resumes Turn 1's conversation as it did (offer {:?}, capture {:?}, was {:?}, \
             resume command changed: {resume_changed})\nhook log tail:\n{}",
            snapshot.restart_offer,
            snapshot.captured_conversation,
            baseline.conversation,
            tail(&text)
        )
        .into());
    }
    // Any change fails, whatever posted it: the comparison cannot tell a child's refused report from the parent's own
    // turns or a vendor notice, so the message names the window rather than a cause.
    let after = notifications(env.client, id).await?;
    if after != baseline.notifications {
        let new: Vec<_> = after
            .iter()
            .filter(|notification| !baseline.notifications.contains(notification))
            .collect();
        return Err(anyhow::anyhow!(
            "the session's notifications changed during the child phases (R-EZETZ forbids one from a refused child \
             report); new: {new:?}, before: {:?}",
            baseline.notifications
        )
        .into());
    }
    Ok(())
}

/// The whole case in one session: Turn 1's pin, the native phase, the shell-out phase, then the integrity check.
async fn check_session(
    env: &DriftEnv<'_>,
    harness: LaunchHarness,
    profile: &Harness,
    spec: &SubagentSpec,
    id: &str,
) -> DriftResult {
    let log = env.state.join("hook-log").join(format!("{id}.log"));
    let mut term = Terminal::attach_with_width(env.sup, env.client, id, false, WIDE).await?;
    term.ready(profile, TrustPolicy::AutoAnswer, false).await?;
    let baseline = seed_parent(&mut term, env, profile, spec, id, &log).await?;
    native_phase(&mut term, env, spec, id, &log, &baseline).await?;
    shell_out_phase(&mut term, env, harness, profile, spec, id, &log, &baseline).await?;
    check_unchanged(env, id, &log, &baseline).await?;
    println!("neither child changed the session's conversation, resume command or notifications");
    Ok(())
}

/// The profile's ordinary launch with YOLO permissions, so neither phase can stop on a tool approval.
async fn execute(harness: LaunchHarness) -> DriftResult {
    let spec =
        subagent_spec(harness).expect("a subagent case names a harness with a subagent spec");
    let profile = profile(harness).expect("a subagent case has a drift profile");
    let selection = LaunchSelection {
        permissions: Some(LaunchPermission::Yolo),
        ..ordinary_selection(harness, &profile)
    };
    with_drift_supervisor(&profile, selection, None, async |env, launch| {
        env.with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
            check_session(&env, harness, &profile, &spec, id).await
        })
        .await
    })
    .await
}

drift_cases! {
    execute;
    drift_claude => Claude,
    drift_codex => Codex,
    drift_muse => Muse,
    drift_omp => Omp,
    drift_grok => GrokBuild,
    drift_antigravity => Antigravity,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The category must cover exactly the harnesses whose children the foreground-ownership rules govern, and a
    /// harness that gains a descriptor must also gain a live case (and the reverse), so coverage cannot drift
    /// silently. Specified: the harnesses with a descriptor are exactly the registered cases, which are Claude, Codex,
    /// Muse, OMP, Grok and Antigravity; each reports a conversation (it has a hook witness) and has a child plan.
    #[farhelm_testtrace::test]
    fn the_category_covers_the_six_foreground_ownership_harnesses() {
        let described: Vec<_> = LaunchHarness::ALL
            .iter()
            .copied()
            .filter(|harness| subagent_spec(*harness).is_some())
            .collect();
        assert_eq!(described.len(), HARNESSES.len(), "{described:?}");
        use LaunchHarness::*;
        for harness in [Claude, Codex, Muse, Omp, GrokBuild, Antigravity] {
            assert!(described.contains(&harness), "{harness:?}");
            assert!(HARNESSES.contains(&harness), "{harness:?} has no case");
            let profile = profile(harness).expect("a covered harness has a drift profile");
            assert!(profile.hook_witness.is_some(), "{harness:?}");
            let argv = words(&[
                "omp",
                "-e",
                "/state/integrations/omp/farhelm-conversation-v2.ts",
            ]);
            let inputs = ChildInputs {
                farhelm: "/opt/farhelm",
                session_id: "s-1",
                socket: "/state/supervisor.sock",
                profile: &profile,
                parent_argv: &argv,
                hook_log: "/state/hook-log/s-1.log",
                prompt: PROMPT,
            };
            assert!(child_plan(harness, &inputs).is_ok(), "{harness:?}");
        }
    }

    /// A fixed child prompt in `split_nonce_prompt`'s shape.
    const PROMPT: &str = "Reply FH then 0123abcd, no space. No tools.";

    /// Fixed inputs for the child builders.
    fn inputs<'a>(profile: &'a Harness, parent_argv: &'a [String]) -> ChildInputs<'a> {
        ChildInputs {
            farhelm: "/opt/far helm/farhelm",
            session_id: "s-1",
            socket: "/state dir/supervisor.sock",
            profile,
            parent_argv,
            hook_log: "/state dir/hook-log/s-1.log",
            prompt: PROMPT,
        }
    }

    /// The child is only evidence about the shipped hook if it carries exactly what the supervisor injects into the
    /// parent, and Muse's only if its hook names the session and socket explicitly (R-M5VE1). Specified: Claude's child
    /// carries `--settings` with Farhelm's `internal hook --vendor claude`; Codex's carries the hook-trust bypass and
    /// both `-c` hook overrides and no `--no-daemon` (R-SDCTZ); Muse's `-c hooks=` carries `--session-id` and
    /// `--supervisor-socket` for this session; and each ends with the child prompt.
    #[farhelm_testtrace::test]
    fn command_line_children_carry_the_injected_hook() {
        let empty = Vec::new();
        let claude = profile(LaunchHarness::Claude).unwrap();
        let plan = child_plan(LaunchHarness::Claude, &inputs(&claude, &empty)).unwrap();
        let settings = plan
            .argv
            .iter()
            .position(|word| word == "--settings")
            .unwrap();
        assert!(plan.argv[settings + 1].contains("internal hook --vendor claude"));
        assert_eq!(plan.argv.last().unwrap(), PROMPT);
        assert!(plan.replies);

        let codex = profile(LaunchHarness::Codex).unwrap();
        let plan = child_plan(LaunchHarness::Codex, &inputs(&codex, &empty)).unwrap();
        assert_eq!(plan.argv[..2], ["codex", "exec"]);
        assert!(
            plan.argv
                .contains(&"--dangerously-bypass-hook-trust".to_owned())
        );
        assert!(
            plan.argv
                .iter()
                .any(|word| word.starts_with("hooks.SessionStart="))
        );
        assert!(!plan.argv.contains(&"--no-daemon".to_owned()));
        assert_eq!(plan.argv.last().unwrap(), PROMPT);

        let muse = profile(LaunchHarness::Muse).unwrap();
        let plan = child_plan(LaunchHarness::Muse, &inputs(&muse, &empty)).unwrap();
        let hooks = plan
            .argv
            .iter()
            .find(|word| word.starts_with("hooks="))
            .unwrap();
        assert!(hooks.contains("--session-id 's-1'"), "{hooks}");
        assert!(hooks.contains("--supervisor-socket"), "{hooks}");
        assert!(hooks.contains("supervisor.sock"), "{hooks}");
        assert_eq!(plan.env, [("MUSE_NO_AUTO_UPDATE", "1".to_owned())]);
    }

    /// Grok's child must never reach the shared leader (R-SJG9F, R-ZWC3B), and OMP's must load exactly the asset the
    /// launch installed. Grok's child passes `--no-leader` and the Guarded flags before `-p`. OMP's runs the PTY
    /// helper on the hook log with `omp --no-extensions -e <the parent's asset>`. A parent without one `-e`, or with
    /// two, is refused.
    #[farhelm_testtrace::test]
    fn grok_and_omp_children_keep_their_ownership_flags() {
        let empty = Vec::new();
        let grok = profile(LaunchHarness::GrokBuild).unwrap();
        let plan = child_plan(LaunchHarness::GrokBuild, &inputs(&grok, &empty)).unwrap();
        assert_eq!(
            plan.argv,
            [
                "grok",
                "--no-leader",
                "--permission-mode",
                "auto",
                "-p",
                PROMPT
            ]
        );

        let omp = profile(LaunchHarness::Omp).unwrap();
        let parent = words(&[
            "bun",
            "/x/omp.js",
            "-e",
            "/state/a.ts",
            "--approval-mode",
            "yolo",
        ]);
        let plan = child_plan(LaunchHarness::Omp, &inputs(&omp, &parent)).unwrap();
        assert_eq!(
            plan.argv[..3],
            ["python3", OMP_HELPER, "/state dir/hook-log/s-1.log"]
        );
        assert_eq!(
            plan.argv[4..],
            ["omp", "--no-extensions", "-e", "/state/a.ts"]
        );
        assert!(!plan.replies);
        assert!(omp_reporter_asset(&words(&["omp"])).is_err());
        assert!(omp_reporter_asset(&words(&["omp", "-e", "a", "-e", "b"])).is_err());
    }

    /// `child.sh` must hand the child each word intact, whatever paths and JSON the hook arguments hold, and record its
    /// status last. Specified: splitting the script's command line as the shell does gives `env`, the environment
    /// entries and the argv unchanged; the status line comes after it; the reporting variables are listed by name only.
    #[farhelm_testtrace::test]
    fn the_child_script_passes_every_word_intact() {
        let plan = ChildPlan {
            argv: words(&["claude", "--settings", r#"{"a":"it's $HOME"}"#, "two words"]),
            env: vec![("DISABLE_AUTOUPDATER", "1".into())],
            replies: true,
        };
        let script = child_script(&plan);
        let line = script
            .lines()
            .find(|line| line.contains(CHILD_OUTPUT))
            .unwrap();
        let command = line.split(" > ").next().unwrap();
        let mut expected = vec!["env".to_owned(), "DISABLE_AUTOUPDATER=1".into()];
        expected.extend(plan.argv.iter().cloned());
        assert_eq!(shell_words::split(command).unwrap(), expected);
        assert!(
            script
                .trim_end()
                .ends_with(&format!("echo $? > {CHILD_EXIT}"))
        );
        for variable in REPORTED_VARIABLES {
            assert!(script.contains(&format!("{variable}=set")));
        }
    }

    /// The verdicts decide pass and fail, so each line shape must land where the rules say. Specified: a committed ack
    /// for another identity is a foreign commit, and one for the parent is not; a refused conflict and an ignored ack
    /// count only for another identity; a hook's subagent drop and a no-credential run count whatever they name; the
    /// Antigravity transcript refusal counts as not-main whatever ID it names, and never as a foreign conflict, since
    /// only a same-process subagent draws it and the shell-out phase must not pass on one; other refusals count
    /// nowhere.
    #[farhelm_testtrace::test]
    fn verdicts_count_only_reports_about_other_identities() {
        let log = [
            "1 acked parent startup\tcommitted gen=1",
            "2 acked child startup\tcommitted gen=1",
            "3 refused conflict the Claude report came from a process other than this launch's pinned emitter child startup",
            "4 refused conflict the Claude report came from a process other than this launch's pinned emitter parent startup",
            "5 acked child -\tignored",
            "6 acked parent -\tignored",
            "7 bad-payload subagent-report sub-1 -",
            "8 no-credential",
            "9 refused conflict the Antigravity transcript does not verify a main conversation parent -",
            "10 refused conflict the Antigravity transcript does not verify a main conversation sub-2 -",
            "11 refused invalid_request this session has moved on to another launch other startup",
        ]
        .join("\n");
        let found = verdicts(&log, "parent");
        assert_eq!(
            found.foreign_committed,
            ["2 acked child startup\tcommitted gen=1"]
        );
        assert_eq!(
            found.foreign_conflicts,
            [
                "3 refused conflict the Claude report came from a process other than this launch's pinned emitter child startup"
            ]
        );
        assert_eq!(found.foreign_ignored, 1);
        assert_eq!(found.subagent_reports, 1);
        assert_eq!(found.no_credential, 1);
        assert_eq!(found.not_main, 2);
    }

    /// The shell-out phase must notice when a child is turned away by some other rule than the one its harness relies
    /// on. Specified: each harness's expected rule matches the refusal line the supervisor wrote for that harness's
    /// child in a live run (2026-12-10), and a refusal by another rule (a child outside the session's process tree)
    /// does not.
    #[farhelm_testtrace::test]
    fn the_child_must_be_refused_by_its_harness_rule() {
        let refused = |detail: &str| Verdicts {
            foreign_conflicts: vec![format!("1 refused conflict {detail} child startup")],
            ..Verdicts::default()
        };
        let seen = [
            (
                LaunchHarness::Claude,
                "the Claude report came from a process other than this launch's pinned emitter",
            ),
            (
                LaunchHarness::Codex,
                "a process other than the pinned process cannot report a Codex conversation for this launch",
            ),
            (
                LaunchHarness::Muse,
                "the Muse report came from a process other than this launch's pinned emitter",
            ),
            (
                LaunchHarness::Omp,
                "a nested OMP process cannot report for the foreground",
            ),
            (
                LaunchHarness::GrokBuild,
                "the Grok report came from a process other than this launch's pinned emitter",
            ),
            (
                LaunchHarness::Antigravity,
                "the Antigravity report came from a process other than this launch's pinned emitter",
            ),
        ];
        assert_eq!(seen.len(), HARNESSES.len());
        let elsewhere = refused(
            "the Claude report carries no process ancestry reaching this session's \
             terminal root process",
        );
        for (harness, detail) in seen {
            let rule = subagent_spec(harness)
                .expect("a covered harness")
                .child_refusal;
            assert!(refused_by(&refused(detail), rule), "{harness:?}");
            assert!(!refused_by(&elsewhere, rule), "{harness:?}");
        }
        assert!(!refused_by(&Verdicts::default(), PINNED_EMITTER));
    }

    /// Grok and OMP log a locator whose file evidence can be cut short; the parent's own lines must still read as the
    /// parent's. Specified: a committed ack whose bounded runtime ID is the parent's is not foreign even when the shown
    /// locator is truncated, and the same line under another ID is.
    #[farhelm_testtrace::test]
    fn a_truncated_locator_line_keeps_its_runtime_identity() {
        let line = "1 acked grok:{\"version\":1, -\tcommitted gen=2 id=parent";
        assert!(verdicts(line, "parent").foreign_committed.is_empty());
        assert_eq!(verdicts(line, "other").foreign_committed.len(), 1);
    }

    /// The final check must let the parent's own prompts renew Grok's selection time and still catch a child that took
    /// over the session. Specified: two Grok captures that differ only in `selected_at` compare equal; a different
    /// session ID, transcript path or resumability, or a lost selection time, does not; another vendor's capture is
    /// returned unchanged even when it has a field of that name.
    #[farhelm_testtrace::test]
    fn only_a_renewed_grok_selection_time_counts_as_unchanged() {
        let grok = |id: &str, file: &str, seconds: Option<u64>, resumable: bool| {
            let locator = serde_json::json!({
                "version": 2,
                "session_id": id,
                "session_file": file,
                "selected_at": seconds.map(|seconds| serde_json::json!({"seconds": seconds, "nanos": 0})),
                "resumable": resumable,
            });
            without_selection_time(&format!("grok:{locator}"))
        };
        let before = grok("parent", "/s/parent", Some(1), true);
        assert_eq!(before, grok("parent", "/s/parent", Some(2), true));
        assert_ne!(before, grok("child", "/s/parent", Some(1), true));
        assert_ne!(before, grok("parent", "/s/child", Some(1), true));
        assert_ne!(before, grok("parent", "/s/parent", Some(1), false));
        assert_ne!(before, grok("parent", "/s/parent", None, true));
        let other = r#"omp:{"selected_at":{"seconds":1}}"#;
        assert_eq!(without_selection_time(other), other);
    }

    /// A phase's verdicts must come from that phase's lines alone. Specified: the slice after an unchanged prefix is
    /// returned; a log that no longer starts with the baseline (truncated at its size cap) is an error.
    #[farhelm_testtrace::test]
    fn a_phase_reads_only_the_lines_after_its_baseline() {
        assert_eq!(since("a\nb\nc\n", "a\n").unwrap(), "b\nc\n");
        assert!(since("c\n", "a\nb\n").is_err());
    }

    /// The witnesses that read the hook log must not pass on an empty phase. Specified: a subagent drop satisfies only
    /// `SubagentReport`, a not-main refusal only `NotMainConversation`, and a screen witness needs one of its markers.
    #[farhelm_testtrace::test]
    fn each_native_witness_needs_its_own_evidence() {
        let baseline = Baseline {
            conversation: "parent".into(),
            resume_argv: Vec::new(),
            parent: "parent".into(),
            notifications: Vec::new(),
            transcript: None,
        };
        let none = Verdicts::default();
        let drop = Verdicts {
            subagent_reports: 1,
            ..Verdicts::default()
        };
        let not_main = Verdicts {
            not_main: 1,
            ..Verdicts::default()
        };
        let report = NativeWitness::SubagentReport;
        let main = NativeWitness::NotMainConversation;
        assert!(!native_witnessed(report, &none, String::new, &baseline).unwrap());
        assert!(native_witnessed(report, &drop, String::new, &baseline).unwrap());
        assert!(!native_witnessed(report, &not_main, String::new, &baseline).unwrap());
        assert!(native_witnessed(main, &not_main, String::new, &baseline).unwrap());
        assert!(!native_witnessed(main, &drop, String::new, &baseline).unwrap());
        let screen = NativeWitness::Screen(&["spawned subagent ·"]);
        assert!(
            native_witnessed(
                screen,
                &none,
                || "◆ spawned subagent · run it".into(),
                &baseline
            )
            .unwrap()
        );
        assert!(!native_witnessed(screen, &none, || "nothing".into(), &baseline).unwrap());
    }

    /// The terminal output a screen witness reads also holds every prompt the case typed, so a marker that a prompt
    /// contains would pass without any subagent. Specified: no harness's screen markers occur in its own lowercased
    /// native prompt.
    #[farhelm_testtrace::test]
    fn native_screen_markers_are_not_in_the_prompt() {
        for &harness in HARNESSES {
            let spec = subagent_spec(harness).expect("a covered harness");
            let NativeWitness::Screen(markers) = spec.native else {
                continue;
            };
            let prompt = native_prompt(spec.delegate, "FH0123456789").to_lowercase();
            for marker in markers {
                assert!(
                    !prompt.contains(marker),
                    "{harness:?}'s marker {marker:?} is in its prompt"
                );
            }
        }
    }

    /// A transcript witness must find the subagent's own file beside the parent's, and nothing else. Specified: a
    /// `.jsonl` file naming the script under `<parent stem>/<subdir>` satisfies it; the parent's transcript itself,
    /// which also names the script in the prompt, does not, and neither does a missing directory.
    #[farhelm_testtrace::test]
    fn a_subagent_transcript_is_found_beside_the_parents_only() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("conversation.jsonl");
        std::fs::write(&parent, format!("run sh ./{NATIVE_SCRIPT}")).unwrap();
        let locator = format!(
            "claude:{}",
            serde_json::json!({"version": 1, "session_id": "s", "session_file": parent.to_str().unwrap()})
        );
        let transcript = captured_transcript(LocatorVendor::Claude, &locator).unwrap();
        let found = |subdir| subagent_transcript(&transcript, subdir).unwrap();
        assert!(!found("subagents"));
        let dir = root.path().join("conversation").join("subagents");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("agent-a.jsonl"), "unrelated").unwrap();
        assert!(!found("subagents"));
        std::fs::write(dir.join("agent-b.jsonl"), format!("sh ./{NATIVE_SCRIPT}")).unwrap();
        assert!(found("subagents"));
        assert!(!found(""));
    }

    /// The helper's cleanup is what keeps a refused OMP child's processes from outliving the case (R-NVVVC). A child
    /// that obeys SIGTERM can leave a descendant in its process group that ignores it, and stopping once the child is
    /// reaped would leave that descendant running. Specified: when the hook log gains a `refused` line while the child's
    /// descendant ignores SIGTERM (and SIGHUP, which the child's exit as session leader would send), the helper reports
    /// `refused`, exits 0, and leaves that descendant gone or a zombie. The descendant writes the verdict itself, after
    /// its traps are set, so the helper's time limit is only a bound and never races the setup.
    #[farhelm_testtrace::test]
    fn the_omp_helper_ends_a_descendant_that_ignores_sigterm() {
        let dir = farhelm_teststate::tempdir().unwrap();
        let helper = dir.path().join(OMP_HELPER);
        std::fs::write(&helper, OMP_HELPER_SOURCE).unwrap();
        let child = dir.path().join("child.sh");
        // The descendant keeps the child's process group; `exec` carries its ignored signals over to `sleep`.
        std::fs::write(
            &child,
            "sh -c 'trap \"\" TERM HUP; echo $$ > \"$1\"; echo \"s-1 refused\" >> \"$2\"; exec sleep 600' \
             descendant \"$1\" \"$2\" &\nwait\n",
        )
        .unwrap();
        let pidfile = dir.path().join("descendant.pid");
        let log = dir.path().join("hook.log");
        let output = std::process::Command::new("python3")
            .arg(&helper)
            .arg(&log)
            .arg("60")
            .arg("sh")
            .arg(&child)
            .arg(&pidfile)
            .arg(&log)
            .output()
            .unwrap();
        let report = format!(
            "stdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let pid = std::fs::read_to_string(&pidfile)
            .unwrap_or_else(|error| panic!("the descendant wrote no pid ({error})\n{report}"));
        let pid = pid.trim();
        let alive = std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .ok()
            .and_then(|stat| {
                stat.rsplit_once(") ")
                    .map(|(_, rest)| !rest.starts_with('Z'))
            })
            .unwrap_or(false);
        // Do not leave a stray `sleep 600` behind a failure, and kill only that: the pid could have been reused.
        let ours = std::fs::read(format!("/proc/{pid}/cmdline"))
            .is_ok_and(|cmdline| cmdline == b"sleep\x00600\x00");
        if alive && ours {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", pid])
                .status();
        }
        assert!(
            !(alive && ours),
            "the SIGTERM-ignoring descendant {pid} outlived the helper\n{report}"
        );
        assert_eq!(output.status.code(), Some(0), "{report}");
        assert!(
            String::from_utf8_lossy(&output.stdout).ends_with("omp-child outcome: refused\n"),
            "{report}"
        );
    }
}
