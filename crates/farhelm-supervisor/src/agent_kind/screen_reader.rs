//! Per-harness screen readers: what one sampled terminal screen says about
//! the agent behind it.
//!
//! The supervisor's ticker captures each live agent terminal on a budgeted
//! round robin (`service::ticker`), and every classification of a live
//! session — the running/waiting/idle status on the wire, and the
//! transitions that order the session list, date its activity, and mark it
//! unseen — is derived from what a [`ScreenReader`] concluded about those
//! captures. The shared layer consumes readings and nothing else: it holds
//! no per-harness knowledge, and a harness differs from another only in
//! which reader [`reader_for_launch`] hands out.
//!
//! Two kinds of evidence exist, and a [`Reading`] records which one it
//! rests on:
//!
//! - CHANGE COUNTING, the generic rule every harness falls back to: a
//!   screen that keeps changing reads working, one that stayed unchanged
//!   for [`QUIET_SAMPLES_BEFORE_IDLE`] of its own consecutive comparisons
//!   reads idle. It needs no knowledge of the agent, and it cannot tell an
//!   agent asking a question from one that finished, so it never reads
//!   waiting. Its weakness is the reason this module exists: agents redraw
//!   parts of their screen while idle (Claude Code's `/clear` hint, Codex's
//!   recap block and rate-limit footer), and change counting reads every
//!   such redraw as work.
//! - RECOGNIZED CONTENT ("anchored" readings): the dedicated agent
//!   readers know what their agent draws — its spinner, its input box, the
//!   key-hint footer of every dialog that asks the user something — and
//!   answer from that, whatever the screen did since the last sample. The
//!   rules are anchored on wording and layout observed in real captures
//!   (`tests/fixtures/screens/`, captured by
//!   `scripts/capture-agent-screens.py` or the manual TUI procedure), preferring text the vendor shows
//!   the user as an instruction over decoration such as spinner glyphs.
//!
//! A dedicated reader that recognizes none of its anchors (a vendor UI
//! change, an older version) falls back to change counting for that sample
//! and says so ([`Reading::anchored`] false), which the sampler logs once
//! per run as likely rule drift. A screen it recognizes as carrying no
//! state at all — a model picker, a transcript view the user opened —
//! reads [`ScreenState::Unknown`], and the sampler keeps the previous
//! reading.
//!
//! Readers are stateless. The history change counting needs (how many
//! samples, how long the screen stood still) is kept by the sampler in
//! `ticker::ActivitySample` and handed in as [`SampleCounts`]; keeping it
//! there is what lets a rename share that history and a relaunch start a
//! fresh one without any reader having to know about either.
//!
//! Permission display is separate from activity: [`status_line_yolo`] reads
//! a launch harness's footer and returns only definite bypass/non-bypass
//! evidence. The sampler latches bypass evidence for the run: neither a later
//! non-bypass footer nor an obscuring dialog clears it. A replacement starts
//! without old-run evidence.
//!
//! Robustness: readers run on arbitrary terminal bytes that survived a
//! lossy UTF-8 decode, on a supervisor that is also serving live
//! terminals. A panic would take down the sampler, so a
//! reader never indexes or slices by byte offset.

use super::{codex_working, is_codex_composer_padding};
use farhelm_proto::AgentKind;
use unicode_width::UnicodeWidthChar as _;

/// Read only a vendor's permission footer, never its transcript or slash-command output.
///
/// `None` means there is no definite reading; `Some(false)` means a recognized
/// non-bypass footer. The sampler keeps bypass evidence once seen, regardless of
/// later readings. This is advisory display evidence, not permission authority.
/// Dispatch uses the launch harness because permission modes belong to the
/// launch configuration, and a legacy integration kind does not declare a harness.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn status_line_yolo(harness: farhelm_proto::LaunchHarness, text: &str) -> Option<bool> {
    use farhelm_proto::LaunchHarness;
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    match harness {
        LaunchHarness::Claude => claude_permission_footer(&lines),
        LaunchHarness::Grok | LaunchHarness::GrokBuild => grok_permission_footer(&lines),
        LaunchHarness::Muse => muse_permission_footer(&lines),
        LaunchHarness::Cursor => cursor_permission_footer(&lines),
        LaunchHarness::Codex
        | LaunchHarness::Goose
        | LaunchHarness::Pi
        | LaunchHarness::Omp
        | LaunchHarness::Antigravity
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::OpenCode
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => None,
    }
}

/// What [`status_line_yolo`] can read from a launch harness's permission footer: nothing, only the bypass (YOLO)
/// footer, or both the bypass footer and a recognized non-bypass one. It is the one statement of which harnesses have a
/// footer reader, written beside the dispatch it describes, so the captured-footer fixtures and the live drift tests
/// read it instead of each keeping its own list that drifts when a reader is added.
#[cfg(any(test, feature = "test-seams"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusLineYoloSupport {
    /// No footer reader: every screen reads `None`.
    None,
    /// The bypass footer reads `Some(true)`, and nothing reads `Some(false)` (Cursor shows no definite non-bypass
    /// footer, so its absent label stays unreadable).
    YoloOnly,
    /// The bypass footer reads `Some(true)` and a recognized non-bypass footer `Some(false)`.
    YoloAndNonYolo,
}

/// Which footers [`status_line_yolo`] reads for `harness` ([`StatusLineYoloSupport`]). Keep it in step with that
/// dispatch: the captured-footer fixture test requires fixtures for every harness this names, of each kind it names.
#[cfg(any(test, feature = "test-seams"))]
#[warn(clippy::wildcard_enum_match_arm)]
pub fn status_line_yolo_support_for_test(
    harness: farhelm_proto::LaunchHarness,
) -> StatusLineYoloSupport {
    use farhelm_proto::LaunchHarness;
    match harness {
        LaunchHarness::Claude
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild
        | LaunchHarness::Muse => StatusLineYoloSupport::YoloAndNonYolo,
        LaunchHarness::Cursor => StatusLineYoloSupport::YoloOnly,
        LaunchHarness::Codex
        | LaunchHarness::Goose
        | LaunchHarness::Pi
        | LaunchHarness::Omp
        | LaunchHarness::Antigravity
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::AntigravityAcp
        | LaunchHarness::OpenCode
        | LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom => StatusLineYoloSupport::None,
    }
}

/// [`status_line_yolo`] as the supervisor's sampler applies it: to the last [`SAMPLE_TAIL_BYTES`] of `raw_screen`,
/// trimmed the way the sampler trims, so a test reading a whole live screen gets the reading the session listing is
/// built from. For the drift tests, which see a real agent's screen but cannot call the crate-private reader; the
/// listing's `screen_yolo` alone cannot tell a recognized non-bypass footer from an unreadable one, since only
/// `Some(true)` is latched.
#[cfg(any(test, feature = "test-seams"))]
pub fn status_line_yolo_for_test(
    harness: farhelm_proto::LaunchHarness,
    raw_screen: &str,
) -> Option<bool> {
    status_line_yolo(
        harness,
        farhelm_terminal_emulator::trim_screen_tail(raw_screen, SAMPLE_TAIL_BYTES),
    )
}

/// Read workspace trust for an explicitly declared launch or its session's own reader.
///
/// The launch-harness route preserves hints for existing Muse launches. Command
/// and legacy launches retain their kind's reader; unrelated Generic command
/// output must never become Muse trust evidence.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn workspace_trust_prompt(
    harness: Option<farhelm_proto::LaunchHarness>,
    reader: &dyn ScreenReader,
    text: &str,
) -> bool {
    use farhelm_proto::LaunchHarness;
    match harness {
        Some(LaunchHarness::Muse) => muse_trust_prompt(text),
        Some(
            LaunchHarness::Claude
            | LaunchHarness::Codex
            | LaunchHarness::Goose
            | LaunchHarness::Grok
            | LaunchHarness::GrokBuild
            | LaunchHarness::Antigravity
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Cursor
            | LaunchHarness::OpenCode,
        )
        | None => reader.trust_prompt(text),
        // A directly integrated agent has no screen to read: its trust
        // questions arrive as protocol events.
        Some(
            LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::CodexDirect
            | LaunchHarness::AntigravityAcp,
        ) => false,
    }
}

/// Muse's startup trust menu ends in its own input instructions, without a composer.
/// Requiring the question, workspace, both choices and final footer keeps quoted
/// phrases and a completed dialog followed by ordinary output from becoming hints.
fn muse_trust_prompt(text: &str) -> bool {
    // The screen text keeps physical word wraps (one line per terminal
    // row). Normalize them before checking the dialog. Muse clips its footer
    // at narrow widths, so require its specific key hints and accept only a
    // prefix of the remaining sentence.
    // The caution, selected menu and footer must stay contiguous at the end:
    // transcript text after a completed dialog still withdraws the hint.
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some((menu, footer_tail)) = joined.rsplit_once("Use Up/Down or 1/2, then") else {
        return false;
    };
    if !" Enter. Esc quits.".starts_with(footer_tail) {
        return false;
    }
    let menu = menu.trim_end();
    let Some(caution) = menu
        .strip_suffix("⟩ 1 Trust and continue 2 Quit")
        .or_else(|| menu.strip_suffix("1 Trust and continue ⟩ 2 Quit"))
    else {
        return false;
    };
    caution
        .trim_end()
        .ends_with("Only trust this workspace when you trust its contents.")
        && joined.contains("Do you trust this workspace?")
        && joined.contains("Workspace: ")
}

/// Claude's mode follows its composer and custom status line; dialogs may hide it.
///
/// Plan mode is deliberately not a non-YOLO reading: Claude says a session
/// started with bypass permissions keeps bypassing in plan mode ("plan mode
/// won't ask before most edits or commands"), so it keeps the last reading.
///
/// Guarded launches with `--permission-mode auto` (R-ANTM3), which Claude Code
/// 2.1.332 and later draw as `⏵⏵ auto mode on`. The older `⏸ auto mode on`
/// spelling is gone rather than kept beside it, because no supported Claude
/// Code draws it any more (R-J5SR4).
fn claude_permission_footer(lines: &[&str]) -> Option<bool> {
    let line = *lines.last()?;
    if line.starts_with("⏵⏵ bypass permissions on") {
        Some(true)
    } else if ["⏸ manual mode on", "⏵⏵ auto mode on", "⏵⏵ accept edits on"]
        .iter()
        .any(|prefix| line.starts_with(prefix))
    {
        Some(false)
    } else {
        None
    }
}

/// Grok puts the mode in the lower border of its composer, above optional key hints.
fn grok_permission_footer(lines: &[&str]) -> Option<bool> {
    let border = lines
        .iter()
        .rev()
        .take(3)
        .find(|line| line.starts_with('╰') && line.ends_with('╯'))?;
    if border.contains(" · always-approve ─") {
        Some(true)
    } else if border.contains(" · auto-review ─") {
        Some(false)
    } else {
        None
    }
}

/// Muse's footer immediately follows the composer's lower rule, even on a tall grid.
fn muse_permission_footer(lines: &[&str]) -> Option<bool> {
    let [.., rule, footer] = lines else {
        return None;
    };
    if !rule.chars().all(|c| c == '─') {
        return None;
    }
    if footer.contains(" · YOLO") {
        Some(true)
    } else if footer.contains(" · Auto-review") {
        Some(false)
    } else {
        None
    }
}

/// Cursor exposes only the enabled label. Its absence is not evidence of a safe mode.
fn cursor_permission_footer(lines: &[&str]) -> Option<bool> {
    let [.., footer, _cwd] = lines else {
        return None;
    };
    footer.ends_with("Run Everything").then_some(true)
}

/// How many of a session's OWN consecutive comparisons must show an
/// unchanged screen before the generic rule reads it idle rather than
/// working.
///
/// Counted in samples, not seconds, and that is the whole design. The
/// sampler works through live sessions on a budgeted round robin
/// (`ticker::SAMPLE_TAIL_BUDGET`), so a session's real sampling period is
/// `ceil(live / budget) × interval` — unbounded in the number of live
/// sessions. Any wall-clock window would therefore be crossed by a terminal
/// that changed at EVERY one of its own samples as soon as a host ran
/// enough sessions, turning "how busy is this host" into "this session is
/// idle". Counting the session's own observations makes the cadence cancel
/// out: the question is "how many times have I looked and seen nothing
/// new", which means the same thing at any population.
///
/// Three, for the reasons a shorter count is wrong rather than for a
/// timing: a screen can legitimately repeat for a sample or two while an
/// agent is working — between tool calls, on a spinner frame that renders
/// identically, on output that lands and is overwritten within one sample
/// gap — and a count of one would flip such a session to idle on every one
/// of those. Three consecutive silent looks is a pattern rather than a
/// coincidence. Nothing wants it much larger: at the production cadence
/// with a small fleet this is a handful of seconds, and an idle that takes
/// a minute to appear is not the signal the status column exists to give.
pub(crate) const QUIET_SAMPLES_BEFORE_IDLE: u64 = 3;

/// How much of a sampled terminal's screen is kept.
///
/// Enough for the bottom of a normal terminal — an 80x24 screen of dense
/// text is under 2 KiB — with headroom for a wide one, because the
/// readers have to see a whole approval prompt to recognize it. The cap
/// exists because this is held per session for as long as the session
/// lives, and a terminal rendering a 500-column wall of text should not be
/// able to grow the supervisor's resident memory through it.
pub(crate) const SAMPLE_TAIL_BYTES: usize = 4096;

/// What one screen is evidence for.
///
/// Deliberately smaller than the wire `SessionStatus`: a screen is
/// evidence about what a live agent is doing, never about whether its
/// process exists. Exits, launch errors, and interrupted sessions come
/// from the lifecycle record and the terminal host's liveness verdict in
/// `service::status`, which consults a reading only for a live terminal.
///
/// Public only so the drift tests can see it through [`read_screen_for_test`]: the module itself is crate-private,
/// and nothing outside the crate names this type in a shipped build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenState {
    /// The agent is producing output or showing that it is busy.
    Working,
    /// The agent shows a pending question or approval directed at the user.
    Waiting,
    /// The agent is alive and at rest.
    Idle,
    /// A recognized screen that says nothing about the agent's state (a
    /// menu or viewer the user opened). The sampler keeps the previous
    /// reading rather than storing this.
    Unknown,
}

/// One reader's conclusion about one sampled screen.
///
/// Public, with its fields, for the same reason as [`ScreenState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    /// What the screen says the agent is doing.
    pub state: ScreenState,
    /// Whether the conclusion rests on recognized screen content rather
    /// than on change counting alone.
    ///
    /// The sampler reads this three ways: a recognized screen is fresh
    /// evidence on its first sample (it ends the startup gap after a
    /// supervisor restart), a recognized working screen dates activity
    /// whether or not it changed, and an unanchored reading from a
    /// dedicated reader is the fallback that signals rule drift.
    pub anchored: bool,
}

impl Reading {
    /// A reading from recognized content.
    fn anchored(state: ScreenState) -> Self {
        Reading {
            state,
            anchored: true,
        }
    }
}

/// Before any screen has been read, a session reads as change counting
/// with no history does: working, unanchored — the conservative answer for
/// a terminal nobody has looked at yet.
impl Default for Reading {
    fn default() -> Self {
        generic_reading(SampleCounts::default())
    }
}

/// The change-counting history the sampler keeps for one session run,
/// after folding the sample being read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SampleCounts {
    /// How many successful captures this run has folded, including the
    /// current one.
    pub(crate) samples: u64,
    /// How many consecutive comparisons, ending with the current one,
    /// found the screen unchanged. A screen that differs as a resize's redraw
    /// is skipped, so a streak can stand although this screen is not the last
    /// one (`ActivitySample::note_size`).
    pub(crate) unchanged_streak: u64,
}

/// One sampled screen, as the reader sees it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Screen<'a> {
    /// The bottom of the visible grid, bounded to the sampler's retained
    /// tail size and trimmed of the blank rows a terminal is padded out with.
    pub(crate) text: &'a str,
    /// The terminal title the agent last set (OSC 0/2), or empty when the
    /// reader did not ask for it ([`ScreenReader::wants_title`]) or it
    /// could not be read.
    pub(crate) title: &'a str,
}

