//! Opt-in checks that the installed CLIs still accept Farhelm's launch and resume commands.
//!
//! Each test owns a new workspace, supervisor state and terminal or agent host. Most use the ordinary vendor login and
//! settings. Browser opener and credential delivery cases start in private homes with no login. Agents with global
//! hook files get Farhelm's real setup in a private copy of their configuration (`private_config`). Each category
//! declares which agents it exercises and reuses this module's supervisor and verdict handling.

mod private_config;

use super::{
    SCREEN_BYTES, StreamText, hook_log_names_identity, reported_runtime_identity,
    serving_supervisor, which_binary,
};
use crate::harness::*;
use farhelm_proto::session_launch::CONVERSATION_PLACEHOLDER;
use farhelm_proto::{
    LaunchEffort, LaunchHarness, LaunchSelection, RestartOffer, SessionStatus, StreamKind,
};
use farhelm_supervisor::agent_kind::AgentHooks;
use farhelm_supervisor::hook_report::{HookLogLine, ReportAdmission, parse_log_line};
use farhelm_supervisor::hosts::{HostTerminal, Liveness};
use futures_util::FutureExt as _;
use std::cell::Cell;
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::panic::{AssertUnwindSafe, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// The runner supplies a private result file. A crash, timeout or missing result is a runner-visible failure.
const VERDICT_FILE: &str = "FARHELM_DRIFT_VERDICT_FILE";
const COLS: u16 = 115;
const ROWS: u16 = 35;
const START_LIMIT: Duration = Duration::from_secs(90);
const TURN_LIMIT: Duration = Duration::from_secs(180);
/// A vendor's ID-discovery command has its own budget inside the live case.
const LOOKUP_LIMIT: Duration = Duration::from_secs(30);
/// Both Antigravity integrations use the same executable and upgrade recipe.
const AGY: &str = "agy";
/// How long an unchanged trust prompt stays on screen before the same answer is sent again. A key the dialog drops
/// would otherwise strand the case until START_LIMIT.
const TRUST_RETRY: Duration = Duration::from_secs(3);
/// Ask for `RECALL-<label>` without naming the label, so neither the prompt echo nor Turn 1 (which answers with the
/// bare label) can supply the recall witness. This is the conversation-rotation and named-conversation categories'
/// wording: the earlier spelled-out prefix ("Join R E C A L L, a hyphen, ...") was answered literally as
/// `R-E-C-A-L-L-…` by Claude Haiku on 2026-11-27.
const RECALL_PROMPT: &str = "Reply RECALL- then my test label. No spaces or tools.";

/// Different categories need different evidence from the trust screen. Most answer it in their empty workspace and
/// go on to a turn, while a test of the explicit trust choice must reject an unexpected prompt.
#[derive(Clone, Copy)]
enum TrustPolicy<'a> {
    AutoAnswer,
    /// A trusted launch must produce its post-trust composer without rendering any known question.
    FailOnPrompt {
        composer: &'a [&'a str],
        /// A category can recognize a current vendor screen that ordinary starts would not answer.
        extra_prompt: Option<fn(&str) -> bool>,
    },
}

/// An unavailable prerequisite gives no verdict. Once a turn succeeds, a startup or resume refusal is a failure.
#[derive(Debug)]
enum DriftError {
    CouldNotRun(String),
    Failed(anyhow::Error),
}

impl From<anyhow::Error> for DriftError {
    fn from(error: anyhow::Error) -> Self {
        Self::Failed(error)
    }
}

type DriftResult = Result<(), DriftError>;

/// The result of a session that starts after another session of the same case completed a turn. The login and the
/// usage allowance worked then, so a refusal now is a failure, although the new session's own checks know of no turn.
fn after_successful_turn<T>(result: Result<T, DriftError>) -> Result<T, DriftError> {
    result.map_err(|error| match error {
        DriftError::CouldNotRun(reason) => {
            anyhow::anyhow!("after a successful turn of this case: {reason}").into()
        }
        failed => failed,
    })
}

/// Hold a real command open across the second prompt. Publish both its shell PID and its outcome by rename
/// so a poll never reads half a number or word. Only a normal release writes `released`. If the test goes
/// away, the script gives up on its own and writes `timeout`. Keep the release path open at the end.
/// The ACP case appends the command that prints its reply code there.
///
/// A killed script writes no outcome. Touch `alive.flag` before publishing `started.flag` and on every poll
/// so a case can detect a stalled heartbeat while it waits ([`HEARTBEAT_STALE`]).
const HOLD_SCRIPT: &str = r#"#!/bin/sh
touch alive.flag || exit 1
echo "$$" > started.tmp && mv started.tmp started.flag || exit 1
i=0
while [ ! -e release.flag ]; do
  touch alive.flag
  i=$((i + 1))
  if [ "$i" -gt @POLLS@ ]; then
    echo timeout > done.tmp && mv done.tmp done.flag
    echo 'hold.sh: gave up waiting for release'
    exit 1
  fi
  sleep 0.2
done
echo released > done.tmp && mv done.tmp done.flag
echo 'hold.sh: released'
"#;

/// How old `hold.sh`'s heartbeat may get before the test reads the script as gone. It touches `alive.flag` every 0.2 s,
/// so 3 s is fifteen missed polls, enough slack for a loaded machine.
const HEARTBEAT_STALE: Duration = Duration::from_secs(3);

/// The flag files `hold.sh` and the test exchange in the session's workspace.
struct HoldFlags {
    alive: PathBuf,
    started: PathBuf,
    release: PathBuf,
    done: PathBuf,
}

impl HoldFlags {
    /// Run `sh hold.sh` in this same fresh directory. The terminal case needs only a short hold, whereas
    /// a background command may have to wait through another real model turn.
    fn install(work: &Path, limit: Duration) -> anyhow::Result<Self> {
        // Each poll sleeps 0.2 seconds. The timeout is a backstop, so round up.
        let polls = limit.as_millis().div_ceil(200);
        let script = HOLD_SCRIPT.replace("@POLLS@", &polls.to_string());
        std::fs::write(work.join("hold.sh"), script)?;
        Ok(Self {
            alive: work.join("alive.flag"),
            started: work.join("started.flag"),
            release: work.join("release.flag"),
            done: work.join("done.flag"),
        })
    }

    /// The script's outcome word, or `None` while it is still holding (or never ran).
    fn outcome(&self) -> Option<String> {
        std::fs::read_to_string(&self.done)
            .ok()
            .map(|text| text.trim().to_owned())
    }

    /// How long ago the script last touched its heartbeat, or `None` when it never did.
    fn heartbeat_age(&self) -> Option<Duration> {
        let touched = std::fs::metadata(&self.alive).ok()?.modified().ok()?;
        Some(touched.elapsed().unwrap_or_default())
    }

    /// Every flag's state, for a failure message: whether the script started and is still beating, whether the test
    /// released it, and how it ended.
    fn state(&self) -> String {
        format!(
            "heartbeat age {:?}, started.flag {}, release.flag {}, done.flag {:?}",
            self.heartbeat_age(),
            if self.started.exists() {
                "present"
            } else {
                "absent"
            },
            if self.release.exists() {
                "present"
            } else {
                "absent"
            },
            self.outcome()
        )
    }
}

/// Keep the installed CLI version under test through both Start and Restart.
#[derive(Clone, Copy)]
enum UpdateOverride {
    /// Claude once installed an update between two launches of one case.
    Claude,
    Muse,
    Omp,
}

/// Some report paths acknowledge subordinate or stale callbacks. The strict profiles need a write for the runtime
/// identity after Restart, because an untouched binding can still contain the right identity and resume command.
#[derive(Clone, Copy)]
enum HookWitness {
    Fresh,
    MatchingIdentity,
    CommittedIdentity { resumed_generation: Option<i64> },
}

/// Per-harness launch inputs and rendered composer cues. An omitted model leaves the choice to the agent's
/// configuration, including any override from `drift_launch_env`.
struct Harness {
    binary: &'static str,
    model: Option<&'static str>,
    effort: Option<LaunchEffort>,
    composer: &'static [&'static str],
    hook_witness: Option<HookWitness>,
    trust_at_launch: bool,
    update_override: Option<UpdateOverride>,
}

/// Only built-in agents available for new terminal launches get a live test profile.
#[warn(clippy::wildcard_enum_match_arm)]
fn profile(kind: LaunchHarness) -> Option<Harness> {
    use LaunchHarness::*;
    // Naming an OpenRouter model selects that provider. Otherwise preserve the vendor's configured provider and model.
    let flash = std::env::var_os("OPENROUTER_API_KEY")
        .filter(|key| !key.is_empty())
        .map(|_| "z-ai/glm-5.3-flash");
    let (binary, model, effort, composer, witness, trust_at_launch, update_override) = match kind {
        Claude => (
            "claude",
            Some("haiku"),
            Some(LaunchEffort::Low),
            &["claude code v", "❯"][..],
            Some(HookWitness::MatchingIdentity),
            false,
            Some(UpdateOverride::Claude),
        ),
        Codex => (
            "codex",
            Some("gpt-6-luna"),
            Some(LaunchEffort::Low),
            // The footer's context segment ("GPT-6-Luna low · <dir> · Context 0% used", 0.172.0) is drawn only once
            // the composer is live. The banner and the `›` are not enough: 0.172.0's "Folder access" dialog selects
            // with `› 1. Trust and continue`, and its input hint can paint before that dialog appears. The segment
            // was missing from a private home holding only a dummy API key, so the `base` case's private-home
            // probes wait on their own cue (`base::codex_probe_ready`).
            &[" · context "][..],
            Some(HookWitness::CommittedIdentity {
                resumed_generation: None,
            }),
            true,
            None,
        ),
        Antigravity => (
            AGY,
            Some("gemini-4-hydrogen"),
            Some(LaunchEffort::Low),
            // Not the bare name: 1.5.14's "Welcome to the Antigravity CLI ... Signing in..." splash, shown before
            // its trust prompt, contains it, and a prompt typed into the splash is lost. 1.5.14's composer has
            // "? for shortcuts" under the input box.
            &["? for shortcuts", "type a message"][..],
            Some(HookWitness::CommittedIdentity {
                resumed_generation: None,
            }),
            false,
            None,
        ),
        Goose => (
            "goose",
            flash,
            None,
            &["goose session", "enter your message", "( o)>"][..],
            Some(HookWitness::Fresh),
            false,
            None,
        ),
        GrokBuild => (
            "grok",
            None,
            None,
            // Grok Build 2.0.15's boxed input. Its name alone can match the welcome banner.
            &["│ ❯"][..],
            Some(HookWitness::CommittedIdentity {
                resumed_generation: None,
            }),
            false,
            None,
        ),
        Muse => (
            "muse",
            Some("muse-ember-1.1"),
            None,
            // Muse 1.5.1 shows ❯ alone on the empty input row. Earlier prompts also start with ❯,
            // and the model in the footer varies across the catalog cases.
            &["\n❯\n"][..],
            Some(HookWitness::MatchingIdentity),
            true,
            Some(UpdateOverride::Muse),
        ),
        Pi => (
            "pi",
            flash,
            Some(LaunchEffort::Low),
            &[
                "pi v", "/hotkeys", "ctrl+c",
                // A resumed conversation can push the startup header, and with it every cue above, off the top of
                // the screen; 1.6.0 did on 2026-11-23 when startup warnings added lines. The context-usage figure in
                // the footer under the editor stays: "2.9%/262k", or "?/262k" while usage is unknown.
                "%/", "?/",
            ][..],
            Some(HookWitness::Fresh),
            false,
            None,
        ),
        Omp => (
            "omp",
            flash,
            Some(LaunchEffort::Low),
            &[
                "omp v",
                "oh-my-pi",
                "/hotkeys",
                "start your prompt",
                "to change thinking effort",
                // A resumed conversation can fill the screen and leave only the editor border.
                "\n╰─",
            ][..],
            Some(HookWitness::Fresh),
            false,
            Some(UpdateOverride::Omp),
        ),
        OpenCode => (
            "opencode",
            None,
            None,
            // The agent and model line under the composer ("Build auto · GPT Luna Latest OpenRouter", or "Build · ..."
            // without --auto), drawn once the TUI has its configuration from its server. OpenCode 2.5.1 draws the
            // placeholder ("Ask anything…") and the "ctrl+p commands" hint about 1.4 seconds earlier, before its event
            // stream connects, and an Enter sent then is dropped: the base case typed its prompt on the placeholder
            // and the turn never started (2026-12-09). 1.19.6 drew the same line, with its server in-process.
            //
            // The cue keeps the composer's left bar ("┃  Build ..."). Every earlier reply in a resumed conversation ends
            // in a footer like "Build · GPT Luna Latest · 824ms", without the bar, drawn about half a second before the
            // composer's line. A bare "build · " matched that footer, and the named-conversation case lost its Enter.
            &["┃  build auto · ", "┃  build · "][..],
            None,
            false,
            None,
        ),
        Cursor | Grok | Bash | Zsh | Custom | AntigravityAcp | ClaudeDirect | CodexDirect => {
            return None;
        }
    };
    Some(Harness {
        binary,
        model,
        effort,
        composer,
        hook_witness: witness,
        trust_at_launch,
        update_override,
    })
}