/// What a harness knows about reading its own agent's screen.
///
/// Every method has the generic behavior as its default, so a harness
/// with no dedicated reader is simply one that overrides nothing.
pub(crate) trait ScreenReader: Sync {
    /// A current workspace-trust question, never transcript text or a draft.
    fn trust_prompt(&self, _text: &str) -> bool {
        false
    }
    /// The legacy wire flag is Claude-only: older UIs use it without checking
    /// the session's harness and would otherwise show Claude's settings hint.
    fn claude_trust_prompt(&self, _text: &str) -> bool {
        false
    }
    /// Whether the sampler should fetch the terminal title for this reader.
    /// A separate read per sample, so only readers that use it ask.
    fn wants_title(&self) -> bool {
        false
    }

    /// Whether this reader recognizes its agent's screens at all. When it
    /// does, an unanchored reading is a fallback worth logging: the
    /// agent's UI no longer looks like what the rules were written for.
    ///
    /// Answering true also promises that the agent at work reads anchored
    /// `Working`. For an agent that reports only with a prompt, the wait for
    /// that report starts at such a reading (`capture::timed_from_seen_work`,
    /// R-JWRWJ), so a reader without it would silence the warning for good.
    fn has_screen_rules(&self) -> bool {
        false
    }

    /// Whether [`ScreenReader::trust_prompt`] recognizes any screen at all, so that a harness this reader serves can
    /// be expected to show a recognized workspace-trust question. Only the tests ask: the sampler calls
    /// `trust_prompt` on every screen whatever the answer, and a reader without trust rules answers false there by
    /// default. Keep it true exactly where `trust_prompt` is overridden. The captured trust screens hold it to that
    /// only for readers a launch harness reaches through its kind and that have a captured trust screen
    /// (`screen_fixtures`); Muse's harness is answered by its own rule set, so Muse's override goes unchecked, and so
    /// would a new reader's without a capture.
    #[cfg(any(test, feature = "test-seams"))]
    fn has_trust_prompt_rules(&self) -> bool {
        false
    }

    /// Classify one screen given the run's change-counting history.
    fn read(&self, counts: SampleCounts, screen: &Screen<'_>) -> Reading {
        let _ = screen;
        generic_reading(counts)
    }
}

/// The generic change-counting rule, which every reader falls back to.
///
/// Idle needs at least two samples (one comparison) and a quiet streak of
/// [`QUIET_SAMPLES_BEFORE_IDLE`]; everything else reads working, which is
/// the conservative answer while the evidence is thin — a terminal nobody has
/// compared yet, or one whose captures just recovered from a failure, is
/// not known to be at rest.
pub(crate) fn generic_reading(counts: SampleCounts) -> Reading {
    let idle = counts.samples >= 2 && counts.unchanged_streak >= QUIET_SAMPLES_BEFORE_IDLE;
    Reading {
        state: if idle {
            ScreenState::Idle
        } else {
            ScreenState::Working
        },
        anchored: false,
    }
}

/// The reader for one agent kind. Kinds without a dedicated reader get the
/// generic one, which is also what an explicitly non-integrated session
/// uses.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn reader_for(kind: AgentKind) -> &'static dyn ScreenReader {
    match kind {
        AgentKind::Claude => &ClaudeReader,
        AgentKind::Codex => &CodexReader,
        AgentKind::Muse => &MuseReader,
        AgentKind::Antigravity => &AntigravityReader,
        // No screen reader: a directly integrated agent's status comes from
        // its protocol, and the generic reader never sees a screen for it.
        AgentKind::ClaudeDirect
        | AgentKind::CodexDirect
        | AgentKind::AntigravityAcp
        | AgentKind::Goose
        | AgentKind::Pi
        | AgentKind::Omp
        // Two different programs share this kind, so the kind alone cannot pick
        // a reader: Grok Build gets its own in `reader_for_launch`.
        | AgentKind::Grok
        | AgentKind::Custom
        | AgentKind::Generic => &GenericReader,
    }
}

/// The reader for one session, which is what the sampler uses.
///
/// Usually that is its kind's reader ([`reader_for`]). Grok is why the stored
/// launch has a say: Grok Build 2.x and the retired Grok 1.x share
/// `AgentKind::Grok` but are different programs with different screens. The
/// rules were written against Grok Build, so only a session known to run it
/// gets them. Old Grok, and a Grok session whose stored launch does not say
/// which one it runs, stay on change counting.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn reader_for_launch(
    harness: Option<farhelm_proto::LaunchHarness>,
    kind: AgentKind,
) -> &'static dyn ScreenReader {
    use farhelm_proto::LaunchHarness;
    match harness {
        Some(LaunchHarness::GrokBuild) => &GrokBuildReader,
        Some(
            LaunchHarness::Claude
            | LaunchHarness::ClaudeDirect
            | LaunchHarness::Codex
            | LaunchHarness::CodexDirect
            | LaunchHarness::Goose
            | LaunchHarness::Grok
            | LaunchHarness::Antigravity
            | LaunchHarness::AntigravityAcp
            | LaunchHarness::Muse
            | LaunchHarness::Pi
            | LaunchHarness::Omp
            | LaunchHarness::Cursor
            | LaunchHarness::OpenCode
            | LaunchHarness::Bash
            | LaunchHarness::Zsh
            | LaunchHarness::Custom,
        )
        | None => reader_for(kind),
    }
}

/// The reader a new launch of `harness` gets, for tests that start from the
/// harness rather than from a stored session.
#[cfg(any(test, feature = "test-seams"))]
pub(crate) fn reader_for_harness(
    harness: farhelm_proto::LaunchHarness,
) -> &'static dyn ScreenReader {
    reader_for_launch(Some(harness), harness.agent_kind())
}

// ---------------------------------------------------------------------
// Test seams: the readers as the drift tests see them
// ---------------------------------------------------------------------

/// What the reader for a `harness` session concludes from a live screen, read the way the supervisor's ticker reads
/// it: the last [`SAMPLE_TAIL_BYTES`] of `raw_screen` after trailing whitespace is trimmed, and the title only when
/// the reader asks for one ([`ScreenReader::wants_title`]). For the live drift tests, which capture a real agent's whole screen and need
/// what the session listing cannot show them: whether the reading rests on recognized content (`anchored`), and the
/// [`ScreenState::Unknown`] a menu or viewer reads as, which the sampler drops instead of storing.
///
/// The counts are a run's first sample (no history, no comparison yet), so an unanchored answer is change counting's
/// conservative working reading. A test that cares about change counting reads the wire status instead.
#[cfg(any(test, feature = "test-seams"))]
pub fn read_screen_for_test(
    harness: farhelm_proto::LaunchHarness,
    raw_screen: &str,
    title: &str,
) -> Reading {
    read_as_ticker(reader_for_harness(harness), raw_screen, title)
}

/// [`read_screen_for_test`] for any reader, so the unit tests can show the title gating with a reader built to make it
/// visible: every real reader that ignores the title also does not ask for it.
#[cfg(any(test, feature = "test-seams"))]
fn read_as_ticker(reader: &dyn ScreenReader, raw_screen: &str, title: &str) -> Reading {
    let text = farhelm_terminal_emulator::trim_screen_tail(raw_screen, SAMPLE_TAIL_BYTES);
    let title = if reader.wants_title() { title } else { "" };
    let first_sample = SampleCounts {
        samples: 1,
        unchanged_streak: 0,
    };
    reader.read(first_sample, &Screen { text, title })
}

/// Whether a `harness` session's reader recognizes its agent's screens ([`ScreenReader::has_screen_rules`]): the
/// harnesses whose live screens the drift tests expect to read anchored as working and idle.
#[cfg(any(test, feature = "test-seams"))]
pub fn has_screen_rules_for_test(harness: farhelm_proto::LaunchHarness) -> bool {
    reader_for_harness(harness).has_screen_rules()
}

/// Whether the sampler can recognize a workspace-trust question on a session launched with `harness`: the harnesses
/// whose untrusted launches the drift tests expect to raise the session's trust flag.
///
/// Mirrors [`workspace_trust_prompt`]'s dispatch rather than asking the kind's reader alone, since that dispatch is
/// what the sampler runs: Muse has its own rule, plain shells, custom commands and directly integrated agents never
/// carry the hint (a directly integrated agent has no screen; its questions arrive as protocol events), and every other
/// harness goes through the reader its sessions get ([`reader_for_launch`]).
#[cfg(any(test, feature = "test-seams"))]
#[warn(clippy::wildcard_enum_match_arm)]
pub fn recognizes_trust_prompt_for_test(harness: farhelm_proto::LaunchHarness) -> bool {
    use farhelm_proto::LaunchHarness;
    match harness {
        LaunchHarness::Muse => true,
        LaunchHarness::Claude
        | LaunchHarness::Codex
        | LaunchHarness::Goose
        | LaunchHarness::Grok
        | LaunchHarness::GrokBuild
        | LaunchHarness::Antigravity
        | LaunchHarness::Pi
        | LaunchHarness::Omp
        | LaunchHarness::Cursor
        | LaunchHarness::OpenCode => reader_for_harness(harness).has_trust_prompt_rules(),
        LaunchHarness::Bash
        | LaunchHarness::Zsh
        | LaunchHarness::Custom
        | LaunchHarness::ClaudeDirect
        | LaunchHarness::CodexDirect
        | LaunchHarness::AntigravityAcp => false,
    }
}

/// The screen's non-blank lines, top to bottom, with trailing blanks
/// trimmed. Blank rows carry no anchor and would only make "the last few
/// lines" depend on how tall the terminal is.
fn content_lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim_end)
        .filter(|line| !line.trim().is_empty())
        .collect()
}

/// The last `count` entries of `lines` (all of them when there are fewer).
fn last_lines<'a>(lines: &'a [&'a str], count: usize) -> &'a [&'a str] {
    &lines[lines.len().saturating_sub(count)..]
}

/// Whether any of `lines` contains `needle`, ignoring ASCII case. Vendors
/// capitalize their key hints inconsistently ("Esc to cancel" in Claude
/// Code, "esc to cancel" in Codex), and the wording is the anchor, not the
/// case.
fn any_contains(lines: &[&str], needle: &str) -> bool {
    lines
        .iter()
        .any(|line| line.to_ascii_lowercase().contains(needle))
}

// ---------------------------------------------------------------------
// Change counting alone
// ---------------------------------------------------------------------

/// Change counting alone: every session without a dedicated reader.
struct GenericReader;

impl ScreenReader for GenericReader {}

/// Antigravity has a distinct startup trust menu (captured on 1.5.13, and
/// seen live on 1.5.27 with its model and effort on a row of their own).
/// Only that menu supplies a Waiting reading. Other screens still use change
/// counting, without treating a lack of anchors as screen-reader drift.
struct AntigravityReader;

impl ScreenReader for AntigravityReader {
    #[cfg(any(test, feature = "test-seams"))]
    fn has_trust_prompt_rules(&self) -> bool {
        true
    }

    fn trust_prompt(&self, text: &str) -> bool {
        // The terminal wraps both paths and prose at narrow widths. The complete
        // question, selected answer and final key hints must still form one menu
        // at the bottom of the screen.
        const FOOTER: &str = "↑/↓ Navigate · enter Confirm";
        // Antigravity 1.5.27 can draw the model and effort on a row of their
        // own below the footer. That row is set aside first, and what is left
        // must then end in the footer like any other screen. The row above it
        // has to end the way the footer does, because the footer itself has
        // the status row's `<a> · <b>` shape and must not be set aside.
        let text = text.trim_end();
        let text = text
            .rsplit_once('\n')
            .filter(|(above, last)| {
                is_antigravity_status_row(last) && above.trim_end().ends_with("enter Confirm")
            })
            .map_or(text, |(above, _)| above.trim_end());
        // The footer can also share its physical row with the model and
        // effort. Any other row below it is output, and means the menu is no
        // longer the current view.
        let body = text.rsplit_once('\n').and_then(|(body, last)| {
            let status = last.trim_start().strip_prefix(FOOTER)?;
            (status.is_empty() || status.starts_with(char::is_whitespace)).then_some(body)
        });
        let words = body
            .unwrap_or(text)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let Some(menu) = body
            .map(|_| words.as_str())
            .or_else(|| words.strip_suffix(FOOTER).map(str::trim_end))
        else {
            return false;
        };
        let Some(explanation) = menu
            .strip_suffix(" > Yes, I trust this folder No, exit")
            .or_else(|| menu.strip_suffix(" Yes, I trust this folder > No, exit"))
        else {
            return false;
        };
        let Some(workspace) = explanation.strip_suffix(
            " Do you trust the contents of this project? Antigravity CLI requires permission to read, edit, and execute files here.",
        ) else {
            return false;
        };
        workspace
            .rsplit_once("Accessing workspace: ")
            .is_some_and(|(_, path)| !path.is_empty())
    }

    fn read(&self, counts: SampleCounts, screen: &Screen<'_>) -> Reading {
        if self.trust_prompt(screen.text) {
            Reading::anchored(ScreenState::Waiting)
        } else {
            generic_reading(counts)
        }
    }
}

/// Whether `line` is Antigravity's model and effort drawn on a row of its own
/// below the trust menu's footer, as Antigravity 1.5.27 sometimes draws it
/// (`Gemini 4 Hydrogen · low`, pushed to the right edge).
///
/// The shape, not the model names, because the catalog changes: one
/// `<model> · <effort>` pair and nothing else, indented. The indent is what
/// was observed (the row is right-aligned), and it keeps a line of output at
/// column zero, such as an agent reply, from passing for the status row and
/// reviving a menu that is no longer current.
///
/// Accepted gap: any indented row of that shape that is the last row below a
/// menu that is otherwise intact, with nothing but blank rows between them,
/// reads as the status row, so the menu still counts as current. Nothing like
/// it has been seen. The cost would be a session listed as waiting on a trust
/// question for as long as that row is the last one.
fn is_antigravity_status_row(line: &str) -> bool {
    if !line.starts_with(char::is_whitespace) {
        return false;
    }
    let Some((model, effort)) = line.trim().split_once(" · ") else {
        return false;
    };
    !model.trim().is_empty() && !effort.trim().is_empty() && !effort.contains(" · ")
}

// ---------------------------------------------------------------------
// Muse Code (observed on 1.4.14 and 1.5.1)
// ---------------------------------------------------------------------

/// Read work, rest and pending questions from Muse's captured controls,
/// leaving the previous status in place while the model picker is open.
///
/// The ruled composer anchors work and rest. A question sits above it and
/// a shell approval replaces it, both with a spinner still in the title.
/// Only the startup menu also supplies the workspace-trust hint.
struct MuseReader;

impl ScreenReader for MuseReader {
    fn trust_prompt(&self, text: &str) -> bool {
        muse_trust_prompt(text)
    }

    #[cfg(any(test, feature = "test-seams"))]
    fn has_trust_prompt_rules(&self) -> bool {
        true
    }

    fn has_screen_rules(&self) -> bool {
        true
    }

    fn read(&self, counts: SampleCounts, screen: &Screen<'_>) -> Reading {
        if self.trust_prompt(screen.text) {
            return Reading::anchored(ScreenState::Waiting);
        }
        let lines = content_lines(screen.text);
        if muse_model_picker(&lines) {
            return Reading::anchored(ScreenState::Unknown);
        }
        let Some(top_rule) = muse_composer_top(&lines) else {
            if muse_shell_approval(&lines) {
                return Reading::anchored(ScreenState::Waiting);
            }
            return generic_reading(counts);
        };
        if muse_question(&lines[..top_rule]) {
            return Reading::anchored(ScreenState::Waiting);
        }
        if top_rule > 0 && is_muse_working_line(lines[top_rule - 1]) {
            return Reading::anchored(ScreenState::Working);
        }
        Reading::anchored(ScreenState::Idle)
    }
}

/// The model picker replaces the status footer below the composer. Its
/// confirm key belongs to a user-opened menu, so it supplies no status.
fn muse_model_picker(lines: &[&str]) -> bool {
    let [body @ .., controls] = lines else {
        return false;
    };
    controls.trim() == "↑↓ move · enter confirm · esc go back"
        && body
            .windows(2)
            .any(|pair| is_muse_rule(pair[0]) && pair[1].trim() == "Choose model")
}

/// A shell approval replaces the composer itself. The caller rules out
/// the composer first because a draft can quote even the entire menu.
/// This can miss a real approval when an earlier submitted prompt follows
/// a horizontal rule and looks like the start of a draft.
fn muse_shell_approval(lines: &[&str]) -> bool {
    let [
        body @ ..,
        "Change approval defaults in /permissions",
        bottom,
        footer,
    ] = lines
    else {
        return false;
    };
    if !is_muse_rule(bottom) || !footer.contains(" · ") {
        return false;
    }
    let Some(top) = body.iter().rposition(|line| is_muse_rule(line)) else {
        return false;
    };
    let menu = &body[top + 1..];
    menu.first() == Some(&"Would you like to run the following command?")
        && menu
            .iter()
            .any(|line| line.ends_with(". Allow this stage once (y)"))
        && menu
            .last()
            .is_some_and(|line| line.ends_with(". Abort the entire command (esc)"))
}

/// The question tool keeps running while it waits. Require its timer and
/// the form's last choice and controls just above the composer. A reply
/// ending in an exact copy of that whole form is indistinguishable here.
fn muse_question(above_composer: &[&str]) -> bool {
    let Some(header) = above_composer.iter().rposition(|line| {
        is_muse_rule(line) || line.starts_with(['❯', '◆']) || line.contains(" Request user input ")
    }) else {
        return false;
    };
    let Some((_, timer)) = above_composer[header]
        .split_once(' ')
        .and_then(|(_, line)| line.strip_prefix("Request user input "))
        .and_then(|tool| tool.rsplit_once(" — running ("))
    else {
        return false;
    };
    if !timer.starts_with(|c: char| c.is_ascii_digit()) || !timer.ends_with(')') {
        return false;
    }

    // Word wrapping can split both the last choice and the key hints.
    // Keep the full wording so a fragment alone can't trigger an alert.
    let form = above_composer[header + 1..]
        .iter()
        .flat_map(|line| line.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ");
    form.split_once("⟩ ")
        .is_some_and(|(_, choice)| choice.starts_with(|c: char| c.is_ascii_digit()))
        && form.contains("1. ")
        && form.ends_with(
            ". Tell Muse what to do instead Type a direct instruction instead of answering. \
             Enter to select · ↑/↓ to move · Tab for an optional note · Esc to interrupt",
        )
}

/// Both the composer and the command approval occupy a ruled box.
fn is_muse_rule(line: &str) -> bool {
    !line.is_empty() && line.chars().all(|c| c == '─')
}

/// Locate Muse's current composer, excluding submitted prompts in the transcript.
///
/// The composer opens with a horizontal rule and a `❯` row, and closes with
/// another rule immediately before its model/workspace footer. Draft text may
/// wrap between the prompt and closing rule. Neither the provider name, working
/// directory nor optional permission label is fixed.
fn muse_composer_top(lines: &[&str]) -> Option<usize> {
    let [.., bottom_rule, footer] = lines else {
        return None;
    };
    if !is_muse_rule(bottom_rule) || !footer.contains(" · ") {
        return None;
    }
    (1..lines.len() - 2)
        .rev()
        .find(|&index| lines[index].starts_with('❯') && is_muse_rule(lines[index - 1]))
        .map(|index| index - 1)
}

/// Match the observed turn instruction without depending on an animated glyph.
///
/// Placement above the composer is checked by the caller, so matching text in an
/// unsent draft cannot become working evidence. Other verbs and timer formats
/// have no captured evidence and are not inferred.
fn is_muse_working_line(line: &str) -> bool {
    let mut chars = line.trim().chars();
    let Some(glyph) = chars.next() else {
        return false;
    };
    if glyph.is_alphanumeric() || glyph.is_whitespace() || chars.next() != Some(' ') {
        return false;
    }
    let rest = chars.as_str();
    let Some(timer) = rest
        .strip_prefix("Working (")
        .or_else(|| rest.strip_prefix("Thinking ("))
        .or_else(|| rest.strip_prefix("Calling tools ("))
    else {
        return false;
    };
    timer.starts_with(|c: char| c.is_ascii_digit()) && timer.ends_with(" · esc to interrupt)")
}

// ---------------------------------------------------------------------
// Claude Code (observed on 2.1.285, 2.1.296 and 2.1.319; the model
// picker's footer also on 2.1.341)
// ---------------------------------------------------------------------

/// Claude Code's reader.
///
/// Claude draws its input box as a `❯` line directly below a horizontal
/// rule and above a closing rule, with a user-configurable status area
/// below it. A spinner line (`✶ Imagining… (2s · thinking)`, the glyph and
/// verb rotating) stays near the box during a turn, tool runs included.
/// Multi-word spinners such as `✻ Compacting conversation… (1m 3s)` count too.
/// Every dialog that needs the user — permission prompts, question forms,
/// the folder-trust prompt — replaces the box and ends in a key-hint footer
/// containing "Esc to cancel".
///
/// Claude can leave `✻ Waiting for 5 background agents to finish` in the
/// transcript after the turn ends. Only a wait right at the prompt counts.
/// A notice below a live wait, as Claude puts below a timed spinner, would
/// hide that wait (R-SGKRV's accepted gap). A footer hint or a list of background
/// tasks alone can appear while Claude waits for the user's next message.
/// Claude keeps the title at `✳ <topic>` through a whole turn, so it says
/// nothing about work.
struct ClaudeReader;

/// How far from the bottom a Claude dialog's key-hint footer may sit.
/// Dialogs put it on the last line; the slack covers a wrapped footer,
/// whose phrases [`claude_footer`] reads across the break.
const CLAUDE_FOOTER_LINES: usize = 2;

/// How far from the bottom the `/model` picker's own key hint may sit. Its
/// footer is the longest and takes three rows in the narrowest panes. Read
/// over two, it would lose the hint that names the picker while keeping the
/// "esc to cancel" of a question, and an open picker would read as one.
const CLAUDE_PICKER_FOOTER_LINES: usize = 3;

/// The last `rows` rows as one lowercased line with single spaces, for
/// matching a dialog's or viewer's key hints.
///
/// The screen text keeps one line per terminal row, so in a narrow pane a
/// break can fall inside a hint ("Esc to" / "cancel"). Matched row by row,
/// neither half would be recognized, and an unanswered question would read
/// idle after a few quiet samples.
fn claude_footer(lines: &[&str], rows: usize) -> String {
    last_lines(lines, rows)
        .iter()
        .flat_map(|line| line.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

/// How far above the input box's top rule a timed spinner may sit.
/// Claude puts notices (a connector warning, a tip, and, where Claude
/// believes it runs in tmux, a hint about scrolling in tmux) between the
/// two; six covers every observed arrangement. Blank lines are omitted,
/// so an idle screen can also put the end of its transcript in this window.
const CLAUDE_SPINNER_LINES_ABOVE_BOX: usize = 6;

impl ScreenReader for ClaudeReader {
    fn claude_trust_prompt(&self, text: &str) -> bool {
        self.trust_prompt(text)
    }

    #[cfg(any(test, feature = "test-seams"))]
    fn has_trust_prompt_rules(&self) -> bool {
        true
    }

    fn trust_prompt(&self, text: &str) -> bool {
        let lines = content_lines(text);
        // The screen text keeps physical wraps. The same dialog must be
        // recognized when its question or choices span several terminal rows.
        let joined = lines
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_lowercase();
        let footer = claude_footer(&lines, CLAUDE_FOOTER_LINES);
        claude_input_box_rule(&lines).is_none()
            && footer.contains("enter to confirm")
            && footer.contains("esc to cancel")
            && joined.contains("is this a project you created or one you trust?")
            && joined.contains("yes, i trust this folder")
            && joined.contains("no, exit")
    }

    fn has_screen_rules(&self) -> bool {
        true
    }

    fn read(&self, counts: SampleCounts, screen: &Screen<'_>) -> Reading {
        let lines = content_lines(screen.text);
        let Some(box_rule) = claude_input_box_rule(&lines) else {
            // Every dialog and viewer replaces the input box, so footers are
            // only looked for when the box is gone; with the box drawn, the
            // same words could be the user's own unsent draft.
            let footer = claude_footer(&lines, CLAUDE_FOOTER_LINES);
            // Menus and viewers the user opened. Checked before the dialog
            // footer because the model picker ends in "Esc to cancel" too.
            if footer.contains("showing detailed transcript")
                || claude_model_picker(&claude_footer(&lines, CLAUDE_PICKER_FOOTER_LINES))
            {
                return Reading::anchored(ScreenState::Unknown);
            }
            if footer.contains("esc to cancel") {
                return Reading::anchored(ScreenState::Waiting);
            }
            return generic_reading(counts);
        };
        let above_box = &lines[box_rule.saturating_sub(CLAUDE_SPINNER_LINES_ABOVE_BOX)..box_rule];
        if above_box
            .iter()
            .rev()
            .enumerate()
            .any(|(rows_below, line)| is_claude_working_line(line, rows_below))
        {
            return Reading::anchored(ScreenState::Working);
        }
        Reading::anchored(ScreenState::Idle)
    }
}

/// Whether Claude's dialog footer is the `/model` picker's, which asks the
/// user nothing.
///
/// Two spellings. Through 2.1.319 the footer read "Enter to set as default ·
/// s to use this session only · Esc to cancel". By 2.1.341 it reads "↑/↓ to
/// navigate · s to use this session only · enter to save · esc to cancel".
/// Both carry the picker-only "s to use this session only", which is what
/// the new spelling is recognized by; "enter to save" is not used, because
/// it is the kind of hint another dialog could show, and an unrecognized
/// dialog ending in "esc to cancel" should keep reading Waiting.
///
/// `footer` is [`claude_footer`]'s line over [`CLAUDE_PICKER_FOOTER_LINES`].
/// In it the rows above can run into the footer, which is harmless here: both
/// phrases start at a key hint, and neither can be made up by the join alone
/// unless a row ends in the hint's first words.
fn claude_model_picker(footer: &str) -> bool {
    footer.contains("enter to set as default") || footer.contains("s to use this session only")
}

/// The index of the horizontal rule that opens Claude's input box: the
/// last `❯` line with a rule directly above it and another rule somewhere
/// below it, the box's closing rule.
///
/// The last one, because Claude echoes submitted prompts into the
/// transcript with the same `❯` prefix; only the box has a rule directly
/// above it. Menus draw `❯` at their selected option, and that can sit
/// under a rule too: the captured question dialog separates its last
/// option (`Chat about this`) from the others with one, so highlighting
/// that option puts `❯ 4. …` right under it. Every captured input box has a
/// closing rule below its `❯` row and that dialog has none below its last
/// option, so the box's whole shape is required rather than just its top.
/// A dialog not yet captured that draws a rule below such an option would
/// still pass for a box.
///
/// Somewhere below rather than directly below, because a draft longer than
/// one row puts its wrapped rows between the `❯` row and the closing rule.
fn claude_input_box_rule(lines: &[&str]) -> Option<usize> {
    (1..lines.len())
        .rev()
        .find(|&index| {
            lines[index].starts_with('❯')
                && lines[index - 1].starts_with('─')
                && lines[index + 1..].iter().any(|line| line.starts_with('─'))
        })
        .map(|index| index - 1)
}

/// Whether this row in the spinner window shows Claude is still working.
/// `rows_below` counts nonblank rows between it and the box's top rule.
/// A timed spinner can have notices below it. A wait counts only at zero,
/// since a short reply can leave an old wait inside the spinner window.
///
/// The shape rather than a glyph list, because the glyphs rotate and have
/// changed between versions. The finished-turn line (`✻ Cogitated for 26s`)
/// carries no ellipsis, and the background announcement must end exactly at
/// `to finish`.
/// Spinner verbs may contain several words. The parenthesis must start with
/// an ASCII digit, optionally after the exact `running Stop hook · ` prefix
/// observed in Claude Code 2.1.310. Other hook names and timer forms are not
/// inferred. The ellipsis and timer exclude ordinary finished-turn prose, but
/// reply text with that same shape can still read as working in the
/// input-box window.
/// That false-positive risk is accepted to cover multi-word spinners.
fn is_claude_working_line(line: &str, rows_below: usize) -> bool {
    let mut chars = line.trim().chars();
    let Some(glyph) = chars.next() else {
        return false;
    };
    if glyph.is_alphanumeric() || glyph.is_whitespace() || chars.next() != Some(' ') {
        return false;
    }
    let rest = chars.as_str();
    if let Some(background) = rest.strip_prefix("Waiting for ") {
        if rows_below != 0 {
            return false;
        }
        let Some(background) = background.strip_suffix(" to finish") else {
            return false;
        };
        let mut words = background.split_ascii_whitespace();
        let Some(count) = words.next() else {
            return false;
        };
        return count.chars().all(|c| c.is_ascii_digit())
            && words.next() == Some("background")
            && words.next().is_some()
            && words.next().is_none();
    }
    let Some((verb, after)) = rest.split_once("… (") else {
        return false;
    };
    let timer = after.strip_prefix("running Stop hook · ").unwrap_or(after);
    !verb.trim().is_empty() && timer.starts_with(|c: char| c.is_ascii_digit())
}

// ---------------------------------------------------------------------
// Codex (observed on 0.159.0 and 0.166.0; the trust menu's footer also on
// 0.175.0)
// ---------------------------------------------------------------------

/// Codex's reader.
///
/// Codex's composer is the last `›` line on screen, with only indented
/// rows below it: wrapped draft lines and one or two footer rows (a
/// configurable status line, key hints). While a turn runs,
/// Codex animates a Braille spinner at the start of the terminal title for the
/// whole turn; the on-screen `Working (…)` widget appears during tool runs
/// but not while prose streams, so the title is the primary working
/// signal and the widget a second one for a host where the title could not
/// be read. When Codex needs the user it says so in the title
/// (`[ ! ] Action Required`, alternating with `[ . ]`) and on screen:
/// approvals end in "esc to cancel", its question form in "enter to
/// submit answer" or "enter to submit all", the folder-trust prompt in
/// "enter continue", and a question queued during a turn shows as
/// `? N question(s)` with a "to answer" hint.
///
/// The footer's rate-limit counters and the recap block Codex appends
/// after a stretch without focus sit above or below an unchanged composer,
/// so they read idle like the rest of an idle screen.
struct CodexReader;

/// How far from the bottom a Codex dialog's key-hint footer may sit. Dialogs
/// put it on the last line; the slack covers a wrapped footer. An idle
/// screen's last two lines are its own footer rows, never the composer, so
/// a draft cannot be mistaken for a dialog footer.
const CODEX_FOOTER_LINES: usize = 2;

/// How far above the input prompt a queued question's two rows may sit.
/// Draft continuation rows below that prompt never spend this search budget.
const CODEX_QUEUED_QUESTION_LINES: usize = 8;

/// The title prefixes Codex alternates between while it needs the user.
/// Only the prefix counts: the rest of the title is the conversation topic,
/// which may contain the same words.
const CODEX_ACTION_REQUIRED_TITLES: [&str; 2] = ["[ ! ] Action Required", "[ . ] Action Required"];

impl ScreenReader for CodexReader {
    fn trust_prompt(&self, text: &str) -> bool {
        let lines = content_lines(text);
        let joined = lines
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        codex_dialog_may_be_open(&lines, text)
            && joined.contains("Folder access")
            && joined.contains("Trust this folder?")
            && joined.contains("1. Trust and continue")
            // Each exit choice belongs to its own footer. The footer must
            // end the screen: transcript output after it retires the hint.
            // Codex 0.175.0 added "^c quit" to the Back menu's footer. The
            // Quit menu was only ever reported with its old footer, so that
            // stays the only one it pairs with.
            && [
                ("2. Back to Agent Command Center", "enter continue · esc back"),
                ("2. Back to Agent Command Center", "enter continue · esc back · ^c quit"),
                ("2. Quit", "enter continue · esc quit"),
            ]
            .iter()
            .any(|(choice, footer)| joined.contains(choice) && joined.ends_with(footer))
    }

    fn wants_title(&self) -> bool {
        true
    }

    fn has_screen_rules(&self) -> bool {
        true
    }

    #[cfg(any(test, feature = "test-seams"))]
    fn has_trust_prompt_rules(&self) -> bool {
        true
    }

    fn read(&self, counts: SampleCounts, screen: &Screen<'_>) -> Reading {
        let lines = content_lines(screen.text);
        // Codex draws its dialogs as numbered menus in place of the composer
        // (`› 1. Yes, proceed`). With a plain draft in the composer instead,
        // no dialog is open, and footer words in its last rows are the
        // user's own text.
        let footer: Vec<&str> = if codex_dialog_may_be_open(&lines, screen.text) {
            last_lines(&lines, CODEX_FOOTER_LINES)
                .iter()
                .copied()
                .filter(|line| !line.starts_with('›'))
                .collect()
        } else {
            Vec::new()
        };
        if screen.text.contains("Select Model and Effort") && any_contains(&footer, "esc back") {
            return Reading::anchored(ScreenState::Unknown);
        }
        if CODEX_ACTION_REQUIRED_TITLES
            .iter()
            .any(|prefix| screen.title.starts_with(prefix))
            || any_contains(&footer, "esc to cancel")
            || any_contains(&footer, "enter to submit answer")
            || any_contains(&footer, "enter to submit all")
            || any_contains(&footer, "enter continue")
            || codex_queued_question(&lines)
        {
            return Reading::anchored(ScreenState::Waiting);
        }
        if screen
            .title
            .starts_with(|c: char| ('\u{2800}'..='\u{28ff}').contains(&c))
            || codex_working(screen.text)
        {
            return Reading::anchored(ScreenState::Working);
        }
        if codex_has_composer(&lines) {
            return Reading::anchored(ScreenState::Idle);
        }
        generic_reading(counts)
    }
}

/// Whether Codex output above its last input prompt has a queued question.
/// A `? N question(s)` row followed by its "to answer" hint needs the user;
/// the same text inside an unsent draft is only input and cannot prove waiting.
fn codex_queued_question(lines: &[&str]) -> bool {
    // Everything from the last input prompt onward belongs to the unsent
    // draft or its footer. Question-shaped pasted text is not agent output.
    let above_prompt = lines
        .iter()
        .rposition(|line| line.starts_with('›'))
        .map_or(lines, |prompt| &lines[..prompt]);
    last_lines(above_prompt, CODEX_QUEUED_QUESTION_LINES)
        .windows(2)
        .any(|pair| {
            let row = pair[0].trim_start();
            row.starts_with("? ") && row.contains(" question") && pair[1].contains("to answer")
        })
}

/// Whether a Codex dialog may be on screen.
///
/// Codex draws its dialogs as menus in place of the composer: the selected
/// option marked `› 1. …` with another numbered option below it
/// (`  2. …`) or, when the highlight sits on the last option, in the same
/// block of rows above it. A `›` row that is not such a menu is the composer holding a
/// draft, which Codex never shows beside a dialog, and so is a screen whose
/// last rows carry the idle composer's own `? for shortcuts` hint. With no
/// `›` row at all, a dialog may be open.
///
/// The block above is read in the raw grid (`raw`), not in `lines`, which
/// drops blank rows, and it ends at the first blank row: the composer always
/// has a blank padding row over it, so for a numbered draft the block is
/// empty, while a menu's options sit together in one block even when an
/// option wraps onto a continuation row. Looking past that blank row would
/// let a numbered list at the end of the transcript turn a draft into a
/// menu.
fn codex_dialog_may_be_open(lines: &[&str], raw: &str) -> bool {
    if last_lines(lines, CODEX_FOOTER_LINES)
        .iter()
        .any(|line| line.contains("for shortcuts"))
    {
        return false;
    }
    let Some(prompt) = lines.iter().rposition(|line| line.starts_with('›')) else {
        return true;
    };
    let is_option = |text: &str| {
        let digits = text.chars().take_while(char::is_ascii_digit).count();
        digits > 0 && text.chars().nth(digits) == Some('.')
    };
    let selected = lines[prompt]
        .strip_prefix('›')
        .unwrap_or(lines[prompt])
        .trim_start();
    let option_below = lines[prompt + 1..]
        .iter()
        .any(|line| is_option(line.trim_start()));
    let option_above = raw
        .lines()
        .rev()
        .skip_while(|line| !line.starts_with('›'))
        .skip(1)
        .take_while(|line| !line.trim().is_empty())
        .any(|line| is_option(line.trim_start()));
    is_option(selected) && (option_below || option_above)
}

/// Whether a Codex screen ends in its composer: the last `›` line, with
/// nothing below it but indented rows (wrapped draft lines, the footer
/// rows) and sparkle padding.
///
/// Layout rather than content, because the composer holds whatever the user
/// typed, a numbered list or a long wrapped paragraph included. The
/// transcript echoes submitted prompts with the same `›`, but an echo is
/// always followed by the agent's reply at column zero (`• …`), which is
/// what rules it out. The working check's `codex_composer_top` locates the
/// same composer more strictly, because it also needs the padding above the
/// prompt; see its docs for how the two differ. Codex menus mark their selected option with `›` as
/// well; the dialogs among them are recognized by their footers before this
/// is asked.
fn codex_has_composer(lines: &[&str]) -> bool {
    let Some(prompt) = lines.iter().rposition(|line| line.starts_with('›')) else {
        return false;
    };
    lines[prompt + 1..]
        .iter()
        .all(|line| line.starts_with(char::is_whitespace) || is_codex_composer_padding(line))
}

// ---------------------------------------------------------------------
// Grok Build (observed on 2.0.31)
// ---------------------------------------------------------------------

/// Grok Build's reader.
///
/// Grok asks in three shapes, and each one takes over the bottom of the
/// screen:
///
/// - A tool approval or a question is a card, a block of rows that start with
///   a heavy bar (`┃`), drawn where the composer normally is with only the
///   key-hint footer below it. It stays there when the user moves the keyboard
///   to the transcript, so which keys the footer names says nothing about it.
/// - A plan waiting for approval fills the pane, and the composer under it says
///   `plan approval` in its bottom border.
/// - The folder-trust question is a startup screen with neither composer nor
///   card.
///
/// At every other time the composer is the last thing above the footer. That
/// is what keeps a quoted card from reading as a question: Grok draws the
/// transcript above the composer, never below it, and a draft stays inside the
/// composer's box.
///
/// The title leads with a Braille spinner while a turn runs. It does so while a
/// question is open too, which is why the cards are checked first. Grok also
/// puts `⚠ Action required - ` in front of it for an approval (not for a
/// question), but that is deliberately not waiting evidence: in a terminal
/// without focus Grok blinks those words on and off about twice a second, and
/// the other half of the blink looks exactly like work. A session read from
/// them would flip between waiting and running, and each flip would count as a
/// new question. They only stop a screen with no recognized card from reading
/// idle.
///
/// The user can reorder or empty Grok's title, so the status row above the
/// composer (`⠙ Waiting for response… 0.3s … [stop]`) is a second working sign.
///
/// Accepted gaps: Grok's minimal mode, a form an MCP server asks for and the
/// panel for cancelling a turn were never captured. They read as whatever is
/// at the bottom of the screen, or by change counting when that is nothing
/// known.
struct GrokBuildReader;

/// The label a plan waiting for approval puts at the end of the composer's
/// bottom border. The same border names the model and the permission mode.
const GROK_PLAN_APPROVAL_BORDER: &str = " · plan approval ─╯";

/// How far a card's bar may sit from the left edge of the conversation pane.
/// Grok 2.0.31 draws it 2 columns in and the transcript's text 5 columns in, so
/// a card copied into a reply does not qualify.
const GROK_CARD_INDENT: usize = 2;

/// The indent of the rows Grok keeps directly above the composer: a turn's
/// status row and the list of background tasks. Transcript text starts further
/// in, so a reply that repeats such a row does not count as one.
const GROK_STATUS_INDENT: usize = 3;

impl ScreenReader for GrokBuildReader {
    /// The folder-trust question, which Grok 2.0.31 shows before its composer
    /// when it starts in a folder it does not know and hooks are in play.
    ///
    /// It names the folder, warns, offers two choices and ends the screen with
    /// the product's version. Every part is required, in that order, with
    /// nothing below, so a reply about the prompt cannot pass and the question
    /// is over as soon as anything else is drawn. In a narrow terminal Grok
    /// clips the sentences at the right edge instead of wrapping them, so a row
    /// may hold only the start of one. Which choice is selected shows in color
    /// alone and does not matter here.
    fn trust_prompt(&self, text: &str) -> bool {
        const QUESTION: &str = "Do you trust the contents of this directory?";
        const QUESTION_STEM: &str = "Do you trust the contents";
        let lines = content_lines(text);
        let [above @ .., yes, no, version] = lines.as_slice() else {
            return false;
        };
        let is_choice = |line: &str, words: [&str; 3]| line.split_whitespace().eq(words);
        let Some(question) = above.iter().rposition(|line| {
            let line = line.trim();
            line.starts_with(QUESTION_STEM) && QUESTION.starts_with(line)
        }) else {
            return false;
        };
        is_choice(yes, ["Yes,", "proceed", "y"])
            && is_choice(no, ["No,", "quit", "n"])
            && version
                .trim_start()
                .strip_prefix("Grok Build")
                .is_some_and(|rest| rest.trim_start().starts_with(|c: char| c.is_ascii_digit()))
            && above[question + 1..].iter().any(|line| {
                line.trim_start()
                    .starts_with("Grok Build may run or modify")
            })
    }

    fn wants_title(&self) -> bool {
        true
    }

    fn has_screen_rules(&self) -> bool {
        true
    }

    #[cfg(any(test, feature = "test-seams"))]
    fn has_trust_prompt_rules(&self) -> bool {
        true
    }

    fn read(&self, counts: SampleCounts, screen: &Screen<'_>) -> Reading {
        if self.trust_prompt(screen.text) {
            return Reading::anchored(ScreenState::Waiting);
        }
        let lines = grok_conversation_pane(screen.text);
        let asks_for_plan = grok_composer_border(&lines)
            .is_some_and(|border| border.ends_with(GROK_PLAN_APPROVAL_BORDER));
        if asks_for_plan || grok_card_waits(&lines, screen.title) {
            return Reading::anchored(ScreenState::Waiting);
        }
        if screen.title.starts_with("⚠ Action required") {
            // Grok says it needs the user, on a screen these rules don't know.
            return generic_reading(counts);
        }
        if screen
            .title
            .starts_with(|c: char| ('\u{2800}'..='\u{28ff}').contains(&c))
        {
            return Reading::anchored(ScreenState::Working);
        }
        let Some(above) = grok_above_composer(&lines) else {
            return generic_reading(counts);
        };
        let turn_runs = above.last().is_some_and(|line| is_grok_status_row(line));
        if turn_runs || grok_background_task_runs(above) {
            return Reading::anchored(ScreenState::Working);
        }
        Reading::anchored(ScreenState::Idle)
    }
}

/// The conversation pane's non-blank rows, without Grok's session sidebar.
///
/// From about 140 columns Grok puts a list of sessions beside the
/// conversation, so every row of the screen starts with a sidebar column and a
/// `│`. Nothing below could find a card or a composer through that. The sidebar
/// is recognized by its bar being on every single row, blank ones included:
/// without it, the blank rows, the composer's borders and the footer leave rows
/// with no bar at all. The first row is not asked, since the sampler's tail can
/// start in the middle of it.
///
/// A session's name can hold a bar of its own, so a row's first bar need not be
/// the divider. Most sidebar rows hold no name though, so the column where most
/// rows have their first bar is the divider. Each row is cut at its bar nearest
/// to that column. Nearest rather than equal, because [`bars`] can count a name
/// with emoji in it wider than the terminal draws it. That miscount is also why
/// the rightmost first bar would be the wrong choice.
fn grok_conversation_pane(text: &str) -> Vec<&str> {
    let first_bars: Option<Vec<usize>> = text
        .lines()
        .skip(1)
        .map(|line| bars(line).next().map(|(column, _)| column))
        .collect();
    let divider = first_bars.and_then(|columns| {
        columns
            .iter()
            .copied()
            .max_by_key(|column| columns.iter().filter(|other| *other == column).count())
    });
    text.lines()
        .map(|line| {
            divider
                .and_then(|divider| bars(line).min_by_key(|(column, _)| column.abs_diff(divider)))
                .map_or(line, |(_, pane)| pane)
        })
        .map(str::trim_end)
        .filter(|line| !line.trim().is_empty())
        .collect()
}

/// Every `│` in `line`, as its terminal column and the text after it. Wide
/// characters take two columns. The column is an estimate: the emulator can
/// narrow or widen an emoji by the variation selector after it, which isn't
/// counted here.
fn bars(line: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut column = 0;
    line.char_indices().filter_map(move |(at, c)| {
        let start = column;
        column += c.width().unwrap_or(0);
        (c == '│').then(|| (start, &line[at + c.len_utf8()..]))
    })
}

/// How many spaces `line` starts with.
fn indent(line: &str) -> usize {
    line.chars().take_while(|&c| c == ' ').count()
}

/// The composer's bottom border, which is the row above the footer whenever
/// Grok shows a composer.
fn grok_composer_border<'a>(lines: &[&'a str]) -> Option<&'a str> {
    let [.., border, _footer] = lines else {
        return None;
    };
    (border.trim_start().starts_with('╰') && border.ends_with('╯')).then_some(*border)
}

/// Everything above the current composer, or `None` when the screen does not
/// end in one.
///
/// The composer is a box: its bottom border, the draft's rows between `│` bars,
/// and its top border. A draft long enough to fill the sampled tail pushes the
/// top border out of it, and then nothing is left above.
fn grok_above_composer<'a, 'b>(lines: &'b [&'a str]) -> Option<&'b [&'a str]> {
    grok_composer_border(lines)?;
    let body = &lines[..lines.len() - 2];
    let draft_rows = body
        .iter()
        .rev()
        .take_while(|line| line.trim_start().starts_with('│'))
        .count();
    let above = &body[..body.len() - draft_rows];
    match above {
        [] => Some(above),
        [rest @ .., top] if top.trim_start().starts_with('╭') => Some(rest),
        _ => None,
    }
}