/// Screen-based categories can only drive agents that stream a grid. Direct agents have their own protocol checks.
fn drifts_in_a_terminal(harness: LaunchHarness) -> bool {
    match harness.agent_kind().stream_kind() {
        StreamKind::Grid => true,
        StreamKind::DirectAgent => false,
    }
}

/// The profile's ordinary launch: its model, effort and workspace-trust choice, with the agent's default permissions.
/// A category that needs nothing else from the launcher starts from this.
fn ordinary_selection(harness: LaunchHarness, profile: &Harness) -> LaunchSelection {
    LaunchSelection {
        custom_agent: None,
        harness,
        model: profile.model.map(str::to_owned),
        effort: profile.effort.map(Into::into),
        permissions: None,
        guarded_reviewer: None,
        permission_flags: None,
        wrapper_prefix: None,
        container: None,
        workspace_trust: profile.trust_at_launch.then_some(true),
    }
}

/// A visible login or credential error, as opposed to a CLI rejecting Farhelm's argv.
fn auth_block(text: &str) -> Option<&'static str> {
    [
        "select a login method",
        "sign in to continue",
        "log in to continue",
        "please log in",
        "press any key to log in",
        "not logged in",
        "not authenticated",
        "authentication failed",
        "invalid api key",
        "api key is missing",
        "api key not found",
        "no api key",
        "missing api key",
        "401 unauthorized",
        "run /login",
        "login required",
        "sign in required",
        "your session has expired",
        // Grok 1.0.106's device sign-in screen, drawn in place of the composer once its login has lapsed: "Approve
        // in your browser to finish signing in." above a pairing code and "Waiting for approval…".
        "finish signing in",
        // Grok Build 2.0.15 offers an offline composer. It cannot perform the signed-in recall check.
        "continue signed out",
        // Farhelm's own words in Claude (Farhelm), whose adapter withholds the vendor's error text.
        "sign in to claude code on the session host",
    ]
    .into_iter()
    .find(|marker| text.contains(marker))
}

/// The line of `text` or `tail` that a login or usage marker matched, trimmed and capped, so the COULD NOT RUN
/// reason shows what the agent drew rather than only which marker fired. A marker can match text the user put on
/// screen (a context file or skill listed at startup), and only the line tells a reader which happened.
fn marker_line(text: &str, tail: &str, marker: &str) -> String {
    text.lines()
        .chain(tail.lines())
        .find(|line| line.contains(marker))
        .map(|line| line.trim().chars().take(200).collect())
        .unwrap_or_default()
}

/// A vendor account that may not run the selected model right now, as opposed to a CLI or Farhelm fault. Cursor
/// 2026.11.22 answered a base turn with "GPT-5.6 Luna is not included in your weekly usage. Buy credits or switch to
/// a Grok model to continue." on an account whose allowance for that model was spent.
fn usage_block(text: &str) -> Option<&'static str> {
    [
        "not included in your weekly usage",
        "prepaid_balance_exhausted",
        // Farhelm's words, as in `auth_block`.
        "claude reached a usage limit",
        "claude is waiting for a usage limit",
    ]
    .into_iter()
    .find(|marker| text.contains(marker))
}

/// A flag refusal takes precedence over an auth hint. After a successful turn every failure is actionable. A
/// [`vendor_question`] ends the case either way, since nothing may be typed while it is up.
fn refusal(text: &str, tail: &str, turned: bool) -> Option<DriftError> {
    let tail = tail.to_lowercase();
    if [
        "unexpected argument",
        "unrecognized argument",
        "unknown option",
        "unknown flag",
        "unrecognized option",
        // OpenCode 2.5.1: "Unrecognized flag: --model in command opencode".
        "unrecognized flag",
    ]
    .iter()
    .any(|marker| text.contains(marker) || tail.contains(marker))
    {
        return Some(
            anyhow::anyhow!(
                "CLI refused launch arguments\nscreen:\n{text}\nrecent output:\n{tail}"
            )
            .into(),
        );
    }
    if let Some(question) = vendor_question(text) {
        return Some(if turned {
            anyhow::anyhow!("after a successful turn, {question}\nscreen:\n{text}").into()
        } else {
            DriftError::CouldNotRun(question.to_owned())
        });
    }
    if !turned && let Some(marker) = auth_block(text).or_else(|| auth_block(&tail)) {
        let line = marker_line(text, &tail, marker);
        return Some(DriftError::CouldNotRun(format!(
            "vendor login or credentials needed ({marker}): {line}"
        )));
    }
    if !turned && let Some(marker) = usage_block(text).or_else(|| usage_block(&tail)) {
        let line = marker_line(text, &tail, marker);
        return Some(DriftError::CouldNotRun(format!(
            "the vendor account's usage does not cover this model now ({marker}): {line}"
        )));
    }
    None
}

/// An untracked seed turn has no captured ID. OpenCode's session list must identify exactly one conversation
/// for the workspace. A refusal after the turn succeeded fails the case, even if the same refusal would have
/// meant missing credentials before that turn.
#[warn(clippy::wildcard_enum_match_arm)]
async fn untracked_selector(env: &DriftEnv<'_>, profile: &Harness) -> Result<String, DriftError> {
    use LaunchHarness::*;
    let binary = profile.binary;
    let work = env.work;
    let args = match env.harness {
        // OpenCode 2.x refuses the old `--pure` option. Use `--standalone` so this lookup outside any
        // Farhelm session cannot start a shared background server that would outlive the test.
        OpenCode => [
            "session",
            "list",
            "--standalone",
            "--format",
            "json",
            "--max-count",
            "32",
        ],
        Cursor | Claude | Codex | Antigravity | Goose | GrokBuild | Grok | Muse | Pi | Omp
        | Bash | Zsh | Custom | AntigravityAcp | ClaudeDirect | CodexDirect => {
            return Err(anyhow::anyhow!(
                "no way to find an uncaptured conversation for {:?}",
                env.harness
            )
            .into());
        }
    };
    let mut command = tokio::process::Command::new(binary);
    command
        .args(args)
        .current_dir(work)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    let output = tokio::time::timeout(LOOKUP_LIMIT, command.output())
        .await
        .map_err(|_| anyhow::anyhow!("{binary} {args:?} timed out"))?
        .map_err(|error| {
            anyhow::Error::new(error).context(format!("could not run {binary} {args:?}"))
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(
            refusal(&stderr.to_lowercase(), &stdout, true).unwrap_or_else(|| {
                anyhow::anyhow!("{binary} {args:?} exited {}\n{stderr}", output.status).into()
            }),
        );
    }
    let listed = String::from_utf8(output.stdout).map_err(anyhow::Error::from)?;
    opencode_session(&listed, work).map_err(Into::into)
}

/// Accept either spelling of a symlinked workspace. Keep the raw path when resolution fails, and require
/// a single match so an unrelated session or a second launch can never supply the selector.
fn opencode_session(output: &str, work: &Path) -> anyhow::Result<String> {
    #[derive(serde::Deserialize)]
    struct Session {
        id: String,
        directory: PathBuf,
    }

    let sessions: Vec<Session> = serde_json::from_str(output).map_err(|error| {
        anyhow::Error::new(error).context("could not decode the OpenCode session list")
    })?;
    let listed = sessions.len();
    let canonical = work.canonicalize().unwrap_or_else(|_| work.to_path_buf());
    let mut matching = sessions.into_iter().filter(|session| {
        session
            .directory
            .canonicalize()
            .as_deref()
            .unwrap_or(&session.directory)
            == canonical.as_path()
    });
    let owned = matching.next().ok_or_else(|| {
        anyhow::anyhow!("OpenCode listed no session for the seed workspace among {listed} rows")
    })?;
    anyhow::ensure!(
        matching.next().is_none(),
        "OpenCode listed more than one session for the seed workspace"
    );
    Ok(owned.id)
}

/// The known workspace questions' words, lowercased.
const TRUST_PROMPTS: [&str; 6] = [
    "do you trust",
    "is this a project you created",
    "trust this workspace",
    "trust this directory",
    "trust the contents",
    "trust this folder?",
];

/// Distinguish the known workspace questions from composer banners containing an agent name.
fn trust_prompt(text: &str) -> bool {
    TRUST_PROMPTS.iter().any(|marker| text.contains(marker))
}

/// How [`vendor_question`] names Codex's model retirement notice.
const CODEX_RETIREMENT_NOTICE: &str = "Codex asks whether to switch from a model it is retiring";

/// Names a question a vendor asks about its user's own account or settings, if one is on this lowercased screen.
///
/// The answer can be saved in the real configuration most cases run with, so it is never the test's to give, unlike a
/// trust question about the test's own empty directory. These menus can also carry an agent's composer cue (Claude
/// marks a selection with `❯`), so they have to be ruled out before a cue counts. Each needs several of its own phrases
/// together: Claude's ordinary footer also mentions bypassing permissions.
///
/// Claude's strings were read out of the installed 2.1.357, whose question has not been seen on a screen here.
fn vendor_question(text: &str) -> Option<&'static str> {
    let shows = |phrases: &[&str]| phrases.iter().all(|phrase| text.contains(phrase));
    if shows(&["try new model", "use existing model", "enter/esc confirm"]) {
        Some(CODEX_RETIREMENT_NOTICE)
    } else if shows(&["yes, i accept", "bypass permissions mode"]) {
        Some("Claude asks whether to accept running without permission checks")
    } else {
        None
    }
}

/// Whether an answered trust question has given way to the composer while staying in the screen's text. Cursor
/// 2026.11.22 draws its startup banner and composer below its trust box once trusted, leaving the box on screen, so
/// the question alone cannot mean the dialog is still waiting. The composer has to be drawn after the last question,
/// and no selected answer may be left anywhere on screen: a dialog still up keeps its selection mark (Cursor's `▶`,
/// and Claude's `❯`, which is also its composer cue), while Cursor's answered box shows none.
fn composer_after_answered_prompt(text: &str, composer: &[&str]) -> bool {
    let Some(after) = TRUST_PROMPTS
        .iter()
        .filter_map(|marker| text.rfind(marker).map(|at| at + marker.len()))
        .max()
        .map(|end| &text[end..])
    else {
        return false;
    };
    trust_answer(text).is_none() && composer.iter().any(|marker| after.contains(marker))
}

/// Whether a trust question still waits on screen, as opposed to one that was answered and left behind above the
/// composer (`composer_after_answered_prompt`). For checks that read the screen after `Terminal::ready` returned.
fn trust_dialog_waiting(text: &str, composer: &[&str]) -> bool {
    trust_prompt(text) && !composer_after_answered_prompt(text, composer)
}

/// Compare the selected option before answering a known workspace question in the test's empty directory.
fn trust_answer(text: &str) -> Option<&'static [u8]> {
    // Grok Build 2.0.15 asked in an empty project with a SessionStart hook. The text shows a key per answer
    // ("Yes, proceed   y") and no selection glyph. Pressing y alone reached the composer.
    if text
        .lines()
        .map(str::trim)
        .any(|line| line.starts_with("yes, proceed") && line.split_whitespace().last() == Some("y"))
    {
        return Some(b"y");
    }
    // Cursor 2026.11.22 draws its dialog in a box, so an option line starts with the box's `│` border, and marks the
    // selected option with `▶`.
    for line in text
        .lines()
        .map(|line| line.trim().trim_matches('│').trim())
    {
        let Some(option) = line.strip_prefix(['❯', '⟩', '›', '>', '▶']) else {
            continue;
        };
        let option = option.trim_start();
        if option.contains("trust") && !option.contains("don't") && !option.contains("do not") {
            return Some(b"\r");
        }
        if option.contains("no, exit") && text.contains("yes, i trust") {
            // The menu can consume a batched arrow and Enter as one input. Wait for the affirmative
            // selection to render before confirming it on the next pass.
            return Some(b"\x1b[B");
        }
    }
    None
}

/// One connected terminal and its live output after replay. Reading the on-screen composer through the supervisor
/// is safe while the attachment drains the stream used to send input.
struct Terminal<'a> {
    host: HostTerminal,
    client: &'a SupervisorClient,
    channel: u32,
    replay_tail: Vec<u8>,
    output: StreamText,
    drain: tokio::task::JoinHandle<()>,
}

impl Drop for Terminal<'_> {
    fn drop(&mut self) {
        self.drain.abort();
    }
}

impl<'a> Terminal<'a> {
    /// Attach after the replay boundary so input and post-launch output belong to the tested generation.
    async fn attach(
        sup: &Supervisor,
        client: &'a SupervisorClient,
        id: &str,
        turned: bool,
    ) -> Result<Self, DriftError> {
        Self::attach_with_width(sup, client, id, turned, COLS).await
    }