/// Whether the card at the bottom of the screen asks the user for something.
///
/// The card has to sit directly on the key-hint footer, which is where Grok puts
/// it in place of the composer, and then look like one of the two kinds seen:
///
/// - An approval offers a `Yes` next to a refusal. The refusal may be missing
///   from the text while the user types feedback into it, so the `›` that heads
///   the request counts as well.
/// - A question has answers or the hint for moving between them, and Grok says
///   it is waiting for answers in its status row or its title. Without that it
///   would be a form the user opened.
fn grok_card_waits(lines: &[&str], title: &str) -> bool {
    let Some((footer, body)) = lines.split_last() else {
        return false;
    };
    if !is_grok_key_footer(footer) {
        return false;
    }
    let card_rows = body
        .iter()
        .rev()
        .take_while(|line| indent(line) <= GROK_CARD_INDENT && line.trim_start().starts_with('┃'))
        .count();
    if card_rows == 0 {
        return false;
    }
    let (above, card) = body.split_at(body.len() - card_rows);
    let rows: Vec<&str> = card
        .iter()
        .map(|line| line.trim_start().trim_start_matches('┃').trim())
        .collect();
    let options: Vec<&str> = rows.iter().filter_map(|row| grok_option(row)).collect();

    let offers = |label: &str| options.iter().any(|option| option.starts_with(label));
    let is_request = rows.iter().any(|row| row.starts_with('›'));
    if options.len() >= 2 && offers("Yes") && (offers("No, reject") || is_request) {
        return true;
    }
    let says_waiting = |text: &str| text.contains("Waiting for answers:");
    let asks = above
        .last()
        .is_some_and(|line| is_grok_status_row(line) && says_waiting(line))
        || says_waiting(title);
    asks && (!options.is_empty() || rows.iter().any(|row| row.contains("↑/↓ navigate")))
}

/// Whether `line` is the footer Grok draws under a card: no further in than the
/// card, starting with a key hint such as `2/4:select` or `Tab:question`, and
/// with a `│` between its hints. The bar is what output like `exit:ok` lacks.
///
/// Every captured card has one, with the keyboard in the card, in its text field
/// or in the transcript. Without it, a card with a line of output below it would
/// still read as a live question. The hints are not listed here, because they
/// change with what has the keyboard and get clipped in a narrow terminal.
fn is_grok_key_footer(line: &str) -> bool {
    indent(line) <= GROK_CARD_INDENT
        && line.contains('│')
        && line
            .split_whitespace()
            .next()
            .and_then(|hint| hint.split_once(':'))
            .is_some_and(|(key, action)| !key.is_empty() && action.starts_with(char::is_alphabetic))
}

/// The label of an answer row in a card: an optional one-character shortcut, a
/// radio mark, then the label (`2 (●) Yes, proceed`).
fn grok_option(row: &str) -> Option<&str> {
    let after_shortcut = row
        .split_once(' ')
        .filter(|(shortcut, _)| shortcut.chars().count() == 1)
        .map_or(row, |(_, rest)| rest.trim_start());
    after_shortcut
        .strip_prefix("(●) ")
        .or_else(|| after_shortcut.strip_prefix("(○) "))
}

/// Whether `line` is the row Grok keeps above the composer, or above a card,
/// while a turn runs. Its `[stop]` button is the anchor: the glyph animates and
/// the words name whatever Grok is doing.
fn is_grok_status_row(line: &str) -> bool {
    indent(line) == GROK_STATUS_INDENT && line.ends_with("[stop]")
}