    /// Model verification can widen the attach to keep long model IDs visible beside CLI notices.
    async fn attach_with_width(
        sup: &Supervisor,
        client: &'a SupervisorClient,
        id: &str,
        turned: bool,
        cols: u16,
    ) -> Result<Self, DriftError> {
        let host = sup
            .agent_host_for_test(id)
            .await
            .ok_or_else(|| anyhow::anyhow!("no terminal host for {id}"))?;
        let (channel, mut stream) =
            client
                .attach_at_boundary(id, cols, ROWS)
                .await
                .map_err(|error| {
                    let screen = host.screen_tail(SCREEN_BYTES).to_lowercase();
                    refusal(&screen, "", turned).unwrap_or_else(|| error.context(screen).into())
                })?;
        // A CLI can report missing credentials and close before ReplayComplete. Keep the suffix needed for that verdict.
        let mut replay = Vec::new();
        let attached = tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                match stream.recv().await {
                    Some(TermEvent::Data(bytes)) => {
                        replay.extend_from_slice(&grid_text(&bytes));
                        let excess = replay.len().saturating_sub(4096);
                        replay.drain(..excess);
                    }
                    Some(TermEvent::ReplayComplete) => return Ok(()),
                    Some(TermEvent::Detached(reason)) => return Err(reason.to_string()),
                    None => return Err("attachment closed".into()),
                }
            }
        })
        .await;
        if !matches!(attached, Ok(Ok(()))) {
            let screen = host.screen_tail(SCREEN_BYTES).to_lowercase();
            let tail = String::from_utf8_lossy(&replay);
            return Err(refusal(&screen, &tail, turned).unwrap_or_else(|| {
                anyhow::anyhow!("attachment ended before ReplayComplete: {attached:?}\nscreen:\n{screen}\nreplay:\n{tail}").into()
            }));
        }
        let output = StreamText::default();
        let drain = output.record(stream);
        Ok(Self {
            host,
            client,
            channel,
            replay_tail: replay,
            output,
            drain,
        })
    }

    /// Keep failure diagnostics on the owned terminal. The transcript tail survives a final redraw before exit.
    fn diagnostics(&self) -> String {
        format!(
            "screen:\n{}\nrecent live output:\n{}",
            self.host.screen_tail(SCREEN_BYTES),
            self.output.tail(4096)
        )
    }

    /// Check startup refusals before interpreting any ready marker. Credential failures only count as an unavailable
    /// prerequisite before this test has seen a successful vendor turn. [`Self::type_text`] calls this right before it
    /// types, which keeps a prompt out of a [`vendor_question`] that was drawn after [`Self::ready`] returned.
    async fn check(&mut self, text: &str, turned: bool) -> DriftResult {
        let ended = self.drain.is_finished()
            || !matches!(self.host.liveness(), Liveness::Running { child: Some(_) });
        let tail = if ended {
            // An exit record can reach the host reader before the attachment queues its last rows and closes.
            let _ = tokio::time::timeout(Duration::from_secs(2), &mut self.drain).await;
            format!(
                "{}\n{}",
                String::from_utf8_lossy(&self.replay_tail),
                self.output.tail(4096)
            )
        } else {
            String::new()
        };
        if let Some(error) = refusal(text, &tail, turned) {
            return Err(error);
        }
        if ended {
            return Err(anyhow::anyhow!(
                "agent terminal ended: {:?}\n{}",
                self.host.liveness(),
                self.diagnostics()
            )
            .into());
        }
        Ok(())
    }

    /// Await an interactive screen. A trust response is sent once per newly rendered prompt, and again when that
    /// same rendering is still on screen after TRUST_RETRY. The caller decides whether the workspace can be trusted
    /// or the prompt means the launch choice was ignored. Once an answer was sent, a composer drawn below the
    /// answered question also counts as ready (`composer_after_answered_prompt`).
    ///
    /// A question for the vendor's user ([`vendor_question`]) is never answered: [`Self::check`] ends the wait before
    /// the menu's own marks can count as a composer.
    ///
    /// The retry exists because Claude Code 2.1.330 lost the answer twice in a row on 2026-11-22: once it reset the
    /// selection to "No, exit" after the Enter, and once the Down never registered. Answering each rendering only
    /// once then waited out START_LIMIT on an unchanged dialog. Answering the same dialog by hand worked every time.
    async fn ready(
        &mut self,
        profile: &Harness,
        trust: TrustPolicy<'_>,
        turned: bool,
    ) -> DriftResult {
        // A trust check needs evidence of the composer beyond the dialog. A CLI's startup banner can draw earlier.
        let (composer, extra_prompt) = match trust {
            TrustPolicy::FailOnPrompt {
                composer,
                extra_prompt,
            } => (composer, extra_prompt),
            TrustPolicy::AutoAnswer => (profile.composer, None),
        };
        let deadline = tokio::time::Instant::now() + START_LIMIT;
        let mut answered: Option<(String, tokio::time::Instant)> = None;
        loop {
            let rendered = self.host.screen_tail(SCREEN_BYTES);
            let text = rendered.to_lowercase();
            self.check(&text, turned).await?;
            if trust_prompt(&text) || extra_prompt.is_some_and(|is_prompt| is_prompt(&text)) {
                match trust {
                    TrustPolicy::FailOnPrompt { .. } => {
                        return Err(anyhow::anyhow!(
                            "unexpected workspace trust prompt\n{}",
                            self.diagnostics()
                        )
                        .into());
                    }
                    TrustPolicy::AutoAnswer => {}
                }
                if answered.is_some() && composer_after_answered_prompt(&text, composer) {
                    return Ok(());
                }
                let unanswered = answered
                    .as_ref()
                    .is_none_or(|(screen, at)| *screen != rendered || at.elapsed() >= TRUST_RETRY);
                if unanswered && let Some(keys) = trust_answer(&text) {
                    self.client.send_keys(self.channel, keys.to_vec()).await;
                    answered = Some((rendered, tokio::time::Instant::now()));
                }
            } else if composer.iter().any(|marker| text.contains(marker)) {
                return Ok(());
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(anyhow::anyhow!(
                    "interactive screen did not become ready\n{}",
                    self.diagnostics()
                )
                .into());
            }
            pace().await;
        }
    }

    /// Type first, then require a rendered echo before Enter. This catches lost input and keeps Enter separate from
    /// paste, which some composers would treat as a literal line break.
    async fn type_text(&mut self, value: &str, turned: bool) -> DriftResult {
        self.check(&self.host.screen_tail(SCREEN_BYTES).to_lowercase(), turned)
            .await?;
        self.client
            .send_keys(self.channel, value.as_bytes().to_vec())
            .await;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        loop {
            let text = self.host.screen_tail(SCREEN_BYTES);
            self.check(&text.to_lowercase(), turned).await?;
            if text.contains(value) {
                return Ok(());
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(anyhow::anyhow!(
                    "composer did not echo the new input\n{}",
                    self.diagnostics()
                )
                .into());
            }
            pace().await;
        }
    }
}

/// A captured conversation's launch selector, including any vendor-specific spelling present in saved argv.
/// The resume template is the source of its position because agents put the value after different flags.
fn conversation_selector<'a>(
    resume_template: &[String],
    resume_argv: &'a [String],
) -> Option<&'a str> {
    let slot = resume_template
        .iter()
        .position(|word| word == CONVERSATION_PLACEHOLDER)?;
    resume_argv.get(slot).map(String::as_str)
}

/// Pace rendered-screen and hook polling while leaving readiness to each observer.
async fn pace() {
    // sleep-ok: shared cadence for polling the real CLI's screen and accepted-report evidence.
    tokio::time::sleep(Duration::from_millis(350)).await;
}

// ---- Between turns: rest, the live command line and Codex's shell mode -------------------------------------------
//
// Several categories drive a session past its first turn: the base case stops it for Restart, the rotation category
// types a slash command into it, and the subagent-rejection category sends it two more turns that start children of
// its own. Each needs to know that the vendor is between turns, and some need the session's live command line or
// Codex's model-free shell mode. These helpers are shared so the categories agree on what "at rest" means.

/// The running-turn hint Claude Code 2.1.332, Codex 0.172.0 and Muse Code 1.4.25 show beside their work indicator
/// (still shown by Claude Code 2.1.341 and Codex 0.175.0), lowercased: the `busy` markers for [`wait_until_settled`]
/// where Farhelm's status reads at rest before the vendor will take input, and the hint the prompt-delivery category's
/// strict idle requires gone. Muse 1.4.25 kept "Double checking (… esc to interrupt)" after its reply and its `Stop` on
/// 2026-11-27 and refused a command typed then, after the session's status had already read at rest.
///
/// The checks that press Stop after a turn also pass it for every agent, except the rotation category, which keeps its
/// own markers per agent, and Goose's hooks-off Restart, which has its own wait. An agent that never draws the hint is
/// judged by its status alone.
const INTERRUPTIBLE: &[&str] = &["esc to interrupt"];

/// Whether the agent will take the next input: Farhelm's own status detection reads it at rest (idle, or waiting on
/// its user) and the vendor shows none of `busy`, its running-turn markers. Either alone has let a command in too
/// early, and a refused command closes a vendor's menu just as an accepted one does. A caller with no markers relies
/// on the status alone.
fn at_rest(status: &SessionStatus, screen: &str, busy: &[&str]) -> bool {
    matches!(status, SessionStatus::Idle | SessionStatus::Waiting)
        && !busy.iter().any(|marker| screen.contains(marker))
}

/// Wait until [`at_rest`] holds for session `id`, so that a Stop, a slash command or the next prompt lands between
/// turns rather than inside one. A reply renders before the vendor's turn ends, so the capture that follows it says
/// nothing about whether the agent is done. `busy` is the lowercase on-screen markers of a running turn, empty when
/// the status alone is enough. Refusals and an ended agent end the wait with their own reason.
async fn wait_until_settled(
    terminal: &mut Terminal<'_>,
    client: &SupervisorClient,
    id: &str,
    busy: &[&str],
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
            .ok_or_else(|| anyhow::anyhow!("the drift session vanished"))?
            .status;
        if at_rest(&status, &screen, busy) {
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "the agent never came to rest after its turn (status {status:?})\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// The owned CLI process's whole command line, program first: for a native binary, the CLI and its arguments; for an
/// npm install, the interpreter and script come first. Callers pass words from it back to a vendor (the base case's
/// negative control, and the reporter asset the subagent-rejection category hands OMP's nested child), so an argument
/// that is not UTF-8 is refused (R-039HR) rather than replaced. The read is revalidated against the host's pinned
/// child (`read_child_proc`).
fn child_argv(term: &Terminal<'_>) -> anyhow::Result<Vec<String>> {
    let bytes = read_child_proc(term, "cmdline")?;
    split_cmdline(&bytes)
}

/// Split a NUL-terminated `/proc/<pid>/cmdline` into its arguments, empty ones included.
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

/// Run `command` through Codex's shell mode (`!` in its composer) without a model turn: no vendor turn is spent, and
/// no model can decline it. That matters on a machine whose user instructions tell the model to do something else
/// first; Codex once refused to run the script when such a step failed. A `!` command is executed by Codex's app
/// server, the same process that runs the model's tool calls, embedded or shared, so where it runs is where Codex's
/// own commands run; it skips the sandbox and approval those take (Codex 0.163.0's source). Call it only after the
/// case completed a turn: a login screen here is then a failure (`refusal`).
///
/// The `!` is sent alone and the footer's "Shell mode" awaited before the command is typed, because a `!` and the
/// command sent together left the command unsubmitted; the cue must be absent beforehand, or the wait could end at
/// once and bring that race back.
async fn run_in_codex_shell_mode(terminal: &mut Terminal<'_>, command: &str) -> DriftResult {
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
        terminal.check(&text, true).await?;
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
    terminal.type_text(command, true).await?;
    terminal
        .client
        .send_keys(terminal.channel, b"\r".to_vec())
        .await;
    Ok(())
}

/// A model response and an accepted resumable report are independent evidence. After Restart the report must be
/// newer than the stopped generation's baseline and keep the exact argv the supervisor derived from Turn 1.
struct TurnExpectation<'a> {
    reply: &'a str,
    acked_before: usize,
    original_argv: Option<&'a [String]>,
    hook_witness: HookWitness,
}

impl TurnExpectation<'_> {
    fn saw_reply(&self, text: &str) -> bool {
        reply_on_screen(text, self.reply)
    }

    /// An acknowledgment for an earlier launch cannot prove admission on the resumed launch, even if the vendor
    /// sends the same ID and the snapshot still offers the same resume command.
    fn saw_report(&self, log: &str, resume_argv: Option<&[String]>, conversation: &str) -> bool {
        if !resume_argv
            .is_some_and(|argv| self.original_argv.is_none_or(|original| argv == original))
        {
            return false;
        }
        if let HookWitness::CommittedIdentity {
            resumed_generation: Some(generation),
        } = self.hook_witness
        {
            let expected = reported_runtime_identity(conversation);
            return acknowledged_reports(log).any(|entry| {
                entry.admission == Some(ReportAdmission::Committed { generation })
                    && entry
                        .identity()
                        .is_some_and(|id| hook_log_names_identity(id, &expected))
            });
        }
        let mut fresh = acknowledged_reports(log).skip(self.acked_before);
        match self.hook_witness {
            HookWitness::Fresh => fresh.next().is_some(),
            HookWitness::MatchingIdentity | HookWitness::CommittedIdentity { .. } => {
                let expected = reported_runtime_identity(conversation);
                fresh.any(|entry| {
                    entry
                        .identity()
                        .is_some_and(|id| hook_log_names_identity(id, &expected))
                })
            }
        }
    }
}