/// Whether the task list above the composer shows background work still running.
///
/// A command or agent that Grok moved to the background outlives its turn, and
/// Grok lists it with a running timer (`▾ Tasks 1`, then
/// `⁙ Run Background sleep   14s`) until it ends. That session is not finished:
/// Grok starts another turn by itself when the work is done, and restarting it
/// would kill the work.
fn grok_background_task_runs(above_composer: &[&str]) -> bool {
    let dock_rows = above_composer
        .iter()
        .rev()
        .take_while(|line| indent(line) == GROK_STATUS_INDENT)
        .count();
    let dock = &above_composer[above_composer.len() - dock_rows..];
    let is_timer = |word: &str| {
        word.starts_with(|c: char| c.is_ascii_digit()) && word.ends_with(['s', 'm', 'h'])
    };
    dock.iter()
        .position(|line| line.trim_start().starts_with("▾ Tasks "))
        .is_some_and(|header| {
            dock[header + 1..]
                .iter()
                .any(|line| line.split_whitespace().last().is_some_and(is_timer))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::LaunchHarness;

    /// Trust must be visible to status and the discovery hint while either
    /// answer is selected. Wrapping keeps the same menu, but quoted text or
    /// output after the menu closes must leave the ordinary activity reader in charge.
    #[test]
    fn antigravity_reads_only_the_current_trust_menu() {
        let trust =
            include_str!("../../tests/fixtures/screens/antigravity/1.5.13/waiting-trust.txt");
        let reader = reader_for(AgentKind::Antigravity);
        let wrapped = trust.replace("read, edit,", "read,\nedit,");
        let status = trust.replace("enter Confirm", "enter Confirm  gemini-4-neon · auto");
        let declined = trust.replace(
            "> Yes, I trust this folder\n  No, exit",
            "  Yes, I trust this folder\n> No, exit",
        );
        assert_ne!(wrapped, trust);
        assert_ne!(declined, trust);
        assert_ne!(status, trust);
        for text in [trust, &wrapped, &declined, &status] {
            assert!(reader.trust_prompt(text));
            let reading = reader.read(counts(9, 9), &Screen { text, title: "" });
            assert_eq!(reading.state, ScreenState::Waiting);
            assert!(reading.anchored);
        }
        assert!(!reader.has_screen_rules());
        let completed = format!("{trust}\nType your message");
        let completed_with_status = format!("{status}\nType your message");
        for text in [
            "Type your message",
            "The dialog says: Do you trust the contents of this project?",
            completed.as_str(),
            completed_with_status.as_str(),
        ] {
            assert!(!reader.trust_prompt(text));
            let quiet = counts(9, 9);
            let reading = reader.read(quiet, &Screen { text, title: "" });
            assert_eq!(reading.state, generic_reading(quiet).state);
            assert!(!reading.anchored);
        }
    }

    /// Antigravity 1.5.27's trust menu as a live drift run saw it (run
    /// `4179c725`, 2026-12-10), with the workspace path replaced: the model and
    /// effort drawn right-aligned on a row of their own below the key hints.
    fn antigravity_trust_with_status_row() -> String {
        [
            "Accessing workspace:",
            "",
            "/work/d",
            "",
            "Do you trust the contents of this project?",
            "",
            "Antigravity CLI requires permission to read, edit, and execute files here.",
            "",
            "> Yes, I trust this folder",
            "  No, exit",
            "",
            "  ↑/↓ Navigate · enter Confirm",
            &format!("{}Gemini 4 Hydrogen · low", " ".repeat(92)),
        ]
        .join("\n")
    }

    /// Antigravity 1.5.27 sometimes draws its model and effort on their own
    /// row under the trust menu, and the menu was then not recognized: the
    /// session listed idle with no trust flag for as long as a live drift run
    /// waited. Specified: the trust question is recognized, and reads anchored
    /// Waiting, with that row below the footer (also when the footer wraps),
    /// with either answer selected, and in the captured 1.5.13 layouts (no status, or status on the
    /// footer's row); output after the status row, or a status-shaped row at
    /// column zero, is not the menu.
    #[test]
    fn antigravity_trust_menu_allows_its_status_on_a_row_of_its_own() {
        let reader = reader_for(AgentKind::Antigravity);
        let live = antigravity_trust_with_status_row();
        let declined = live.replace(
            "> Yes, I trust this folder\n  No, exit",
            "  Yes, I trust this folder\n> No, exit",
        );
        assert_ne!(declined, live, "fixture premise: both answers exist");
        let wrapped_footer = live.replace("Navigate · enter", "Navigate ·\n  enter");
        assert_ne!(wrapped_footer, live, "fixture premise: the footer exists");
        let captured =
            include_str!("../../tests/fixtures/screens/antigravity/1.5.13/waiting-trust.txt");
        let captured_with_status =
            captured.replace("enter Confirm", "enter Confirm  gemini-4-neon · auto");
        assert_ne!(
            captured_with_status, captured,
            "fixture premise: the footer exists"
        );
        for text in [
            live.as_str(),
            &declined,
            &wrapped_footer,
            captured,
            &captured_with_status,
        ] {
            assert!(reader.trust_prompt(text), "{text}");
            let reading = reader.read(counts(9, 9), &Screen { text, title: "" });
            assert_eq!(reading, Reading::anchored(ScreenState::Waiting), "{text}");
        }
        let unindented = live.replace(&" ".repeat(92), "");
        assert_ne!(
            unindented, live,
            "fixture premise: the status row is indented"
        );
        for text in [
            format!("{live}\nType your message"),
            unindented,
            live.replace("Gemini 4 Hydrogen · low", "Gemini 4 Hydrogen low"),
        ] {
            assert!(!reader.trust_prompt(&text), "{text}");
        }
    }

    /// Claude Code 2.1.341 respelled the `/model` picker's footer, and the
    /// picker then read as a dialog: opening it listed the session as waiting
    /// for the user (live drift run `b208f29a`, 2026-12-10). Specified: the
    /// picker reads anchored Unknown, which keeps the session's status, under
    /// both the 2.1.341 footer and the captured 2.1.319 one; a dialog ending in
    /// "enter to save · esc to cancel" without the picker's "s to use this
    /// session only" still reads Waiting.
    #[test]
    fn claude_model_picker_is_recognized_by_either_footer() {
        // The live picker, abridged: one of its model rows (`3. Fable`), the
        // prices and two wrapped continuation rows are left out. Its last two
        // non-blank rows, the effort row and the footer, are as seen, and no
        // row is shaped like the input box.
        let live = [
            "▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔",
            "  Select model",
            "  Your pick is the default for new sessions. For other models, use --model.",
            "",
            "    1. Default (recommended)  Use the default model (currently Opus 5.5)",
            "    2. Opus                   Opus 5.5 · Best for everyday, complex tasks",
            "    4. Sonnet                 Sonnet 5.5 · Efficient for routine tasks",
            "  ❯ 5. Haiku ✔                Haiku 5.5 · Fastest for quick answers",
            "",
            "  ○ Low effort ←/→ to adjust",
            "",
            "  ↑/↓ to navigate · s to use this session only · enter to save · esc to cancel",
        ]
        .join("\n");
        let captured =
            include_str!("../../tests/fixtures/screens/claude/2.1.319/unknown-model-picker.txt");
        assert!(
            captured.contains("Enter to set as default"),
            "fixture premise: the captured picker has the old footer"
        );
        for text in [live.as_str(), captured] {
            assert_eq!(
                read(AgentKind::Claude, text, ""),
                Reading::anchored(ScreenState::Unknown),
                "{text}"
            );
        }
        let other_dialog = live.replace("s to use this session only · ", "");
        assert_ne!(
            other_dialog, live,
            "fixture premise: the picker hint exists"
        );
        assert_eq!(
            read(AgentKind::Claude, &other_dialog, ""),
            Reading::anchored(ScreenState::Waiting),
            "{other_dialog}"
        );
    }

    /// In a narrow pane Claude's key hints can break across two rows, and a
    /// pending question then read idle after three quiet samples: no waiting
    /// mark, sound or phone alert (R-X67KB). No capture shows Claude this
    /// narrow, so the screens are the captured ones with their footer broken by
    /// hand at a word (R-554ZY); whether Claude wraps there or clips the footer
    /// is not known. Specified: the question reads anchored Waiting with its
    /// footer broken inside "Esc to cancel", as a terminal 45 columns wide would
    /// break it; the trust question is still recognized with "Enter to confirm"
    /// broken; the 2.1.341 model picker, whose footer also ends in "esc to
    /// cancel", still reads Unknown with its only hint broken over two rows,
    /// and with its footer over three rows and "esc to cancel" broken too; and
    /// "Esc to cancel" on the last row of a draft in the input box, within the
    /// rows a footer is looked for in, leaves the idle screen idle.
    #[test]
    fn claude_footers_are_recognized_across_a_row_break() {
        let broken = |captured: &str, whole: &str, rows: &str| {
            let screen = captured.replace(whole, rows);
            assert_ne!(
                screen, captured,
                "fixture premise: the footer reads {whole:?}"
            );
            screen
        };
        let question = broken(
            include_str!("../../tests/fixtures/screens/claude/2.1.319/waiting-question.txt"),
            "Enter to select · ↑/↓ to navigate · Esc to cancel",
            "Enter to select · ↑/↓ to navigate · Esc to\ncancel",
        );
        assert_eq!(
            read(AgentKind::Claude, &question, ""),
            Reading::anchored(ScreenState::Waiting),
            "{question}"
        );
        let trust = broken(
            include_str!("../../tests/fixtures/screens/claude/2.1.319/waiting-trust.txt"),
            "Enter to confirm",
            "Enter to\n confirm",
        );
        assert!(
            reader_for(AgentKind::Claude).trust_prompt(&trust),
            "{trust}"
        );
        for footer in [
            "  ↑/↓ to navigate · s to use this session\n  only · enter to save · esc to cancel",
            "  ↑/↓ to navigate · s to use this\n  session only · enter to save · esc to\n  cancel",
        ] {
            let picker = format!("  Select model\n\n  ○ Low effort ←/→ to adjust\n\n{footer}");
            assert_eq!(
                read(AgentKind::Claude, &picker, ""),
                Reading::anchored(ScreenState::Unknown),
                "{picker}"
            );
        }
        let draft = [
            "● Done.",
            "────────────────────────",
            "❯ tell me",
            "  what Esc to cancel does",
            "────────────────────────",
        ]
        .join("\n");
        assert!(
            claude_footer(&content_lines(&draft), CLAUDE_FOOTER_LINES).contains("esc to cancel"),
            "premise: only the input box keeps the draft from reading as a footer"
        );
        assert_eq!(
            read(AgentKind::Claude, &draft, ""),
            Reading::anchored(ScreenState::Idle),
            "{draft}"
        );
    }

    /// Codex 0.175.0's trust menu as a live drift run saw it (run `f09fbfcb`,
    /// 2026-12-10), with the folder path replaced.
    fn codex_trust_with_ctrl_c_hint() -> String {
        [
            "  Folder access",
            "  /work/repository",
            "",
            "  Trust this folder? Codex can read, edit, and run files here, subject to your permission settings. Folder",
            "  settings can run code automatically, even without a model request. Continue only if you trust these files. Your",
            "  trust decision will be saved.",
            "",
            "› 1. Trust and continue",
            "  2. Back to Agent Command Center",
            "",
            "  enter continue · esc back · ^c quit",
        ]
        .join("\n")
    }

    /// Codex 0.175.0 added "^c quit" to its trust menu's key hints, and the
    /// session then listed as waiting without being flagged as a trust
    /// question (live drift run `f09fbfcb`, 2026-12-10). Specified: the Back
    /// menu is a trust question with or without that hint, reading anchored
    /// Waiting; the hint still has to end the screen, and it does not let the
    /// Quit choice pair with the Back menu's footer.
    #[test]
    fn codex_trust_prompt_accepts_the_ctrl_c_hint() {
        let reader = reader_for(AgentKind::Codex);
        let live = codex_trust_with_ctrl_c_hint();
        let selected_back = live.replace(
            "› 1. Trust and continue\n  2. Back to Agent Command Center",
            "  1. Trust and continue\n› 2. Back to Agent Command Center",
        );
        assert_ne!(selected_back, live, "fixture premise: both choices exist");
        let captured = include_str!("../../tests/fixtures/screens/codex/0.159.0/waiting-trust.txt");
        assert!(
            captured.trim_end().ends_with("enter continue · esc back"),
            "fixture premise: the captured footer has no ^c hint"
        );
        for text in [live.as_str(), &selected_back, captured] {
            assert!(reader.trust_prompt(text), "{text}");
            assert!(!reader.claude_trust_prompt(text), "{text}");
            assert_eq!(
                read(AgentKind::Codex, text, ""),
                Reading::anchored(ScreenState::Waiting),
                "{text}"
            );
        }
        for text in [
            format!("{live}\n• That was the trust dialog."),
            live.replace("2. Back to Agent Command Center", "2. Quit"),
            live.replace("esc back · ", ""),
        ] {
            assert!(!reader.trust_prompt(&text), "{text}");
        }
    }

    /// Real trust dialogs have a specific question, two answers and footer.
    /// Ordinary permission dialogs and quoted transcript text must not advertise
    /// the managed-checkout setting merely because they contain a trust phrase.
    #[test]
    fn claude_trust_prompt_matches_captured_dialogs_only() {
        let reader = reader_for(AgentKind::Claude);
        for trust in [
            include_str!("../../tests/fixtures/screens/claude/2.1.285/waiting-trust.txt"),
            include_str!("../../tests/fixtures/screens/claude/2.1.296/waiting-trust.txt"),
        ] {
            assert!(reader.trust_prompt(trust));
            assert!(reader.claude_trust_prompt(trust));
            let wrapped = trust
                .replace("project you created", "project you\ncreated")
                .replace("trust this folder", "trust this\nfolder");
            assert!(reader.trust_prompt(&wrapped));
            assert!(!reader_for(AgentKind::Codex).trust_prompt(trust));
            assert!(!reader_for(AgentKind::Generic).trust_prompt(trust));
            assert!(!reader.trust_prompt(&format!(
                "{trust}\n─────\n❯ quoted trust dialog\n─────\n? for shortcuts"
            )));
        }
        assert!(
            !reader.trust_prompt(
                "Do you want to proceed?\n❯ Yes\nNo\nEnter to confirm · Esc to cancel"
            )
        );
    }

    /// Codex's trust hint needs its actual menu and footer. Dialog words in
    /// ordinary transcript output or an unsent composer must not suggest that
    /// changing the managed-checkout setting would answer a current question.
    #[test]
    fn codex_trust_prompt_matches_captured_dialog_only() {
        let reader = reader_for(AgentKind::Codex);
        let trust = include_str!("../../tests/fixtures/screens/codex/0.159.0/waiting-trust.txt");
        assert!(reader.trust_prompt(trust));
        let wrapped = trust.replace("Trust this folder?", "Trust this\nfolder?");
        assert_ne!(wrapped, trust, "fixture premise: the question exists");
        assert!(reader.trust_prompt(&wrapped));
        let selected_back = trust.replace(
            "› 1. Trust and continue\n  2. Back to Agent Command Center",
            "  1. Trust and continue\n› 2. Back to Agent Command Center",
        );
        assert_ne!(selected_back, trust, "fixture premise: both choices exist");
        assert!(reader.trust_prompt(&selected_back));
        assert!(!reader.claude_trust_prompt(trust));
        assert!(!reader_for(AgentKind::Claude).trust_prompt(trust));
        assert!(!reader_for(AgentKind::Generic).trust_prompt(trust));
        for suffix in [
            "\n\n› quoted trust dialog\n\n  ? for shortcuts",
            "\n• That was the trust dialog.",
        ] {
            assert!(!reader.trust_prompt(&format!("{trust}{suffix}")));
        }
        let approval =
            include_str!("../../tests/fixtures/screens/codex/0.159.0/waiting-permission.txt");
        assert!(!reader.trust_prompt(approval));
    }

    /// The reported Quit menu answers the same folder-trust question as Back,
    /// but its choice and footer must travel together. This derived screen
    /// pins that variant without claiming it was captured from this version.
    #[test]
    fn codex_trust_prompt_accepts_quit_only_with_its_current_footer() {
        let reader = reader_for(AgentKind::Codex);
        let trust = include_str!(
            "../../tests/fixtures/screens/codex/0.159.0/waiting-derived-trust-quit.txt"
        );
        assert!(trust.contains("› 1. Trust and continue\n  2. Quit"));
        assert!(trust.trim_end().ends_with("enter continue · esc quit"));
        assert!(reader.trust_prompt(trust));
        let selected_quit = trust.replace(
            "› 1. Trust and continue\n  2. Quit",
            "  1. Trust and continue\n› 2. Quit",
        );
        assert_ne!(selected_quit, trust, "fixture premise: both choices exist");
        let wrapped = trust.replace("Trust this folder?", "Trust this\nfolder?");
        assert_ne!(wrapped, trust, "fixture premise: the question exists");
        for screen in [trust, selected_quit.as_str(), wrapped.as_str()] {
            assert!(reader.trust_prompt(screen));
            assert!(!reader.claude_trust_prompt(screen));
            assert!(!reader_for(AgentKind::Claude).trust_prompt(screen));
            assert!(!reader_for(AgentKind::Generic).trust_prompt(screen));
            for suffix in [
                "\n\n› quoted trust dialog\n\n  ? for shortcuts",
                "\n• That was the trust dialog.",
            ] {
                assert!(!reader.trust_prompt(&format!("{screen}{suffix}")));
            }
        }
        for (from, to) in [
            ("esc quit", "esc back"),
            ("2. Quit", "2. Back to Agent Command Center"),
        ] {
            let mismatched = trust.replace(from, to);
            assert_ne!(mismatched, trust, "fixture premise: {from} exists");
            assert!(!reader.trust_prompt(&mismatched));
        }
    }

    /// A Generic command needs an explicitly declared Muse launch to produce a
    /// Muse trust hint. Its footer
    /// must remain current; echoing the dialog above subsequent output is not
    /// evidence of a question waiting to be answered.
    #[test]
    fn muse_trust_prompt_requires_its_launch_harness_and_current_dialog() {
        use farhelm_proto::LaunchHarness;
        let reader = reader_for(AgentKind::Generic);
        let trust = include_str!(
            "../../tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-workspace.txt"
        );
        assert!(workspace_trust_prompt(
            Some(LaunchHarness::Muse),
            reader,
            trust
        ));
        let selected_quit = trust.replace(
            "⟩ 1  Trust and continue\n  2  Quit",
            "  1  Trust and continue\n⟩ 2  Quit",
        );
        assert_ne!(
            selected_quit, trust,
            "fixture premise: initial selected choice exists"
        );
        assert!(workspace_trust_prompt(
            Some(LaunchHarness::Muse),
            reader,
            &selected_quit
        ));
        assert!(!workspace_trust_prompt(None, reader, trust));
        assert!(!workspace_trust_prompt(
            Some(LaunchHarness::Pi),
            reader,
            trust
        ));
        assert!(!reader.claude_trust_prompt(trust));
        for suffix in [
            "\n> quoted trust dialog",
            "\nAssistant: That was the trust dialog.",
        ] {
            assert!(!workspace_trust_prompt(
                Some(LaunchHarness::Muse),
                reader,
                &format!("{trust}{suffix}")
            ));
        }
    }

    /// Actual narrow Muse screens wrap the question and caution but clip the
    /// footer. The captured menu remains recognizable without reconstructing
    /// terminal geometry; a different footer or subsequent output must reject it.
    #[test]
    fn muse_trust_prompt_matches_captured_clipped_footers() {
        use farhelm_proto::LaunchHarness;
        let reader = reader_for(AgentKind::Generic);
        for (trust, footer) in [
            (
                include_str!(
                    "../../tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-narrow-24.txt"
                ),
                "Use Up/Down or 1/2, then",
            ),
            (
                include_str!(
                    "../../tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-narrow-40.txt"
                ),
                "Use Up/Down or 1/2, then Enter. Esc quit",
            ),
        ] {
            assert_eq!(
                trust.trim_end().lines().last(),
                Some(footer),
                "fixture premise: the actual footer is clipped, not wrapped"
            );
            assert!(
                !trust.contains("Only trust this workspace when you trust its contents."),
                "fixture premise: the captured caution wraps"
            );
            let recognizes =
                |text: &str| workspace_trust_prompt(Some(LaunchHarness::Muse), reader, text);
            assert!(recognizes(trust));
            assert!(!workspace_trust_prompt(None, reader, trust));
            assert!(!workspace_trust_prompt(
                Some(LaunchHarness::Pi),
                reader,
                trust
            ));
            assert!(!recognizes(&format!(
                "{trust}\nAssistant: That was the trust dialog."
            )));
            let missing_choice = trust.replace("Quit", "");
            assert_ne!(missing_choice, trust, "fixture premise: Quit choice exists");
            assert!(!recognizes(&missing_choice));
            assert!(
                !recognizes(&trust.replace('⟩', "")),
                "the selected menu is required"
            );
            assert!(
                !recognizes(&trust.replace("Only trust", "Earlier trust")),
                "the full caution remains required"
            );
            assert!(
                !recognizes(&trust.replace("Do you trust this", "An earlier question")),
                "the full question remains required"
            );
            assert!(
                !recognizes(&trust.replace("Workspace:", "Location:")),
                "the workspace label remains required"
            );
            assert!(
                !recognizes(&trust.replace(footer, "")),
                "footer is required"
            );
            assert!(
                !recognizes(&trust.replace(footer, "Use Up/Down or 1/2,")),
                "shorter key hints do not meet the minimum footer anchor"
            );
            assert!(
                !recognizes(&trust.replace(footer, "Use Up/Down or 1/2, then run another command")),
                "the observed footer must be a prefix of the known sentence"
            );
        }
    }

    fn counts(samples: u64, unchanged_streak: u64) -> SampleCounts {
        SampleCounts {
            samples,
            unchanged_streak,
        }
    }

    fn read(kind: AgentKind, text: &str, title: &str) -> Reading {
        reader_for(kind).read(counts(9, 0), &Screen { text, title })
    }

    /// Muse's own kind recognizes the captured trust question even without a
    /// launch-harness declaration. Completing the dialog withdraws both the
    /// hint and the waiting reading; Generic commands inherit neither.
    #[test]
    fn muse_reader_recognizes_only_a_current_trust_question() {
        let trust = include_str!("../../tests/fixtures/screens/muse/1.4.14/waiting-trust.txt");
        let reader = reader_for(AgentKind::Muse);
        assert!(reader.trust_prompt(trust));
        assert!(!reader.claude_trust_prompt(trust));
        assert!(workspace_trust_prompt(None, reader, trust));
        assert!(!reader_for(AgentKind::Generic).trust_prompt(trust));
        assert_eq!(
            read(AgentKind::Muse, trust, ""),
            Reading::anchored(ScreenState::Waiting)
        );
        let completed = format!("{trust}\nThe workspace is trusted.");
        assert!(!reader.trust_prompt(&completed));
        assert!(!read(AgentKind::Muse, &completed, "").anchored);
    }

    const MUSE_QUESTION: &str =
        include_str!("../../tests/fixtures/screens/muse/1.5.1/waiting-question.txt");
    const MUSE_SHELL: &str =
        include_str!("../../tests/fixtures/screens/muse/1.5.1/waiting-shell.txt");

    /// The shell approval keeps a busy line that would mean work above a
    /// composer. The question form occupies that slot with its controls.
    /// Both waits should trigger alerts without a workspace-trust hint.
    #[test]
    fn muse_dialogs_take_precedence_over_work() {
        let reader = reader_for(AgentKind::Muse);
        let idle = include_str!("../../tests/fixtures/screens/muse/1.5.1/idle-new.txt");
        let (_, composer) = idle.split_once("\n─").expect("idle top rule");
        let busy = MUSE_SHELL
            .lines()
            .find(|line| line.contains("Calling tools ("))
            .expect("approval still shows its tool call");
        let working = format!("{busy}\n─{composer}");
        assert_eq!(
            read(AgentKind::Muse, &working, ""),
            Reading::anchored(ScreenState::Working)
        );
        for dialog in [MUSE_QUESTION, MUSE_SHELL] {
            assert!(!reader.trust_prompt(dialog));
            assert_eq!(
                read(AgentKind::Muse, dialog, ""),
                Reading::anchored(ScreenState::Waiting)
            );
        }
    }

    /// Row breaks alone shouldn't hide a pending question. Conversely, the
    /// same controls quoted below a finished tool don't ask for an answer.
    #[test]
    fn muse_question_allows_wrapped_controls_but_requires_a_running_tool() {
        let wrapped = MUSE_QUESTION
            .replace("direct instruction", "direct\n    instruction")
            .replace("Tab for", "Tab\n  for");
        assert!(wrapped.contains("direct\n    instruction") && wrapped.contains("Tab\n  for"));
        assert_eq!(
            read(AgentKind::Muse, &wrapped, ""),
            Reading::anchored(ScreenState::Waiting)
        );
        let finished = wrapped.replace(" — running (", " — finished (");
        assert_ne!(finished, wrapped);
        assert_eq!(
            read(AgentKind::Muse, &finished, ""),
            Reading::anchored(ScreenState::Idle)
        );
    }

    /// Opening /model should preserve the previous status even though the
    /// menu asks the user to confirm a choice and the composer stays visible.
    #[test]
    fn muse_model_picker_preserves_status() {
        let picker = include_str!("../../tests/fixtures/screens/muse/1.5.1/unknown-model.txt");
        assert!(!reader_for(AgentKind::Muse).trust_prompt(picker));
        assert_eq!(
            read(AgentKind::Muse, picker, ""),
            Reading::anchored(ScreenState::Unknown)
        );
    }

    /// Quoting the controls in a reply or a multiline draft must leave the
    /// session idle. Use the real dialog wording, including its last key hint.
    #[test]
    fn muse_dialog_text_in_transcript_or_draft_is_not_waiting() {
        let idle = include_str!("../../tests/fixtures/screens/muse/1.5.1/idle-new.txt");
        let (above, below) = idle.split_once("\n❯\n").expect("idle composer");
        let (_, composer) = idle.split_once("\n─").expect("idle top rule");
        let (question, _) = MUSE_QUESTION.split_once("\n─").expect("composer top");
        let (approval, _) = MUSE_SHELL.rsplit_once("\n─").expect("approval bottom");
        for quoted in [question, approval] {
            let transcript = format!("{quoted}\n◆ That was the dialog.\n─{composer}");
            let draft = format!("{above}\n❯ Explain this dialog\n{quoted}\n{below}");
            for text in [transcript, draft] {
                assert_eq!(
                    read(AgentKind::Muse, &text, ""),
                    Reading::anchored(ScreenState::Idle)
                );
            }
        }
    }

    /// Working-shaped text in the transcript or an unsent draft is not a turn
    /// indicator. The current composer and the adjacent vendor instruction
    /// distinguish the real captured turn from those ordinary idle screens.
    #[test]
    fn muse_working_indicator_must_sit_above_the_current_composer() {
        let working = include_str!("../../tests/fixtures/screens/muse/1.4.14/working-echo.txt");
        let indicator = "◇ Working (0s · esc to interrupt)";
        assert!(
            working.contains(indicator),
            "fixture premise: busy line exists"
        );
        let finished = working.replace(indicator, &format!("{indicator}\n◆ The turn is complete."));
        assert_eq!(
            read(AgentKind::Muse, &finished, "").state,
            ScreenState::Idle
        );
        let draft = working
            .replace(indicator, "◆ The turn is complete.")
            .replace(
                "\n❯\n",
                &format!("\n❯ Explain this indicator:\n{indicator}\n"),
            );
        assert!(
            draft.contains("❯ Explain this indicator:"),
            "fixture premise: composer replaced"
        );
        assert_eq!(read(AgentKind::Muse, &draft, "").state, ScreenState::Idle);
        let without_composer = working.split(indicator).next().expect("split has a prefix");
        assert!(!read(AgentKind::Muse, without_composer, "").anchored);
    }

    /// Unfamiliar Muse screens keep ordinary change counting. A title borrowed
    /// from another agent cannot supply unsupported Muse waiting/work evidence.
    #[test]
    fn muse_unrecognized_screens_keep_generic_history() {
        let reader = reader_for(AgentKind::Muse);
        assert!(reader.has_screen_rules());
        assert!(!reader.wants_title());
        for history in [counts(1, 0), counts(9, QUIET_SAMPLES_BEFORE_IDLE)] {
            assert_eq!(
                reader.read(
                    history,
                    &Screen {
                        text: "A vendor screen not yet captured",
                        title: "[ ! ] Action Required"
                    }
                ),
                generic_reading(history)
            );
        }
    }

    /// One captured Grok Build screen, from the fixture directory of the version
    /// the rules were written against.
    macro_rules! grok {
        ($name:literal) => {
            include_str!(concat!(
                "../../tests/fixtures/screens/grok/2.0.31/",
                $name,
                ".txt"
            ))
        };
    }

    /// Read a screen of a session stored as Grok Build, whose title says
    /// nothing unless the test gives one.
    fn read_grok(text: &str, title: &str) -> Reading {
        reader_for_harness(LaunchHarness::GrokBuild).read(counts(9, 0), &Screen { text, title })
    }

    /// The captured screens where Grok Build is asking for something other than
    /// folder trust, at each width and with the keyboard in the card, in its
    /// text field, or parked in the transcript.
    const GROK_ASKING: [&str; 13] = [
        grok!("waiting-shell"),
        grok!("waiting-shell-moved"),
        grok!("waiting-shell-narrow"),
        grok!("waiting-shell-parked-narrow"),
        grok!("waiting-shell-small"),
        grok!("waiting-shell-sidebar"),
        grok!("waiting-edit"),
        grok!("waiting-question"),
        grok!("waiting-question-typing"),
        grok!("waiting-question-narrow"),
        grok!("waiting-question-parked-narrow"),
        grok!("waiting-plan"),
        grok!("waiting-plan-narrow"),
    ];

    /// Only a session known to run Grok Build gets its reader. The retired Grok
    /// shares the kind but draws other screens, and a stored Grok session
    /// without a launch choice could be either, so both keep change counting
    /// even on a real Grok Build approval.
    #[test]
    fn grok_screen_rules_apply_only_to_grok_build_launches() {
        let approval = grok!("waiting-shell");
        assert_eq!(
            reader_for_launch(Some(LaunchHarness::GrokBuild), AgentKind::Grok).read(
                counts(9, 0),
                &Screen {
                    text: approval,
                    title: ""
                }
            ),
            Reading::anchored(ScreenState::Waiting)
        );
        for harness in [Some(LaunchHarness::Grok), None] {
            let reader = reader_for_launch(harness, AgentKind::Grok);
            assert!(
                !reader.has_screen_rules() && !reader.wants_title(),
                "{harness:?}"
            );
            assert!(!reader.trust_prompt(grok!("waiting-trust")), "{harness:?}");
            assert_eq!(
                reader.read(
                    counts(9, 0),
                    &Screen {
                        text: approval,
                        title: ""
                    }
                ),
                generic_reading(counts(9, 0)),
                "{harness:?}"
            );
        }
    }

    /// A Grok card reads waiting whatever the title says. During a question the
    /// title is an ordinary spinner. During an approval in an unfocused terminal
    /// it alternates between "Action required" and a plain spinner. The user can
    /// also turn the title off. None of that may make the session look busy or
    /// flip it back and forth, since each flip would start a new wait.
    #[test]
    fn grok_cards_wait_through_every_title() {
        for screen in GROK_ASKING {
            for title in [
                "⚠ Action required - ⠧ - Sleep 8s… - grok",
                "⠧ - Sleep 8s… - grok",
                "grok",
                "",
            ] {
                assert_eq!(
                    read_grok(screen, title),
                    Reading::anchored(ScreenState::Waiting),
                    "title {title:?} on:\n{screen}"
                );
            }
        }
    }

    /// Grok's blinking "Action required" title is not waiting evidence by
    /// itself: with no card it only keeps an unfamiliar screen from reading
    /// idle. Reading it as waiting would flip the session with every blink.
    #[test]
    fn grok_action_required_title_alone_is_not_waiting() {
        let title = "⚠ Action required - ⠧ - Something new… - grok";
        for screen in ["A request screen not yet captured", grok!("idle-finished")] {
            assert_eq!(read_grok(screen, title), generic_reading(counts(9, 0)));
        }
    }

    /// Card text in the conversation or in an unsent draft is not a question.
    ///
    /// Why it matters: people paste Grok's own prompts into Grok, and a false
    /// waiting alert is worse than a missed one. Both copies are taken whole
    /// from the real screens, with their original indentation, so only their
    /// place on the screen tells them apart from a live card.
    #[test]
    fn grok_cards_above_or_inside_the_composer_are_not_waiting() {
        let idle = grok!("idle-finished");
        let (above, composer) = idle.split_once("\n  ╭").expect("composer top");
        let (top, draft_and_rest) = composer.split_once("\n  │ ❯").expect("draft row");
        for screen in [
            grok!("waiting-shell"),
            grok!("waiting-edit"),
            grok!("waiting-question"),
        ] {
            let card: Vec<&str> = screen.lines().filter(|line| line.contains('┃')).collect();
            assert!(card.len() > 5, "fixture premise: the card is there");
            let quoted = format!("{above}\n{}\n\n  ╭{composer}", card.join("\n"));
            let drafted: String = card
                .iter()
                .map(|line| format!("\n  │   {:<124}│", line.trim()))
                .collect();
            let (first_row, rest) = draft_and_rest.split_once('\n').expect("footer follows");
            let drafted = format!("{above}\n  ╭{top}\n  │ ❯{first_row}{drafted}\n{rest}");
            for text in [quoted, drafted] {
                assert_eq!(
                    read_grok(&text, "grok"),
                    Reading::anchored(ScreenState::Idle),
                    "{text}"
                );
            }
        }
    }

    /// A card counts only while it sits on Grok's key-hint footer. Once anything
    /// is drawn below it, it is history, also when that is the screen's last row
    /// and so stands where the footer would be.
    #[test]
    fn grok_card_with_output_below_it_is_not_waiting() {
        let approval = grok!("waiting-shell").trim_end();
        let (card, footer) = approval.rsplit_once('\n').expect("footer row");
        for below in [
            &format!("     The command ran.\n\n{footer}"),
            "     The command ran.",
            "  Done: the command ran.",
            "     exit:ok",
            "  exit:ok",
        ] {
            let answered = format!("{card}\n{below}");
            assert_eq!(
                read_grok(&answered, "grok"),
                generic_reading(counts(9, 0)),
                "{answered}"
            );
        }
    }

    /// A form on the footer is not a question from the agent unless Grok says
    /// it is waiting for answers. Without the status row and the title, the
    /// same card falls back to change counting, because a form the user opened
    /// must not send an alert.
    #[test]
    fn grok_question_form_needs_grok_to_say_it_waits_for_answers() {
        let question = grok!("waiting-question");
        let unasked = question.replace("Waiting for answers:", "Collecting notes:");
        assert_ne!(unasked, question);
        assert_eq!(read_grok(&unasked, "grok"), generic_reading(counts(9, 0)));
        assert_eq!(
            read_grok(
                &unasked,
                "⠧ - Waiting for answers: Pick red or blue.… - grok"
            ),
            Reading::anchored(ScreenState::Waiting),
            "a card tall enough to push out the status row still has the title"
        );
    }

    /// The trust question is recognized from the startup screen alone, also
    /// where a narrow terminal clips it, and raises the session's trust flag. An
    /// approval does not raise it. The question is over when anything follows
    /// it, and prose about it is not the question.
    #[test]
    fn grok_trust_prompt_matches_only_the_current_startup_screen() {
        let reader = reader_for_harness(LaunchHarness::GrokBuild);
        let asks = |text: &str| {
            workspace_trust_prompt(Some(LaunchHarness::GrokBuild), reader, text.trim_end())
        };
        for trust in [grok!("waiting-trust"), grok!("waiting-trust-narrow")] {
            assert!(asks(trust), "{trust}");
            assert!(!reader.claude_trust_prompt(trust));
            let moved_on = format!("{}\n     Loading the workspace.", trust.trim_end());
            assert!(!asks(&moved_on));
            assert!(!asks(&trust.replace("No, quit", "No, later")));
            let quoted = format!("{}\n{}", trust.trim_end(), grok!("idle-finished"));
            assert!(!asks(&quoted));
            assert_eq!(
                read_grok(&quoted, "grok"),
                Reading::anchored(ScreenState::Idle)
            );
        }
        for screen in GROK_ASKING {
            assert!(!asks(screen), "{screen}");
        }
    }

    /// Work shows in the title, in the status row above the composer, or as a
    /// running background task, and any one of them is enough. Grok's title is
    /// configurable, so without the status row a session with a custom title
    /// would read idle during its turns.
    #[test]
    fn grok_work_is_read_from_the_title_or_the_rows_above_the_composer() {
        for screen in [
            grok!("working-response"),
            grok!("working-read-narrow"),
            grok!("working-command-sidebar"),
            grok!("working-background-sidebar"),
        ] {
            assert_eq!(
                read_grok(screen, "my session"),
                Reading::anchored(ScreenState::Working),
                "{screen}"
            );
        }
        let idle = grok!("idle-finished");
        assert_eq!(
            read_grok(idle, "⠙ - Waiting for response… - grok"),
            Reading::anchored(ScreenState::Working)
        );
        assert_eq!(
            read_grok(idle, "my session"),
            Reading::anchored(ScreenState::Idle)
        );
    }

    /// The same words elsewhere are not work: a status row repeated in a reply
    /// is indented like the rest of the transcript, one in a draft is inside the
    /// box, and a task list with no running timer has nothing left to wait for.
    #[test]
    fn grok_work_rows_in_the_transcript_or_draft_are_not_work() {
        let working = grok!("working-response");
        let status = working
            .lines()
            .find(|line| line.ends_with("[stop]"))
            .expect("status row");
        let reply = working.replace(status, &format!("  {status}"));
        let draft = working
            .replace(status, "")
            .replace("│ ❯  ", &format!("│ ❯ {}", status.trim()));
        assert!(draft.contains("│ ❯ ⠦ Waiting"), "premise: drafted");
        let tasks = grok!("working-background-sidebar");
        let finished = tasks.replace("       3s\n", "     done\n");
        assert_ne!(finished, tasks);
        for text in [&reply, &draft, &finished] {
            assert_eq!(
                read_grok(text, "grok"),
                Reading::anchored(ScreenState::Idle),
                "{text}"
            );
        }
    }

    /// The sidebar is taken off whatever its rows hold. The names there are
    /// sessions the user or Grok named, and the card is lost if one of its rows is
    /// cut in the wrong place. Wide characters move the divider to another
    /// character position, and a name with a bar in it puts one before the
    /// divider. Both are put beside the answers, the rows the approval is
    /// recognized by, on a real screen whose sidebar is 39 columns wide.
    #[test]
    fn grok_sidebar_is_removed_whatever_the_session_names_hold() {
        let approval = grok!("waiting-shell-sidebar");
        let blank = " ".repeat(39);
        for (name, columns) in [
            ("Build │ CI", 10),
            ("実行するコマンドの確認中", 24),
            ("実行 │ 確認中", 13),
            ("│ │ │", 5),
        ] {
            let sidebar = format!("   {name}{}│", " ".repeat(39 - 3 - columns));
            for row in [
                "  ┃  2 (●) Yes, proceed",
                "  ┃  3 (○) No, reject",
                "  ┃  ›  Sleep 8s",
            ] {
                let plain = format!("{blank}│{row}");
                assert!(approval.contains(&plain), "premise: {row:?} has no name");
                let named = approval.replace(&plain, &format!("{sidebar}{row}"));
                assert_eq!(
                    read_grok(&named, ""),
                    Reading::anchored(ScreenState::Waiting),
                    "{named}"
                );
            }
        }
    }

    /// One session name the emulator draws narrower than [`bars`] counts it must
    /// not move the divider for the whole screen: the composer would be cut at its
    /// own border and the background task missed, so a working session would go
    /// Idle. The screen goes through the real emulator, because its widths are
    /// what the count disagrees with.
    #[test]
    fn grok_sidebar_survives_a_name_the_emulator_draws_narrower() {
        use farhelm_terminal_emulator::{Collected, Emulator, FeedMode, Size};
        let tasks = grok!("working-background-sidebar");
        let blank = format!("{}│", " ".repeat(39));
        let named = tasks
            .lines()
            .position(|line| line == blank)
            .expect("premise: a sidebar row without a name");
        let mut output = String::new();
        for (row, line) in tasks.lines().enumerate() {
            output += &format!("\x1b[{};1H{line}", row + 1);
        }
        output += &format!(
            "\x1b[{0};4H⌚\u{fe0e}⌚\u{fe0e}⌚\u{fe0e}\x1b[{0};40H│",
            named + 1
        );
        let mut emulator = Emulator::new(
            Size {
                columns: 200,
                lines: u16::try_from(tasks.lines().count()).expect("a screen's rows"),
            },
            0,
        );
        emulator.feed(
            output.as_bytes(),
            std::time::Instant::now(),
            FeedMode::Live,
            &mut Collected::default(),
        );
        let screen = emulator.screen_text();
        let row = screen.lines().nth(named).expect("the named row");
        assert_eq!(
            bars(row).next().map(|(column, _)| column),
            Some(42),
            "premise: counted three columns too wide: {row:?}"
        );
        assert_eq!(
            read_grok(&screen, "grok"),
            Reading::anchored(ScreenState::Working),
            "{screen}"
        );
    }

    /// Screens no rule knows keep ordinary change counting, and no cut of a real
    /// screen makes the reader panic: the sampler's tail can begin anywhere.
    #[test]
    fn grok_unrecognized_screens_keep_generic_history() {
        for history in [counts(1, 0), counts(9, QUIET_SAMPLES_BEFORE_IDLE)] {
            assert_eq!(
                reader_for_harness(LaunchHarness::GrokBuild).read(
                    history,
                    &Screen {
                        text: "A vendor screen not yet captured",
                        title: "grok"
                    }
                ),
                generic_reading(history)
            );
        }
        for screen in GROK_ASKING {
            let rows: Vec<&str> = screen.lines().collect();
            for start in 0..=rows.len() {
                read_grok(&rows[start..].join("\n"), "");
                read_grok(&rows[..start].join("\n"), "");
            }
        }
    }

    /// The generic rule's two edges: idle needs both a comparison and a
    /// full quiet streak, and nothing about it is anchored.
    ///
    /// Why it matters: this is the whole status for every harness without
    /// a dedicated reader, and the fallback for the ones with one.
    #[test]
    fn generic_reading_needs_a_comparison_and_a_full_quiet_streak() {
        assert_eq!(generic_reading(counts(0, 0)).state, ScreenState::Working);
        assert_eq!(
            generic_reading(counts(1, QUIET_SAMPLES_BEFORE_IDLE)).state,
            ScreenState::Working,
            "one sample has nothing to have compared against"
        );
        assert_eq!(
            generic_reading(counts(9, QUIET_SAMPLES_BEFORE_IDLE - 1)).state,
            ScreenState::Working
        );
        assert_eq!(
            generic_reading(counts(9, QUIET_SAMPLES_BEFORE_IDLE)).state,
            ScreenState::Idle
        );
        assert!(!generic_reading(counts(9, 9)).anchored);
    }

    /// Kinds without a dedicated reader ignore what their screen shows,
    /// even a screen Claude's reader would read as waiting, and ask for no
    /// title. Grok's kind is one of them: only the stored launch picks Grok
    /// Build's reader (`reader_for_launch`).
    ///
    /// Why it matters: per-harness knowledge must be reached only through
    /// that harness's reader, or a generic session would inherit another
    /// agent's rules.
    #[test]
    fn kinds_without_a_dedicated_reader_use_change_counting_alone() {
        let dialog = "Do you want to proceed?\n❯ 1. Yes\n  2. No\nEsc to cancel";
        for kind in [
            AgentKind::Goose,
            AgentKind::Pi,
            AgentKind::Omp,
            AgentKind::Grok,
            AgentKind::Antigravity,
            AgentKind::Generic,
        ] {
            let reader = reader_for(kind);
            assert!(
                !reader.wants_title() && !reader.has_screen_rules(),
                "{kind:?}"
            );
            assert_eq!(
                read(kind, dialog, "[ ! ] Action Required"),
                generic_reading(counts(9, 0)),
                "{kind:?}"
            );
        }
    }

    /// Claude's working indicators are recognized by their shape, whatever
    /// the glyph, while background-task listings and finished-turn prose are
    /// not.
    ///
    /// Why it matters: the glyphs rotate every frame and have changed
    /// between versions, and Claude's background count can differ from its
    /// visible task list. The finished-turn line sits in the same place and
    /// must read idle. Compaction uses a multi-word verb and can run past a
    /// minute, so neither a one-word verb nor a seconds-only timer is required.
    #[test]
    fn claude_working_line_is_recognized_by_shape() {
        for line in [
            "✶ Imagining… (2s · thinking)",
            "· Imagining… (3s · ↓ 262 tokens)",
            "* Tempering… (48s · ↓ 2.9k tokens · thinking with high effort)",
            "  ✢ Slithering… (1m 4s · ↓ 224 tokens)",
            "✶ Two words… (2s)",
            "* Compacting conversation… (1s · ↓ 2 tokens)",
            "✻ Compacting conversation… (1m 3s · ↓ 224 tokens)",
            "✻ Waiting for 5 background agents to finish",
            "✻ Waiting for 1 background agent to finish",
            "✻ Waiting for 2 background shells to finish",
            // The broad multi-word rule deliberately accepts this reply shape
            // too; proximity to the input box does not prove a line's author.
            "- Ran the suite… (2 failures)",
        ] {
            assert!(is_claude_working_line(line, 0), "{line:?}");
        }
        for line in [
            "✻ Cogitated for 26s · done 3:41 PM",
            "● Skillette is loaded… (not a spinner)",
            "Imagining… (2s)",
            "✻ Compacting conversation for 1m 3s",
            "● Compacting conversation… (soon)",
            "● Compacting conversation… without a timer",
            "✶   … (2s)",
            "✶ Imagining… (soon)",
            "Waiting for 5 background agents to finish",
            "✻ Waiting for background agents to finish",
            "✻ Waiting for five background agents to finish",
            "✻ Waiting for 5 background agents to finish.",
            "● Waiting for 3 background",
            "  agents to finish.",
            "",
        ] {
            assert!(!is_claude_working_line(line, 0), "{line:?}");
        }
    }

    /// Claude Code 2.1.341 left the wait in the transcript after the agent
    /// finished. A one-word reply left it close enough to the prompt that
    /// Farhelm kept showing Running until more output scrolled it away.
    /// The very next sample must read idle, yet recognize either kind of
    /// fresh work below that same finished turn.
    #[test]
    fn claude_background_wait_must_be_the_last_nonblank_line_above_the_box() {
        let wait = "✻ Waiting for 1 background agent to finish";
        let finished = format!(
            "{wait}\n● Agent \"Run native.sh script\" finished · 4s\n● Done\n✻ Cogitated for 6s · done"
        );
        let notice = "  ⎿  Tip: Use /theme to change the color theme";
        let composer = "────────────────────\n❯ \n────────────────────";
        // Even with a new spinner and a notice, the old wait must still
        // be in range. An out-of-range wait would pass even before the fix.
        assert!(content_lines(&finished).len() + 2 <= CLAUDE_SPINNER_LINES_ABOVE_BOX);
        assert!(is_claude_working_line(wait, 0));
        for (above, expected) in [
            (finished.clone(), ScreenState::Idle),
            (format!("{wait}\n{notice}"), ScreenState::Idle),
            (format!("{finished}\n{wait}\n  \n"), ScreenState::Working),
            (
                format!("{finished}\n✢ Imagining… (2s · thinking)\n{notice}"),
                ScreenState::Working,
            ),
        ] {
            let screen = format!("{above}\n{composer}");
            assert_eq!(
                read(AgentKind::Claude, &screen, ""),
                Reading::anchored(expected),
                "{screen}"
            );
        }
    }

    /// The observed silent Stop callback draws a working indicator in Claude Code
    /// 2.1.310. Treat the two observed forms as work above the normal composer,
    /// while keeping the empty composer and a non-digit near miss idle. These
    /// synthetic screens exercise the reader without changing captured fixtures.
    #[test]
    fn claude_stop_hook_indicators_keep_the_composer_working() {
        let composer = "────────────────────\n❯ \n────────────────────";
        assert_eq!(
            read(AgentKind::Claude, composer, ""),
            Reading::anchored(ScreenState::Idle)
        );
        for indicator in [
            "✽ Undulating… (running Stop hook · 4s · ↓ 205 tokens · thinking with high effort)",
            "✶ Channeling… (running Stop hook · 2s · ↓ 6 tokens)",
        ] {
            assert_eq!(
                read(AgentKind::Claude, &format!("{indicator}\n{composer}"), ""),
                Reading::anchored(ScreenState::Working),
                "{indicator:?}"
            );
            assert_eq!(
                read(AgentKind::Claude, indicator, ""),
                generic_reading(counts(9, 0)),
                "a hook indicator alone does not establish a Claude composer"
            );
            assert_eq!(
                read(
                    AgentKind::Claude,
                    &format!("{indicator}\na\nb\nc\nd\ne\nf\n{composer}"),
                    "",
                ),
                Reading::anchored(ScreenState::Idle),
                "the hook form must stay within the existing composer window"
            );
        }
        for indicator in [
            "✶ Channeling… (running Stop hook · soon)",
            "✶ Channeling… (running Stop hook · ２s)",
            "✶ Channeling… (running SessionStart hook · 2s)",
            "✶ Channeling… (running Stop hook 2s)",
            "Channeling… (running Stop hook · 2s)",
            "✶   … (running Stop hook · 2s)",
            "✶ Channeling (running Stop hook · 2s)",
        ] {
            assert_eq!(
                read(AgentKind::Claude, &format!("{indicator}\n{composer}"), ""),
                Reading::anchored(ScreenState::Idle),
                "{indicator:?}"
            );
        }
    }

    /// A Claude screen with none of the anchors falls back to change
    /// counting, unanchored.
    ///
    /// Why it matters: an unrecognized screen must not be guessed at from
    /// the rules; the fallback keeps the pre-reader behavior and is what the
    /// sampler reports as rule drift.
    #[test]
    fn unrecognized_claude_and_codex_screens_fall_back_to_change_counting() {
        for kind in [AgentKind::Claude, AgentKind::Codex] {
            assert_eq!(
                read(kind, "some shell output\n$ ", "sh"),
                generic_reading(counts(9, 0)),
                "{kind:?}"
            );
        }
    }

    /// Codex's title alone decides working while prose streams, and a
    /// waiting title wins over a working widget.
    ///
    /// Why it matters: Codex draws no on-screen working indicator while it
    /// streams a reply, so without the title a streaming turn reads idle;
    /// and a question queued mid-turn is the interaction the user is asked
    /// for, even while a tool still runs.
    #[test]
    fn codex_title_decides_streaming_work_and_waiting_wins() {
        let composer = "• Running the requested command.\n› Ask Codex to do anything\n  footer\n  ? for shortcuts";
        assert_eq!(
            read(AgentKind::Codex, composer, "⠏ ⠏ | codex").state,
            ScreenState::Working
        );
        assert_eq!(
            read(AgentKind::Codex, composer, "codex").state,
            ScreenState::Idle
        );
        let queued = "• Working (2s • esc to interrupt)\n• Queued follow-up inputs\n  ? 1 question\n    shift+← to answer\n› Ask Codex to do anything\n  footer";
        assert_eq!(
            read(AgentKind::Codex, queued, "⠙ task | codex").state,
            ScreenState::Waiting
        );
        assert_eq!(
            read(
                AgentKind::Codex,
                composer,
                "[ ! ] Action Required | task | codex"
            )
            .state,
            ScreenState::Waiting
        );
    }

    /// Question-shaped text in an unsent draft must not request attention.
    /// The same two rows above the editor are still a real queued question,
    /// including when a long draft pushes them outside the screen's last rows.
    #[test]
    fn codex_queued_questions_exclude_unsent_drafts() {
        let marker = "  ? 1 question\n    shift+← to answer";
        let draft = format!("• Done\n› Please explain this UI\n{marker}\n  footer");
        assert_eq!(
            read(AgentKind::Codex, &draft, "codex").state,
            ScreenState::Idle
        );
        let question = format!(
            "• Working\n{marker}\n› my draft\n{}",
            "  continuation\n".repeat(10)
        );
        assert_eq!(
            read(AgentKind::Codex, &question, "codex").state,
            ScreenState::Waiting
        );
    }

    /// Codex's composer is recognized by where it sits, whatever the user
    /// typed into it, and a transcript echo of a submitted prompt is not it.
    ///
    /// Why it matters: an unrecognized composer falls back to change
    /// counting, and then every edit of an unsent draft and every sparkle
    /// frame reads as work — the idle noise this reader removes.
    #[test]
    fn codex_composer_is_recognized_by_layout_not_content() {
        assert!(codex_has_composer(&[
            "› Ask Codex to do anything",
            "  footer"
        ]));
        assert!(codex_has_composer(&[
            "› 1. Fix the bug",
            "  2. Then the docs",
            "  footer"
        ]));
        assert!(codex_has_composer(&["⠁", "› ⠂draft", "⠄", "  footer"]));
        assert!(codex_has_composer(&[
            "› a long draft that wraps",
            "  onto a second row",
            "  and a third row",
            "  and a fourth row",
            "  and a fifth row",
            "  and a sixth row",
            "  status line",
            "  ? for shortcuts",
        ]));
        assert!(
            !codex_has_composer(&["› Run this command", "• Running it now.", "  └ done"]),
            "a transcript echo is followed by the agent's reply"
        );
        assert!(!codex_has_composer(&["  footer only"]));
    }

    /// A Codex menu with its last option highlighted reads waiting even when
    /// the option above it wraps onto a continuation row, and with no title
    /// to go on.
    ///
    /// Why it matters: Codex is a first-class harness (R-X67KB), and the
    /// permission dialog's second option is long enough to wrap in an
    /// 80-column terminal. With the highlight on the last option,
    /// the row right above it is then that continuation, and a check of only
    /// that row read the dialog as an idle numbered draft. The title usually
    /// says "Action Required" too, but a reader must not depend on it: some
    /// hosts cannot read titles.
    #[test]
    fn codex_last_option_under_a_wrapped_option_reads_waiting() {
        let menu = concat!(
            "  $ sleep 20 && echo done > marker.txt\n",
            "\n",
            "  1. Yes, proceed (y)\n",
            "  2. Yes, and don't ask again for commands that start with\n",
            "     `sleep 20 && echo done` (p)\n",
            "› 3. No, and tell Codex what to do differently (esc)\n",
            "\n",
            "  Press enter to confirm or esc to cancel",
        );
        assert_eq!(read(AgentKind::Codex, menu, "").state, ScreenState::Waiting);
    }

    /// Text that merely mentions a dialog's words is not a dialog: a draft
    /// in either agent's input, and a conversation topic in Codex's title.
    ///
    /// Why it matters: a false waiting reading moves the session up the
    /// list, dates it, and can mark it unread — the exact noise the readers
    /// exist to remove.
    #[test]
    fn dialog_words_in_a_draft_or_topic_are_not_a_dialog() {
        let codex_draft =
            "output\n› Explain the Esc to cancel shortcut\n  status line\n  ? for shortcuts";
        for draft in [
            "output\n› Explain the shortcut\n  Esc to cancel\n  status line",
            "output\n› 1. Explain the shortcut\n  Esc to cancel\n  status line",
            "output\n› 1. Explain\n  2. the shortcut\n  Esc to cancel\n  ? for shortcuts",
            // A numbered list ending the transcript sits above the composer's
            // blank padding row, never directly above the draft, so it does
            // not make a numbered draft read as a highlighted last option.
            "1. first\n2. second\n\n› 3. Explain the shortcut\n  Esc to cancel\n  status line",
        ] {
            assert_eq!(
                read(AgentKind::Codex, draft, "task | codex").state,
                ScreenState::Idle,
                "a wrapped draft row in the footer position is still the user's text: {draft:?}"
            );
        }
        assert_eq!(
            read(AgentKind::Codex, codex_draft, "task | codex").state,
            ScreenState::Idle
        );
        let topic = "Fix Action Required banner | codex";
        assert_eq!(
            read(AgentKind::Codex, codex_draft, topic).state,
            ScreenState::Idle
        );
        assert_eq!(
            read(AgentKind::Codex, codex_draft, &format!("⠋ {topic}")).state,
            ScreenState::Working
        );
        for prefix in CODEX_ACTION_REQUIRED_TITLES {
            assert_eq!(
                read(
                    AgentKind::Codex,
                    codex_draft,
                    &format!("{prefix} | task | codex")
                )
                .state,
                ScreenState::Waiting,
                "{prefix}"
            );
        }
        let claude_draft =
            "● done\n────────\n❯ what does Esc to cancel do\n────────\n  user@host:~/work";
        assert_eq!(
            read(AgentKind::Claude, claude_draft, "").state,
            ScreenState::Idle
        );
        // A draft that wraps puts rows between the `❯` row and the box's
        // closing rule; the box must still be recognized.
        let wrapped_draft =
            "● done\n────────\n❯ what does Esc to\n  cancel do\n────────\n  user@host:~/work";
        assert_eq!(
            read(AgentKind::Claude, wrapped_draft, "").state,
            ScreenState::Idle
        );
    }

    /// The drift tests' screen seam reads only the tail the sampler keeps: the last [`SAMPLE_TAIL_BYTES`] of the
    /// screen once trailing blank rows are trimmed.
    ///
    /// Why it matters: the drift tests read a real agent's whole screen and use this seam to say what the sampler
    /// concludes from it. A seam that read more than the sampler could pass on an anchor the sampler never sees.
    ///
    /// Specified: a Codex model picker reads `Unknown` through the seam while its heading is inside the tail, even
    /// with a tall terminal's empty rows below the footer; with the heading pushed more than the tail's size above the
    /// footer, the reader still reads `Unknown` from the whole screen, but the seam does not.
    #[test]
    fn the_screen_seam_reads_only_the_sampled_tail() {
        let menu = "› 1. Model A   Fast.\n  2. Model B   Thorough.\n\n  enter select · esc back";
        let near = format!("  Select Model and Effort\n\n{menu}");
        assert_eq!(
            read_screen_for_test(LaunchHarness::Codex, &near, "codex"),
            Reading::anchored(ScreenState::Unknown)
        );
        let padded = format!("{near}{}", "\n".repeat(SAMPLE_TAIL_BYTES));
        assert_eq!(
            read_screen_for_test(LaunchHarness::Codex, &padded, "codex"),
            Reading::anchored(ScreenState::Unknown)
        );

        let filler: String = (0..80)
            .map(|n| format!("  note {n:02}: {}\n", "x".repeat(60)))
            .collect();
        assert!(filler.len() > SAMPLE_TAIL_BYTES);
        let far = format!("  Select Model and Effort\n{filler}\n{menu}");
        // Premise: the reader recognizes the picker when handed the whole screen, so only the trim can change the
        // seam's answer below.
        assert_eq!(
            read(AgentKind::Codex, &far, "codex"),
            Reading::anchored(ScreenState::Unknown)
        );
        assert_ne!(
            read_screen_for_test(LaunchHarness::Codex, &far, "codex").state,
            ScreenState::Unknown
        );
    }

    /// A reader whose reading is decided by the title alone, so that whether a title reached it is visible.
    struct TitleDecides {
        wants_title: bool,
    }

    impl ScreenReader for TitleDecides {
        fn wants_title(&self) -> bool {
            self.wants_title
        }

        fn read(&self, _counts: SampleCounts, screen: &Screen<'_>) -> Reading {
            Reading::anchored(if screen.title.is_empty() {
                ScreenState::Idle
            } else {
                ScreenState::Working
            })
        }
    }

    /// The screen seam hands a reader the title only when the reader asks for it, as the ticker does.
    ///
    /// Why it matters: the ticker fetches no title for a reader that does not want one, so a seam that passed the
    /// title anyway could read a screen differently from the sampler. Every real reader that ignores the title also
    /// does not ask for it, which is why a reader built for the test shows the gate.
    ///
    /// Specified: a reader that does not want the title is read with an empty one, and one that wants it gets it;
    /// through Codex's reader, a Braille spinner title on an idle composer reads anchored `Working` and a plain title
    /// anchored `Idle`; a screen no reader recognizes reads unanchored `Working`, never a change-counting `Idle`.
    #[test]
    fn the_screen_seam_hands_the_title_only_to_readers_that_ask() {
        let screen = "anything";
        let spinner = "⠋ task | codex";
        assert_eq!(
            read_as_ticker(&TitleDecides { wants_title: false }, screen, spinner).state,
            ScreenState::Idle
        );
        assert_eq!(
            read_as_ticker(&TitleDecides { wants_title: true }, screen, spinner).state,
            ScreenState::Working
        );

        let composer = "• Done.\n› Ask Codex to do anything\n  footer\n  ? for shortcuts";
        assert_eq!(
            read_screen_for_test(LaunchHarness::Codex, composer, spinner),
            Reading::anchored(ScreenState::Working)
        );
        assert_eq!(
            read_screen_for_test(LaunchHarness::Codex, composer, "codex"),
            Reading::anchored(ScreenState::Idle)
        );
        assert_eq!(
            read_screen_for_test(LaunchHarness::Custom, screen, spinner),
            Reading {
                state: ScreenState::Working,
                anchored: false,
            }
        );
    }
}