/// A reply starts a line after any answer bullet, in any casing. Goose and OMP can add prose after "OK", so
/// match the word at a boundary. The prompt echo can mention the same word later in a line and supplies no reply
/// evidence.
fn reply_on_screen(text: &str, reply: &str) -> bool {
    text.lines().map(str::trim).any(|line| {
        let line = line
            .trim_start_matches(['•', '●', '✦', '◆', '-', '*'])
            .trim_start();
        line.get(..reply.len()).is_some_and(|word| {
            word.eq_ignore_ascii_case(reply)
                && !line[reply.len()..]
                    .chars()
                    .next()
                    .is_some_and(char::is_alphanumeric)
        })
    })
}

/// Submit one prompt whose answer is `reply`, refusing to start when that answer is already on screen: replayed or
/// earlier output that already holds the witness would let a later wait pass without the agent answering. The prompt
/// is typed and echoed before Enter is sent on its own (`Terminal::type_text`).
async fn send_prompt(
    terminal: &mut Terminal<'_>,
    prompt: &str,
    reply: &str,
    turned: bool,
) -> DriftResult {
    if reply_on_screen(&terminal.host.screen_tail(SCREEN_BYTES), reply) {
        return Err(anyhow::anyhow!("the reply was already visible before the prompt").into());
    }
    terminal.type_text(prompt, turned).await?;
    terminal
        .client
        .send_keys(terminal.channel, b"\r".to_vec())
        .await;
    Ok(())
}

/// Wait up to TURN_LIMIT for the rendered reply of a turn that has no hook report to wait for: an agent Farhelm does
/// not track, or a launch whose report is not the evidence the case needs. The screen is checked for refusals and an
/// ended agent on every pass, so a failed turn ends the wait early with the reason.
async fn wait_for_reply(terminal: &mut Terminal<'_>, reply: &str, turned: bool) -> DriftResult {
    let waited = tokio::time::timeout(TURN_LIMIT, async {
        loop {
            let text = terminal.host.screen_tail(SCREEN_BYTES);
            terminal.check(&text.to_lowercase(), turned).await?;
            if reply_on_screen(&text, reply) {
                return Ok(());
            }
            pace().await;
        }
    })
    .await;
    waited.unwrap_or_else(|_| {
        Err(anyhow::anyhow!(
            "the drift prompt got no matching reply ({reply})\n{}",
            terminal.diagnostics()
        )
        .into())
    })
}

/// A short no-tools prompt and the one-word reply it asks for. The answer is split in the prompt ("FH" and a random
/// nonce, joined only in the reply) so a prompt echo can never read as the answer: a wrapped echo on screen, or the
/// echo a headless child of the subagent-rejection category writes into its own output (`codex exec` repeats the
/// prompt on stderr). The prompt is short: `Terminal::type_text` waits for the whole prompt on one screen line, and
/// OpenCode's composer wraps well before the terminal's width.
fn split_nonce_prompt() -> (String, String) {
    let random = uuid::Uuid::new_v4().simple().to_string();
    let nonce = &random[..8];
    (
        format!("Reply FH then {nonce}, no space. No tools."),
        format!("FH{nonce}"),
    )
}

/// One short no-tools turn judged by its rendered reply alone, for a launch with no hook report to wait for (an agent
/// Farhelm does not track, or an agent run outside Farhelm). It proves that an interactive turn works, not only that
/// the CLI starts. `turned` says whether this case already saw a successful turn, which decides whether a login screen
/// before the reply is COULD NOT RUN or a failure (`refusal`).
async fn untracked_turn(terminal: &mut Terminal<'_>, turned: bool) -> DriftResult {
    let (prompt, reply) = split_nonce_prompt();
    send_prompt(terminal, &prompt, &reply, turned).await?;
    wait_for_reply(terminal, &reply, turned).await
}

/// Read `/proc/<child>/<file>` of the owned CLI child, refusing the read if the host's pinned child (checked against
/// its kernel start identity) changed while it ran, so the bytes always belong to the process the host tracks.
fn read_child_proc(term: &Terminal<'_>, file: &str) -> anyhow::Result<Vec<u8>> {
    let child = term
        .host
        .child_root()
        .ok_or_else(|| anyhow::anyhow!("the owned CLI child is no longer live"))?;
    let bytes = std::fs::read(format!("/proc/{}/{file}", child.pid))?;
    anyhow::ensure!(
        term.host.child_root() == Some(child),
        "the CLI child changed during the process read"
    );
    Ok(bytes)
}

/// A launch scope contains its subgroups too. Compare whole path components in `/proc/<pid>/cgroup` so a similar
/// unit name cannot establish containment for an agent or one of its commands.
fn in_unit(cgroup: &[u8], unit: &str) -> bool {
    String::from_utf8_lossy(cgroup).lines().any(|line| {
        line.splitn(3, ':')
            .nth(2)
            .is_some_and(|path| path.split('/').any(|part| part == unit))
    })
}

/// The host revalidates the child against its pinned kernel start identity. Check adjacent argument words and keep
/// the actual command and environment private even when the check fails.
fn check_child_words(term: &Terminal<'_>, file: &str, words: &[&str]) -> anyhow::Result<()> {
    let bytes = read_child_proc(term, file)?;
    let entries: Vec<_> = bytes.split(|byte| *byte == 0).collect();
    anyhow::ensure!(
        entries.windows(words.len()).any(|window| {
            window
                .iter()
                .zip(words)
                .all(|(actual, expected)| *actual == expected.as_bytes())
        }),
        "the owned CLI child did not receive the expected {file} words"
    );
    Ok(())
}

/// The owned CLI child's command line holds none of `words` as a whole argument. Like [`check_child_words`], the
/// child is revalidated around the read and the command line stays out of the error, which names only the word: a
/// launch command can carry a session credential.
fn check_child_lacks_words(term: &Terminal<'_>, words: &[&str]) -> anyhow::Result<()> {
    let bytes = read_child_proc(term, "cmdline")?;
    match first_whole_word(&bytes, words) {
        None => Ok(()),
        Some(word) => Err(anyhow::anyhow!("the owned CLI child was given {word:?}")),
    }
}

/// The first of `words` that is a whole entry of NUL-separated `bytes` (a `/proc/<pid>/cmdline`), or `None` when
/// none is. A word only counts as a whole argument: `-c` does not match `--config` or `-cfoo`.
fn first_whole_word<'w>(bytes: &[u8], words: &[&'w str]) -> Option<&'w str> {
    words.iter().copied().find(|word| {
        bytes
            .split(|byte| *byte == 0)
            .any(|entry| entry == word.as_bytes())
    })
}

/// What an agent's hook prints back to the agent as its protocol answer, which the agent must consume without
/// rendering. The text prompts these cases send never ask for it, so seeing it on screen means it leaked.
#[warn(clippy::wildcard_enum_match_arm)]
fn hook_protocol_reply(harness: LaunchHarness) -> Option<&'static str> {
    use LaunchHarness::*;
    match harness {
        // Antigravity's hook answers on stdout with `{}`.
        Antigravity => Some("{}"),
        Claude | Codex | Goose | GrokBuild | Grok | Muse | Pi | Omp | Cursor | OpenCode | Bash
        | Zsh | Custom | AntigravityAcp | ClaudeDirect | CodexDirect => None,
    }
}

/// No hook output reached the terminal: neither Farhelm's own hook diagnostics nor the agent's protocol reply. The
/// retained replay and live output are checked as well as the current screen, because a redraw can erase output that
/// leaked earlier. A vendor's own notice that a hook failed, in words that do not quote Farhelm's, is not detected.
fn hook_invisible(harness: LaunchHarness, term: &Terminal<'_>) -> anyhow::Result<()> {
    let leaked = |text: &str| {
        text.contains("farhelm: when the user writes")
            || text.contains("farhelm internal hook")
            || text.contains("farhelm: hook")
            || hook_protocol_reply(harness).is_some_and(|reply| text.contains(reply))
    };
    anyhow::ensure!(
        !leaked(&term.host.screen_tail(SCREEN_BYTES))
            && !leaked(&String::from_utf8_lossy(&term.replay_tail))
            && !leaked(&term.output.text()),
        "hook output reached the rendered terminal\n{}",
        term.diagnostics()
    );
    Ok(())
}

/// Count acknowledgments for the legacy baseline without mistaking them for committed writes.
fn acknowledged_reports(log: &str) -> impl Iterator<Item = HookLogLine<'_>> {
    log.lines()
        .filter_map(parse_log_line)
        .filter(|entry| entry.word == "acked" && entry.about.is_some())
}

/// Only a committed acknowledgment proves that the supervisor selected this runtime ID. A hook may have written
/// a report the supervisor ignored, and the locator in the log may be truncated before its path ends.
fn committed_report(log: &str, runtime: &str, source: Option<&str>) -> bool {
    acknowledged_reports(log).any(|entry| {
        matches!(entry.admission, Some(ReportAdmission::Committed { .. }))
            && entry
                .identity()
                .is_some_and(|reported| hook_log_names_identity(reported, runtime))
            && source
                .is_none_or(|expected| entry.about.is_some_and(|(_, source)| source == expected))
    })
}

/// A fresh Grok Build conversation reports its ID before it has saved anything. On load the same event already
/// supplies the evidence needed for Restart. Check both boundaries before any input could trigger another report.
enum GrokStart<'a> {
    Fresh,
    NewAfter(&'a str),
    Load(&'a str),
}

/// Wait for Grok's own selection. The caller compares its UUID to the one available for Restart after the turn.
/// Fresh and named launches each have a new session log. After `/new` the previous ID cannot count as evidence.
async fn wait_for_grok_start(
    env: &DriftEnv<'_>,
    term: &mut Terminal<'_>,
    id: &str,
    log: &Path,
    start: GrokStart<'_>,
) -> Result<String, DriftError> {
    let deadline = tokio::time::Instant::now() + START_LIMIT;
    let (source, offer) = match start {
        GrokStart::Fresh | GrokStart::NewAfter(_) => ("new", RestartOffer::NotCaptured),
        GrokStart::Load(_) => ("load", RestartOffer::Resume),
    };
    loop {
        term.check(
            &term.host.screen_tail(SCREEN_BYTES).to_lowercase(),
            !matches!(start, GrokStart::Fresh),
        )
        .await?;
        let reports = std::fs::read_to_string(log).unwrap_or_default();
        let row = env
            .sup
            .session_snapshot(id)
            .await?
            .ok_or_else(|| anyhow::anyhow!("Grok session vanished before input"))?;
        if let Some(locator) = row.captured_conversation.as_deref() {
            let uuid = reported_runtime_identity(locator);
            let selected = match start {
                GrokStart::Fresh => true,
                GrokStart::NewAfter(previous) => previous != uuid,
                GrokStart::Load(target) => target == uuid,
            };
            if selected && committed_report(&reports, &uuid, Some(source)) {
                if row.restart_offer != offer {
                    return Err(anyhow::anyhow!(
                        "Grok reported {source} but Restart was {:?}, expected {offer:?}",
                        row.restart_offer
                    )
                    .into());
                }
                return Ok(uuid);
            }
        }
        if tokio::time::Instant::now() >= deadline {
            let tail: Vec<_> = reports.lines().rev().take(8).collect();
            return Err(anyhow::anyhow!(
                "no matching Grok {source} report before input (offer {:?}, recent hook log {tail:?})\n{}",
                row.restart_offer, term.diagnostics()
            ).into());
        }
        pace().await;
    }
}

/// The hook log belongs to this new session only. A startup hook can fire before the prompt, so both an accepted
/// resumable identity and a rendered model answer are required.
async fn wait_for_turn(
    terminal: &mut Terminal<'_>,
    sup: &Supervisor,
    id: &str,
    hook_log: &Path,
    expected: &TurnExpectation<'_>,
) -> Result<SessionSnapshot, DriftError> {
    wait_for_turn_matching(terminal, sup, id, hook_log, expected, |text| {
        expected.saw_reply(text)
    })
    .await
}

/// Categories can require a complete reply across several screen rows while keeping the same capture evidence.
async fn wait_for_turn_matching(
    terminal: &mut Terminal<'_>,
    sup: &Supervisor,
    id: &str,
    hook_log: &Path,
    expected: &TurnExpectation<'_>,
    mut saw_reply: impl FnMut(&str) -> bool,
) -> Result<SessionSnapshot, DriftError> {
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    let mut answered = false;
    let mut acked = 0;
    loop {
        let text = terminal.host.screen_tail(SCREEN_BYTES);
        answered |= saw_reply(&text);
        terminal
            .check(
                &text.to_lowercase(),
                answered || expected.original_argv.is_some(),
            )
            .await?;
        if answered {
            // Read the acknowledgment first. A snapshot sampled before the report could still show the original
            // conversation inherited from Restart even when the new report names a different one.
            let log = std::fs::read_to_string(hook_log).unwrap_or_default();
            acked = acknowledged_reports(&log).count();
            let snapshot = sup
                .session_snapshot(id)
                .await?
                .ok_or_else(|| anyhow::anyhow!("launched session vanished"))?;
            if let Some(conversation) = snapshot.captured_conversation.as_deref()
                && snapshot.restart_offer == RestartOffer::Resume
                && !matches!(
                    expected.hook_witness,
                    HookWitness::CommittedIdentity {
                        resumed_generation: Some(generation),
                    } if generation != snapshot.generation
                )
                && expected.saw_report(&log, snapshot.resume_argv.as_deref(), conversation)
            {
                return Ok(snapshot);
            }
        }
        if tokio::time::Instant::now() >= deadline {
            let reason = if !answered && expected.original_argv.is_some() {
                "the restarted agent did not recall the original code word"
            } else if answered && acked > expected.acked_before && expected.original_argv.is_some()
            {
                "recall arrived, but the new hook evidence did not confirm the original conversation on this launch"
            } else if answered {
                "reply arrived but no accepted resumable conversation report followed"
            } else {
                "no response to the drift prompt"
            };
            let hook_tail = std::fs::read_to_string(hook_log).map_or_else(
                |error| format!("log unavailable: {error}"),
                |log| {
                    log.lines()
                        .rev()
                        .take(8)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>()
                        .join("\n")
                },
            );
            return Err(anyhow::anyhow!(
                "{reason}\n{}\nhook log tail:\n{hook_tail}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// Restart must recall the label from the first turn and accept a new report for the resumed session.
/// Run each category's launch checks as soon as the composer is ready, before spending a turn. The second
/// argument to `after_ready` is false on Start and true on Restart. The caller owns cleanup via `with_session`.
async fn check_tracked_restart(
    env: &DriftEnv<'_>,
    profile: &Harness,
    id: &str,
    trust: TrustPolicy<'_>,
    mut after_ready: impl AsyncFnMut(&mut Terminal<'_>, bool) -> DriftResult,
) -> DriftResult {
    let hook_witness = profile
        .hook_witness
        .expect("Restart requires a tracked agent");
    let (sup, client, state) = (env.sup, env.client, env.state);
    let mut first = Terminal::attach(sup, client, id, false).await?;
    first.ready(profile, trust, false).await?;
    after_ready(&mut first, false).await?;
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
    // which is the profile's readiness cue, so the resumed terminal never read as ready (2026-12-09). The status alone
    // is not enough: Muse reads at rest while it still shows its running-turn hint ([`INTERRUPTIBLE`]).
    wait_until_settled(&mut first, client, id, INTERRUPTIBLE).await?;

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
    after_ready(&mut second, true).await?;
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

/// Disable OMP's automatic install for both start and resume without editing its saved settings.
/// Preserve the caller's config overlays and append only this launch's update override.
fn omp_update_override(state: &Path) -> anyhow::Result<String> {
    let overlay = state.join("drift-omp.yml");
    std::fs::write(&overlay, "update:\n  auto: false\n")?;
    let mut overlays: Vec<_> = std::env::var_os("PI_CONFIG_FILES")
        .iter()
        .flat_map(std::env::split_paths)
        .collect();
    overlays.push(overlay);
    let paths = std::env::join_paths(overlays)?;
    let paths = paths
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("OMP config paths are not UTF-8"))?;
    let word = format!("PI_CONFIG_FILES={paths}");
    Ok(shell_words::quote(&word).into_owned())
}

/// The private supervisor and workspace a category borrows for its sessions. A named start can reuse the same
/// workspace as the session that produced its conversation.
struct DriftEnv<'a> {
    harness: LaunchHarness,
    sup: &'a Arc<Supervisor>,
    client: &'a SupervisorClient,
    work: &'a Path,
    state: &'a Path,
    private: Option<&'a private_config::PrivateConfig>,
    session_cleanup: &'a SessionCleanup,
    /// Whether this fixture's supervisor may install this agent's persistent reporter files.
    installs_hooks: bool,
}

/// A create can leave an agent behind even when the supervisor fails to return a session ID.
/// Count each attempt until Delete confirms cleanup. Terminal-host shutdown alone cannot provide that confirmation.
#[derive(Default)]
struct SessionCleanup(Cell<usize>);

impl SessionCleanup {
    fn begin_create(&self) {
        self.0.set(self.0.get() + 1);
    }

    fn record_delete(&self, result: &anyhow::Result<()>) {
        if result.is_ok() {
            self.0.set(self.0.get() - 1);
        }
    }

    fn allows_copy_back(&self, terminal_hosts_closed: bool) -> bool {
        terminal_hosts_closed && self.0.get() == 0
    }

    /// Once Create returned an ID, Delete owns the process-tree sweep even if the live assertion unwinds.
    async fn check_and_delete<T>(
        &self,
        check: impl Future<Output = Result<T, DriftError>>,
        delete: impl Future<Output = anyhow::Result<()>>,
    ) -> Result<T, DriftError> {
        let result = AssertUnwindSafe(check).catch_unwind().await;
        let deleted = delete.await;
        self.record_delete(&deleted);
        finish_check(result, deleted)
    }
}

impl DriftEnv<'_> {
    /// A launch that sets its environment after shell startup must point at the same private files
    /// the supervisor installed. Get the path from the mirror, even if the caller has this variable set.
    fn mirror(&self, name: &str) -> Option<&Path> {
        self.private?
            .redirects()
            .find_map(|(key, path)| (key == name).then_some(path))
    }

    /// The same supervisor, cleanup accounting and private configuration, with sessions created in `work` instead of
    /// the fixture's own workspace. For a case that needs several fresh workspaces in one supervisor; `work` must
    /// outlive the sessions, which the fixture's workspace guarantees for a directory inside it.
    fn in_work<'w>(&'w self, work: &'w Path) -> DriftEnv<'w> {
        DriftEnv { work, ..*self }
    }

    /// Start with the category's one-time extras and delete the session after its checks, even on failed attachment
    /// or startup. Hook setup always targets the private copy for agents with global hook files.
    async fn with_session<T>(
        &self,
        launch: farhelm_proto::SessionLaunch,
        mut extras: farhelm_helm::CreateExtras,
        check: impl AsyncFnOnce(&str) -> Result<T, DriftError>,
    ) -> Result<T, DriftError> {
        // The case, binary preflight and hook mirror belong to one harness. Several distinct harnesses share
        // the generic integration, so compare the harness itself.
        if launch.agent_type() != Some(self.harness) {
            return Err(anyhow::anyhow!(
                "launch harness {:?} does not match the drift fixture for {:?}",
                launch.agent_type(),
                self.harness
            )
            .into());
        }
        extras.setup_persistent_hooks =
            self.harness.agent_kind().offers_persistent_hooks() && self.private.is_some();
        self.create_and_check(launch, extras, async |id| {
            if let Some(private) = self.private {
                private.check_hook_setup(self.installs_hooks)?;
            }
            check(id).await
        })
        .await
    }

    /// Start a command launch with no agent type, as a user's own shell command would run, in the same workspace and
    /// with the same cleanup accounting as [`Self::with_session`]. It skips what only an agent launch has: the
    /// harness match, the consent to set up persistent hooks (nothing is installed for it) and the hook setup check.
    /// The supervisor's launch environment still applies, so the command starts with the mirror's variables set.
    async fn with_plain_session<T>(
        &self,
        command: String,
        check: impl AsyncFnOnce(&str) -> Result<T, DriftError>,
    ) -> Result<T, DriftError> {
        self.create_and_check(
            farhelm_proto::SessionLaunch::plain_command(command),
            farhelm_helm::CreateExtras::default(),
            check,
        )
        .await
    }

    /// Create the session and run `check` on it, then Delete it whatever the check did. The create is counted before
    /// it is sent, so a create that fails without returning an ID still keeps the mirror's copy-back unconfirmed.
    async fn create_and_check<T>(
        &self,
        launch: farhelm_proto::SessionLaunch,
        extras: farhelm_helm::CreateExtras,
        check: impl AsyncFnOnce(&str) -> Result<T, DriftError>,
    ) -> Result<T, DriftError> {
        let work = self.work.to_str().ok_or_else(|| {
            anyhow::anyhow!("drift workspace is not UTF-8: {}", self.work.display())
        })?;
        self.session_cleanup.begin_create();
        let session = self
            .client
            .create_session_with_extras(work, launch, None, COLS, ROWS, extras)
            .await?;
        self.session_cleanup
            .check_and_delete(check(&session.id), self.client.delete_session(&session.id))
            .await
    }
}

// ---------------------------------------------------------------------
// A private Codex home and a fresh git workspace
// ---------------------------------------------------------------------

// Shared by the `base` category's daemon probes and the `screen_status` category's untrusted launch: both need a
// Codex that reaches its composer, or its trust question, without a vendor login and without reading or writing the
// user's real `~/.codex`, beyond what R-J8PDG requires.

/// Codex's own daemon settings file under `CODEX_HOME`, with its updater turned off. Left on, the private shared
/// server downloads the newest Codex and swaps its app server for it within minutes (0.172.0 fetched and ran 0.175.0
/// in December 2026), so the negative control would exercise a Codex other than the one under test, and the updater
/// process outlives `codex app-server daemon stop`. The key is read by `codex-rs/app-server-daemon/src/settings.rs`
/// (`rust-v0.172.0`); a Codex that stopped reading it shows up as the version check in `daemon_answers` failing.
const DAEMON_SETTINGS: (&str, &str) = (
    "app-server-daemon/settings.json",
    r#"{"updater":{"autoUpdateEnabled":false}}"#,
);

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
    prepare_private_codex_home_without_auth(home)
}

/// Credential delivery needs the same updater settings but must reach its endpoint with no login of its own.
fn prepare_private_codex_home_without_auth(home: &Path) -> anyhow::Result<()> {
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

/// The `CODEX_HOME` launch environment entry (`SupervisorSeams::launch_env`) that gives every launch of a drift
/// supervisor the private home. A home that is not UTF-8 is refused rather than converted lossily (R-039HR): a replaced
/// character would name another directory, possibly none, and Codex would then fall back to a home of its own choosing.
///
/// The login shell starts with this entry, and its startup files can replace it. A case whose login shell reads the
/// user's startup files therefore also puts [`codex_home_wrapper`] in front of its structured launch. This entry alone
/// is enough only for `credential_delivery`, whose shell skips those files.
fn codex_home_launch_env(home: &Path) -> anyhow::Result<(String, String)> {
    let home = home.to_str().ok_or_else(|| {
        anyhow::anyhow!(
            "the private CODEX_HOME path is not UTF-8: {}",
            home.display()
        )
    })?;
    Ok(("CODEX_HOME".into(), home.into()))
}

/// The `CODEX_HOME=<home>` entry as it appears in a process environment (`/proc/<pid>/environ`) and in an `env`
/// command: for checking that a Codex process got the private home, for [`codex_home_wrapper`], and for the `base`
/// negative control's command.
fn codex_home_entry(home: &Path) -> anyhow::Result<String> {
    let (name, value) = codex_home_launch_env(home)?;
    Ok(format!("{name}={value}"))
}

/// The wrapper prefix that gives a structured Codex launch the private home whatever the login shell exported. A
/// startup file that exports `CODEX_HOME` would otherwise send the case into the user's own Codex folder.
///
/// Farhelm asks Codex for its home behind the same prefix before it writes the per-launch profile (R-T7RS3, R-ERPMS),
/// so the profile lands in the private home too. A prefix is raw shell words, so the entry is quoted into one. A home
/// that is not UTF-8 is refused (R-039HR).
fn codex_home_wrapper(home: &Path) -> anyhow::Result<Vec<String>> {
    let entry = codex_home_entry(home)?;
    Ok(vec!["env".into(), shell_words::quote(&entry).into_owned()])
}

/// Make `work` a new, empty git repository: a fresh workspace Codex has never seen.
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

/// Keep the installed CLI version under test through both Start and Restart.
fn update_override_prefix(
    update_override: Option<UpdateOverride>,
    state: &Path,
) -> anyhow::Result<Option<Vec<String>>> {
    // All overrides are assignments. Keep the one leading env here so the fixture can append more assignments.
    let assignment = match update_override {
        // Documented at https://code.claude.com/docs/en/env-vars; it leaves the user's own settings alone.
        Some(UpdateOverride::Claude) => "DISABLE_AUTOUPDATER=1".into(),
        Some(UpdateOverride::Muse) => "MUSE_NO_AUTO_UPDATE=1".into(),
        Some(UpdateOverride::Omp) => omp_update_override(state)?,
        None => return Ok(None),
    };
    Ok(Some(vec!["env".into(), assignment]))
}

/// The latest OpenAI Luna on OpenRouter, through OpenRouter's own alias for it: a very cheap model that the
/// maintainer chose for OpenCode's drift turns, and the alias keeps the case on the newest Luna without edits.
const OPENCODE_DRIFT_MODEL: &str = "openrouter/~openai/gpt-luna-latest";

/// Environment entries a harness's drift launches carry in their wrapper prefix, set after the login shell has loaded
/// its startup files, on Start and on Restart alike. Each entry is one shell word, already quoted: the prefix reaches
/// the launch as raw shell words, and an unquoted JSON value lost its double quotes there.
///
/// OpenCode's ordinary turns use OpenRouter, which the launcher can't select for OpenCode. Pin the model through
/// `OPENCODE_CONFIG_CONTENT` so the user's default provider needn't be working. The OpenRouter key comes from OpenCode's
/// own login store. When a case chooses a model, the compiled command needs that variable and refuses to overwrite it.
/// Use the case's actual selection here, since the OpenCode profile itself always leaves the model blank.
#[warn(clippy::wildcard_enum_match_arm)]
fn drift_launch_env(harness: LaunchHarness, model: Option<&str>) -> Vec<String> {
    use LaunchHarness::*;
    match harness {
        OpenCode if model.is_none() => {
            let config = serde_json::json!({ "model": OPENCODE_DRIFT_MODEL });
            let entry = format!("OPENCODE_CONFIG_CONTENT={config}");
            vec![shell_words::quote(&entry).into_owned()]
        }
        OpenCode | Claude | Codex | Antigravity | Goose | GrokBuild | Grok | Muse | Pi | Omp
        | Cursor | Bash | Zsh | Custom | AntigravityAcp | ClaudeDirect | CodexDirect => Vec::new(),
    }
}

/// A category-specific mirror may depend on the canonical workspace the launch will use.
type ExtraPrivateConfig = fn(&Path, &Path) -> anyhow::Result<private_config::PrivateConfig>;

/// Give the category an owned supervisor and its compiled launch. Agents with global hooks always use the mirror
/// planned by Farhelm. A category may supply a mirror for another kind, such as Claude's config for a trust check.
/// Confirm the terminal hosts are gone before reconciling any vendor writes to that mirror.
async fn with_drift_supervisor(
    profile: &Harness,
    selection: LaunchSelection,
    extra_config: Option<ExtraPrivateConfig>,
    run: impl AsyncFnOnce(DriftEnv<'_>, farhelm_proto::SessionLaunch) -> DriftResult,
) -> DriftResult {
    with_drift_supervisor_using(
        profile,
        selection,
        extra_config,
        SupervisorSeams::default(),
        run,
    )
    .await
}

/// The capture category can turn hooks off while keeping the same ownership and mirror checks as ordinary drift.
async fn with_drift_supervisor_hooks(
    profile: &Harness,
    selection: LaunchSelection,
    extra_config: Option<ExtraPrivateConfig>,
    agent_hooks: AgentHooks,
    run: impl AsyncFnOnce(DriftEnv<'_>, farhelm_proto::SessionLaunch) -> DriftResult,
) -> DriftResult {
    let seams = SupervisorSeams {
        agent_hooks,
        ..SupervisorSeams::default()
    };
    with_drift_supervisor_using(profile, selection, extra_config, seams, run).await
}

/// Start with an explicit supervisor policy (its hook setting, its agent instructions) while preserving the
/// fixture's private paths and teardown.
async fn with_drift_supervisor_using(
    profile: &Harness,
    selection: LaunchSelection,
    extra_config: Option<ExtraPrivateConfig>,
    seams: SupervisorSeams,
    run: impl AsyncFnOnce(DriftEnv<'_>, farhelm_proto::SessionLaunch) -> DriftResult,
) -> DriftResult {
    with_drift_supervisor_core(
        profile.binary,
        profile.update_override,
        selection,
        extra_config,
        seams,
        run,
    )
    .await
}

/// Apply the fixture's environment after the login shell has read its startup files. In particular, both
/// Grok launches must read the same mirror that received the hooks. The fixture contributes only flagless
/// `env` assignments, so a category starting with another such `env` can share the same invocation.
fn compile_drift_launch(
    mut selection: LaunchSelection,
    update_override: Option<UpdateOverride>,
    state: &Path,
    grok_home: Option<&Path>,
) -> anyhow::Result<farhelm_proto::SessionLaunch> {
    let mut prefix = update_override_prefix(update_override, state)?.unwrap_or_default();
    let mut entries = drift_launch_env(selection.harness, selection.model.as_deref());
    if let Some(home) = grok_home {
        let path = home
            .to_str()
            .ok_or_else(|| anyhow::anyhow!("Grok home is not UTF-8: {}", home.display()))?;
        entries.push(shell_words::quote(&format!("GROK_HOME={path}")).into_owned());
    }
    if !entries.is_empty() && prefix.is_empty() {
        prefix.push("env".into());
    }
    prefix.extend(entries);
    if !prefix.is_empty() {
        let wrapper = selection.wrapper_prefix.take().unwrap_or_default();
        let combined = wrapper.first().is_some_and(|word| word == "env")
            && farhelm_proto::yolo::effective_program_index(&wrapper).is_some();
        prefix.extend(wrapper.into_iter().skip(usize::from(combined)));
        selection.wrapper_prefix = Some(prefix);
    }
    farhelm_helm::compile_agent_launch(selection).map_err(anyhow::Error::msg)
}

/// Direct agents need the same private configuration and teardown as terminal agents. Taking just the
/// executable and update policy here lets them use that setup without inventing a screen profile.
async fn with_drift_supervisor_core(
    binary: &str,
    update_override: Option<UpdateOverride>,
    selection: LaunchSelection,
    extra_config: Option<ExtraPrivateConfig>,
    seams: SupervisorSeams,
    run: impl AsyncFnOnce(DriftEnv<'_>, farhelm_proto::SessionLaunch) -> DriftResult,
) -> DriftResult {
    with_drift_fixture(
        binary,
        selection.harness,
        extra_config,
        seams,
        async |env| {
            let launch = compile_drift_launch(
                selection,
                update_override,
                env.state,
                env.mirror("GROK_HOME"),
            )?;
            run(env, launch).await
        },
    )
    .await
}

/// Both launch kinds need the same private vendor configuration, supervisor and teardown. Build the launch
/// inside the fixture so even a hand-written command can name the mirror and the temporary update overlay.
/// A panic still goes through terminal-host shutdown before any vendor writes can be copied back.
async fn with_drift_fixture(
    binary: &str,
    harness: LaunchHarness,
    extra_config: Option<ExtraPrivateConfig>,
    mut seams: SupervisorSeams,
    run: impl AsyncFnOnce(DriftEnv<'_>) -> DriftResult,
) -> DriftResult {
    if which_binary(binary).is_none() {
        return Err(DriftError::CouldNotRun(format!(
            "{binary} is not installed on PATH"
        )));
    }
    let _slot = SLOTS.acquire().await.expect("semaphore is never closed");
    // The private vendor configuration must outlive the agent reading it.
    let config = farhelm_teststate::tempdir().map_err(anyhow::Error::from)?;
    let work = farhelm_teststate::tempdir().map_err(anyhow::Error::from)?;
    let kind = harness.agent_kind();
    let private = if kind.offers_persistent_hooks() {
        private_config::PrivateConfig::prepare(kind, config.path()).await?
    } else {
        extra_config
            .map(|prepare| prepare(config.path(), work.path()))
            .transpose()?
    };
    let installs_hooks = seams.agent_hooks.allows(kind);
    if let Some(private) = &private {
        private.apply(&mut seams);
    }
    // State reaps the terminal or agent host if startup fails, and drops before the workspace and configuration.
    let state = farhelm_teststate::tempdir().map_err(anyhow::Error::from)?;
    let (sup, client, accepting) = serving_supervisor(state.path(), seams).await;
    let session_cleanup = SessionCleanup::default();
    let result = AssertUnwindSafe(async {
        run(DriftEnv {
            harness,
            sup: &sup,
            client: &client,
            work: work.path(),
            state: state.path(),
            private: private.as_ref(),
            session_cleanup: &session_cleanup,
            installs_hooks,
        })
        .await
    })
    .catch_unwind()
    .await;
    let accept_stopped = accepting.stop_checked().await;
    drop(client);
    drop(sup);
    finish_case(result, |result| {
        let stopped = state.close().map_err(anyhow::Error::from);
        let finished = private.as_ref().map_or(Ok(()), |config| {
            config
                .finish(session_cleanup.allows_copy_back(stopped.is_ok()))
                .map(drop)
        });
        after_cleanup(
            after_cleanup(after_cleanup(result, accept_stopped), stopped),
            finished,
        )
    })
}

/// Report a failed Delete before propagating a check panic to the outer case cleanup.
fn finish_check<T>(
    result: std::thread::Result<Result<T, DriftError>>,
    deleted: anyhow::Result<()>,
) -> Result<T, DriftError> {
    match result {
        Ok(result) => after_cleanup(result, deleted),
        Err(payload) => {
            if let Err(error) = deleted {
                eprintln!("drift: Delete after panic failed: {error:#}");
            }
            resume_unwind(payload)
        }
    }
}

/// Keep cleanup diagnostics when a case panics, then resume that same panic so the runner still sees a failure.
fn finish_case(
    result: std::thread::Result<DriftResult>,
    cleanup: impl FnOnce(DriftResult) -> DriftResult,
) -> DriftResult {
    match result {
        Ok(result) => cleanup(result),
        Err(payload) => {
            if let Err(DriftError::Failed(error)) = cleanup(Ok(())) {
                eprintln!("drift: cleanup after panic failed: {error:#}");
            }
            resume_unwind(payload)
        }
    }
}

/// Keep the original check's evidence if cleanup also failed. Cleanup failure makes the whole case fail even
/// when the live check passed or a missing login otherwise would have made its coverage unavailable.
fn after_cleanup<T>(
    result: Result<T, DriftError>,
    cleanup: anyhow::Result<()>,
) -> Result<T, DriftError> {
    let Err(cleanup) = cleanup else {
        return result;
    };
    Err(match result {
        Ok(_) => cleanup,
        Err(DriftError::CouldNotRun(reason)) => {
            cleanup.context(format!("drift could not run: {reason}"))
        }
        Err(DriftError::Failed(error)) => {
            error.context(format!("drift cleanup also failed: {cleanup:#}"))
        }
    }
    .into())
}

/// A direct ignored test fails loudly when a prerequisite is absent. The manual runner turns that same outcome
/// into an explicit unknown verdict and keeps the ordinary test recorder's evidence.
async fn run_case(kind: LaunchHarness, execute: impl AsyncFnOnce(LaunchHarness) -> DriftResult) {
    let outcome = execute(kind).await;
    let (verdict, detail) = match &outcome {
        Ok(()) => ("passed", "completed the selected live checks".to_owned()),
        Err(DriftError::CouldNotRun(reason)) => ("could_not_run", reason.clone()),
        Err(DriftError::Failed(error)) => ("failed", format!("{error:#}")),
    };
    let result_file = std::env::var_os(VERDICT_FILE);
    if let Some(path) = &result_file {
        let payload = serde_json::json!({"verdict": verdict, "detail": detail});
        std::fs::write(path, payload.to_string()).expect("write the real-harness verdict");
    }
    match outcome {
        Err(DriftError::CouldNotRun(_)) if result_file.is_some() => {
            println!("COULD NOT RUN: {detail}")
        }
        Err(_) => panic!("{verdict}: {detail}"),
        Ok(()) => println!("PASSED: {detail}"),
    }
}

/// Register a category's ignored entry points and keep its coverage list available to the category's unit tests.
macro_rules! drift_cases {
    ($execute:path; $($name:ident => $kind:ident),+ $(,)?) => {
        const HARNESSES: &[LaunchHarness] = &[$(LaunchHarness::$kind),+];
        $(
        #[farhelm_testtrace::test]
        #[ignore = "manual live vendor drift check"]
        async fn $name() {
            run_case(LaunchHarness::$kind, $execute).await;
        }
    )+ };
}

mod acp_base;
mod acp_mid_turn_prompt;
mod base;
mod browser_opener;
mod capture_timing_hooks;
mod claude_direct;
mod codex_direct;
mod conversation_rotation;
mod credential_delivery;
mod declared_command;
mod initial_prompt;
mod instructions_delivery;
mod model_selection;
mod named_conversation;
mod permission_modes;
mod persistent_hooks;
mod prompt_delivery;
mod reasoning_effort;
mod screen_status;
mod subagent_rejection;
mod workspace_trust;
mod wrapper_prefix;

#[cfg(test)]
mod tests {
    use super::*;

    /// A question for the vendor's user must be recognized as one, or the case types its prompt into a menu that can
    /// change that user's settings. Specified: Codex's retirement notice and Claude's bypass question are each named,
    /// Claude's ordinary bypass footer and a lone phrase are not, and Codex's composer cues do not match the notice.
    /// Either question ends the case: as a missing prerequisite before a completed turn, as a failure after one.
    #[farhelm_testtrace::test]
    fn vendor_questions_are_told_apart_from_the_composer() {
        let notice = "gpt-5.6 terra retires on december 23, 2026.\n\
            › 1. try new model\n2. use existing model\nenter/esc confirm";
        assert_eq!(vendor_question(notice), Some(CODEX_RETIREMENT_NOTICE));
        let codex = profile(LaunchHarness::Codex).unwrap();
        assert!(!codex.composer.iter().any(|cue| notice.contains(cue)));

        let bypass = "warning: claude code running in bypass permissions mode\n❯ 1. no, exit\n2. yes, i accept";
        assert!(vendor_question(bypass).is_some_and(|name| name.starts_with("Claude")));
        for question in [notice, bypass] {
            assert!(matches!(
                refusal(question, "", false),
                Some(DriftError::CouldNotRun(_))
            ));
            assert!(matches!(
                refusal(question, "", true),
                Some(DriftError::Failed(_))
            ));
        }
        for ordinary in [
            "❯\n⏵⏵ bypass permissions on (shift+tab to cycle)",
            "claude code running in bypass permissions mode\n❯",
            "use existing model",
        ] {
            assert_eq!(vendor_question(ordinary), None, "{ordinary}");
        }
    }

    /// A case that starts several sessions must not excuse a refusal once one of them completed a turn, or a real
    /// failure reads as a missing login. Specified: the refusal becomes a failure that keeps its reason.
    #[farhelm_testtrace::test]
    fn a_refusal_after_an_earlier_session_turned_is_a_failure() {
        let refused = || Err::<(), _>(DriftError::CouldNotRun("login screen".into()));
        let Err(DriftError::Failed(error)) = after_successful_turn(refused()) else {
            panic!("the refusal was still excused");
        };
        assert!(error.to_string().contains("login screen"), "{error}");
    }

    /// A prompt echo must never pass for the reply: on screen when the echo wraps, and in a headless child's output
    /// where `codex exec` repeats its prompt (the subagent-rejection category). Specified: the reply
    /// `split_nonce_prompt` asks for never occurs in its prompt.
    #[farhelm_testtrace::test]
    fn a_split_nonce_prompt_never_contains_its_reply() {
        for _ in 0..32 {
            let (prompt, reply) = split_nonce_prompt();
            assert!(!prompt.contains(&reply), "{prompt:?} contains {reply:?}");
        }
    }

    /// Reaping the terminal hosts cannot make up for a failed Create or an unconfirmed Delete.
    /// A later successful Delete accounts for only its own create.
    #[farhelm_testtrace::test]
    fn copy_back_requires_every_created_session_to_be_accounted_for() {
        let cleanup = SessionCleanup::default();
        cleanup.begin_create();
        assert!(!cleanup.allows_copy_back(true), "no session ID returned");
        cleanup.begin_create();
        cleanup.record_delete(&Ok(()));
        assert!(
            !cleanup.allows_copy_back(true),
            "earlier attempt still unconfirmed"
        );

        let cleanup = SessionCleanup::default();
        cleanup.begin_create();
        cleanup.record_delete(&Err(anyhow::anyhow!("owned Delete refused")));
        assert!(!cleanup.allows_copy_back(true), "Delete failed");
        cleanup.record_delete(&Ok(()));
        assert!(
            !cleanup.allows_copy_back(false),
            "terminal hosts still unconfirmed"
        );
        assert!(cleanup.allows_copy_back(true));
    }

    /// A case panic after Create must attempt Delete before the outer mirror cleanup decides whether it can copy.
    #[farhelm_testtrace::test]
    async fn a_panicking_drift_check_runs_cleanup_and_resumes_the_original_panic() {
        let session_cleanup = SessionCleanup::default();
        session_cleanup.begin_create();
        let result = AssertUnwindSafe(session_cleanup.check_and_delete::<()>(
            async { panic!("fixture check panicked") },
            async {
                assert!(!session_cleanup.allows_copy_back(true));
                Ok(())
            },
        ))
        .catch_unwind()
        .await;
        let cleaned = Cell::new(false);
        let resumed = std::panic::catch_unwind(AssertUnwindSafe(|| {
            finish_case(result, |result| {
                assert!(
                    session_cleanup.allows_copy_back(true),
                    "Delete settled the prior create"
                );
                cleaned.set(true);
                result
            })
        }));
        assert!(cleaned.get());
        assert_eq!(
            resumed.unwrap_err().downcast_ref::<&str>(),
            Some(&"fixture check panicked")
        );
    }

    /// Other directories are never fallback candidates. Two rows in the same directory cannot identify the seed.
    #[farhelm_testtrace::test]
    fn opencode_only_resumes_a_session_in_the_test_workspace() {
        let scratch = farhelm_teststate::tempdir().expect("owned workspace");
        let work = scratch.path().canonicalize().expect("workspace exists");
        let other = serde_json::json!({"id": "ses_other", "directory": work.join("another")});
        let seed = serde_json::json!({"id": "ses_seed", "directory": work});
        let single = serde_json::json!([other, seed]).to_string();
        assert_eq!(opencode_session(&single, &work).unwrap(), "ses_seed");
        let missing = serde_json::json!([other]).to_string();
        assert!(
            opencode_session(&missing, &work)
                .unwrap_err()
                .to_string()
                .contains("listed no session")
        );
        let ambiguous =
            serde_json::json!([other, seed, {"id": "ses_second", "directory": work}]).to_string();
        assert!(
            opencode_session(&ambiguous, &work)
                .unwrap_err()
                .to_string()
                .contains("listed more than one session")
        );
    }

    /// OpenCode may write the workspace's canonical name or the name the test opened. A different spelling can
    /// identify the same session, but two rows using those spellings are still ambiguous.
    #[farhelm_testtrace::test]
    fn opencode_matches_a_symlinked_test_workspace_from_either_side() {
        let scratch = farhelm_teststate::tempdir().expect("owned workspace");
        let work = scratch.path().join("workspace");
        let alias = scratch.path().join("alias");
        std::fs::create_dir(&work).expect("workspace exists");
        std::os::unix::fs::symlink(&work, &alias).expect("workspace alias");
        assert_ne!(work, alias);
        assert_eq!(alias.canonicalize().unwrap(), work.canonicalize().unwrap());

        let real = serde_json::json!({"id": "ses_real", "directory": work});
        let linked = serde_json::json!({"id": "ses_linked", "directory": alias});
        assert_eq!(
            opencode_session(&serde_json::json!([real]).to_string(), &alias).unwrap(),
            "ses_real"
        );
        assert_eq!(
            opencode_session(&serde_json::json!([linked]).to_string(), &work).unwrap(),
            "ses_linked"
        );
        assert!(
            opencode_session(&serde_json::json!([real, linked]).to_string(), &work)
                .unwrap_err()
                .to_string()
                .contains("listed more than one session")
        );
    }

    /// The selector comes from the corresponding argv position even when another argument would look like a
    /// conversation ID. A partial saved command cannot supply that evidence.
    #[farhelm_testtrace::test]
    fn conversation_selector_uses_the_templates_slot() {
        let template = [
            "agent".into(),
            "--session".into(),
            CONVERSATION_PLACEHOLDER.into(),
        ];
        let argv = ["agent".into(), "--session".into(), "vendor:91abc".into()];
        assert_eq!(
            conversation_selector(&template, &argv),
            Some("vendor:91abc")
        );
        assert_eq!(conversation_selector(&template, &argv[..2]), None);
        assert_eq!(conversation_selector(&argv, &argv), None);
    }

    /// A prior report is already in the log, and the old conversation command is still in memory after Restart.
    fn after_restart(original_argv: &[String]) -> TurnExpectation<'_> {
        TurnExpectation {
            reply: "RECALL-FH78C1E9AF",
            acked_before: 1,
            original_argv: Some(original_argv),
            hook_witness: HookWitness::CommittedIdentity {
                resumed_generation: Some(7),
            },
        }
    }

    /// A rendered recall line and a second accepted report prove two separate parts of the same-conversation check.
    #[farhelm_testtrace::test]
    fn the_resumed_turn_recalls_the_code_word_and_keeps_its_identity() {
        let argv = ["resume".into(), "original".into()];
        let expected = after_restart(&argv);
        assert!(expected.saw_reply("Agent\n  • recall-fh78c1e9af\nComposer"));
        let log = "1 acked original stop\tcommitted gen=6\n2 written original start\n3 acked original start\tcommitted gen=7\n";
        assert!(expected.saw_report(log, Some(&argv), "original"));
    }

    /// The ready binding survives Restart. An ignored callback with that same identity supplies no new write.
    #[farhelm_testtrace::test]
    fn same_identity_acknowledgment_needs_a_write_in_the_resumed_generation() {
        let argv = ["resume".into(), "original".into()];
        let expected = after_restart(&argv);
        for suffix in ["\tignored", "\tcommitted gen=6", ""] {
            let log =
                format!("1 acked original stop\tcommitted gen=6\n2 acked original start{suffix}\n");
            assert!(!expected.saw_report(&log, Some(&argv), "original"), "{log}");
        }
    }

    /// Grok's log can truncate the file evidence after its ID. The ID and generation still have to match exactly.
    #[farhelm_testtrace::test]
    fn grok_restart_matches_the_logged_id_in_a_truncated_locator() {
        let argv = ["resume".into(), "example".into()];
        let expected = after_restart(&argv);
        let stored = r#"grok:{"session_id":"example","session_file":"path"}"#;
        let log = "1 acked grok:{\"version\":1, -\tcommitted gen=7 id=example";
        assert!(expected.saw_report(log, Some(&argv), stored));
        let different = log.replace("id=example", "id=example-other");
        assert!(!expected.saw_report(&different, Some(&argv), stored));
    }

    /// Retained Turn-1 history, typed input and a line merely containing the token are insufficient witnesses.
    #[farhelm_testtrace::test]
    fn replay_and_prompt_echo_cannot_supply_the_recall_line() {
        let argv = ["resume".into(), "original".into()];
        let expected = after_restart(&argv);
        let screen = format!(
            "Remember test label FH78C1E9AF. Reply with only that label. No tools.\n• FH78C1E9AF\n› {RECALL_PROMPT}"
        );
        assert!(!expected.saw_reply(&screen));
        assert!(!expected.saw_reply("I can't remember the code word."));
        assert!(!expected.saw_reply("› RECALL-FH78C1E9AF"));
        assert!(!expected.saw_reply("The code is RECALL-FH78C1E9AF."));
        // A longer token that merely starts with the label is a different answer.
        assert!(!expected.saw_reply("RECALL-FH78C1E9AF0"));
    }

    /// Grok's trust menu shows no selection glyph in text, only a key per answer; a bare mention of the words is not
    /// an option line, and menus with a selection glyph keep their own handling.
    #[farhelm_testtrace::test]
    fn a_trust_menu_with_answer_keys_is_answered_with_the_affirmative_key() {
        let grok = "do you trust the contents of this directory?\n  /tmp/x\n\n   yes, proceed                 y\n   \
                    no, quit                     n\n";
        assert!(trust_prompt(grok));
        assert_eq!(trust_answer(grok), Some(&b"y"[..]));
        assert_eq!(
            trust_answer("do you trust this?\nsay yes, proceed if you like"),
            None
        );
        assert_eq!(
            trust_answer("do you trust the contents?\n> yes, i trust this folder\n  no, exit"),
            Some(&b"\r"[..])
        );
    }

    /// Cursor draws its trust dialog inside a box and marks the selected option with `▶`, so its option lines start
    /// with the box border. Without reading through the border the base case waited out its start limit on an
    /// unanswered dialog (Cursor 2026.11.22). Specified: the boxed screen, lowercased as `ready` reads it, is a trust
    /// prompt answered with Enter while the trust option is selected, and with nothing while Quit is.
    #[farhelm_testtrace::test]
    fn a_boxed_trust_dialog_is_answered_through_its_border() {
        let screen = |trust: &str, quit: &str| {
            format!(
                "  ╭──────╮\n  │  ⚠ workspace trust required   │\n  │  do you trust the contents of this \
                 directory?   │\n  │  {trust}[a] trust this workspace   │\n  │  {quit}[q] quit   │\n  ╰──────╯\n"
            )
        };
        let selected = screen("▶ ", "  ");
        assert!(trust_prompt(&selected));
        assert_eq!(trust_answer(&selected), Some(&b"\r"[..]));
        assert_eq!(trust_answer(&screen("  ", "▶ ")), None);
    }

    /// With no model selected the OpenRouter pin must reach OpenCode as one shell word with the JSON quotes intact.
    /// Losing them once made OpenCode exit on invalid configuration before the first turn.
    #[farhelm_testtrace::test]
    fn opencode_gets_its_model_pin_as_one_intact_shell_word() {
        let entries = drift_launch_env(LaunchHarness::OpenCode, None);
        let words = shell_words::split(&entries.join(" ")).unwrap();
        assert_eq!(
            words,
            [format!(
                "OPENCODE_CONFIG_CONTENT={{\"model\":\"{OPENCODE_DRIFT_MODEL}\"}}"
            )]
        );
        assert!(drift_launch_env(LaunchHarness::Codex, None).is_empty());
    }

    /// The model-selection case must reach OpenCode with the launcher's choice. A wrapper pin would trip the
    /// launcher's check for an existing OPENCODE_CONFIG_CONTENT before the case could read the active model.
    #[farhelm_testtrace::test]
    fn an_explicit_opencode_model_gets_no_drift_pin() {
        assert!(
            drift_launch_env(LaunchHarness::OpenCode, Some("opencode/glm-5.3-flash")).is_empty()
        );
    }

    /// A spent vendor allowance is a missing prerequisite like a login, not a Farhelm or CLI fault, so before any turn
    /// has succeeded it must read as COULD NOT RUN rather than FAILED. Specified: Cursor's usage refusal (screen
    /// text lowercased as the checks read it) is CouldNotRun before a turn and no verdict of its own after one.
    #[farhelm_testtrace::test]
    fn a_spent_vendor_allowance_could_not_run() {
        let screen = "→ reply fh then 0db8c0a6\nerror: gpt-5.6 luna is not included in your weekly usage\nbuy credits \
                      or switch to a grok model to continue.\nratelimitreason: prepaid_balance_exhausted\n";
        assert!(matches!(
            refusal(screen, "", false),
            Some(DriftError::CouldNotRun(_))
        ));
        assert!(refusal(screen, "", true).is_none());
    }

    /// A lapsed login must report a missing prerequisite before the first turn. Recognize both Grok Build's
    /// signed-out option and the device prompt, even if the CLI stays open. Quote the line so a reader can spot
    /// a marker in ordinary user text. Once a turn has worked, neither prompt excuses a later failure.
    #[farhelm_testtrace::test]
    fn a_device_sign_in_screen_could_not_run_and_names_its_line() {
        let screen = "  /t/fh-it.x/d\n\n              approve in your browser to finish signing in.\n\n            \
                      gam5-663n\n\n              waiting for approval…\n\n              ctrl+q  quit\n";
        let Some(DriftError::CouldNotRun(reason)) = refusal(screen, "", false) else {
            panic!("a device sign-in screen before any turn must be CouldNotRun");
        };
        assert_eq!(
            reason,
            "vendor login or credentials needed (finish signing in): approve in your browser to finish signing in."
        );
        assert!(refusal(screen, "", true).is_none());
        assert!(matches!(
            refusal("continue signed out", "", false),
            Some(DriftError::CouldNotRun(_))
        ));
        assert!(refusal("continue signed out", "", true).is_none());
    }

    /// OpenCode 2.5.1's resumed conversation draws each earlier reply's footer ("Build · GPT Luna Latest · 824ms")
    /// about half a second before the composer's agent line, and a prompt typed on that early screen lost its Enter
    /// (2026-12-09). Specified: a resumed screen with only the footer is not ready; the composer's line, with or
    /// without `--auto`, is.
    #[farhelm_testtrace::test]
    fn an_opencode_reply_footer_is_not_its_composer() {
        let cues = profile(LaunchHarness::OpenCode)
            .expect("OpenCode has a drift profile")
            .composer;
        let ready = |screen: &str| {
            let text = screen.to_lowercase();
            cues.iter().any(|cue| text.contains(cue))
        };
        let footer = "  ┃\n  ┃  Remember FH12345678. Reply with that label. No tools.\n  ┃\n\n     FH12345678\n\n     \
                      Build · GPT Luna Latest · 824ms · 109.9 tok/s\n";
        assert!(!ready(footer));
        for line in [
            "Build auto · GPT Luna Latest OpenRouter",
            "Build · GPT Luna Latest OpenRouter",
        ] {
            assert!(
                ready(&format!("{footer}\n  ┃\n  ┃  {line}\n  ╹▀▀▀▀\n")),
                "{line}"
            );
        }
    }

    /// OpenCode 2.5.1 rejects a flag it no longer takes with "Unrecognized flag", a wording none of the older
    /// markers matched, so a removed launch flag was not reported as a refused launch.
    /// Specified: that line (lowercased, as screens reach `refusal`) is a FAILED refusal of the launch arguments
    /// both before and after a turn, because a refused flag is drift whatever the account state.
    #[farhelm_testtrace::test]
    fn an_unrecognized_flag_is_a_refused_launch() {
        let screen = "error: unrecognized flag: --model in command opencode\n";
        for turned in [false, true] {
            let Some(DriftError::Failed(error)) = refusal(screen, "", turned) else {
                panic!("an unrecognized flag must fail the case (turned: {turned})");
            };
            assert!(
                error
                    .to_string()
                    .starts_with("CLI refused launch arguments")
            );
        }
    }

    /// Cursor 2026.11.22 leaves its answered trust box on screen and draws its banner and composer below it; the
    /// base case then waited out its start limit on a screen that still read as a trust question. A dialog that is
    /// still up must not count, even where its selection glyph is also the agent's composer cue. Specified: Cursor's
    /// screen after the answer (no selection left, "trusting workspace...", then the composer's arrow) is ready; the
    /// same box before the answer is not, even with a composer cue drawn below it; Claude's dialog, whose `❯` is
    /// also its composer cue, is not; and a screen with no trust question at all is not ready by this rule (the plain
    /// composer check covers it).
    #[farhelm_testtrace::test]
    fn a_composer_below_an_answered_trust_box_is_ready() {
        let cursor = ["cursor agent", "→"];
        let boxed = |options: &str, tail: &str| {
            format!(
                "  │  cursor agent can execute code and access files in this directory.   │\n  │  do you trust the \
                 contents of this directory?   │\n{options}{tail}"
            )
        };
        let after = boxed(
            "  │    [a] trust this workspace   │\n  │    [q] quit   │\n",
            "  │  ⏳ trusting workspace...   │\n  ╰───╯\n\n  cursor agent\n  v2026.11.22\n\n  → plan, search, build anything\n",
        );
        assert!(composer_after_answered_prompt(&after, &cursor));
        let before = boxed(
            "  │  ▶ [a] trust this workspace   │\n  │    [q] quit   │\n",
            "  │  use arrow keys to navigate, enter to select   │\n  ╰───╯\n",
        );
        assert!(!composer_after_answered_prompt(&before, &cursor));
        // The open box with a composer cue drawn below it still waits on its selected answer.
        let open_over_composer =
            format!("{before}\n  cursor agent\n  → plan, search, build anything\n");
        assert!(!composer_after_answered_prompt(
            &open_over_composer,
            &cursor
        ));
        assert!(trust_dialog_waiting(&open_over_composer, &cursor));
        assert!(!trust_dialog_waiting(&after, &cursor));
        let claude = "claude code v2.1\ndo you trust the files in this folder?\n❯ 1. yes, i trust this folder\n  2. no, exit\n";
        assert!(!composer_after_answered_prompt(
            claude,
            &["claude code v", "❯"]
        ));
        assert!(!composer_after_answered_prompt(
            "cursor agent\n→ plan",
            &cursor
        ));
    }

    /// Weak models decorate the answer they were told to give alone; the word still has to open the line.
    #[farhelm_testtrace::test]
    fn a_reply_may_continue_after_the_expected_word() {
        let turn_one = TurnExpectation {
            reply: "OK",
            acked_before: 0,
            original_argv: None,
            hook_witness: HookWitness::Fresh,
        };
        assert!(turn_one.saw_reply("OK (test label FH2713A357 noted)."));
        assert!(turn_one.saw_reply(" OK — test label FH98E78B3E noted."));
        assert!(turn_one.saw_reply("◆ ok"));
        assert!(!turn_one.saw_reply("OKAY"));
        assert!(!turn_one.saw_reply("Noted, OK."));
        assert!(!turn_one.saw_reply("O"));
    }

    /// A recalled word proves access to history, while the accepted report must preserve the resume identity.
    #[farhelm_testtrace::test]
    fn recall_with_a_changed_or_missing_resume_identity_is_incomplete() {
        let original = ["resume".into(), "original".into()];
        let other = ["resume".into(), "different".into()];
        let expected = after_restart(&original);
        let log =
            "1 acked original stop\tcommitted gen=6\n2 acked different start\tcommitted gen=7\n";
        assert!(expected.saw_reply("RECALL-FH78C1E9AF"));
        assert!(!expected.saw_report(log, Some(&other), "different"));
        assert!(!expected.saw_report(log, None, "original"));
        // A callback may be acknowledged even if the supervisor keeps the old identity.
        assert!(!expected.saw_report(log, Some(&original), "original"));
    }

    /// Unchanged stored argv can survive the restart itself. A written or refused hook cannot confirm it afresh.
    #[farhelm_testtrace::test]
    fn the_saved_resume_identity_needs_a_new_accepted_report() {
        let argv = ["resume".into(), "original".into()];
        let expected = after_restart(&argv);
        let log =
            "1 acked original stop\n2 written original start\n3 refused stale original start\n";
        assert_eq!(acknowledged_reports(log).count(), 1);
        assert!(expected.saw_reply("RECALL-FH78C1E9AF"));
        assert!(!expected.saw_report(log, Some(&argv), "original"));
    }

    /// The `--no-daemon` probe's verdict rests on what the CLI was not given: an argument that could keep Codex off its
    /// shared server as a side effect would make a pass meaningless. Specified: a word matches only a whole
    /// NUL-separated argument, so `-c` finds `-c` but not `--config` or `-cfoo`; the first listed word present is the
    /// one reported; an empty command line matches nothing.
    #[farhelm_testtrace::test]
    fn a_forbidden_word_matches_only_a_whole_argument() {
        let cmdline = b"codex\0--no-daemon\0--config\0-cfoo\0";
        assert_eq!(first_whole_word(cmdline, &["-c"]), None);
        assert_eq!(
            first_whole_word(cmdline, &["-c", "--config", "--no-daemon"]),
            Some("--config")
        );
        assert_eq!(first_whole_word(b"codex\0-c\0x=1\0", &["-c"]), Some("-c"));
        assert_eq!(first_whole_word(b"", &["-c"]), None);
    }

    /// A Codex launch reaches its private home through the `CODEX_HOME` launch environment entry and a wrapper prefix. A
    /// home that loses a character would point Codex, and the shim's per-launch profile, at another home: the user's
    /// real one, or one where the `base` category's shared server under test is not running. Specified: the launch
    /// environment entry names exactly `CODEX_HOME` and the path, spaces and `$` included; the environ entry checked
    /// against the Codex process is the same `CODEX_HOME=<path>`; the prefix, read as shell words, is exactly `env` and
    /// that entry; and a non-UTF-8 home is refused by all three. The `base` negative control's own quoting
    /// is specified with the control (`the_negative_control_is_the_checked_launch_without_no_daemon`).
    #[farhelm_testtrace::test]
    fn the_private_codex_home_reaches_codex_as_one_exact_word() {
        use std::os::unix::ffi::OsStrExt as _;
        let home = Path::new("/tmp/fh-it.x/a home $HOME");
        assert_eq!(
            codex_home_launch_env(home).unwrap(),
            ("CODEX_HOME".to_string(), home.to_str().unwrap().to_string())
        );
        assert_eq!(
            codex_home_entry(home).unwrap(),
            "CODEX_HOME=/tmp/fh-it.x/a home $HOME"
        );
        let wrapper = codex_home_wrapper(home).unwrap();
        assert_eq!(wrapper.len(), 2, "one raw shell word per entry");
        assert_eq!(
            shell_words::split(&wrapper.join(" ")).unwrap(),
            ["env", "CODEX_HOME=/tmp/fh-it.x/a home $HOME"]
        );
        let not_utf8 = Path::new(std::ffi::OsStr::from_bytes(b"/tmp/fh-it.x/\xff"));
        assert!(codex_home_launch_env(not_utf8).is_err());
        assert!(codex_home_entry(not_utf8).is_err());
        assert!(codex_home_wrapper(not_utf8).is_err());
    }
}
