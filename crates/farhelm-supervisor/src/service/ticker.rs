//! The supervisor's own heartbeat: one periodic task, started by `serve`,
//! that advances the work nobody should have to ask for — activity
//! sampling, conversation capture, and the dead-tab reap (R-X6VMT's "A tab
//! whose process exits on its own is reaped silently"; listing paths are
//! reads that must not carry the side effect).
//!
//! The reap also has an event to ride, so that an exited tab does not wait
//! up to a whole interval for the next tick: a terminal host's runtime
//! announces its program's exit on the supervisor's liveness notifier
//! (`crate::hosts::LivenessNotifier`), and the task wakes on that (see
//! [`start_ticker`]). Passing unavailability changes also wake the
//! re-adoption task, so recovering an agent's or tab's host need not wait
//! for a periodic tick. The periodic tick remains the fallback for a close
//! a busy session put off.
//!
//! # Timer-owned reconciliation
//!
//! The timer observes launch outcomes without a polling helm and backs up the
//! independent file watcher that applies hook reports promptly (`report_watch`).
//! Lists and rename replies read that state, plus fresh terminal liveness and
//! tabs: launch-error classification, exact-record readiness and notifications
//! may lag by one nominal tick. The liveness wake promptly commits newly dead
//! owned agent terminals, without sampling screens or sweeping the stopped
//! population.
//! Startup, reload and decision-time Restart retain their capture pass.
//! There is no global pass lock or reply-driven coalescing.
//!
//! # The sampling rule
//!
//! Keep sampling off the terminal input path (R-4MQ7F). Two things enforce
//! that here.
//!
//! - [`start_ticker`] is called from exactly one place (`serve`), the
//!   sample pass from exactly one place (this task), and nothing on the
//!   attach, input, or resize path awaits either.
//! - The tick takes its permit from [`Supervisor::sampling_admission`],
//!   NOT from the request-handling `admission` semaphore. Sharing the
//!   latter looked reasonable — the same kind of terminal work — and was a SPEC
//!   violation: periodic work holding a request permit can park
//!   `handle_control`, and with it the connection read loop that
//!   dispatches keystrokes. That field's docs carry the full argument.
//!
//! The ticker alone advances a session's last activity time (R-R1Z4Y).
//! Creation seeds it with `created_at`, restart reloads it verbatim and
//! listings read only the published cell. Keep every newer observation,
//! even seconds apart. A short answer may have no other evidence to
//! publish when the session goes idle. Steady work waits for the shared
//! flush (R-3YG7J). As with capture, `may_record` gates the durable write.
//!
//! Stable list ordering has its own `last_work_started_at` key. Only a
//! known idle/waiting-to-running transition with changed normalized output
//! advances it, immediately and independently of the activity-age quantum.
//! Pending writes retain their exact key so retry timing cannot reorder work.
//!
//! Report refresh applies the store's write-standing and generation checks
//! before changing durable readiness. Its per-session claim keeps a refresh
//! from overwriting a newer report while the ticker and Restart overlap.
//!
//! # What the samples are for
//!
//! This module measures and stores; it does not classify. Each successful
//! capture is handed to the session kind's screen reader
//! (`agent_kind::screen_reader`), which turns the screen plus this
//! module's change-counting history — how many of the session's own
//! consecutive samples showed nothing new — into a reading, and
//! `service::status::live_status` maps the stored reading onto the wire.
//!
//! Keeping the rules in the readers rather than here is what lets the whole
//! classification be unit-tested against hand-built screens and counts. Keeping them
//! expressed in SAMPLES rather than seconds is what keeps this task free
//! to be late — under a budgeted round robin its cadence is a function of
//! how many sessions are live, and a classification that read a clock
//! would silently turn that population into a status. See
//! [`ActivitySample`]'s own docs, which carry the argument.
//!
//! Being free to be late is not the same as being free to run flat out.
//! The loop's own deadline is ANCHORED so a pass that takes part of its
//! interval does not push every later tick later, and it is floored so a
//! pass that OVERRUNS its interval is not followed instantly by the next
//! one — which is what a supervisor too loaded to keep up would otherwise
//! do, starting passes as fast as it could finish them.
//! [`next_deadline`] is both rules, as a pure function, for the same
//! reason the thresholds live in `status`: it can then be asserted rather
//! than timed.
//!
//! # Shutdown contract
//!
//! [`start_ticker`] returns a [`TickerHandle`] that OWNS the task. In
//! production `serve` holds it for the process's life; if `serve` is ever
//! cancelled or unwound the handle drops and the task stops. The task
//! additionally holds only a `Weak<Supervisor>`, so a supervisor dropped
//! out from under it ends the loop cleanly rather than keeping a whole
//! state directory, its terminal hosts' runtimes, and SQLite connection alive for as long
//! as the runtime lives.
//!
//! Dropping the handle does NOT abort the task. An abort could land
//! anywhere, including inside a capture pass between a durable write and
//! the in-memory state that mirrors it, so the stop is COOPERATIVE and the
//! places it is honoured are chosen:
//!
//! - At the top of the loop, before sleeping.
//! - Between individual pending work-start retries and terminal samples. A
//!   retry keeps its lifecycle claim through its generation-fenced SQLite
//!   write; a sample keeps its screen read and the write that follows it
//!   whole.
//! - Between individual sessions of the activity flush that ends each pass
//!   ([`flush_held_activity`]), and of the publish for sessions found ended
//!   (`publish_held_for_ended`). One session's publish and its durable write
//!   stay whole; held advances a stopped ticker never reached are lost with
//!   the process (see the flush for what that costs).
//! - NOT inside any of these operations. Splitting one could separate a
//!   durable write from the in-memory state that mirrors it.
//! - NOT during a conversation-capture pass: once begun, its durable writes
//!   and in-memory mirrors complete together before shutdown returns.
//!
//! So the retry phase adds at most the lifecycle wait and SQLite write for
//! one entry before honoring a stop. The sampling phase adds one screen capture
//! and its immediate work-start write, and the activity publishes one
//! activity write; an already-started conversation pass must also finish.
//! It is NOT "the next await point", which the first version of this doc
//! claimed while the code only checked at the top of the loop.
//!
//! The handle also owns the independent report watcher. Its drain does not
//! delay sampling; it finishes an in-flight admission before stopping, while
//! a closed supervisor lifetime channel ends an idle watch without another event.
//!
//! `TickerHandle::shutdown` waits for both tasks to actually be gone and
//! fails if it panicked, so "no leaked task" and "the ticker did not die
//! screaming" are both assertions rather than hopes. In production
//! `TickerHandle::watch` is what turns the same information into a loud
//! log line — see `serve`.
//!
//! Automatic tab closes are supervisor-owned work, separate from those tasks.
//! Stopping the ticker prevents new closes but does not join teardown already
//! started. Each close retains its session's lifecycle claim until completion,
//! or until runtime drop, as an explicit close does after caller cancellation.

use super::core::{SessionEntry, Supervisor};
use super::launch_artifacts::cleanup_error_once;
use super::status::observe_entry;
use crate::agent_kind::screen_reader::{
    QUIET_SAMPLES_BEFORE_IDLE, Reading, SAMPLE_TAIL_BYTES, SampleCounts, Screen, ScreenReader,
    ScreenState, reader_for_launch,
};
// The sampler picks a reader by stored launch; only the test helpers go by kind alone.
#[cfg(test)]
use crate::agent_kind::screen_reader::reader_for;
use crate::hosts::HostTerminal;
use crate::store::LastOutcome;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use terminal_host::protocol::Size;
use tokio::sync::oneshot;
use tracing::{debug, error, warn};

/// How often the supervisor's periodic task fires in production.
///
/// Chosen against the helm's 3-second `ListSessions` drain of the time
/// rather than independently: a ticker SLOWER than the drain would leave
/// drains answering from samples nothing had refreshed since the previous
/// one, while a much faster one would spend work producing samples no
/// reader ever gets to see. The helm's backstop poll has since become
/// thirty seconds (protocol 95), and what a sample finds now reaches it
/// through the change hint the sample itself sends, so two seconds is
/// simply how promptly a status transition is noticed.
///
/// ## What this interval is, and is not, a bound on
///
/// It is the period of the TASK, not of any one session's sampling. A
/// live session is sampled once every `ceil(live / SAMPLE_TAIL_BUDGET)`
/// ticks, so its own refresh period is
/// `ceil(live / budget) × interval`, plus however long each round's work
/// takes. An earlier version of this doc promised a drain would find a
/// sample "no older than one interval"; that was only ever true below the
/// budget, and it is not what anything depends on.
///
/// Nothing depends on it because the classification does not read a clock
/// at all: `status::live_status` counts a session's OWN consecutive
/// unchanged samples ([`ActivitySample`]), so a longer effective period
/// makes a transition arrive later without ever making it wrong. Screen
/// freshness — what a reader recognizes prompts in — has the same
/// population-dependent bound, with the same consequence: a prompt that
/// appeared is noticed at the session's next sample, whenever that is.
///
/// Hook report pickup does not wait for this interval: the independent file
/// watcher applies reports promptly, and the tick remains its backstop.
///
/// Overridable per supervisor through [`crate::service::SupervisorSeams`],
/// which is how tests get a cadence measured in milliseconds.
pub(crate) const TICKER_INTERVAL: Duration = Duration::from_secs(2);

/// How many terminal tails one tick may read.
///
/// Each tail renders a host's screen to text and runs the agent's screen
/// reader over it, so an unbounded pass would make the ticker's per-tick
/// work scale with the number of live sessions. Sessions past the budget are not skipped,
/// they are DEFERRED: the pass resumes where the previous one stopped, so
/// a live session is sampled once every `ceil(live / budget)` ticks rather
/// than every tick. With more live sessions than the budget allows,
/// the sampler can take longer to notice a status transition.
const SAMPLE_TAIL_BUDGET: usize = 16;

/// Minimum advance for the periodic flush of ongoing work, also the
/// interval between flushes (R-RRR6Z). The immediate publishes bypass
/// both limits.
///
/// This is a rate limit, not a precision choice, and the two costs it
/// bounds are worth spelling out separately because they scale
/// differently and neither is local to this file.
///
/// Every publish costs an `UPDATE` against the session's row
/// ([`SessionStore::record_activity`]), so a field that moved on every
/// sample would be a write per active session per two seconds, forever,
/// for a value nobody reads that fast.
///
/// The other is the helm's refresh. The helm detects a changed session by
/// comparing the whole serialized `SessionInfo` against what its cache
/// holds (`farhelm-helm`'s `replace_host_sessions`), and each refresh
/// that finds anything different costs it a re-read and comparison of
/// everything it pushes to every connected window, work that grows with the
/// fleet. That wake is coalesced per refresh, not per session, but a
/// per-session quantum alone does not keep it rare at scale: with N busy
/// sessions, N stamps cross it every minute, spread across the sampler's
/// rotation, so a host of hundreds of working agents produced a changed
/// refresh about once a second (`lore/2026-11-26-desktop-idle-cpu.md`).
/// This quantum is therefore ALSO the period of the fleet-wide flush:
/// steady drift is held and published once per quantum for all sessions
/// together ([`flush_held_activity`]), while a sample that already hints
/// for its session publishes that session's advance at once
/// ([`publish_held_activity`]). A working fleet then costs the helm one refresh a
/// minute for activity, and an otherwise settled fleet wakes on real
/// changes only.
///
/// Applying the same limit at idle would lose short answers from the
/// unseen comparison. The age shown for a session that is still
/// working can lag reality by up to about two quanta (the gate, then the
/// wait for the flush), plus the sampler's rotation period once more than
/// [`SAMPLE_TAIL_BUDGET`] sessions are live. A session that goes idle,
/// starts waiting or ends publishes when the ticker sees it, so an idle,
/// waiting or ended row's age, and the unseen dot only idle rows show, are
/// not delayed by the flush. That is the right trade for a rendered age and
/// would not be for a status.
pub(crate) const ACTIVITY_STAMP_QUANTUM: Duration = Duration::from_secs(60);

/// Decide whether the periodic flush may publish an observation.
/// A smaller advance stays held for a later sample or a session end.
///
/// A `now` that is EARLIER than `stored` also yields `None`, which is the
/// case a host clock stepped backwards produces. Refusing to move
/// backwards here (and again, durably, in
/// `SessionStore::record_activity`'s SQL predicate) keeps a visibly busy
/// session's displayed age from sliding backwards because NTP corrected
/// the clock.
fn advanced_activity_stamp(stored: i64, now: i64, quantum: i64) -> Option<i64> {
    (now.saturating_sub(stored) >= quantum).then_some(now)
}

/// What folding one successful capture concluded, as the sampler needs it
/// to date activity and order the session list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Observation {
    /// Whether the screen differs from this run's previous capture in a way
    /// that counts as output. A resize's redraw and changes during
    /// Restart's startup don't count (R-R1Z4Y). A recognized screen
    /// answers for itself.
    pub(crate) changed: bool,
    /// The reading this sample may count as a transition away from: the
    /// previous stored reading of this run, or `None` until a sample has
    /// established a baseline.
    pub(crate) prior: Option<Reading>,
    /// This sample's reading, or `None` when it says nothing about the
    /// agent: the reader recognized a screen that does not tell (a menu the
    /// user opened), or did not recognize a frame taken for a resize's redraw
    /// (see [`ActivitySample::note_size`]). The previous reading then stands
    /// and nothing transitions.
    pub(crate) fresh: Option<Reading>,
}

impl Observation {
    /// Whether this sample advances the session's last-activity stamp, and
    /// with it the age a row shows and the helm's unseen comparison.
    ///
    /// Recognized work refreshes it on every sample. Change counting
    /// needs actual changes after startup (see [`Self::changed`]), since
    /// it also reads working for a few quiet samples before it decays.
    /// Waiting sets it once, when it
    /// begins, so a question left unanswered for three hours shows three
    /// hours. Idle never does, which is what keeps an agent's own idle-time
    /// redraws from making an untouched session look recent and unread.
    /// A baseline sample never dates anything (see [`Self::prior`]).
    pub(crate) fn dates_activity(&self) -> bool {
        let (Some(prior), Some(fresh)) = (self.prior, self.fresh) else {
            return false;
        };
        match fresh.state {
            ScreenState::Working => fresh.anchored || self.changed,
            ScreenState::Waiting => prior.state != ScreenState::Waiting,
            ScreenState::Idle | ScreenState::Unknown => false,
        }
    }

    /// Whether this sample begins a new work burst, which moves the session
    /// up the recently-active order.
    ///
    /// Idle to working, anything to waiting (a question for the user is
    /// work the user should see), and waiting to working (the user
    /// answered). Continued work, a redraw of the same question, and
    /// finishing do not. Both sides must be readings of this run's
    /// successful samples, for the reason [`Self::prior`] gives.
    pub(crate) fn starts_work(&self) -> bool {
        let (Some(prior), Some(fresh)) = (self.prior, self.fresh) else {
            return false;
        };
        matches!(
            (prior.state, fresh.state),
            (
                ScreenState::Idle | ScreenState::Waiting,
                ScreenState::Working
            ) | (
                ScreenState::Idle | ScreenState::Working,
                ScreenState::Waiting
            )
        )
    }
}

/// Permits in [`Supervisor::sampling_admission`] — see that field's docs
/// for why the ticker may not draw on the request semaphore at all.
///
/// One, because there is exactly one ticker and its captures are
/// sequential. It is a real limiter rather than a formality only for a
/// future second sampler; what it buys today is a chokepoint a test can
/// hold in order to prove that a wedged sampler cannot delay a request.
pub(crate) const SAMPLING_ADMISSION_PERMITS: usize = 1;

/// How many samples after a resize only set the text later samples are
/// compared with, unless the user types or pastes first (R-R1Z4Y).
///
/// Two rather than one, because the sampler reads the text before the size
/// and the program redraws some time after the resize: the first sample can
/// still hold the old text, or a redraw that is half done.
const RESIZE_BASELINE_SAMPLES: u8 = 2;

/// The last resize requested but not yet seen in a sample. A request can
/// replace another before the terminal host even sees it, so only the
/// latest target matters. A sample at an intermediate size still gets
/// its own redraw window. On a drag back to the original width, only
/// the request number distinguishes an old capture at that width from
/// a sample after the host applied the return resize.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PendingResize {
    target: Size,
    /// Zero means the host confirmed this size at re-adoption.
    /// Every caught-up sample then suffices, even before the first
    /// request from the new runtime completes.
    request: u64,
    /// Input arrived after the request. Seeing this size must not start
    /// ignoring output again, even if the emulator took a while to catch up.
    cleared: bool,
}

/// What the sampler last observed on one session's agent terminal.
///
/// Stored per entry (see [`super::core::RunCells::activity`] for why there and not
/// in a map on `Supervisor`) and never persisted: it describes what THIS
/// process has watched happen, and a value restored from disk would claim
/// knowledge of a stretch of time nobody was looking.
///
/// The classification itself is the session kind's screen reader's: this
/// cell only keeps the history a reader needs (counts and the previous
/// comparison text) and stores what the reader concluded, so every rule
/// lives in one place per harness rather than being half-decided here.
///
/// # Why nothing here is a timestamp
///
/// The obvious shape for "is this terminal still producing output" is an
/// instant of last change, compared by the classifier against a wall-clock
/// window. That shape is WRONG here, and the reason is [`SAMPLE_TAIL_BUDGET`]:
/// a session is sampled once every `ceil(live / budget)` ticks, so on a
/// host with more than `budget` live sessions the gap between one
/// session's OWN samples grows past any fixed window — and a terminal that
/// changed between every one of its samples would still read "quiet for
/// longer than the window" and classify idle. The status would then be a
/// function of how many OTHER sessions the host is running, which is
/// nonsense a user would experience as the column going idle as their
/// fleet grew.
///
/// Counting the session's own consecutive unchanged samples instead makes
/// the sampling cadence cancel out of the classification entirely: the
/// question becomes "how many times have I looked at THIS terminal and seen
/// nothing new", which means the same thing at any budget, any population,
/// and any interval.
#[derive(Debug, Default)]
pub(crate) struct ActivitySample {
    /// During a terminal Restart, change counting can't tell startup
    /// output from work. Keep listing Running but don't date those
    /// changes or play a sound on the way to idle (R-54KKX).
    pub(crate) restart_settling: bool,
    /// Input can end startup before any output arrives. Publish the
    /// first dated sample after it even if the session stays Running.
    publish_next_activity: bool,
    /// Whether this run has ever shown a definite YOLO permission footer. Later
    /// non-YOLO or unreadable screens cannot withdraw that evidence: a missed
    /// switch back to bypass must not leave a reassuring shield. Replacement or
    /// reload resets it; it never participates in admission or inheritance.
    pub(crate) screen_yolo: bool,
    /// Claude-only compatibility signal for UIs predating harness-neutral hints.
    pub(crate) claude_trust_prompt: bool,
    /// Current trust question, cleared by a later sample without the dialog
    /// or by a fresh run sample cell. A rename keeps the current cell.
    pub(crate) workspace_trust_prompt: bool,
    /// A reloaded terminal has no process-local screen history yet. While this
    /// is true, the list reply leaves its status provisional so the helm
    /// can keep the last cached answer until this process sees real evidence.
    /// A recognized wait is returned immediately and retires this flag.
    /// New launches start false: their initial `Running` is intentional.
    pub(crate) startup_provisional: bool,
    /// How many times this session has been sampled at all.
    ///
    /// Load-bearing rather than a statistic: the FIRST sample of a terminal
    /// establishes the baseline that later ones are compared against, and
    /// must not itself count as output. Without this, every session would
    /// look busy the moment it was first looked at — including one that
    /// has sat at a shell prompt untouched since a reboot. The classifier
    /// reads it as "has this terminal been watched twice yet", which is the
    /// question [`ActivitySample::unchanged_streak`] cannot answer on its
    /// own (a streak of zero means both "never compared" and "just
    /// changed").
    pub(crate) samples: u64,
    /// How many consecutive COMPARISONS have found the screen unchanged,
    /// reset to zero by any observed change.
    ///
    /// The decay signal `status::live_status` turns into idle. Counted in
    /// this session's own samples rather than in seconds — see the type's
    /// own docs for why a wall-clock window is the wrong shape under a
    /// budgeted round robin.
    ///
    /// Only ever incremented by a comparison, so the first sample of a
    /// terminal leaves it at zero: there was nothing to compare against, and
    /// counting that as quiet would start every session's decay one step
    /// in. Text that differs as a resize's redraw is skipped: it neither
    /// adds to the streak nor ends it (see [`ActivitySample::note_size`]).
    pub(crate) unchanged_streak: u64,
    /// The screen text compared with the preceding sample, bounded to
    /// [`SAMPLE_TAIL_BYTES`]. `None` before the first sample.
    pub(crate) comparison: Option<String>,
    /// The terminal's size at the latest sample, or `None` before the first.
    size: Option<Size>,
    /// Size changes actually applied by the emulator at that sample.
    /// Two can reflow the screen and leave the dimensions unchanged.
    /// Unknown until the first sample from this runtime.
    resizes: Option<u64>,
    /// Kept even before the first sample, when an attach can already
    /// have resized a reloaded terminal and the user can already type.
    pending_resize: Option<PendingResize>,
    /// How many of the coming samples are still a new starting point after a
    /// size change; see [`ActivitySample::note_size`].
    resize_baselines: u8,
    /// The latest reading that said something about the agent. Before a
    /// sample arrives the cell has its default. A "can't tell" screen
    /// (`ScreenState::Unknown`) leaves the previous reading in place.
    ///
    /// Stored rather than recomputed per reply: replies read it and never
    /// run a reader, and the reading is a function of the capture, which is
    /// not retained.
    pub(crate) reading: Reading,
    /// Whether [`Self::reading`] came from a successful sample of this run,
    /// so that the next sample may count as a transition away from it.
    ///
    /// Starts false on a new or reloaded run. The first recognized sample
    /// may see a question that has been on screen for hours. Treating that
    /// sample as a transition into `Waiting` would move the session to the
    /// top of its group and make it read "just now" after every restart.
    transition_ready: bool,
    /// Whether this run already logged that its dedicated screen reader
    /// fell back to change counting. Once per run, so a vendor UI change
    /// that breaks the rules shows up in the log without flooding it.
    fallback_logged: bool,
    /// How many consecutive samples of this run the dedicated reader fell
    /// back on. The log waits for a streak so that a half-drawn frame while
    /// the agent starts up does not read as the vendor's UI having changed.
    fallback_streak: u64,
    /// Newest work-start key whose generation-conditional durable write has
    /// not succeeded yet.
    ///
    /// A write failure keeps the same key for the next visit; a later proven
    /// burst replaces it with the newer key. Lifecycle replacement transfers
    /// this accepted history into a fresh sample without carrying over the
    /// old screen or allowing late observations from an obsolete entry.
    pub(crate) pending_work_started_at: Option<i64>,
    /// A work start observed while another operation held the session's
    /// lifecycle claim, not yet checked against the current run.
    ///
    /// The sampler never waits for that claim: Stop, Restart and Delete hold
    /// it for seconds, and the sample pass is serial, so waiting would freeze
    /// status for every session on the host (R-1QVQG). The observation is
    /// parked here instead and completed by a later pass once the claim is free, which then does the
    /// same current-run check and key reservation an immediate write does.
    /// Run-scoped on purpose: [`ActivitySample::replacement`] does not carry
    /// it, so an unverified observation of an old run dies with that run.
    deferred_work_start: bool,
    /// A directly integrated agent's last informative status this run, as a
    /// screen state, for [`direct_work_starts`]: the runtime's status plays
    /// the part a sampled screen's reading plays for a terminal agent.
    /// `None` until the first informative status, which is only a baseline
    /// (R-89R2Z); run-scoped like [`Self::reading`], so a restart or a
    /// supervisor restart starts from no baseline again.
    direct_state: Option<ScreenState>,
    /// A queued prompt can start work as startup ends, with Running
    /// on both sides. Remember that transition separately (R-3YG7J).
    direct_settling: bool,
    /// When a sample first recognized the agent working after the launch's
    /// first submitted line, which is where the silent-hook clock starts for
    /// an agent that reports only with a prompt (`capture::silent_hook_clock`,
    /// R-JWRWJ).
    ///
    /// An instant is the right shape here although the status must not use
    /// one (see the type's docs): this measures how long a report has been
    /// missing, not whether the terminal is still producing output. Kept with
    /// the sample so that a relaunch or a supervisor restart drops it along
    /// with the screen it was read from.
    pub(crate) work_after_input: Option<Instant>,
}

impl ActivitySample {
    /// Replace both trust hints together from one current screen. The legacy
    /// signal stays Claude-only even when another reader recognizes trust.
    fn observe_trust(
        &mut self,
        harness: Option<farhelm_proto::LaunchHarness>,
        reader: &dyn ScreenReader,
        text: &str,
    ) -> bool {
        let claude = reader.claude_trust_prompt(text);
        let workspace =
            crate::agent_kind::screen_reader::workspace_trust_prompt(harness, reader, text);
        let changed =
            self.claude_trust_prompt != claude || self.workspace_trust_prompt != workspace;
        self.claude_trust_prompt = claude;
        self.workspace_trust_prompt = workspace;
        changed
    }

    /// Latch bypass evidence for this run and notify clients only on its first sighting.
    ///
    /// A non-bypass footer is still a valid parser result, but cannot make the
    /// displayed shield safer after bypass was observed. A new run or supervisor
    /// reload resets it.
    fn observe_permission(
        &mut self,
        harness: Option<farhelm_proto::LaunchHarness>,
        text: &str,
    ) -> bool {
        if self.screen_yolo
            || harness.and_then(|harness| {
                crate::agent_kind::screen_reader::status_line_yolo(harness, text)
            }) != Some(true)
        {
            return false;
        }
        self.screen_yolo = true;
        true
    }
    /// A cell for a session nothing has looked at yet — what every
    /// freshly built [`SessionEntry`] starts with.
    ///
    /// Handed out pre-wrapped because the wrapper is part of the contract:
    /// a rename SHARES this `Arc` while a relaunch mints a new one, and a
    /// constructor returning a bare value would let a call site quietly
    /// pick the wrong side of that rule. (The timestamp cell beside it,
    /// `core::SessionCells::last_activity_at`, takes the opposite side on
    /// relaunch — it is session-scoped where this is run-scoped — which is
    /// exactly why each has its own named constructor.)
    pub(crate) fn unsampled() -> Arc<std::sync::Mutex<ActivitySample>> {
        Arc::new(std::sync::Mutex::new(ActivitySample::default()))
    }

    /// Start a reloaded run without treating a live terminal as evidence
    /// that its agent is producing output right now.
    pub(crate) fn reloaded() -> Arc<std::sync::Mutex<ActivitySample>> {
        Arc::new(std::sync::Mutex::new(ActivitySample {
            startup_provisional: true,
            ..ActivitySample::default()
        }))
    }

    /// Reset run evidence while preserving an already accepted durable retry.
    ///
    /// Callers hold the session lifecycle claim, as does the write path, so
    /// the copied key cannot race a newly accepted burst. The replacement owns
    /// its own cell: rejecting a late old-generation observation must not clear
    /// its retry. A pending key records history, not evidence that the new
    /// terminal has started work.
    pub(crate) fn replacement(
        previous: &std::sync::Mutex<ActivitySample>,
    ) -> Arc<std::sync::Mutex<ActivitySample>> {
        Arc::new(std::sync::Mutex::new(ActivitySample {
            pending_work_started_at: previous
                .lock()
                .expect("activity mutex poisoned")
                .pending_work_started_at,
            ..ActivitySample::default()
        }))
    }

    /// Fold one freshly captured screen into this sample.
    ///
    /// Change is detected by comparing screens rather than by an activity
    /// timestamp of output, because output activity counts any write to the pty — a redraw of an unchanged screen, a
    /// cursor blink from a TUI's own timer — which for status purposes is
    /// exactly the noise that would report an idle agent as working. What
    /// this can miss in exchange is output that lands and is overwritten
    /// entirely between two samples.
    ///
    /// Takes no clock, deliberately: everything the classifier needs is a
    /// count of this session's own observations (see the type's docs), and
    /// a timestamp here would only invite a wall-clock comparison back in.
    /// Returning WHETHER the screen changed is not the same concession —
    /// the caller is what owns a clock, and it dates the observation
    /// outside this type rather than inside it.
    ///
    /// `true` means a comparison against a RETAINED screen actually found
    /// a difference — the only positive evidence of output this type ever
    /// has. A terminal's first sample returns `false`: there is nothing to
    /// compare against, and treating a baseline as output would make every
    /// session look busy the moment it was first looked at.
    /// Fold a screen through the generic reader, returning whether it
    /// changed: a test convenience for the change-counting path.
    #[cfg(test)]
    pub(crate) fn observe(&mut self, tail: String) -> bool {
        self.observe_screen(reader_for(farhelm_proto::AgentKind::Generic), &tail, "")
            .changed
    }

    /// Re-adoption keeps the run's screen, dimensions and any remaining
    /// redraw samples. Only the request numbers and count of reflows
    /// start over. Replay can restore the same screen from a different
    /// checkpoint, so even an increase in the count proves nothing.
    ///
    /// A command may already have produced its entire answer at the
    /// requested size. Keep its clearance for the first recovered
    /// sample only if the host confirms that size (R-ZF624).
    pub(super) fn readopted(&mut self, adopted_size: Option<Size>) {
        self.pending_resize = self
            .pending_resize
            .filter(|pending| pending.cleared && Some(pending.target) == adopted_size)
            .map(|pending| PendingResize {
                request: 0,
                ..pending
            });
        self.resizes = None;
    }

    /// Check under the activity lock, which also orders re-adoption.
    /// The old runtime is permanently unavailable before the new one
    /// can be installed (R-4ZJMK). Its last capture or an attachment
    /// still draining on it must not change the new runtime's window.
    fn accepts(&self, terminal: &HostTerminal) -> bool {
        !matches!(
            terminal.liveness(),
            crate::hosts::Liveness::Unavailable { .. }
        )
    }

    /// Publish to the size watch and record the request atomically to
    /// the sampler. Otherwise its first baseline can already be at the
    /// new width and the second, redrawn frame would count as work.
    /// The callback must only queue the request, never wait for it.
    pub(super) fn queue_resize(
        activity: &std::sync::Mutex<Self>,
        terminal: &HostTerminal,
        target: Size,
        previous: Option<Size>,
        queue: impl FnOnce() -> Result<u64, crate::hosts::ResizeRefused>,
    ) -> Result<(), crate::hosts::ResizeRefused> {
        let mut sample = activity.lock().expect("activity mutex poisoned");
        let current = sample.accepts(terminal);
        let request = queue()?;
        if current {
            // During replay a same-size reattach must not restart a
            // window that typing already ended. Trust the adoption
            // size (R-ZF624) only with a matching retained screen and
            // no newer request. Before the run's first sample there
            // is no screen to compare with.
            let previous = if sample.pending_resize.is_none() && sample.size == Some(target) {
                previous.or_else(|| terminal.adopted_size())
            } else {
                previous
            };
            sample.note_resize(target, previous, request);
        }
        Ok(())
    }

    /// Start allowing for a redraw as soon as the supervisor queues a
    /// resize. The sampled size can lag behind both the request and the
    /// user's first keystroke. Without a retained sample, keep the
    /// request through replay even if the historical size matches.
    fn note_resize(&mut self, target: Size, previous: Option<Size>, request: u64) {
        // A reconnect repeating the same request must leave a cleared
        // window alone. But a drag from 80 to 40 and back to 80 is a
        // new request even if the sampler has yet to see 40.
        if let Some(pending) = &mut self.pending_resize {
            if pending.target == target {
                if pending.request != 0 {
                    pending.request = request;
                    return;
                }
                // A same-size reattach cannot postpone an already
                // confirmed resize. A different live size proves
                // this request would resize the host again.
                if previous.is_none_or(|size| size == target) {
                    return;
                }
            }
        } else if self.size.is_none_or(|last| last == target)
            && (self.resizes.is_some() || previous == Some(target))
        {
            // Before this runtime's first sample, a no-op has to
            // agree with both the host's size and any screen retained
            // across re-adoption.
            return;
        }
        self.pending_resize = Some(PendingResize {
            target,
            request,
            cleared: false,
        });
        self.resize_baselines = RESIZE_BASELINE_SAMPLES;
    }

    /// A key can echo as soon as it reaches the pump. A sample of that
    /// echo must see the window cleared. Pass only the nonblocking queue
    /// handoff here, after encoding and collecting the whole paste.
    ///
    /// Return whether the input ended a Restart's startup so the caller
    /// can hint even when the session still reads Running.
    pub(super) fn queue_user_input(
        activity: &std::sync::Mutex<Self>,
        terminal: &HostTerminal,
        queue: impl FnOnce() -> anyhow::Result<()>,
    ) -> anyhow::Result<bool> {
        let mut sample = activity.lock().expect("activity mutex poisoned");
        let current = sample.accepts(terminal);
        queue()?;
        Ok(current && sample.note_user_input())
    }

    /// Count changes again from the first key or completed paste queued
    /// for this terminal. Input alone says nothing about work (R-R1Z4Y).
    fn note_user_input(&mut self) -> bool {
        self.resize_baselines = 0;
        if let Some(pending) = &mut self.pending_resize {
            pending.cleared = true;
        }
        let settled = std::mem::take(&mut self.restart_settling);
        self.publish_next_activity |= settled;
        settled
    }

    /// Note the terminal's size at a sample, before [`Self::observe_screen`]
    /// folds that sample's text in.
    ///
    /// Opening a session or resizing its window rewraps the text on screen
    /// and makes the program redraw, which looks like output to change
    /// counting: an idle session would read running, move up the list and
    /// say that it was active just now. So once the size changed, this
    /// sample and the next one (`RESIZE_BASELINE_SAMPLES`) only replace the
    /// text later samples are compared with. Every further change starts
    /// that over unless input already cleared this resize's window. Work
    /// that starts and finishes without input within those samples can
    /// still go unnoticed.
    ///
    /// A run's first sample is already a baseline. If an attach resized
    /// the terminal before that sample, it counts as the first of the two.
    pub(crate) fn note_size(&mut self, size: Size, completed: u64, resizes: u64) {
        if self
            .pending_resize
            .is_some_and(|pending| pending.cleared && pending.target == size)
        {
            // Even a redraw window from an intermediate size ends here.
            self.resize_baselines = 0;
        } else if self.size.is_some_and(|last| last != size)
            || self.resizes.is_some_and(|last| last != resizes)
            || self
                .pending_resize
                .is_some_and(|pending| pending.request == 0)
        {
            // A drag away and back can finish between captures.
            // A coalesced request for the same size reflows nothing.
            // A confirmed size at re-adoption that differs from this
            // first sample also proves a resize since recovery.
            self.resize_baselines = RESIZE_BASELINE_SAMPLES;
        }
        // Completion at a different size means a later independent
        // resize has already overtaken this one. Don't let a clearance
        // survive to an unrelated return to the same size.
        if self
            .pending_resize
            .is_some_and(|pending| completed >= pending.request)
        {
            self.pending_resize = None;
        }
        self.size = Some(size);
        self.resizes = Some(resizes);
    }

    /// Fold one successful capture through the session's reader: update the
    /// change-counting history, then store what the reader concludes from
    /// the screen, its title, and that history.
    ///
    /// `text` is the visible grid bounded to [`SAMPLE_TAIL_BYTES`]; `title`
    /// is the terminal title, or empty when the reader did not ask for it.
    ///
    /// The startup gap of a reloaded run ends on the first sample that is
    /// fresh evidence: an observed change, a reading from recognized screen
    /// content, or a full quiet streak. A "can't tell" screen is recognized
    /// but carries no state, so it ends nothing. Text that differs only as a
    /// resize's redraw ([`Self::note_size`]) is no observed change and leaves
    /// the quiet streak where it was, so an idle session stays idle and a
    /// reloaded one stays provisional. What the reader recognizes on such a
    /// sample counts as ever, but a frame it does not recognize leaves the
    /// previous reading in place: an agent recognized as idle can have a short
    /// quiet streak, from which change counting alone would conclude work. For
    /// the same reason the streak then starts out full unless that reading was
    /// working, so that the same frame seen again is no start of work either
    /// (R-XBHY2).
    pub(crate) fn observe_screen(
        &mut self,
        reader: &dyn ScreenReader,
        text: &str,
        title: &str,
    ) -> Observation {
        let mut changed = false;
        let mut redrawn = false;
        let redraw = self.resize_baselines > 0;
        self.resize_baselines = self.resize_baselines.saturating_sub(1);
        if self.samples > 0 {
            match self.comparison.as_deref() {
                Some(previous) if previous == text => self.unchanged_streak += 1,
                // Taken for the redraw: neither output nor quiet.
                Some(_) if redraw => redrawn = true,
                Some(_) => {
                    self.unchanged_streak = 0;
                    changed = true;
                }
                // No retained screen to compare against, which only the first
                // sample has (and that one is not counted here): this sample
                // only establishes the baseline — it is not evidence that
                // anything changed.
                None => self.unchanged_streak = 0,
            }
        }
        self.comparison = Some(text.to_string());
        self.samples += 1;
        let prior = self.transition_ready.then_some(self.reading);
        let reading = reader.read(self.counts(), &Screen { text, title });
        let tells = reading.state != ScreenState::Unknown && (reading.anchored || !redrawn);
        let fresh = tells.then_some(reading);
        if redrawn && !reading.anchored && self.reading.state != ScreenState::Working {
            self.unchanged_streak = self.unchanged_streak.max(QUIET_SAMPLES_BEFORE_IDLE);
        }
        if let Some(reading) = fresh {
            // An unrecognized changing screen can keep a session Running
            // indefinitely. Only the first definite rest, question or
            // recognized work distinguishes it from startup (R-54KKX).
            if reading.anchored || reading.state != ScreenState::Working {
                self.restart_settling = false;
            }
            self.reading = reading;
            self.transition_ready = true;
        }
        // Only a sample that says something about the agent may end the
        // gap: a "can't tell" screen that changes or sits still is not
        // evidence of work or rest, and ending the gap on it would report
        // the default working reading nobody observed.
        if fresh.is_some_and(|reading| {
            changed || reading.anchored || self.unchanged_streak >= QUIET_SAMPLES_BEFORE_IDLE
        }) {
            self.startup_provisional = false;
        }
        Observation {
            changed: changed && !self.restart_settling,
            prior,
            fresh,
        }
    }

    /// Remember the first sample that shows the agent working after its
    /// launch's first submitted line, for the silent-hook clock
    /// ([`Self::work_after_input`]). `submitted` says whether that line had
    /// been noted before this sample's screen was captured, so a sample that
    /// the line may have come after counts for nothing. Work that was under
    /// way before the line and still shows in the next sample does count:
    /// nothing on the screen tells it from the line's own.
    ///
    /// Only recognized work counts. A changing screen is no evidence here,
    /// since the menu that a command such as `/model` opens changes it too.
    pub(crate) fn note_work_after_input(
        &mut self,
        submitted: bool,
        observation: &Observation,
        at: Instant,
    ) {
        let working = observation
            .fresh
            .is_some_and(|reading| reading.anchored && reading.state == ScreenState::Working);
        if submitted && working {
            self.work_after_input.get_or_insert(at);
        }
    }

    /// Record whether this sample's reading was a dedicated reader's
    /// fallback, and say whether to log that now: once per run, after
    /// [`QUIET_SAMPLES_BEFORE_IDLE`] fallbacks in a row. Any recognized
    /// sample, "can't tell" included, resets the streak.
    pub(crate) fn note_fallback(
        &mut self,
        observation: &Observation,
        has_screen_rules: bool,
    ) -> bool {
        // A "can't tell" screen is still one the rules recognized, so it
        // breaks a streak of unrecognized ones just as a readable screen does.
        // A resize's redraw breaks it too: a frame caught half drawn is no
        // sign that the vendor's UI changed.
        match observation.fresh {
            Some(reading) if has_screen_rules && !reading.anchored => self.fallback_streak += 1,
            _ => self.fallback_streak = 0,
        }
        let report = !self.fallback_logged && self.fallback_streak >= QUIET_SAMPLES_BEFORE_IDLE;
        self.fallback_logged |= report;
        report
    }

    /// The change-counting history as a reader receives it.
    pub(crate) fn counts(&self) -> SampleCounts {
        SampleCounts {
            samples: self.samples,
            unchanged_streak: self.unchanged_streak,
        }
    }

    /// Set this cell to a hand-chosen history and screen, reading the screen
    /// with `kind`'s reader as a sample would (or falling back to change
    /// counting when there is no screen), so classifier tests can state the
    /// case they are about without replaying the comparisons that lead to it.
    #[cfg(test)]
    pub(crate) fn set_for_test(
        &mut self,
        kind: farhelm_proto::AgentKind,
        samples: u64,
        unchanged_streak: u64,
        screen: Option<&str>,
    ) {
        self.samples = samples;
        self.unchanged_streak = unchanged_streak;
        let reading = match screen {
            Some(text) => reader_for(kind).read(self.counts(), &Screen { text, title: "" }),
            None => crate::agent_kind::screen_reader::generic_reading(self.counts()),
        };
        if reading.state != ScreenState::Unknown {
            self.reading = reading;
        }
    }
}

/// The owner of a running ticker task.
///
/// Holding this is what keeps the ticker alive, which is why `serve` binds
/// it to a name for the whole of its accept loop rather than discarding
/// it. See the module docs for the shutdown contract, including where the
/// cooperative stop is actually honoured and what it therefore bounds.
pub(crate) struct TickerHandle {
    /// Dropped (or fired) to ask the loop to stop. Never actually sent
    /// through in production — a plain drop resolves the receiver, which
    /// is the same signal — but a `oneshot` rather than a bare `Notify` so
    /// the stop is a latched fact the sampling loop can re-check between
    /// captures rather than an edge it can miss.
    _stop: oneshot::Sender<()>,
    /// Independent event-driven report drains share this owner, never the tick
    /// loop: waiting for report admission must not hold up terminal sampling.
    _report_watch: super::report_watch::ReportWatchHandle,
    /// The task, taken once by whoever observes its end.
    ///
    /// `Option` because a `JoinHandle` must never be polled after it
    /// completes, and [`TickerHandle::watch`] is polled from inside
    /// `serve`'s `select!` on every loop iteration; taking it on the first
    /// completion is what lets the second and later iterations park
    /// forever instead of panicking.
    task: Option<tokio::task::JoinHandle<()>>,
}

impl TickerHandle {
    /// Await the ticker's END and report it, loudly if it panicked; then
    /// never resolve again.
    ///
    /// It also returns, once, when the conversation report watch's task
    /// ends (that task logs its own reason); the ticker keeps running then,
    /// and the next call goes back to waiting on it. So a caller may see this
    /// resolve at most twice over the handle's life.
    ///
    /// `serve` selects on this beside `accept`, which is the only
    /// supervision a task like this can usefully get: restarting it would
    /// re-run whatever input panicked, and failing the process would take
    /// a whole host's sessions offline over best-effort bookkeeping. What
    /// is NOT acceptable is silence — a dead ticker means capture quietly
    /// stops advancing for any session nobody polls, and the first symptom
    /// would be Restart reading as unavailable where a resume was
    /// expected.
    ///
    /// Cancellation-safe: `serve`'s other arm routinely wins the race and
    /// drops this future, which only drops a borrow of the handle.
    pub(crate) async fn watch(&mut self) {
        let Some(task) = self.task.as_mut() else {
            // Already reported. Parking is what keeps this arm quiet for
            // the rest of the accept loop's life.
            std::future::pending::<()>().await;
            return;
        };
        let outcome = tokio::select! {
            outcome = task => outcome,
            () = self._report_watch.watch() => return,
        };
        self.task = None;
        match outcome {
            Ok(()) => warn!(
                "the supervisor's periodic ticker stopped while this process is still \
                 serving; conversation capture and status sampling will no longer advance \
                 on their own, only when a request drives them"
            ),
            Err(e) => error!(
                error = %e,
                "the supervisor's periodic ticker PANICKED; conversation capture and status \
                 sampling will no longer advance on their own, only when a request drives them"
            ),
        }
    }
}

#[cfg(test)]
impl TickerHandle {
    /// Stop the ticker and WAIT for its task to be gone, failing if it
    /// panicked.
    ///
    /// The determinism a test needs and production does not: after this
    /// returns, no further tick can touch the supervisor, so a test may
    /// assert that samples stopped accumulating without racing a pass that
    /// was already in flight. Production stops the ticker by dropping the
    /// handle, which asks for the same thing without waiting.
    ///
    /// The `expect` is load-bearing rather than tidiness: swallowing the
    /// `JoinError` would let a ticker that panicked on its very first tick
    /// pass every shutdown test in this file, since a panicked task is
    /// also a stopped one.
    pub(crate) async fn shutdown(mut self) {
        drop(self._stop);
        self._report_watch.shutdown().await;
        if let Some(task) = self.task.take() {
            task.await.expect("the ticker task must not panic");
        }
    }

    /// Whether the task has ended on its own.
    ///
    /// Only meaningful for the one thing that can end it without a stop
    /// signal: the last `Arc<Supervisor>` going away, which the loop
    /// notices at its next upgrade. Callers still `shutdown()` afterwards,
    /// so a task that ended by PANICKING rather than by noticing the drop
    /// fails the test instead of satisfying it.
    pub(crate) fn is_finished(&self) -> bool {
        self.task
            .as_ref()
            .is_some_and(tokio::task::JoinHandle::is_finished)
    }
}

/// Where the sampler's round robin resumes: the id of the last session it
/// sampled, or `None` to start at the head of the order.
///
/// An ID rather than an index, and [`sample_pass`]'s rotation section
/// carries the argument: an index into a re-sorted population is a position
/// that CHURN MOVES, so deletes ahead of the cursor can step over the
/// sessions behind it indefinitely. The id names a place in the order
/// instead, which nothing else appearing or disappearing can shift.
///
/// The named session need not still exist. Resuming means "the first live
/// session ordered after this one", which is well defined whether or not
/// the session it names is still there — so a deleted session's id needs no
/// cleanup and cannot strand the rotation.
type SampleCursor = Option<String>;

/// The smallest gap the ticker will ever leave between the END of one pass
/// and the START of the next, as a fraction of the configured interval.
///
/// A fraction rather than a constant duration so the rule scales with
/// whatever cadence a caller (or a test) chose: a 2-second production
/// interval and a 50-millisecond test interval want the same SHAPE of
/// recovery pause, not the same number of milliseconds. Half is
/// deliberately generous — under sustained overrun the supervisor spends at
/// least a third of its time not sampling, which is the whole point — and
/// the exact value matters little, because reaching this path at all means
/// the host is already too loaded to sample at the cadence anyone asked
/// for.
const MIN_TICK_GAP_DIVISOR: u32 = 2;

/// Where the next tick lands, given the deadline that just fired, the
/// instant the pass finished, and the configured interval.
///
/// Two rules, and they answer different failures:
///
/// - **Anchored**, not "now plus interval": the deadline advances by whole
///   intervals from its predecessor, so a pass that took 300ms of a
///   2-second cadence still fires the next tick 2 seconds after the LAST
///   one rather than 2.3 seconds later. A sleep-after-work loop makes the
///   real cadence `interval + work`, so every slow pass pushes every later
///   tick permanently later — a drift that compounds for the life of the
///   process and that nobody can see, since the only symptom is samples
///   arriving less often than the interval anyone configured.
/// - **Never sooner than [`MIN_TICK_GAP_DIVISOR`] allows**, which is what
///   the anchoring alone gets wrong. When a pass overruns its period every
///   anchored deadline is already in the past, so an anchor-only rule
///   schedules the next pass for *immediately*, forever — back-to-back
///   subprocess churn with no recovery pause, on precisely the host that is
///   already struggling. Pushing the deadline past `now` is what bounds it.
///
/// A pure function of three values, so the schedule can be tested without a
/// clock, a runtime, or a terminal (`next_deadline_*` below). That is the whole
/// reason it is not inlined into the loop: a scheduling rule verified only
/// by timing a real loop is verified by a stopwatch on a shared CI runner.
fn next_deadline(
    fired: tokio::time::Instant,
    now: tokio::time::Instant,
    interval: Duration,
) -> tokio::time::Instant {
    let mut next = fired + interval;
    if next > now {
        // On cadence: the anchor is in the future and is returned exactly,
        // whatever fraction of the interval the pass consumed. The minimum
        // gap deliberately does NOT apply here — applying it would stretch
        // the cadence of a perfectly healthy ticker whose passes merely
        // take more than half an interval, which is the drift this
        // anchoring exists to prevent.
        return next;
    }
    // Overran: skip whole intervals, so the phase survives a pass that ran
    // through several periods rather than re-anchoring on the overrun. The
    // loop is bounded by however many periods were missed.
    while next <= now {
        next += interval;
    }
    next.max(now + interval / MIN_TICK_GAP_DIVISOR)
}

/// Start this supervisor's periodic task and hand back its owner.
///
/// Called by `serve` once initialization is complete — the session map is
/// final, the socket is bound, the startup reconciliation has run — so
/// that no tick can observe a half-built supervisor. Report refresh reads only
/// durable identities and their exact reported files, not vendor directories.
///
/// The task holds a `Weak`, so this does NOT extend the supervisor's
/// lifetime; a failed upgrade is a normal, silent end to the loop.
pub(crate) fn start_ticker(sup: &Arc<Supervisor>) -> TickerHandle {
    let report_watch = super::report_watch::start_report_watch(sup);
    let interval = sup.seams.ticker_interval;
    let weak = Arc::downgrade(sup);
    // The receiving end of the host terminals' liveness notifier, taken
    // here because there is one ticker (see `Supervisor::host_liveness`).
    let mut host_changes = sup.take_host_liveness_receiver();
    let (stop_tx, mut stop_rx) = oneshot::channel();
    let task = tokio::spawn(async move {
        // Round-robin position in the sampling budget, task-local because
        // there is exactly one ticker: keeping it here rather than on the
        // supervisor means no shared state and no lock for a value only
        // this loop ever reads.
        let mut cursor: SampleCursor = None;
        // ANCHORED rather than a sleep at the end of each pass. A
        // `sleep(interval)` after the work makes the real cadence
        // `interval + work`, so every slow capture pass permanently pushes
        // every later tick later — a drift that compounds for the life of
        // the process and that no reader can see, since the only symptom
        // is samples arriving less often than the interval anyone
        // configured.
        //
        // The first tick is anchored one interval out because `serve` has
        // just run a reload and a capture pass of its own; a tick at t=0
        // would repeat that work before anything could have changed.
        //
        // The deadline is computed rather than taken from a tokio
        // `Interval`, and the reason is the overrun case none of tokio's
        // three `MissedTickBehavior`s covers. All three of them return
        // IMMEDIATELY from a `tick()` whose deadline has already passed —
        // `Skip` only decides where the NEXT deadline lands — so under
        // sustained overrun (a pass that takes longer than the interval,
        // which a loaded host with many live sessions can genuinely do)
        // every tick is already overdue by the time it is awaited and the
        // passes run back to back forever. That is a supervisor sampling as
        // fast as it can, with no pause in which anything could recover; see `next_deadline` for the rule
        // that replaces it, and for why anchoring is still what the
        // non-overrun case gets.
        let mut deadline = tokio::time::Instant::now() + interval;
        // The liveness wakeup lives in this loop, as a second arm of the same
        // `select!`, rather than in a task of its own, so reap passes stay
        // serial with the tick's. The closes they start do run on their own
        // tasks; what keeps two of them off the same corpse is the lifecycle
        // claim each takes with `try_claim` before starting, and
        // `tab_reap_inflight` caps how many run at once.
        loop {
            let wake = tokio::select! {
                _ = &mut stop_rx => break,
                _ = tokio::time::sleep_until(deadline) => Wake::Tick,
                changed = next_host_change(&mut host_changes) => Wake::HostChanged(changed),
            };
            let Some(sup) = weak.upgrade() else {
                break;
            };
            match wake {
                Wake::Tick => {
                    tick(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop_rx).await;
                    deadline = next_deadline(deadline, tokio::time::Instant::now(), interval);
                }
                Wake::HostChanged(Some(change)) => {
                    // Every change already queued is covered by this one
                    // reap, which reads each terminal's state as it is
                    // now. Inspect every drained change too: a passing
                    // unavailability may follow an exit in the same batch.
                    let mut readopt = change.liveness.may_readopt();
                    if let Some(changes) = host_changes.as_mut() {
                        while let Ok(change) = changes.try_recv() {
                            readopt |= change.liveness.may_readopt();
                        }
                    }
                    if readopt {
                        sup.readoption_wake.notify_one();
                    }
                    reap_pass(&sup, &mut stop_rx).await;
                }
                // Unreachable while the supervisor holds its sender; if it
                // ever closes, the tick alone covers host exits.
                Wake::HostChanged(None) => host_changes = None,
            }
            // A stop observed BETWEEN captures has already been taken out
            // of the channel by `stop_requested`, and a `oneshot::Receiver`
            // that has yielded its result panics when polled again — which
            // the `select!` above would do on the next iteration. Breaking
            // here is what keeps the cooperative stop from ending the task
            // by panicking instead of by returning; `try_recv` itself is
            // safe to repeat, so asking again costs nothing.
            if stop_requested(&mut stop_rx) {
                break;
            }
        }
    });
    TickerHandle {
        _stop: stop_tx,
        _report_watch: report_watch,
        task: Some(task),
    }
}

/// What woke the ticker's loop.
enum Wake {
    /// The periodic deadline: run the whole [`tick`].
    Tick,
    /// A host terminal's runtime announced a change of its liveness (its
    /// program exited, or its host ended or became unreadable); `None` when
    /// the notifier's channel closed. Passing unavailability wakes
    /// re-adoption as well as the reap.
    HostChanged(Option<crate::hosts::LivenessChange>),
}

/// The next liveness change a host terminal's runtime announced, for the
/// ticker's `select!`; pending forever once there is no channel (the
/// ticker of a supervisor whose receiver another ticker took, or a closed
/// channel). Cancel-safe, as the `select!` needs: a change is taken out of
/// the channel only when this returns it.
async fn next_host_change(
    changes: &mut Option<tokio::sync::mpsc::UnboundedReceiver<crate::hosts::LivenessChange>>,
) -> Option<crate::hosts::LivenessChange> {
    match changes {
        Some(changes) => changes.recv().await,
        None => std::future::pending().await,
    }
}

/// Reap dead tabs and commit newly dead owned agents between ticks.
///
/// A host terminal's runtime announcing that its program exited (or its host
/// ended or became unreadable; see [`start_ticker`]) runs it. The wake hints
/// first, and successful outcome changes hint again. It shares sampling
/// admission with ticks but runs neither screen sampling nor capture: a tab
/// death must not pull the fleet sweep forward. Already-terminal outcomes and
/// absent or unattributed terminals wait for the tick.
async fn reap_pass(sup: &Arc<Supervisor>, stop: &mut oneshot::Receiver<()>) {
    // A terminal's program exited, which listings show at once: an exited
    // tab drops out of its session's list before any reap, and an exited
    // agent is an exit. That is the change, whatever the reap below then
    // finds (see `hints`).
    sup.hint_sessions_changed();
    let _permit = Arc::clone(&sup.sampling_admission)
        .acquire_owned()
        .await
        .expect("sampling semaphore is never closed");
    let entries: Vec<Arc<SessionEntry>> = sup.sessions.lock().await.values().cloned().collect();
    if entries.is_empty() {
        return;
    }
    reap_dead_host_tabs(sup, &entries, stop);
    // A dead tab must not turn the wake into a fleet sweep. Only an owned
    // dead agent terminal with an unsettled outcome needs prompt persistence;
    // absent terminals and already-stopped sessions remain the timer's work.
    let newly_dead: Vec<_> = entries
        .iter()
        .filter(|entry| {
            matches!(
                *entry.run.outcome.lock().expect("outcome mutex poisoned"),
                LastOutcome::Running | LastOutcome::StopRequested
            ) && match &entry.terminal {
                Some(host) => matches!(
                    host.evidence(),
                    crate::hosts::HostEvidence::Owned { dead: true, .. }
                ),
                None => false,
            }
        })
        .cloned()
        .collect();
    if newly_dead.is_empty() {
        return;
    }
    observe_entries(sup, &newly_dead).await;
    publish_held_for_ended(sup, &newly_dead, stop).await;
}

/// Publish the held activity of every session in `entries` whose agent
/// has ENDED: no terminal at all, a program that exited, or a host that
/// ended (killed, crashed, or confirmed shut down).
///
/// The agent is read through `status::entry_evidence`, so a directly
/// integrated agent, which has no terminal, is judged by its runtime. Read
/// from the terminal alone, every live direct agent would look ended,
/// publishing on every tick that saw output and defeating the shared
/// flush (R-3YG7J).
///
/// No later sample sees an ended session. A held advance inside the
/// minute would otherwise never reach the row. Called by both
/// paths that notice an exit (the wake's `reap_pass` and the tick's
/// `sample_terminals`) after they observe outcomes, under the sampling
/// permit like every other activity writer. An unreadable host
/// (`Unattributed`) proves nothing either way, so it is left to the flush.
///
/// Checks `stop` between sessions, like the flush: after a mass exit there
/// can be one durable write per ended session, and a shutdown waits out at
/// most one of them.
async fn publish_held_for_ended(
    sup: &Arc<Supervisor>,
    entries: &[Arc<SessionEntry>],
    stop: &mut oneshot::Receiver<()>,
) {
    for entry in entries {
        if entry.session.held_activity_at.load(Ordering::Relaxed) == 0 {
            continue;
        }
        if stop_requested(stop) {
            return;
        }
        let ended = !matches!(
            super::status::entry_evidence(entry),
            super::status::TerminalEvidence::Owned(super::status::OwnedTerminal {
                dead: false,
                ..
            }) | super::status::TerminalEvidence::Unattributed
        );
        if ended {
            publish_held_activity(sup, entry).await;
        }
    }
}

/// Whether the ticker has been asked to stop.
///
/// A closed channel is the signal, because production stops the ticker by
/// DROPPING the handle rather than by sending; `try_recv` reports both
/// that and an explicit send without awaiting, which is what makes it
/// usable as a between-captures check inside an otherwise linear pass.
fn stop_requested(stop: &mut oneshot::Receiver<()>) -> bool {
    !matches!(stop.try_recv(), Err(oneshot::error::TryRecvError::Empty))
}

/// One period's work: reap dead tabs, sample a slice of the live
/// terminals, then advance conversation capture.
///
/// All three phases are periodic and sequential, so each pushes the next
/// by up to its own duration; sampling precedes capture because its
/// result is what a drain arriving mid-tick will read, while a capture
/// arriving a beat later costs nothing anybody can observe. The REAP
/// phase (inside `sample_pass`) starts bounded
/// owned work and returns without awaiting teardown. A close retains the
/// target session's LIFECYCLE claim, so an interactive lifecycle operation
/// on that same session may wait behind it; sampling and requests on other
/// sessions do not wait for that cleanup. The request
/// semaphore stays separate (see [`Supervisor::sampling_admission`]'s
/// docs for why sharing it was a SPEC violation rather than a tuning
/// question).
///
/// The permit comes from [`Supervisor::sampling_admission`], never from
/// the request semaphore: see that field's docs for why sharing it was a
/// SPEC violation rather than a tuning question.
///
/// `budget` and `stop` are parameters rather than constants read here so
/// that tests can drive an OVER-budget population without standing up
/// seventeen terminals, and can observe the cooperative stop without
/// racing the loop that owns it.
async fn tick(
    sup: &Arc<Supervisor>,
    cursor: &mut SampleCursor,
    budget: usize,
    stop: &mut oneshot::Receiver<()>,
) {
    // Preparation state is already durable; a wake lets the separate worker
    // examine only owed origins without putting Git or fsync on the ticker.
    sup.spare_builder.wake.notify_one();
    let _permit = Arc::clone(&sup.sampling_admission)
        .acquire_owned()
        .await
        .expect("sampling semaphore is never closed");
    sample_pass(sup, cursor, budget, stop).await;
    direct_agents_pass(sup, stop).await;
    if stop_requested(stop) {
        // A capture pass already in flight is shielded (it runs to
        // completion once begun), but there is no reason to START one for
        // a ticker that has been asked to stop.
        return;
    }
    sup.capture_now().await;
}

/// The direct agents' share of a tick: what a screen sample does for a
/// terminal agent, from the runtime's own status instead of a screen.
///
/// Hold the runtime's latest observation (R-R1Z4Y) and publish on a
/// change of reading, including the end of a Restart's startup. Idle
/// and Waiting also publish without a transition. An entire turn or
/// another question can fit between two ticks. Error publishes too,
/// since a failed agent may never exit. Exited can bring a final
/// observation that the earlier check for ended sessions didn't have
/// (R-3YG7J). A publish can cost one more refresh than the status
/// watch's earlier hint.
///
/// The conversation its protocol reported is committed as the
/// session's captured identity once it differs from
/// the committed one (`Supervisor::record_direct_conversation`), which is
/// what makes Restart available (R-H4XZZ). Its settled model and effort
/// are saved separately, even if its conversation hasn't changed.
/// The observer records the exit itself from the runtime's evidence
/// (`status::direct_evidence`).
/// Stops between sessions, like the sampling loop.
async fn direct_agents_pass(sup: &Arc<Supervisor>, stop: &mut oneshot::Receiver<()>) {
    use farhelm_proto::SessionStatus;
    let entries: Vec<Arc<SessionEntry>> = sup
        .sessions
        .lock()
        .await
        .values()
        .filter(|entry| entry.direct.is_some())
        .cloned()
        .collect();
    for entry in &entries {
        if stop_requested(stop) {
            return;
        }
        // One snapshot for both the activity time and the status reading,
        // so an idle transition between two reads cannot publish an
        // activity time older than the one the idle status ends.
        let Some(snapshot) = entry.direct.as_ref().map(|direct| direct.status()) else {
            continue;
        };
        let Some(core) = snapshot.core.as_ref() else {
            continue;
        };
        let at = i64::try_from(core.last_activity_ms / 1000).unwrap_or(i64::MAX);
        hold_activity(entry, at);
        let status = Some(snapshot.session_status());
        // The reading before and after this pass's status, compared below,
        // is the direct counterpart of the sampler's `status_changed`.
        let (starts, status_changed) = {
            let mut sample = entry.run.activity.lock().expect("activity mutex poisoned");
            let before = sample.direct_state;
            let starts = direct_work_starts(&mut sample, &status);
            // Keep startup evidence over a provisional Unknown, like
            // the reading itself. Reconnecting alone ends no startup.
            let settled = sample.direct_settling && !core.restart_settling;
            sample.direct_settling = core.restart_settling;
            (starts, sample.direct_state != before || settled)
        };
        if status_changed
            || matches!(
                status,
                Some(
                    SessionStatus::Idle
                        | SessionStatus::Waiting
                        | SessionStatus::Error { .. }
                        | SessionStatus::Exited { .. }
                )
            )
        {
            publish_held_activity(sup, entry).await;
        }
        if starts {
            persist_work_started(sup, entry, true).await;
        }
        sup.commit_direct_conversation(entry).await;
        if let Err(error) = sup.commit_direct_config_overrides(entry, None).await {
            warn!(
                session = %entry.info.id,
                error = %format!("{error:#}"),
                "could not save the agent's model and effort"
            );
        }
    }
}

/// Fold a directly integrated agent's current `status` into its run's
/// `sample` and say whether it begins a work burst (R-YV3H2): the same
/// transitions [`Observation::starts_work`] counts for a screen, read from
/// the runtime's status instead. Running is working, Waiting waiting and
/// Idle idle; any other status says nothing and keeps the baseline.
fn direct_work_starts(
    sample: &mut ActivitySample,
    status: &Option<farhelm_proto::SessionStatus>,
) -> bool {
    use farhelm_proto::SessionStatus;
    let fresh = match status {
        Some(SessionStatus::Running) => Some(ScreenState::Working),
        Some(SessionStatus::Waiting) => Some(ScreenState::Waiting),
        Some(SessionStatus::Idle) => Some(ScreenState::Idle),
        _ => None,
    };
    let reading = |state| Reading {
        state,
        anchored: true,
    };
    let observation = Observation {
        changed: false,
        prior: sample.direct_state.map(reading),
        fresh: fresh.map(reading),
    };
    if fresh.is_some() {
        sample.direct_state = fresh;
    }
    observation.starts_work()
}

/// Observe and commit the caller's session snapshot without sampling screens.
///
/// The ticker, liveness wake and deterministic test seam need the same
/// launch-failure precedence and generation-fenced outcome writes. Keeping
/// this phase separate lets tests advance durable state without changing
/// activity classifications or waiting for the timer. The caller decides
/// which entries to observe.
///
/// A failed artifact read defers that entry; a failed batch keeps its
/// launch evidence for the next observation. Neither failure prevents the
/// rest of the fleet from making progress.
/// Error cleanup shares its per-run success latch with Stop. Sampling admission
/// still serializes only observer passes, not those lifecycle requests.
pub(super) async fn observe_entries(sup: &Supervisor, entries: &[Arc<SessionEntry>]) {
    // Persist exit evidence while the terminal still holds it. The shared
    // observer checks launch failures first: a failed exec and an ordinary
    // exit leave the same dead terminal, but only the former must become
    // Error.
    let mut observations = Vec::new();
    let mut sentinel_hits = HashSet::new();
    let mut negative_reads = Vec::new();
    for entry in entries {
        match observe_entry(sup, entry).await {
            Ok(observed) => {
                if observed.settled_error {
                    cleanup_error_once(sup, entry).await;
                    continue;
                }
                if observed.settle_launch_reads {
                    negative_reads.push(entry);
                }
                if let Some(detail) = observed.sentinel {
                    // Stop can commit while the evidence reads are awaited.
                    // Retain provenance for the reply's current-outcome fence,
                    // not only for the store's later atomic arbitration.
                    let detail = super::launch_artifacts::LaunchError {
                        detail,
                        inferred: observed.inferred,
                    };
                    let changed = {
                        let mut cached = entry
                            .run
                            .launch_error
                            .lock()
                            .expect("launch-error mutex poisoned");
                        let changed = cached.as_ref() != Some(&detail);
                        *cached = Some(detail);
                        changed
                    };
                    if changed {
                        sup.hint_sessions_changed();
                    }
                    sentinel_hits.insert(entry.info.id.clone());
                }
                if let Some(transition) = observed.transition {
                    observations.push((entry.info.id.clone(), entry.generation, transition));
                }
            }
            Err(e) => error!(
                session = %entry.info.id, error = %format!("{e:#}"),
                "could not read this session's launch evidence; deferring its ticker exit \
                 observation rather than risking a durable misclassification from terminal state \
                 alone"
            ),
        }
    }
    if !observations.is_empty() {
        match sup.store.transition_many(observations).await {
            Ok(committed) => {
                // `transition_many` returns the current durable value when
                // a restart beat this snapshot. Mirroring that
                // value, rather than the proposed transition, prevents an
                // stale terminal's death from overwriting a fresh launch in RAM.
                for entry in entries {
                    if let Some(outcome) = committed.get(&entry.info.id) {
                        sup.mirror_committed_outcome(entry, outcome);
                    }
                }
                // A sentinel is disposable only after its Error reached
                // SQLite. Retaining it after a failed batch lets the next
                // tick retry instead of turning a real launch failure into
                // an ordinary exit.
                for entry in entries {
                    if sentinel_hits.contains(&entry.info.id)
                        && matches!(
                            committed.get(&entry.info.id),
                            Some(LastOutcome::Error { .. })
                        )
                    {
                        cleanup_error_once(sup, entry).await;
                    }
                }
            }
            Err(e) => {
                warn!(error = %format!("{e:#}"),
                    "could not record ticker-observed session outcomes; the next tick will retry");
                return;
            }
        }
    }
    // A failed transition leaves Running/StopRequested in the mirror, so its
    // negative read remains retryable. Prior terminal rows need no new write,
    // but an uncommitted error still disqualifies them from negative caching.
    for entry in negative_reads {
        if sup.may_record()
            && entry
                .run
                .outcome
                .lock()
                .expect("outcome mutex poisoned")
                .is_terminal()
            && entry
                .run
                .launch_error
                .lock()
                .expect("launch-error mutex poisoned")
                .is_none()
        {
            entry
                .run
                .launch_reads_settled
                .store(true, Ordering::Relaxed);
        }
    }
}

/// Run the observation half of a pass for tests that do not start `serve`.
///
/// Lists will no longer advance durable state. This seam deliberately
/// observes every entry using the shared ownership rules, then its caller
/// applies hook reports; it never samples screens or moves activity stamps.
#[cfg(any(test, feature = "test-seams"))]
pub(super) async fn observe_for_test(sup: &Supervisor) {
    let entries: Vec<Arc<SessionEntry>> = sup.sessions.lock().await.values().cloned().collect();
    if entries.is_empty() {
        return;
    }
    observe_entries(sup, &entries).await;
}

/// Snapshot a BUDGETED slice of the live agent terminals into their
/// entries' [`ActivitySample`] cells.
///
/// Liveness is each host runtime's own state, read from memory. Dead
/// terminals, unreadable hosts and terminal-less entries are skipped rather
/// than sampled as empty: their status is decided entirely by the durable record, so a
/// sample would be work whose result nothing consults.
///
/// # Rotation, and why it is keyed by session ID
///
/// `cursor` names the session this pass should resume AFTER, by id, and
/// the next pass starts at the first live session ordered strictly after
/// it. An earlier version carried a numeric INDEX into the sorted live
/// list, which is a different thing that only looks the same while the
/// population holds still: sessions are sorted by id, so deleting or
/// stopping a session ORDERED BEFORE the cursor shifts every later session
/// one place toward the front, and the next pass resumes one position too
/// far in. Under steady churn ahead of it — which is what a busy host does
/// all day — a session near the end of the order can be stepped over
/// indefinitely and never sampled at all, so its status simply stops
/// updating with nothing anywhere reporting a problem. An id is a position
/// in the ORDER rather than in the list, so churn moves the population
/// around it without moving it.
///
/// `None` starts at the head. Both early returns that mean "there is
/// nothing to rotate through" reset to it, including the empty-map case:
/// carrying a resume point across a population REPLACEMENT would be
/// resuming after a session that no longer exists, and while the id order
/// makes that harmless it is still not what the first pass over a fresh
/// population should do.
///
/// # Cancellation
///
/// `stop` is re-checked between individual samples — and, in the reap
/// phase this pass opens with, between individual close starts — so a
/// shutdown waits out at most one sample and its immediate write.
/// Already-started tab closes keep running independently; the pass never
/// waits for their kill grace periods. The cursor is still
/// advanced past what was actually sampled, so a resumed ticker would not
/// redo work — though in practice nothing resumes a stopped ticker.
///
/// A close the REAP phase started that fails warns (see
/// `Supervisor::try_close_tab`), because it can mean leftover processes with
/// no user-visible handle left to retry through.
///
/// Every pass ends with [`flush_held_activity`], whichever way the sampling
/// part returned, so held activity advances are published on schedule even
/// when nothing is live to sample (see [`sample_terminals`]).
async fn sample_pass(
    sup: &Arc<Supervisor>,
    cursor: &mut SampleCursor,
    budget: usize,
    stop: &mut oneshot::Receiver<()>,
) {
    sample_terminals(sup, cursor, budget, stop).await;
    flush_held_activity(sup, stop).await;
}

/// The sampling part of [`sample_pass`]: work-start retries, the tab reap,
/// outcome observation, and the budgeted round robin of terminal samples
/// described there. Returns early when nothing is live; the pass's activity
/// flush runs regardless.
async fn sample_terminals(
    sup: &Arc<Supervisor>,
    cursor: &mut SampleCursor,
    budget: usize,
    stop: &mut oneshot::Receiver<()>,
) {
    // Cloned out of the map and the lock released before anything below
    // awaits: the session mutex is never held across an await (see
    // `Supervisor`'s lock discipline).
    let entries: Vec<Arc<SessionEntry>> = sup.sessions.lock().await.values().cloned().collect();
    if entries.is_empty() {
        *cursor = None;
        return;
    }
    // Durable retry is independent of current liveness and capture. A
    // session may finish after its immediate write failed, which does not
    // invalidate the burst already observed.
    for entry in &entries {
        if stop_requested(stop) {
            return;
        }
        persist_work_started(sup, entry, false).await;
    }
    // The tick's fallback for tabs, whose exits normally wake `reap_pass` at
    // once: a close the busy session deferred, or one that failed, is
    // started again here.
    reap_dead_host_tabs(sup, &entries, stop);
    observe_entries(sup, &entries).await;
    publish_held_for_ended(sup, &entries, stop).await;

    // Running as far as its screen goes: the exit record has not been
    // processed. An unreadable host is not sampled. Nor is one still
    // catching up with its host's journal (a recovered adoption replays it
    // into the emulator after adoption returns): its screen is a past one,
    // and a sample of it would date activity and report prompts that are no
    // longer there.
    let mut live: Vec<(Arc<SessionEntry>, HostTerminal)> = entries
        .into_iter()
        .filter_map(|entry| {
            let terminal = entry.terminal.clone()?;
            let status = terminal.status();
            let alive = status.caught_up
                && matches!(
                    status.evidence(),
                    crate::hosts::HostEvidence::Owned { dead: false, .. }
                );
            alive.then_some((entry, terminal))
        })
        .collect();
    if live.is_empty() {
        *cursor = None;
        return;
    }
    // A stable order is what makes the round-robin cursor mean anything:
    // over a `HashMap`'s iteration order the budget would resample an
    // arbitrary subset every tick and starve the rest indefinitely.
    live.sort_by(|(a, _), (b, _)| a.info.id.cmp(&b.info.id));
    // Resume at the first session ordered strictly AFTER the one this
    // cursor names — a position in the id order, not an index into the
    // list, so sessions appearing or disappearing ahead of it cannot step
    // over the sessions behind it. `partition_point` finds it in one binary
    // search over the sort just applied, and an id past the end of the
    // population wraps to the head, which is what a full rotation is.
    let start = match cursor.as_deref() {
        Some(last) => {
            live.partition_point(|(entry, _)| entry.info.id.as_str() <= last) % live.len()
        }
        None => 0,
    };
    let take = budget.min(live.len());
    for offset in 0..take {
        if stop_requested(stop) {
            break;
        }
        let (entry, terminal) = &live[(start + offset) % live.len()];
        let reader = reader_for_launch(entry.info.launch.agent_type(), entry.snapshot.kind);
        // Advanced BEFORE the sample rather than after it, so a pass that
        // stops still leaves the rotation past this session: the
        // alternative would resample whatever the ticker was cut off at,
        // forever, every time a shutdown landed on the same entry.
        *cursor = Some(entry.info.id.clone());
        // Read before the text, so that a line submitted in between waits for
        // the next sample instead of claiming a screen from before it.
        let submitted = entry
            .run
            .first_input
            .lock()
            .expect("first-input mutex poisoned")
            .is_some();
        let tail = terminal.screen_tail(SAMPLE_TAIL_BYTES);
        // Read after the text: a resize that lands between the two is then
        // noted with this sample, and the redraw still falls within the
        // samples that `note_size` sets aside.
        let (size, completed, resizes) = terminal.sampled_size();
        // The title is the reader's to ask for. Codex and Grok Build use it:
        // both keep a spinner there for the whole turn.
        let title = if reader.wants_title() {
            terminal.title()
        } else {
            String::new()
        };
        // The status this session lists, before and after this sample: a
        // sample is the only thing that moves a live terminal's status (the
        // three-sample settling into idle included), so comparing across it
        // is how a status transition is noticed (see `hints`). Screen tails
        // and comparison counts change every sample and are not compared:
        // no client sees them.
        let status_before = super::status::live_status(entry);
        let (observation, report_fallback, flags_changed, after_input) = {
            let mut activity = entry.run.activity.lock().expect("activity mutex poisoned");
            if !activity.accepts(terminal) {
                continue;
            }
            let settling = activity.restart_settling;
            let trust_changed =
                activity.observe_trust(entry.info.launch.agent_type(), reader, &tail);
            let permission_changed =
                trust_changed | activity.observe_permission(entry.info.launch.agent_type(), &tail);
            activity.note_size(size, completed, resizes);
            let observation = activity.observe_screen(reader, &tail, &title);
            activity.note_work_after_input(submitted, &observation, Instant::now());
            let report = activity.note_fallback(&observation, reader.has_screen_rules());
            let flags_changed = permission_changed || settling != activity.restart_settling;
            let after_input =
                observation.dates_activity() && std::mem::take(&mut activity.publish_next_activity);
            (observation, report, flags_changed, after_input)
        };
        if report_fallback {
            // No screen content in the log: screen text can carry anything
            // the user typed or the agent printed, secrets included.
            warn!(
                session = %entry.info.id, kind = ?entry.snapshot.kind,
                "this session's screen has matched none of its agent's recognized layouts for \
                 several samples; its status falls back to change counting (logged once per run; \
                 the agent's UI may have changed, see docs/agent-screen-fixtures.md)"
            );
        }
        let status_changed = super::status::live_status(entry) != status_before;
        if flags_changed || status_changed {
            sup.hint_sessions_changed();
        }
        // Activity is always held first. When this sample already makes the
        // helm re-list the host for this session, whatever the session holds
        // is published now rather than at the flush, since that costs no
        // extra refresh (see `hold_activity`). That includes working to
        // idle, which dates nothing itself: the stamp the session held while
        // it worked goes out with the status change. Input that ended
        // startup already hinted between samples, so its first output
        // can cost an extra refresh even if the session stays Running.
        let hints = flags_changed || status_changed || observation.starts_work();
        if observation.dates_activity() {
            hold_activity(entry, crate::store::now_unix());
        }
        if hints || after_input {
            publish_held_activity(sup, entry).await;
        }
        if observation.starts_work() {
            persist_work_started(sup, entry, true).await;
        }
    }
}

/// Allocate or retry a sampler-observed work start under its lifecycle fence.
///
/// `new_start` is true only for changed output after a known idle or waiting
/// state. Retries reuse the pending key; they never consult the clock. The
/// lifecycle claim closes the gap between checking the published entry and
/// the generation-conditional SQL update, while the activity mutex is held
/// only for the small pending-key edits on either side of that await.
async fn persist_work_started(sup: &Arc<Supervisor>, entry: &Arc<SessionEntry>, new_start: bool) {
    let (deferred, pending) = {
        let activity = entry.run.activity.lock().expect("activity mutex poisoned");
        (
            activity.deferred_work_start,
            activity.pending_work_started_at,
        )
    };
    // A start parked by an earlier pass is completed exactly as if it had
    // just been observed; see `ActivitySample::deferred_work_start`.
    let new_start = new_start || deferred;
    if !new_start && pending.is_none() {
        return;
    }
    // Never wait here. The claim's holder may be a Stop, Restart or Delete
    // that runs for seconds, and this runs inside the serial sample pass, so
    // waiting would stall every other session's status behind it. A busy
    // claim parks a new start for the next pass; a pending durable retry is
    // simply tried again then.
    let Some(_lifecycle) = sup.lifecycle_locks.try_claim(&entry.info.id) else {
        if new_start {
            entry
                .run
                .activity
                .lock()
                .expect("activity mutex poisoned")
                .deferred_work_start = true;
        }
        return;
    };
    entry
        .run
        .activity
        .lock()
        .expect("activity mutex poisoned")
        .deferred_work_start = false;
    let current = sup.sessions.lock().await.get(&entry.info.id).cloned();
    let is_current_run = current.is_some_and(|current| {
        current.generation == entry.generation
            && Arc::ptr_eq(&current.run.activity, &entry.run.activity)
    });
    if !is_current_run {
        entry
            .run
            .activity
            .lock()
            .expect("activity mutex poisoned")
            .pending_work_started_at = None;
        return;
    }

    if new_start {
        let at = sup.reserve_work_start();
        entry
            .session
            .last_work_started_at
            .fetch_max(at, std::sync::atomic::Ordering::Relaxed);
        // The list's stable order reads this; it moves only on a move from
        // idle or waiting to running (see `hints`).
        sup.hint_sessions_changed();
        if !sup.may_record() {
            // Like `last_activity_at`, replies still reflect what this
            // process observed. The ownership fence prohibits turning that
            // observation into durable authority, including a deferred
            // write if this process later gains the claim.
            return;
        }
        let mut activity = entry.run.activity.lock().expect("activity mutex poisoned");
        activity.pending_work_started_at = Some(
            activity
                .pending_work_started_at
                .map_or(at, |pending| pending.max(at)),
        );
    }
    let pending = entry
        .run
        .activity
        .lock()
        .expect("activity mutex poisoned")
        .pending_work_started_at;
    let Some(at) = pending else {
        return;
    };
    if !sup.may_record() {
        return;
    }

    match sup
        .store
        .record_work_started(&entry.info.id, entry.generation, at)
        .await
    {
        Ok(()) => {
            let mut activity = entry.run.activity.lock().expect("activity mutex poisoned");
            if activity.pending_work_started_at == Some(at) {
                activity.pending_work_started_at = None;
            }
        }
        Err(error) => warn!(
            session = %entry.info.id,
            error = %format!("{error:#}"),
            "could not persist this session's work-start time; the sampler will retry the same key"
        ),
    }
}

/// Date this session's just-observed change by HOLDING it for publication:
/// in `core::SessionCells::held_activity_at`, not the cell listings read.
///
/// Every listing reads the published cell. Leave it alone until an
/// immediate publish (R-RRR6Z) or the fleet-wide flush, so steady work
/// costs the helm one refresh per quantum across all sessions.
///
/// Only the flush checks the quantum. Keep the newest observed time,
/// even if the last publish was seconds ago. Otherwise a short answer
/// could go idle with nothing to publish.
///
/// The atomic stores are deliberately unconditional rather than
/// compare-and-swaps. Only the ticker writes these cells, there is one
/// ticker, and its captures are sequential, so nothing can interleave
/// between a load and the store after it — even though the cells are shared
/// across a session's entries rather than re-minted per launch
/// (`core::SessionCells::last_activity_at`), because sharing changes which
/// cell is written, not how many writers there are. Monotonicity where it
/// actually matters — across processes, across a clock step — is enforced by
/// [`publish_activity`] in memory and by the store's own predicate on disk.
fn hold_activity(entry: &SessionEntry, at: i64) {
    let published = entry.session.last_activity_at.load(Ordering::Relaxed);
    let held = entry.session.held_activity_at.load(Ordering::Relaxed);
    if let Some(at) = activity_to_hold(published, held, at) {
        entry.session.held_activity_at.store(at, Ordering::Relaxed);
    }
}

/// Keep the latest observation even across a backward clock step.
/// Returning `None` leaves the held cell alone (`0` means empty).
fn activity_to_hold(published: i64, held: i64, now: i64) -> Option<i64> {
    (now > published.max(held)).then_some(now)
}

/// Publish this session's held activity advance, if it holds one, and hint.
///
/// Unlike the periodic flush, this publishes even an advance inside
/// the minute. Idle itself dates nothing, so the last working sample
/// is what can turn a quick answer unread. Hint even when the status
/// change's own hint may already have gone out (R-3YG7J).
async fn publish_held_activity(sup: &Arc<Supervisor>, entry: &Arc<SessionEntry>) {
    let held = entry.session.held_activity_at.load(Ordering::Relaxed);
    if held != 0 && publish_activity(sup, entry, held).await {
        sup.hint_sessions_changed();
    }
}

/// Move the session's published activity stamp to `at`, clear what it held,
/// and persist the new value. Returns whether the published value moved; the
/// caller decides how to hint, since a flush hints once for many sessions.
///
/// Never moves the stamp backwards: a held value at or behind what is
/// already published (a clock step, or a publish that overtook it) is
/// dropped instead.
///
/// A failed write leaves this supervisor answering from memory. A
/// later supervisor can reload an older age until the next successful
/// publish, which may never come if the session stays quiet.
async fn publish_activity(sup: &Arc<Supervisor>, entry: &Arc<SessionEntry>, at: i64) -> bool {
    entry.session.held_activity_at.store(0, Ordering::Relaxed);
    if at <= entry.session.last_activity_at.load(Ordering::Relaxed) {
        return false;
    }
    entry.session.last_activity_at.store(at, Ordering::Relaxed);
    if !sup.may_record() {
        // A supervisor with no claim on this state directory tracks the
        // value for its own replies but does not write facts about
        // sessions that are not its to own — the same standing rule the
        // first-input anchor follows.
        return true;
    }
    if let Err(e) = sup.store.record_activity(&entry.info.id, at).await {
        warn!(
            session = %entry.info.id, error = %format!("{e:#}"),
            "could not persist this session's last-activity time; this supervisor still \
             reports it, and the next activity publish writes again"
        );
    }
    true
}

/// Publish the advances at least a quantum newer than their session's
/// published time, with one hint for all. Leave smaller advances held.
///
/// This is the other half of [`hold_activity`]'s hold: the steady drift of
/// continuously working sessions reaches the helm in one refresh a quantum
/// instead of one per sample tick. Gated by
/// [`Supervisor::activity_flushed_at`] on the monotonic clock, compared with
/// the same `activity_quantum` seam the gate uses, so a supervisor whose
/// quantum is zero (tests) flushes after every pass and keeps today's
/// immediate behavior. Runs at the end of every [`sample_pass`], so a
/// session whose host became unreadable can still publish a full
/// quantum's advance.
///
/// The cost this accepts: a session that keeps working can show a "last
/// active" age up to about two quanta old (the gate, plus the wait for the
/// flush, plus the sampler's rotation period beyond [`SAMPLE_TAIL_BUDGET`]
/// live sessions), instead of about one. Going idle, starting to wait,
/// a direct runtime failure and a session end all publish at once.
///
/// Stops cooperatively like the sampling loop: `stop` is checked between
/// sessions, never inside one session's publish and write, so a shutdown
/// waits out at most one durable write. Held values a stopped supervisor
/// never published are lost with the process: the reloaded stamp can then
/// trail the last observed activity by up to about two quanta, one more than
/// before activity was held.
async fn flush_held_activity(sup: &Arc<Supervisor>, stop: &mut oneshot::Receiver<()>) {
    // A quantum beyond the timestamp range disables periodic publication.
    let Ok(quantum) = i64::try_from(sup.seams.activity_quantum.as_secs()) else {
        return;
    };
    {
        let mut flushed_at = sup
            .activity_flushed_at
            .lock()
            .expect("activity flush mutex poisoned");
        let now = tokio::time::Instant::now();
        if flushed_at.is_some_and(|at| now.duration_since(at) < sup.seams.activity_quantum) {
            return;
        }
        *flushed_at = Some(now);
    }
    // Cloned out of the map and the lock released before anything below
    // awaits, as in `sample_pass`.
    let entries: Vec<Arc<SessionEntry>> = sup.sessions.lock().await.values().cloned().collect();
    let mut published = false;
    for entry in &entries {
        if stop_requested(stop) {
            break;
        }
        let held = entry.session.held_activity_at.load(Ordering::Relaxed);
        let previous = entry.session.last_activity_at.load(Ordering::Relaxed);
        if held != 0 && advanced_activity_stamp(previous, held, quantum).is_some() {
            published |= publish_activity(sup, entry, held).await;
        }
    }
    if published {
        sup.hint_sessions_changed();
    }
}

/// Upper bound on owned tab closes started by one pass.
///
/// The bound is a liveness guard for everything queued behind this
/// function on the ticker's task — activity sampling, conversation
/// capture, and cooperative shutdown — and bounds new teardown work in a
/// burst. A start never waits for the lifecycle claim or the close itself;
/// the owned close keeps the claim, preventing duplicate work. Whatever
/// the budget leaves behind stays hidden from listings and is retried
/// next tick, so the cap trades only reap LATENCY for a mass exit, never
/// correctness. Sized to comfortably cover the ordinary case (one shell
/// exiting at a time) with room for a burst.
pub(crate) const REAP_BUDGET_PER_TICK: usize = 4;

/// Start the automatic close of every tab whose shell has exited (or whose
/// host ended under it, or whose earlier close could not confirm its host
/// ended: `HostTab::reap_due`): the enforcement half of R-X6VMT's "A tab
/// whose process exits on its own is reaped silently" (the listing paths
/// hide exited tabs; this is what actually removes them). It lives on the
/// ticker rather than the listing paths deliberately: listings are reads
/// and stay side-effect-free.
///
/// Driven by the host's exit event, not a poll: the tab's runtime announces
/// its processed exit record on the supervisor's liveness notifier, which
/// wakes [`reap_pass`] at once (see [`start_ticker`]), and the tick runs it
/// too, for a close a busy session put off. Each exited tab is read from its
/// session's cell (`SessionCells::host_tabs`), whatever the session's agent
/// runs in, and closed through [`Supervisor::try_close_tab`], the ordinary
/// close under the session's lifecycle claim, taken without waiting, which
/// checks again that the tab's shell exited before it ends anything. Starts
/// are bounded by [`REAP_BUDGET_PER_TICK`] per pass and re-checked against
/// `stop`; nothing here waits for a close.
///
/// Retired containerized sessions are Delete-only: their tabs stay for
/// whole-session cleanup, excluded before reading the tab cell or taking any
/// close permit or lifecycle claim, so they cannot repeatedly start a refused
/// close or spend the budget ordinary sessions need.
fn reap_dead_host_tabs(
    sup: &Arc<Supervisor>,
    entries: &[Arc<SessionEntry>],
    stop: &mut oneshot::Receiver<()>,
) {
    let mut budget = REAP_BUDGET_PER_TICK;
    for entry in entries {
        if crate::container::is_retired(&entry.info.launch) {
            continue;
        }
        for tab_id in super::core::reap_due_host_tabs(&entry.session.host_tabs) {
            if stop_requested(stop) {
                return;
            }
            if budget == 0 {
                debug!(
                    "the pass's host-tab reap budget is spent; remaining exited tabs stay hidden \
                     and the next pass continues"
                );
                return;
            }
            if sup.try_close_tab(&entry.info.id, &tab_id).is_none() {
                debug!(
                    session = %entry.info.id, tab = %tab_id,
                    "an exited host tab's session is busy with another operation; the reap \
                     retries on a later pass"
                );
                continue;
            }
            budget -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    /// Spec (R-YV3H2, R-89R2Z): a directly integrated agent's runtime status
    /// begins a work burst exactly where a screen reading would. The first
    /// informative status is a baseline; idle or waiting to running, and
    /// idle or running to waiting, start work; staying put, finishing, and a
    /// status that says nothing (connecting, exited) do not, and the last
    /// does not disturb the baseline.
    ///
    /// Why: the list's stable order rests on the work-start key, and a
    /// direct agent has no screen for the sampler to read; without this its
    /// sessions would never move up when they start working or ask.
    #[farhelm_testtrace::test]
    fn a_direct_agent_s_status_begins_work_bursts_like_a_reading() {
        use farhelm_proto::SessionStatus::{Exited, Idle, Running, Unknown, Waiting};
        let mut sample = ActivitySample::default();
        let steps = [
            (Some(Running), false, "the first status is only a baseline"),
            (Some(Running), false, "continued work"),
            (Some(Idle), false, "finishing"),
            (None, false, "no runtime status"),
            (Some(Unknown), false, "a status that says nothing"),
            (
                Some(Running),
                true,
                "idle to working, across a silent status",
            ),
            (Some(Waiting), true, "working to waiting"),
            (Some(Waiting), false, "the same question"),
            (Some(Running), true, "waiting to working"),
            (Some(Idle), false, "done again"),
            (Some(Waiting), true, "idle to waiting"),
            (Some(Exited { exit_code: None }), false, "an exit"),
        ];
        for (status, starts, why) in steps {
            assert_eq!(direct_work_starts(&mut sample, &status), starts, "{why}");
        }
    }

    /// Trust questions reach live replies, clear as soon as their screen is
    /// lost, and belong only to one run. Non-Claude dialogs must never set
    /// the compatibility flag consumed by older UIs without a harness check.
    #[farhelm_testtrace::test]
    async fn trust_evidence_reaches_replies_and_resets_with_the_run() {
        use farhelm_proto::LaunchHarness;
        let cases = [
            (
                AgentKind::Claude,
                LaunchHarness::Claude,
                include_str!("../../tests/fixtures/screens/claude/2.1.296/waiting-trust.txt"),
                true,
            ),
            (
                AgentKind::Codex,
                LaunchHarness::Codex,
                include_str!("../../tests/fixtures/screens/codex/0.159.0/waiting-trust.txt"),
                false,
            ),
            (
                AgentKind::Generic,
                LaunchHarness::Muse,
                include_str!(
                    "../../tests/fixtures/screens/muse/1.4.10-R6427.1/waiting-trust-derived-workspace.txt"
                ),
                false,
            ),
            (
                AgentKind::Antigravity,
                LaunchHarness::Antigravity,
                include_str!("../../tests/fixtures/screens/antigravity/1.5.13/waiting-trust.txt"),
                false,
            ),
            (
                AgentKind::Grok,
                LaunchHarness::GrokBuild,
                include_str!("../../tests/fixtures/screens/grok/2.0.31/waiting-trust.txt"),
                false,
            ),
        ];
        for (kind, harness, trust, legacy) in cases {
            let mut entry = entry_with(Some(a_terminal()), LastOutcome::Running);
            let reader = reader_for_launch(Some(harness), kind);
            {
                let mut sample = entry.run.activity.lock().unwrap();
                assert!(sample.observe_trust(Some(harness), reader, trust));
                assert!(!sample.observe_trust(Some(harness), reader, trust));
            }
            let reply = super::super::status::entry_info(&entry);
            assert!(reply.workspace_trust_prompt, "{harness:?}");
            assert_eq!(reply.claude_trust_prompt, legacy, "{harness:?}");
            let without_terminal = SessionEntry {
                terminal: None,
                direct: None,
                info: entry.info.clone(),
                run: entry.run.clone(),
                session: entry.session.clone(),
                snapshot: entry.snapshot.clone(),
                canonical_cwd: entry.canonical_cwd.clone(),
                generation: entry.generation,
                agent_instance: entry.agent_instance.clone(),
                scope: entry.scope.clone(),
            };
            assert!(
                !super::super::status::entry_info(&without_terminal).workspace_trust_prompt,
                "an absent terminal cannot advertise its last question"
            );
            {
                let mut sample = entry.run.activity.lock().unwrap();
                assert!(sample.observe_trust(Some(harness), reader, "ordinary screen"));
                assert!(!sample.workspace_trust_prompt);
                assert!(!sample.claude_trust_prompt);
                assert!(sample.observe_trust(Some(harness), reader, trust));
            }
            entry.run.activity = ActivitySample::replacement(&entry.run.activity);
            let replaced = super::super::status::entry_info(&entry);
            assert!(!replaced.workspace_trust_prompt);
            assert!(!replaced.claude_trust_prompt);
        }
        let reloaded = ActivitySample::reloaded();
        let reloaded = reloaded.lock().unwrap();
        assert!(!reloaded.workspace_trust_prompt);
        assert!(!reloaded.claude_trust_prompt);
    }

    /// Once bypass reaches replies, neither a manual footer nor an unreadable
    /// screen can withdraw it during the run. Repeated evidence sends no change
    /// hint; replacement and reload reset it so a new process inherits no evidence.
    #[farhelm_testtrace::test]
    async fn permission_evidence_reaches_replies_and_resets_with_the_run() {
        use farhelm_proto::LaunchHarness;
        let mut entry = entry_with(Some(a_terminal()), LastOutcome::Running);
        let yolo = "⏵⏵ bypass permissions on (shift+tab to cycle)";
        {
            let mut sample = entry.run.activity.lock().unwrap();
            assert!(!sample.screen_yolo);
            assert!(!sample.observe_permission(Some(LaunchHarness::Claude), "⏸ manual mode on"));
            assert!(!sample.screen_yolo);
            assert!(sample.observe_permission(Some(LaunchHarness::Claude), yolo));
            assert!(!sample.observe_permission(Some(LaunchHarness::Claude), yolo));
            assert!(!sample.observe_permission(Some(LaunchHarness::Claude), "dialog"));
        }
        let reply = super::super::status::entry_info(&entry);
        assert!(reply.screen_yolo);
        assert!(
            !entry
                .run
                .activity
                .lock()
                .unwrap()
                .observe_permission(Some(LaunchHarness::Claude), "⏸ manual mode on")
        );
        assert!(super::super::status::entry_info(&entry).screen_yolo);
        assert!(
            !entry
                .run
                .activity
                .lock()
                .unwrap()
                .observe_permission(Some(LaunchHarness::Claude), yolo)
        );
        entry.run.activity = ActivitySample::replacement(&entry.run.activity);
        assert!(!super::super::status::entry_info(&entry).screen_yolo);
        assert!(!ActivitySample::reloaded().lock().unwrap().screen_yolo);
    }

    use super::super::channels::ConnectionChannels;
    use super::super::connection::{CONNECTION_WRITER_QUEUE, ConnectionCtx};
    use super::super::core::tests::{StateDir, a_terminal, dummy_exe, entry_with};
    use super::super::core::{SupervisorSeams, SupervisorTimeouts};
    use super::super::handlers::handle_control;
    use super::super::status::live_status;
    use super::super::status::session_status_now as session_status;
    use super::*;
    use crate::agent_kind::IntegrationSnapshot;
    use crate::store::{LastOutcome, StoredSession, Transition, now_unix};
    use farhelm_proto::{AgentKind, ControlMsg, SessionStatus};
    use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
    use tokio::sync::mpsc;

    /// A cadence short enough that a test spends milliseconds rather than
    /// production intervals waiting for a tick, and long enough that the
    /// ticker is not sampling faster than a loaded CI runner can keep up
    /// with.
    const TEST_INTERVAL: Duration = Duration::from_millis(50);

    /// How long the polling assertions below are willing to wait. Sized
    /// for a loaded runner where a host's start and its program's output
    /// can take a surprising fraction of a second, not for the tick
    /// cadence.
    const TEST_DEADLINE: Duration = Duration::from_secs(30);

    /// The retry cadence for a local state transition.
    const TEST_READY_POLL_INTERVAL: Duration = Duration::from_millis(20);

    /// The retry cadence for observations whose answer comes from a
    /// terminal host's program.
    const TEST_HOST_POLL_INTERVAL: Duration = Duration::from_millis(50);

    /// The cadence used while proving that the rotating busy-terminal
    /// fixture produced a new visible screen before its next sample.
    const TEST_BUSY_OUTPUT_POLL_INTERVAL: Duration = Duration::from_millis(80);

    /// A supervisor whose ticker cadence is [`TEST_INTERVAL`], with the
    /// caller's other seams folded in.
    ///
    /// Goes through `new_with_seams` rather than the shorter `new_with_exe`
    /// for exactly one reason — the interval — which is also why the
    /// interval is a seam at all: no test can wait out the production one.
    async fn supervisor_with(state: &StateDir, seams: SupervisorSeams) -> Arc<Supervisor> {
        Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                ticker_interval: TEST_INTERVAL,
                ..seams
            },
        )
        .await
        .expect("supervisor")
    }

    /// Start a real terminal host for session `id` running `sh -c command`,
    /// from this test binary as the host program
    /// (`crate::hosts::test_program`), and adopt it as freshly started: the
    /// agent terminal a live session has.
    ///
    /// Deliberately NOT `create_session`: a create launches through the
    /// farhelm shim, and these tests point at [`dummy_exe`], so the agent
    /// would be dead before anything could sample it. Starting the host
    /// directly is what lets a test choose what the program DOES, which for
    /// a sampler is the entire subject. The host runs in the supervisor's
    /// state directory, whose teardown (`farhelm_teststate::TestDir`) ends
    /// it.
    async fn spawn_host(sup: &Arc<Supervisor>, id: &str, command: &str) -> HostTerminal {
        let child = crate::hosts::ChildSpec {
            argv: vec!["sh".into(), "-c".into(), command.into()],
            cwd: "/tmp".into(),
            env: vec![
                ("PATH".into(), "/usr/local/bin:/usr/bin:/bin".into()),
                ("TERM".into(), "xterm-256color".into()),
            ],
            size: terminal_host::protocol::Size { cols: 80, rows: 24 },
            journal_cap: crate::hosts::DEFAULT_JOURNAL_CAP,
            initial_snapshot: None,
        };
        let tag = crate::hosts::HostTag {
            session_id: id.to_string(),
            created_ns: crate::hosts::tag::creation_stamp(),
            role: crate::hosts::HostRole::Agent {
                generation: 0,
                agent_instance: None,
            },
        };
        let spawned = crate::hosts::spawn_host(
            &crate::hosts::test_program::unit_test_host_program(),
            &sup.state_dir,
            child,
            &tag,
        )
        .await
        .expect("start a terminal host");
        crate::hosts::HostTerminal::adopt(
            &spawned.socket,
            crate::hosts::Adoption::Fresh,
            crate::hosts::HostTerminalOptions::default(),
        )
        .await
        .expect("adopt the terminal host")
    }

    /// Put an entry addressing `terminal` into the session map under `id`,
    /// claiming agent `kind`.
    ///
    /// Reuses `core`'s own entry fixture rather than building a
    /// `SessionEntry` by hand so that a future field addition lands in one
    /// place. The snapshot's kind is the only thing classification reads to
    /// decide which screen reader applies, so no launch has to be faked.
    async fn install_entry_of_kind(
        sup: &Arc<Supervisor>,
        id: &str,
        terminal: HostTerminal,
        kind: AgentKind,
    ) {
        let mut entry = entry_with(Some(terminal), LastOutcome::Running);
        entry.info.id = id.to_string();
        entry.snapshot = IntegrationSnapshot {
            custom_reporting: None,
            restart_compatibility_refusal: None,
            kind,
            wrapper_prefix_words: 0,
            resume_template: None,
        };
        sup.sessions
            .lock()
            .await
            .insert(id.to_string(), Arc::new(entry));
    }

    /// This session's `last_activity_at` as the map holds it right now.
    ///
    /// Read out of the map on every call rather than from a cloned entry:
    /// the tests below restart and republish sessions, and a cached entry
    /// would quietly answer for whichever launch the test happened to grab
    /// first.
    async fn stamp_of(sup: &Arc<Supervisor>, id: &str) -> i64 {
        sup.sessions
            .lock()
            .await
            .get(id)
            .expect("the session is in the map")
            .session
            .last_activity_at
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// A live session: a real terminal host running `command`, and a map
    /// entry that truthfully addresses it.
    async fn install_live_session(sup: &Arc<Supervisor>, id: &str, command: &str) {
        install_live_session_of_kind(sup, id, command, AgentKind::Generic).await;
    }

    /// [`install_live_session`] for an integrated kind.
    async fn install_live_session_of_kind(
        sup: &Arc<Supervisor>,
        id: &str,
        command: &str,
        kind: AgentKind,
    ) {
        let terminal = spawn_host(sup, id, command).await;
        install_entry_of_kind(sup, id, terminal, kind).await;
    }

    /// Install one `Running` session in both places a witnessed exit must
    /// reach: the durable row the ticker transitions and the entry it must
    /// immediately mirror for replies from this supervisor.
    ///
    /// This deliberately bypasses `create_session`. The host is started by
    /// the fixture, so the test can make its program exit at a known code
    /// without involving the launch shim; what matters here is the ticker's
    /// bridge from a real host's state to the already-existing session row.
    async fn install_durable_running_entry(
        sup: &Arc<Supervisor>,
        id: &str,
        terminal: HostTerminal,
    ) -> Arc<SessionEntry> {
        let now = now_unix();
        sup.store
            .insert_session(
                StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: now,
                    last_activity_at: now,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: terminal.recorded_address().to_string(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("insert the row the ticker must update");
        let mut entry = entry_with(Some(terminal), LastOutcome::Running);
        entry.info.id = id.to_string();
        let entry = Arc::new(entry);
        sup.sessions
            .lock()
            .await
            .insert(id.to_string(), Arc::clone(&entry));
        entry
    }

    /// Install one `Running` directly integrated agent session, durably and
    /// in the map, whose runtime is `handle` (a `reporting` handle the test
    /// steers). Like [`install_durable_running_entry`] it bypasses
    /// `create_session`: what these tests need is a row the activity publish
    /// can write and an entry whose only agent evidence is its runtime, since
    /// a direct agent never has a terminal.
    async fn install_durable_direct_entry(
        sup: &Arc<Supervisor>,
        id: &str,
        handle: crate::direct_agent::DirectAgentHandle,
    ) -> Arc<SessionEntry> {
        let now = now_unix();
        sup.store
            .insert_session(
                StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: now,
                    last_activity_at: now,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: "abcdefgh".to_string(),
                    terminal_kind: crate::store::TerminalKind::AgentHost,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("insert the row the activity publish writes");
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.to_string();
        entry.direct = Some(handle);
        let entry = Arc::new(entry);
        sup.sessions
            .lock()
            .await
            .insert(id.to_string(), Arc::clone(&entry));
        entry
    }

    /// A connected direct runtime's status: the agent in `phase`, `waiting`
    /// on a question or not, last active at `activity_ms`, and `exit` once
    /// it ended.
    fn direct_status(
        phase: crate::direct_agent::driver::DriverPhase,
        waiting: bool,
        activity_ms: u64,
        exit: Option<crate::direct_agent::checkpoint::ExitV1>,
    ) -> crate::direct_agent::DirectStatus {
        crate::direct_agent::DirectStatus {
            link: crate::direct_agent::runtime::Link::Connected,
            core: Some(crate::direct_agent::runtime::CoreStatus {
                run_id: None,
                phase,
                turn: None,
                compacting: false,
                waiting,
                exit,
                error: None,
                last_activity_ms: activity_ms,
                conversation: None,
                yolo_latched: false,
                permission_summary: None,
                ended_before_opening: false,
                restart_settling: false,
                has_background_work: false,
                background_work_unknown: false,
            }),
            refused_before: false,
        }
    }

    /// A retained sample or core can outlive the process. Even planted
    /// startup evidence must be invisible beside every non-running status,
    /// including a failure that overrides a live runtime.
    #[farhelm_testtrace::test]
    async fn only_running_rows_can_report_restart_startup() {
        use crate::direct_agent::DirectAgentHandle;
        use crate::direct_agent::driver::DriverPhase;
        use crate::direct_agent::runtime::Link;
        use crate::service::status::entry_info;
        use SessionStatus::*;

        for expected in [
            Running,
            Idle,
            Waiting,
            Unknown,
            Interrupted,
            Exited { exit_code: None },
        ] {
            let outcome = if expected == Interrupted {
                LastOutcome::Interrupted
            } else {
                LastOutcome::Running
            };
            let live = matches!(expected, Running | Idle | Waiting);
            let mut terminal = entry_with(live.then(a_terminal), outcome.clone());
            let mut direct = direct_status(DriverPhase::Starting, expected == Waiting, 0, None);
            let core = direct.core.as_mut().unwrap();
            core.restart_settling = true;
            if expected == Idle {
                core.phase = DriverPhase::Ready;
            }
            if !live {
                direct.link = Link::Gone;
            }
            if expected == Unknown {
                terminal.terminal = Some(a_terminal());
                terminal.run.activity = ActivitySample::reloaded();
                direct.link = Link::Connecting;
            }
            {
                let mut sample = terminal.run.activity.lock().unwrap();
                sample.restart_settling = true;
                sample.reading.state = match expected {
                    Idle => ScreenState::Idle,
                    Waiting => ScreenState::Waiting,
                    _ => ScreenState::Working,
                };
            }
            assert_eq!(direct.restart_settling(), expected == Running);
            let mut agent = entry_with(None, outcome);
            agent.direct = Some(DirectAgentHandle::reporting(direct));
            for entry in [&terminal, &agent] {
                let row = entry_info(entry);
                assert_eq!(row.status, expected);
                assert_eq!(row.restart_settling, expected == Running);
                if expected == Running {
                    *entry.run.outcome.lock().unwrap() = LastOutcome::Error {
                        detail: "launch failed".into(),
                    };
                    let row = entry_info(entry);
                    assert!(matches!(row.status, Error { .. }));
                    assert!(!row.restart_settling);
                }
            }
        }
    }

    /// Read the durable outcome rather than the live entry, so an assertion
    /// distinguishes a ticker that only changed its reply cache from one
    /// that retained the witnessed fact across a future supervisor restart.
    async fn stored_outcome(sup: &Arc<Supervisor>, id: &str) -> LastOutcome {
        sup.store
            .load_all()
            .await
            .expect("read the durable session row")
            .into_iter()
            .find(|row| row.id == id)
            .expect("the session row survives the tick")
            .outcome
    }

    /// An adopted tab whose host has ended. The test process with a
    /// different start token gives the reap a verifiably dead identity.
    /// Without one, Close would need a launch record and these admission
    /// tests would depend on settling a real host.
    fn exited_tab(socket: &std::path::Path) -> super::super::core::HostTab {
        let mut ended =
            crate::hosts::HostProcess::current(std::process::id()).expect("this process");
        ended.start ^= 1;
        let old = crate::hosts::HostTerminal::gone_for_test(ended);
        super::super::core::HostTab {
            number: None,
            tab_id: uuid::Uuid::new_v4().to_string(),
            created_ns: 1,
            scoped: false,
            host: crate::hosts::HostTerminal::gone(socket, Some(&old)),
            shell_reaped: false,
            end_failed: false,
            host_ended: false,
            failed_ends: 0,
            retry_at: None,
        }
    }

    /// Put session `id` into the map with no agent terminal, an exited
    /// agent (so no observation has anything to record), and one exited tab
    /// ([`exited_tab`]), and return the entry and the tab's id.
    async fn install_exited_tab(sup: &Arc<Supervisor>, id: &str) -> (Arc<SessionEntry>, String) {
        let mut entry = entry_with(
            None,
            LastOutcome::Exited {
                exit_code: Some(0),
                annotation: None,
            },
        );
        entry.info.id = id.to_string();
        let tab = exited_tab(&sup.state_dir.join("hosts").join(format!("gone-{id}")));
        let tab_id = tab.tab_id.clone();
        entry.session.host_tabs = super::super::core::host_tab_cell(vec![tab]);
        assert_eq!(
            super::super::core::reap_due_host_tabs(&entry.session.host_tabs),
            vec![tab_id.clone()],
            "premise: the exited tab is eligible for automatic cleanup"
        );
        let entry = Arc::new(entry);
        sup.sessions
            .lock()
            .await
            .insert(id.to_string(), Arc::clone(&entry));
        (entry, tab_id)
    }

    /// Wait until every one of `entries`' tabs is closed (gone from its
    /// session's cell) and no session's lifecycle claim is held any more,
    /// since the owned close holds that claim until it finishes. A timeout
    /// reports the tabs and claims left, so a still-running close is
    /// distinguishable from a missed start.
    async fn wait_for_closed_tabs(sup: &Arc<Supervisor>, entries: &[Arc<SessionEntry>]) {
        let deadline = tokio::time::Instant::now() + TEST_DEADLINE;
        loop {
            let open: Vec<&str> = entries
                .iter()
                .filter(|entry| !entry.session.host_tabs.lock().unwrap().is_empty())
                .map(|entry| entry.info.id.as_str())
                .collect();
            let claimed: Vec<&str> = entries
                .iter()
                .map(|entry| entry.info.id.as_str())
                .filter(|id| sup.lifecycle_locks.claimed_for_test(id))
                .collect();
            if open.is_empty() && claimed.is_empty() {
                return;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "automatic close did not finish: tabs left in {open:?}; live claims: {claimed:?}"
            );
            // sleep-ok: poll the owned close's completion, bounded by TEST_DEADLINE.
            tokio::time::sleep(TEST_READY_POLL_INTERVAL).await;
        }
    }

    /// `entry` with `terminal` as its agent terminal, sharing its cells (the
    /// outcome mirror, the launch-read latches): for an observation of the
    /// same launch through evidence of another shape, such as a host that
    /// has ended.
    fn on_terminal(entry: &SessionEntry, terminal: HostTerminal) -> Arc<SessionEntry> {
        Arc::new(SessionEntry {
            info: entry.info.clone(),
            terminal: Some(terminal),
            direct: None,
            run: entry.run.clone(),
            session: entry.session.clone(),
            snapshot: entry.snapshot.clone(),
            canonical_cwd: entry.canonical_cwd.clone(),
            generation: entry.generation,
            agent_instance: entry.agent_instance.clone(),
            scope: entry.scope.clone(),
        })
    }

    /// A terminal whose host has ended, which the observers read as absent.
    fn gone_terminal(sup: &Supervisor, id: &str) -> HostTerminal {
        crate::hosts::HostTerminal::gone(
            &sup.state_dir.join("hosts").join(format!("gone-{id}")),
            None,
        )
    }

    /// What a `ListSessions` reply would say about this session right now,
    /// computed exactly the way one is.
    ///
    /// Going through the real [`session_status`] rather than reading the
    /// sample cell is the entire point of the tests below — the unit tests
    /// in `status` already pin the classifier against hand-built cells,
    /// and what is left to prove is that a REAL terminal, sampled by the
    /// REAL ticker, reaches it.
    async fn classify(sup: &Arc<Supervisor>, id: &str) -> SessionStatus {
        let entry = sup
            .sessions
            .lock()
            .await
            .get(id)
            .cloned()
            .expect("the session is in the map");
        session_status(&entry).0
    }

    /// This session's sample cell, cloned out so an assertion never holds
    /// the session map's lock while it waits.
    async fn sample_of(sup: &Arc<Supervisor>, id: &str) -> Arc<std::sync::Mutex<ActivitySample>> {
        Arc::clone(
            &sup.sessions
                .lock()
                .await
                .get(id)
                .expect("the session is in the map")
                .run
                .activity,
        )
    }

    /// Poll `condition` until it holds or [`TEST_DEADLINE`] passes.
    ///
    /// Kept local to this module because the condition is synchronous;
    /// the async waiters below name their terminal and sampling boundaries
    /// directly so their evidence remains visible at the call.
    async fn wait_until(what: &str, mut condition: impl FnMut() -> bool) {
        let deadline = tokio::time::Instant::now() + TEST_DEADLINE;
        loop {
            if condition() {
                return;
            }
            assert!(tokio::time::Instant::now() < deadline, "timed out: {what}");
            // sleep-ok: retry the synchronous readiness condition at its original bounded test cadence until the deadline.
            tokio::time::sleep(TEST_READY_POLL_INTERVAL).await;
        }
    }

    /// Wait until this terminal's program has exited and its host's exit
    /// record has been processed, which is when status and the observers
    /// read it as dead with its code.
    ///
    /// The tests below establish this state before asking the ticker to
    /// observe it; a started host alone would make the assertions vacuous.
    async fn wait_for_dead_terminal(terminal: &HostTerminal) {
        let deadline = tokio::time::Instant::now() + TEST_DEADLINE;
        while !matches!(
            terminal.evidence(),
            crate::hosts::HostEvidence::Owned { dead: true, .. }
        ) {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the terminal's program never exited: {:?}",
                terminal.liveness()
            );
            // sleep-ok: the host's exit record has not been processed yet; bounded by TEST_DEADLINE.
            tokio::time::sleep(TEST_HOST_POLL_INTERVAL).await;
        }
    }

    /// Keep a close inside its teardown phase until the test releases it.
    ///
    /// Entry count proves the close reached the boundary under its lifecycle
    /// guard. Closing the semaphore on unwind releases every waiter, so a
    /// failed assertion cannot strand supervisor-owned tasks in the fixture.
    struct HeldTabCloses {
        entered: Arc<std::sync::atomic::AtomicUsize>,
        release: Arc<tokio::sync::Semaphore>,
    }

    impl HeldTabCloses {
        /// Hold admitted closes until explicit release, with unwind cleanup.
        fn new() -> Self {
            Self {
                entered: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
                release: Arc::new(tokio::sync::Semaphore::new(0)),
            }
        }

        /// Expose the existing async fault-hook shape at the teardown boundary.
        fn hook(&self) -> super::super::core::BoundaryGate {
            let entered = Arc::clone(&self.entered);
            let release = Arc::clone(&self.release);
            Arc::new(move || {
                entered.fetch_add(1, Ordering::SeqCst);
                let release = Arc::clone(&release);
                Box::pin(async move {
                    if let Ok(permit) = release.acquire().await {
                        permit.forget();
                    }
                })
            })
        }
    }

    impl Drop for HeldTabCloses {
        fn drop(&mut self) {
            self.release.close();
        }
    }

    /// Wait for the busy fixture to expose a screen different from its last
    /// sampled screen before the next budget-one pass looks at it.
    ///
    /// This is deliberately a terminal observation rather than another
    /// [`sample_pass`]: the test below owns exactly twelve rotation passes,
    /// and an extra sample would change the cursor and the quiet terminals'
    /// counts. A missing baseline still needs a `tick <integer>` producer
    /// line, otherwise startup text could satisfy a comparison that
    /// establishes nothing about the busy fixture.
    async fn wait_for_busy_terminal_to_change(sup: &Arc<Supervisor>, id: &str) {
        let entry = sup
            .sessions
            .lock()
            .await
            .get(id)
            .cloned()
            .expect("the busy session is in the map");
        let terminal = entry
            .terminal
            .clone()
            .expect("the busy session has an owned terminal");
        let baseline = entry
            .run
            .activity
            .lock()
            .expect("activity mutex")
            .comparison
            .clone();
        let deadline = tokio::time::Instant::now() + TEST_DEADLINE;
        let last_captured = loop {
            let captured = terminal.screen_tail(SAMPLE_TAIL_BYTES);
            let changed = baseline.as_ref().map_or_else(
                || {
                    captured.lines().any(|line| {
                        line.strip_prefix("tick ")
                            .is_some_and(|number| number.parse::<u64>().is_ok())
                    })
                },
                |previous| *previous != captured,
            );
            if changed {
                return;
            }

            if tokio::time::Instant::now() >= deadline {
                break captured;
            }
            // sleep-ok: preserve the fixture's original 80ms observation cadence while waiting for an actual producer screen change.
            tokio::time::sleep(TEST_BUSY_OUTPUT_POLL_INTERVAL).await;
        };
        panic!(
            "busy terminal never produced a changed screen before its next rotation sample; \
             last sampled tail: {baseline:?}; last capture: {last_captured:?}; \
             liveness: {:?}",
            terminal.liveness()
        );
    }

    /// Wait until an owned terminal exposes the complete frame a fixture
    /// wrote.
    ///
    /// Exact equality with the screen text the sampler reads proves both
    /// that the shell consumed the phase file and that the emulator holds
    /// the whole requested frame before a sampler pass uses it as evidence.
    async fn wait_for_terminal_frame(sup: &Arc<Supervisor>, id: &str, expected: &str) -> String {
        let entry = sup
            .sessions
            .lock()
            .await
            .get(id)
            .cloned()
            .expect("the session is in the map");
        let terminal = entry.terminal.as_ref().expect("the session has a terminal");
        let deadline = tokio::time::Instant::now() + TEST_DEADLINE;
        loop {
            let captured = terminal.screen_tail(SAMPLE_TAIL_BYTES);
            if captured == expected {
                return captured;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "owned terminal never rendered the complete expected frame {expected:?}; last capture: {captured:?}"
            );
            // sleep-ok: poll the owned shell's phase-file render until the emulator holds the complete frame.
            tokio::time::sleep(TEST_HOST_POLL_INTERVAL).await;
        }
    }

    /// Drive the existing sampler until one session receives a newer
    /// activity stamp, keeping the caller's sampling budget and stop signal.
    async fn sample_until_activity_stamp_advances(
        sup: &Arc<Supervisor>,
        id: &str,
        before: i64,
        cursor: &mut SampleCursor,
        stop: &mut oneshot::Receiver<()>,
        timeout: &str,
    ) {
        let deadline = tokio::time::Instant::now() + TEST_DEADLINE;
        loop {
            sample_pass(sup, cursor, SAMPLE_TAIL_BUDGET, stop).await;
            if stamp_of(sup, id).await > before {
                return;
            }
            assert!(tokio::time::Instant::now() < deadline, "{timeout}");
            // sleep-ok: retain the original retry interval between the sampler passes that are this helper's stimulus.
            tokio::time::sleep(TEST_HOST_POLL_INTERVAL).await;
        }
    }

    /// Hold a negative observation window for a state that must stay put.
    ///
    /// The caller chooses the full existing duration and keeps the
    /// assertion after this wait. This must not become an early-success
    /// poll: the elapsed window is the evidence that a prohibited event did
    /// not occur.
    async fn observe_unchanged_for(window: Duration) {
        // sleep-ok: a negative observation is defined by the whole caller-supplied window, so an early-success poll would weaken the test.
        tokio::time::sleep(window).await;
    }

    /// Retired sessions retain their exited tabs for Delete without taking
    /// claims or crowding ordinary sessions out of the automatic reap.
    ///
    /// Put a full budget of retired sessions first, then a full budget of
    /// ordinary ones. The close gate holds ordinary cleanup in flight, making
    /// admission observable independently of eventual terminal/cell removal.
    /// The current-thread runtime also lets the test inspect claims before any
    /// spawned close runs: a retired close that would immediately refuse is
    /// still an attempt, and must not be mistaken for a successful skip.
    /// Both fixtures use the same agent selection; only the historical
    /// container choice differs. New recipe-backed environments run ordinary
    /// supervisor launches and therefore take the ordinary branch too.
    #[farhelm_testtrace::test(flavor = "current_thread")]
    async fn automatic_tab_reaper_leaves_retired_sessions_out_of_the_budget() {
        let state = StateDir::new();
        let held = HeldTabCloses::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                faults: super::super::core::FaultHooks {
                    tab_close_gate: Some(held.hook()),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .await;
        let mut entries = Vec::new();
        for retired in [true, false] {
            // Distinct sessions keep the lifecycle claim from masking
            // budget spent by an earlier tab in the same session.
            for _ in 0..REAP_BUDGET_PER_TICK {
                let id = uuid::Uuid::new_v4().to_string();
                let mut entry = entry_with(None, LastOutcome::Running);
                let socket = state.path().join("hosts").join(&id);
                assert!(!socket.exists(), "premise: this tab's host is gone");
                entry.session.host_tabs =
                    super::super::core::host_tab_cell(vec![exited_tab(&socket)]);
                assert_eq!(
                    super::super::core::reap_due_host_tabs(&entry.session.host_tabs).len(),
                    1,
                    "premise: the gone host tab is eligible for automatic cleanup"
                );
                entry.info.id = id.clone();
                entry.info.launch = farhelm_proto::SessionLaunch::Agent {
                    custom_reporting: None,
                    selection: farhelm_proto::LaunchSelection {
                        guarded_reviewer: None,
                        custom_agent: None,
                        harness: farhelm_proto::LaunchHarness::Codex,
                        model: None,
                        effort: None,
                        permissions: None,
                        permission_flags: None,
                        wrapper_prefix: None,
                        workspace_trust: None,
                        container: retired.then(|| farhelm_proto::ContainerConfig {
                            engine: farhelm_proto::ContainerEngine::Podman,
                            image: "example.invalid/retired:latest".into(),
                            api_proxy_port: 42000,
                            github_token_file: None,
                        }),
                    },
                    start: vec!["agent".into(), "{farhelm_args}".into()],
                    resume: None,
                };
                entry.snapshot = IntegrationSnapshot::of(&entry.info.launch);
                entry.info.agent_kind = entry.snapshot.kind;
                assert_eq!(crate::container::is_retired(&entry.info.launch), retired);
                let entry = Arc::new(entry);
                sup.sessions.lock().await.insert(id, Arc::clone(&entry));
                entries.push(entry);
            }
        }
        let (retired, ordinary) = entries.split_at(REAP_BUDGET_PER_TICK);
        let (_stop_tx, mut stop) = oneshot::channel();
        reap_dead_host_tabs(&sup, &entries, &mut stop);
        assert!(
            retired
                .iter()
                .all(|entry| !sup.lifecycle_locks.claimed_for_test(&entry.info.id)),
            "retired tabs must not start even an immediately refused close"
        );
        assert!(
            ordinary
                .iter()
                .all(|entry| sup.lifecycle_locks.claimed_for_test(&entry.info.id)),
            "retired tabs must leave the full admission budget for ordinary tabs"
        );
        wait_until("every ordinary close reached teardown", || {
            held.entered.load(Ordering::SeqCst) == REAP_BUDGET_PER_TICK
        })
        .await;
        held.release.add_permits(REAP_BUDGET_PER_TICK);
        wait_for_closed_tabs(&sup, ordinary).await;
        assert!(
            retired
                .iter()
                .all(|entry| { entry.session.host_tabs.lock().unwrap().len() == 1 })
        );
    }

    /// The automatic reap never waits for a session's lifecycle claim: while
    /// another operation holds it, the sample pass still completes and the
    /// exited tab is left for a later tick, which then reaps it.
    ///
    /// Why it matters: the reap runs inside the serial sample pass, so a
    /// waiting close froze status for every session on the host for as long
    /// as one session's Stop, Restart or Delete ran (R-1QVQG). Specified:
    /// with the claim held elsewhere the pass returns within the bound and the tab survives it; once the claim
    /// is free the next pass removes it.
    #[farhelm_testtrace::test]
    async fn exited_tab_reap_skips_a_session_whose_lifecycle_claim_is_busy() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let (entry, _tab) = install_exited_tab(&sup, "busy-reap").await;
        let holder = sup.lifecycle_locks.claim("busy-reap").await;
        assert!(
            sup.lifecycle_locks.claimed_for_test("busy-reap"),
            "test premise: another operation holds the session's lifecycle claim"
        );

        let mut cursor = None;
        let (_stop_tx, mut stop) = oneshot::channel();
        tokio::time::timeout(
            Duration::from_secs(20),
            sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop),
        )
        .await
        .expect("the sample pass must not wait for a busy lifecycle claim");
        assert_eq!(
            entry.session.host_tabs.lock().unwrap().len(),
            1,
            "a busy session's exited tab is left for a later tick"
        );

        drop(holder);
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        wait_for_closed_tabs(&sup, std::slice::from_ref(&entry)).await;
    }

    /// The per-tick reap budget defers, never drops: a burst of exited tabs
    /// larger than [`REAP_BUDGET_PER_TICK`] is finished by the NEXT pass,
    /// with the budget boundary observable in between.
    ///
    /// The boundary matters because the budget is a liveness guard for
    /// everything queued behind the reap on the ticker's task — a budget
    /// that silently dropped the remainder would strand corpses forever,
    /// and one that ignored its own cap would reintroduce the monopoly it
    /// exists to prevent.
    #[farhelm_testtrace::test]
    async fn the_reap_budget_defers_the_overflow_to_the_next_tick() {
        let state = StateDir::new();
        let held = HeldTabCloses::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                faults: super::super::core::FaultHooks {
                    tab_close_gate: Some(held.hook()),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .await;
        let mut entries = Vec::new();
        let mut sessions = Vec::new();
        // Distinct sessions avoid the per-session claim masking a broken cap.
        for index in 0..(REAP_BUDGET_PER_TICK + 1) {
            let id = format!("reap-burst-{index}");
            entries.push(install_exited_tab(&sup, &id).await.0);
            sessions.push(id);
        }

        let mut cursor = None;
        let (_stop_tx, mut stop) = oneshot::channel();
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        wait_until("four closes entered teardown", || {
            held.entered.load(Ordering::SeqCst) >= REAP_BUDGET_PER_TICK
        })
        .await;
        assert_eq!(
            sessions
                .iter()
                .filter(|id| sup.lifecycle_locks.claimed_for_test(id))
                .count(),
            REAP_BUDGET_PER_TICK,
            "one pass starts exactly its budget while all closes remain held"
        );
        assert_eq!(held.entered.load(Ordering::SeqCst), REAP_BUDGET_PER_TICK);
        let started: Vec<_> = entries
            .iter()
            .filter(|entry| sup.lifecycle_locks.claimed_for_test(&entry.info.id))
            .cloned()
            .collect();
        held.release.add_permits(REAP_BUDGET_PER_TICK);
        wait_for_closed_tabs(&sup, &started).await;
        wait_until("first closes released their claims", || {
            sessions
                .iter()
                .all(|id| !sup.lifecycle_locks.claimed_for_test(id))
        })
        .await;

        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        wait_until("next pass admitted the deferred close", || {
            held.entered.load(Ordering::SeqCst) == REAP_BUDGET_PER_TICK + 1
        })
        .await;
        held.release.add_permits(1);
        wait_for_closed_tabs(&sup, &entries).await;
    }

    /// Sampling advances while a tab's owned close is held inside teardown.
    ///
    /// The gate establishes a real close under its lifecycle claim, rather than
    /// inferring slow cleanup from elapsed time. Both tick and liveness-wake
    /// passes must return while it is held; a newer live screen sample proves
    /// the host's status work continued. A duplicate automatic start is refused and an
    /// explicit close still waits for the session claim and its final result.
    #[farhelm_testtrace::test]
    async fn tab_teardown_does_not_block_fresh_samples_or_start_duplicate_closes() {
        let state = StateDir::new();
        let held = HeldTabCloses::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                faults: super::super::core::FaultHooks {
                    tab_close_gate: Some(held.hook()),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .await;
        let (slow, tab) = install_exited_tab(&sup, "slow-reap").await;
        install_live_session(
            &sup,
            "sampling-peer",
            "i=0; while :; do i=$((i+1)); echo \"tick $i\"; sleep 0.05; done",
        )
        .await;
        let mut cursor = None;
        let (_stop_tx, mut stop) = oneshot::channel();
        tokio::time::timeout(
            TEST_DEADLINE,
            sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop),
        )
        .await
        .expect("sampling must not join held tab teardown");
        wait_until("close reached its teardown phase", || {
            held.entered.load(Ordering::SeqCst) == 1
        })
        .await;
        assert!(sup.lifecycle_locks.claimed_for_test("slow-reap"));
        assert!(
            sup.try_close_tab("slow-reap", &tab).is_none(),
            "a held close must exclude a duplicate start"
        );
        let explicit = sup.close_tab("slow-reap", &tab);
        tokio::pin!(explicit);
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(
                explicit.as_mut().poll(cx).is_pending()
            ))
            .await,
            "explicit close must still wait for the lifecycle claim"
        );
        let sample = sample_of(&sup, "sampling-peer").await;
        let before = sample.lock().expect("sample mutex").comparison.clone();
        assert!(
            before.is_some(),
            "first pass must establish a live baseline"
        );
        wait_for_busy_terminal_to_change(&sup, "sampling-peer").await;
        tokio::time::timeout(TEST_DEADLINE, reap_pass(&sup, &mut stop))
            .await
            .expect("liveness-wake pass must not join held teardown");
        tokio::time::timeout(
            TEST_DEADLINE,
            sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop),
        )
        .await
        .expect("next sample must not join held teardown");
        assert_ne!(
            sample.lock().expect("sample mutex").comparison,
            before,
            "peer must receive a fresh sample while close is held"
        );
        assert!(sup.lifecycle_locks.claimed_for_test("slow-reap"));
        assert_eq!(
            held.entered.load(Ordering::SeqCst),
            1,
            "later passes must not start a duplicate"
        );
        held.release.add_permits(1);
        // The explicit close takes the session's claim the moment the
        // automatic close releases it, so it must be driven to completion
        // before waiting for every claim to clear.
        let result = tokio::time::timeout(TEST_DEADLINE, &mut explicit)
            .await
            .expect("explicit close must settle after the automatic close");
        assert_eq!(
            result.expect_err("the original tab is now gone").kind,
            farhelm_proto::ErrorKind::NotFound
        );
        wait_for_closed_tabs(&sup, std::slice::from_ref(&slow)).await;
    }

    /// A pass over a REAL terminal that is producing output dates the
    /// observation on the entry, and a pass over one that is not leaves
    /// the value alone.
    ///
    /// The unit tests above pin the two halves separately — `observe`
    /// reports the change, `advanced_activity_stamp` decides whether it
    /// may move the value — and what is left to prove is that the sampling
    /// pass actually joins them to a live terminal rather than, say, dating
    /// every sample or none. The quantum is injected as zero because the
    /// production minute is unobservable in a test that does not sleep
    /// through one, and zero is exactly the setting that makes every
    /// observed change advance the value.
    ///
    /// Asserted against the ENTRY's cell rather than the database: these
    /// fixtures install entries directly into the session map with no row
    /// behind them, so `record_activity` finds nothing to update. The
    /// durable half is covered where a real create exists — the store's
    /// own tests, and the farhelm crate's e2e suite.
    #[farhelm_testtrace::test]
    async fn a_sampling_pass_dates_a_changing_terminal_and_leaves_a_still_one_alone() {
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                activity_quantum: Duration::ZERO,
                ..SupervisorSeams::default()
            },
        )
        .await;
        // One terminal redrawing a counter forever, one that never writes
        // anything at all. The still terminal's command is deliberately
        // output-FREE rather than "print one line and then wait": a line
        // printed at terminal startup can land between the baseline sample and
        // the next one, which is a genuine observed change and would fail
        // this test at random. The other quiet-terminal fixtures in this file
        // use the same `sleep` for the same reason.
        install_live_session(
            &sup,
            "busy",
            "i=0; while :; do i=$((i+1)); echo \"line $i\"; sleep 0.05; done",
        )
        .await;
        install_live_session(&sup, "still", "sleep 600").await;

        let busy_before = stamp_of(&sup, "busy").await;
        let still_before = stamp_of(&sup, "still").await;

        // Two passes minimum: the first establishes each terminal's baseline
        // and can date nothing, so only the second can observe a change.
        let mut cursor = None;
        let (_stop_tx, mut stop) = oneshot::channel();
        sample_until_activity_stamp_advances(
            &sup,
            "busy",
            busy_before,
            &mut cursor,
            &mut stop,
            "a terminal printing a new line every 50ms never had a change dated",
        )
        .await;

        assert_eq!(
            stamp_of(&sup, "still").await,
            still_before,
            "a terminal whose screen never changed has produced no activity to date"
        );
    }

    /// A real terminal runs the Codex reader end to end: four different
    /// composer frames (sparkle animation, draft edits) read idle and never
    /// move the durable activity cell, although every one of them changed
    /// the screen; a spinner in the terminal title, which is how Codex shows a
    /// running turn, then reads running and dates the session.
    ///
    /// Why it matters: this is the redraw-while-idle case that made idle
    /// sessions look recent and unread, driven through the real capture,
    /// title fetch, and sampling pass rather than a hand-built reading.
    ///
    /// The phase file is the stimulus, and exact equality with the requested
    /// trimmed frame is the readiness oracle. The test therefore waits for
    /// the emulator to hold every row before sampling rather than treating one
    /// phase-specific marker as proof that the rest of the frame arrived.
    #[farhelm_testtrace::test]
    async fn codex_composer_redraws_do_not_date_a_real_terminal_but_output_does() {
        let state = StateDir::new();
        let phase_file = state.path().join("codex-activity-phase");
        std::fs::write(&phase_file, "a").expect("seed the owned phase file");
        let phase_path = shell_words::quote(
            phase_file
                .to_str()
                .expect("the test state path is valid UTF-8"),
        );
        let command = format!(
            "last=''; while :; do phase=$(cat {phase_path}); if [ \"$phase\" != \"$last\" ]; \
             then case \"$phase\" in \
             a) printf '\\033[2J\\033[Hagent output\\n\\n› Ask Codex to do anything\\n\\n  custom footer' ;; \
             b) printf '\\033[2J\\033[Hagent output\\n⠁\\n› ⠂Ask Codex to do anything\\n⠄\\n  custom footer' ;; \
             c) printf '\\033[2J\\033[Hagent output\\n⠈\\n›\\n\\n  edited draft\\n⠐\\n  custom footer' ;; \
             d) printf '\\033[2J\\033[Hagent output\\n⠠\\n› another draft\\n⠁\\n⡀\\n  custom footer' ;; \
             output) printf '\\033]2;⠋ task | codex\\007\\033[2J\\033[Hagent output\\nreal tool output\\n\\n› another draft\\n\\n  custom footer' ;; \
             esac; last=$phase; fi; sleep 0.02; done"
        );
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                activity_quantum: Duration::ZERO,
                ..SupervisorSeams::default()
            },
        )
        .await;
        install_live_session_of_kind(&sup, "codex", &command, AgentKind::Codex).await;
        wait_for_terminal_frame(
            &sup,
            "codex",
            "agent output\n\n› Ask Codex to do anything\n\n  custom footer",
        )
        .await;

        let entry = sup
            .sessions
            .lock()
            .await
            .get("codex")
            .cloned()
            .expect("the Codex session is installed");
        entry
            .session
            .last_activity_at
            .store(1, std::sync::atomic::Ordering::Relaxed);
        let before = stamp_of(&sup, "codex").await;
        let mut cursor = None;
        let (_stop_tx, mut stop) = oneshot::channel();
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        for (phase, frame) in [
            (
                "b",
                "agent output\n⠁\n› ⠂Ask Codex to do anything\n⠄\n  custom footer",
            ),
            (
                "c",
                "agent output\n⠈\n›\n\n  edited draft\n⠐\n  custom footer",
            ),
            (
                "d",
                "agent output\n⠠\n› another draft\n⠁\n⡀\n  custom footer",
            ),
        ] {
            std::fs::write(&phase_file, phase).expect("advance the owned phase file");
            wait_for_terminal_frame(&sup, "codex", frame).await;
            sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        }
        assert_eq!(classify(&sup, "codex").await, SessionStatus::Idle);
        assert_eq!(
            stamp_of(&sup, "codex").await,
            before,
            "composer animation and draft edits must not date the session"
        );

        std::fs::write(&phase_file, "output").expect("request real output");
        wait_for_terminal_frame(
            &sup,
            "codex",
            "agent output\nreal tool output\n\n› another draft\n\n  custom footer",
        )
        .await;
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        assert!(
            stamp_of(&sup, "codex").await > before,
            "a running turn, shown by the title spinner, must advance the activity stamp"
        );
        assert_eq!(classify(&sup, "codex").await, SessionStatus::Running);
    }

    /// The reap still runs when NO agent terminal is live — the sampler's
    /// `live.is_empty()` early return must not be reached before it (an easy
    /// regression: reaping placed after that return would strand tabs on
    /// exactly the sessions whose agents exited).
    ///
    /// A dedicated supervisor whose ONLY session has an exited agent, so the
    /// emptiness is real rather than incidental.
    #[farhelm_testtrace::test]
    async fn an_exited_tab_is_reaped_when_no_agent_is_live() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let (entry, _tab) = install_exited_tab(&sup, "reap-dead-agent").await;
        assert!(
            entry.terminal.is_none(),
            "premise: no live agent terminal anywhere"
        );

        let mut cursor = None;
        let (_stop_tx, mut stop) = oneshot::channel();
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        wait_for_closed_tabs(&sup, std::slice::from_ref(&entry)).await;
    }

    /// A tick retains an agent exit even when no client asks for a list,
    /// while a read-only supervisor leaves the same observed fact unwritten.
    ///
    /// The durable assertion is the important half: without it, an exit
    /// caught between list requests would be lost on the next host reboot,
    /// when reload can no longer recover the dead terminal's status code.
    /// The read-only case uses a second real dead terminal so it verifies
    /// that the
    /// `may_record` gate covers ticker witnessing itself, not merely a
    /// later failure to mirror a successful write.
    #[farhelm_testtrace::test]
    async fn a_tick_retains_a_witnessed_agent_exit_but_read_only_does_not() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;

        let recorded_terminal = spawn_host(&sup, "ticker-exit", "exit 7").await;
        let recorded =
            install_durable_running_entry(&sup, "ticker-exit", recorded_terminal.clone()).await;
        wait_for_dead_terminal(&recorded_terminal).await;
        assert_eq!(
            recorded_terminal.exit_code(),
            Some(7),
            "the fixture must hold the program's real exit code before the ticker observes it"
        );

        let mut cursor = None;
        let (_stop_tx, mut stop) = never_stopped();
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;

        assert_eq!(
            stored_outcome(&sup, "ticker-exit").await,
            LastOutcome::Exited {
                exit_code: Some(7),
                annotation: None,
            },
            "one tick must retain the observed exit without a list request"
        );
        assert_eq!(
            *recorded.run.outcome.lock().expect("outcome mutex"),
            LastOutcome::Exited {
                exit_code: Some(7),
                annotation: None,
            },
            "the ticker must mirror its committed outcome for immediate replies"
        );

        let readonly_terminal = spawn_host(&sup, "ticker-read-only", "exit 7").await;
        let readonly =
            install_durable_running_entry(&sup, "ticker-read-only", readonly_terminal.clone())
                .await;
        wait_for_dead_terminal(&readonly_terminal).await;
        sup.may_record.store(false, Ordering::SeqCst);

        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;

        assert_eq!(
            stored_outcome(&sup, "ticker-read-only").await,
            LastOutcome::Running,
            "a supervisor without write standing must not persist an observed exit"
        );
        assert_eq!(
            *readonly.run.outcome.lock().expect("outcome mutex"),
            LastOutcome::Running,
            "a read-only observation must not turn this supervisor's reply cache into a claim"
        );
    }

    /// A liveness wake preserves an owned agent's exit before the next tick.
    /// Lists show that exit immediately but never store it; the wake must
    /// commit so losing the terminal cannot discard its final exit code.
    ///
    /// The hint check only shows that the wake told the helm something
    /// changed: `reap_pass` hints unconditionally on entry, because an exit
    /// is visible to lists before any reap, so it cannot tell whether the
    /// commit hinted again. The durable outcome is what pins the commit.
    #[farhelm_testtrace::test]
    async fn a_liveness_wake_commits_an_exit_and_hints() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let terminal = spawn_host(&sup, "list-exit", "exit 3").await;
        install_durable_running_entry(&sup, "list-exit", terminal.clone()).await;
        wait_for_dead_terminal(&terminal).await;
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;

        let reply = super::super::listing::list_all(&sup).await.expect("list");
        assert_eq!(
            reply.sessions[0].status,
            SessionStatus::Exited { exit_code: Some(3) }
        );
        assert_eq!(
            stored_outcome(&sup, "list-exit").await,
            LastOutcome::Running,
            "a list must not commit even a positively owned dead terminal"
        );
        let (_stop_tx, mut stop) = never_stopped();
        reap_pass(&sup, &mut stop).await;

        assert_eq!(
            stored_outcome(&sup, "list-exit").await,
            LastOutcome::Exited {
                exit_code: Some(3),
                annotation: None,
            },
            "fixture premise: the wake recorded the exit"
        );
        hints.expect_hint("the exit the wake observed").await;
    }

    /// A read-only observer retains launch errors for repeated cached replies.
    /// The failure detail cannot be reconstructed from a dead terminal, and
    /// neither listing nor a liveness wake may consume queued hook reports.
    #[farhelm_testtrace::test]
    async fn a_wake_caches_uncommitted_launch_errors_without_sweeping_reports() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let terminal = spawn_host(&sup, "wake-failure", "exit 7").await;
        let entry = install_durable_running_entry(&sup, "wake-failure", terminal.clone()).await;
        wait_for_dead_terminal(&terminal).await;
        let spec = crate::launch::spec_path_for_launch(state.path(), "wake-failure", 0);
        std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
        let sentinel = crate::launch::status_path_for_spec(&spec);
        std::fs::write(&sentinel, b"exec_failed argv0=agent errno=2").unwrap();
        let report_dir = crate::hook_report::session_dir(state.path(), "wake-failure").unwrap();
        std::fs::create_dir_all(&report_dir).unwrap();
        let report = report_dir.join("latest.json");
        std::fs::write(&report, b"invalid report").unwrap();
        assert!(
            sentinel.exists() && report.exists(),
            "fixture evidence must precede the wake"
        );
        sup.may_record.store(false, Ordering::SeqCst);
        let (_stop_tx, mut stop) = never_stopped();
        reap_pass(&sup, &mut stop).await;
        assert_eq!(
            stored_outcome(&sup, "wake-failure").await,
            LastOutcome::Running
        );
        assert!(report.exists(), "wake must not drain hook reports");
        std::fs::remove_file(&sentinel).unwrap();
        for _ in 0..2 {
            let reply = super::super::listing::list_all(&sup).await.unwrap();
            assert!(
                matches!(&reply.sessions[0].status, SessionStatus::Error { detail, .. }
                if detail.contains("exec_failed")),
                "cached launch failure survives without a file"
            );
            assert!(
                report.exists(),
                "list must not run capture or discard queued reports"
            );
        }
        assert!(entry.run.launch_error.lock().unwrap().is_some());
        sup.may_record.store(true, Ordering::SeqCst);
        let before = stored_outcome(&sup, "wake-failure").await;
        super::super::listing::list_all(&sup).await.unwrap();
        assert!(report.exists(), "a recording list must not run capture");
        assert_eq!(
            stored_outcome(&sup, "wake-failure").await,
            before,
            "recording authority does not let lists commit"
        );
        // Restore the authoritative evidence for a recording observer to retry.
        std::fs::write(&sentinel, b"exec_failed argv0=agent errno=2").unwrap();
        reap_pass(&sup, &mut stop).await;
        assert!(matches!(
            stored_outcome(&sup, "wake-failure").await,
            LastOutcome::Error { .. }
        ));
        assert!(
            entry.run.launch_error.lock().unwrap().is_none(),
            "durable Error replaces the cache"
        );
        assert!(
            report.exists(),
            "even a recording wake must leave capture to the timer"
        );
    }

    /// Owned terminal death makes successful negative reads final for this launch.
    /// Poisoning the file afterward distinguishes a skipped read from a read
    /// whose result merely happens not to change the durable outcome. Reload
    /// must reset the obligation and discover evidence afresh.
    #[farhelm_testtrace::test]
    async fn settled_launch_reads_stop_until_supervisor_reload() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let terminal = spawn_host(&sup, "settled", "exit 4").await;
        let entry = install_durable_running_entry(&sup, "settled", terminal.clone()).await;
        wait_for_dead_terminal(&terminal).await;
        observe_for_test(&sup).await;
        assert!(matches!(
            stored_outcome(&sup, "settled").await,
            LastOutcome::Exited {
                exit_code: Some(4),
                ..
            }
        ));
        assert!(entry.run.launch_reads_settled.load(Ordering::Relaxed));
        let spec = crate::launch::spec_path_for_launch(state.path(), "settled", 0);
        std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
        let sentinel = crate::launch::status_path_for_spec(&spec);
        std::fs::write(&sentinel, b"").unwrap();
        assert!(
            super::super::launch_artifacts::read_launch_sentinel(state.path(), "settled", 0)
                .await
                .is_err(),
            "premise: an actual read would fail"
        );
        assert!(
            observe_entry(&sup, &entry)
                .await
                .unwrap()
                .sentinel
                .is_none()
        );
        std::fs::write(&sentinel, b"exec_failed argv0=agent errno=2").unwrap();
        // Let go of the host as an orderly stop does, so that the reload
        // below adopts it rather than meeting this supervisor's runtime
        // still connected and leaving the session unread.
        sup.stop_in_order().await;
        drop((terminal, entry));
        drop(sup);
        let reloaded = supervisor_with(&state, SupervisorSeams::default()).await;
        assert!(
            matches!(
                stored_outcome(&reloaded, "settled").await,
                LastOutcome::Error { .. }
            ),
            "reload must read again"
        );
        let entry = reloaded.sessions.lock().await["settled"].clone();
        assert!(!entry.run.launch_reads_settled.load(Ordering::Relaxed));
        assert!(entry.run.launch_cleanup_done.load(Ordering::Relaxed));
        assert!(!sentinel.exists());
    }

    /// Inconclusive observations remain retryable, even after an inferred exit.
    /// Same-boot absence cannot prove the shim finished;
    /// authority, read and write failures cannot settle it either. A cached
    /// uncommitted error also remains an outstanding evidence obligation.
    #[farhelm_testtrace::test]
    async fn unsettled_launch_reads_keep_discovering_late_failures() {
        for mode in [
            "absent",
            "read-only",
            "read-error",
            "write-error",
            "cached-error",
        ] {
            let state = StateDir::new();
            let sup = supervisor_with(&state, SupervisorSeams::default()).await;
            let terminal = spawn_host(&sup, "retry-read", "exit 5").await;
            let entry = install_durable_running_entry(&sup, "retry-read", terminal.clone()).await;
            wait_for_dead_terminal(&terminal).await;
            let spec = crate::launch::spec_path_for_launch(state.path(), "retry-read", 0);
            std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
            let sentinel = crate::launch::status_path_for_spec(&spec);
            // The entry the observer reads: the dead host itself, or, for
            // "absent", the same launch on a host that has ended, which
            // isolates the missing-evidence contract from the host's own
            // retention of its final state.
            let mut observed = Arc::clone(&entry);
            match mode {
                "absent" => {
                    observed = on_terminal(&entry, gone_terminal(&sup, "retry-read"));
                }
                "read-only" => {
                    sup.may_record.store(false, Ordering::SeqCst);
                }
                "read-error" => {
                    std::fs::write(&sentinel, b"").unwrap();
                }
                "write-error" => {
                    let conn =
                        rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
                    conn.execute_batch("CREATE TRIGGER refuse_outcome BEFORE UPDATE OF outcome_state ON sessions BEGIN SELECT RAISE(FAIL, 'injected outcome failure'); END;").unwrap();
                }
                "cached-error" => {
                    *entry.run.launch_error.lock().unwrap() =
                        Some(super::super::launch_artifacts::LaunchError {
                            detail: "uncommitted failure".into(),
                            inferred: false,
                        });
                }
                _ => unreachable!(),
            }
            observe_entries(&sup, std::slice::from_ref(&observed)).await;
            assert!(
                !entry.run.launch_reads_settled.load(Ordering::Relaxed),
                "{mode}"
            );
            if mode == "absent" {
                assert!(
                    matches!(
                        stored_outcome(&sup, "retry-read").await,
                        LastOutcome::Exited { .. }
                    ),
                    "an inferred exit must not settle same-boot absence"
                );
            } else if mode != "cached-error" {
                assert_eq!(
                    stored_outcome(&sup, "retry-read").await,
                    LastOutcome::Running,
                    "{mode}: failure must not commit an exit"
                );
            }
            if mode == "write-error" {
                let conn = rusqlite::Connection::open(state.path().join("supervisor.db")).unwrap();
                conn.execute_batch("DROP TRIGGER refuse_outcome;").unwrap();
            }
            sup.may_record.store(true, Ordering::SeqCst);
            std::fs::write(&sentinel, b"exec_failed argv0=agent errno=2").unwrap();
            assert!(
                super::super::launch_artifacts::read_launch_sentinel(state.path(), "retry-read", 0)
                    .await
                    .unwrap()
                    .is_some(),
                "premise: late failure is readable"
            );
            observe_entries(&sup, std::slice::from_ref(&observed)).await;
            assert!(
                matches!(
                    stored_outcome(&sup, "retry-read").await,
                    LastOutcome::Error { .. }
                ),
                "{mode}: late failure must supersede inference"
            );
        }
    }

    /// An observed reboot ends an already-exited launch's evidence writers too.
    /// Its Exited outcome must survive unchanged, while negative reads become
    /// final even after another supervisor restart in the new boot. Poisoning
    /// the sentinel after settlement proves that later passes skip the read.
    #[farhelm_testtrace::test]
    async fn pre_reboot_exited_launch_reads_settle_across_supervisor_restarts() {
        let state = StateDir::new();
        let seams = |boot: &'static str| SupervisorSeams {
            boot_id: Arc::new(move || Ok(Some(boot.into()))),
            ..SupervisorSeams::default()
        };
        let sup = supervisor_with(&state, seams("boot-a")).await;
        let terminal = spawn_host(&sup, "ended-boot", "exit 4").await;
        install_durable_running_entry(&sup, "ended-boot", terminal.clone()).await;
        wait_for_dead_terminal(&terminal).await;
        observe_for_test(&sup).await;
        let exited = LastOutcome::Exited {
            exit_code: Some(4),
            annotation: None,
        };
        assert_eq!(stored_outcome(&sup, "ended-boot").await, exited);
        let report = terminal.shutdown().await.expect("end the fixture's host");
        assert!(report.ended, "premise: the host has ended: {report:?}");
        assert!(
            !terminal.socket().exists(),
            "premise: nothing serves the host's socket"
        );
        drop(sup);

        let same_boot = supervisor_with(&state, seams("boot-a")).await;
        let entry = same_boot.sessions.lock().await["ended-boot"].clone();
        assert!(!entry.run.launch_boot_ended);
        observe_for_test(&same_boot).await;
        assert!(
            !entry.run.launch_reads_settled.load(Ordering::Relaxed),
            "same-boot absence must remain retryable after supervisor restart"
        );
        drop(same_boot);

        let spec = crate::launch::spec_path_for_launch(state.path(), "ended-boot", 0);
        std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
        let sentinel = crate::launch::status_path_for_spec(&spec);
        // Both constructions use boot-b: only the first witnesses the reboot.
        // The second must recover finality from storage rather than that event.
        for _ in 0..2 {
            let sup = supervisor_with(&state, seams("boot-b")).await;
            assert_eq!(stored_outcome(&sup, "ended-boot").await, exited);
            assert!(!terminal.socket().exists());
            let entry = sup.sessions.lock().await["ended-boot"].clone();
            assert!(entry.run.launch_boot_ended);
            assert!(!entry.run.launch_reads_settled.load(Ordering::Relaxed));
            sup.may_record.store(false, Ordering::SeqCst);
            observe_for_test(&sup).await;
            assert!(!entry.run.launch_reads_settled.load(Ordering::Relaxed));
            sup.may_record.store(true, Ordering::SeqCst);
            std::fs::write(&sentinel, b"").unwrap();
            assert!(
                super::super::launch_artifacts::read_launch_sentinel(state.path(), "ended-boot", 0)
                    .await
                    .is_err(),
                "premise: the negative read cannot succeed yet"
            );
            observe_for_test(&sup).await;
            assert!(!entry.run.launch_reads_settled.load(Ordering::Relaxed));
            std::fs::remove_file(&sentinel).unwrap();
            observe_for_test(&sup).await;
            assert!(entry.run.launch_reads_settled.load(Ordering::Relaxed));
            std::fs::write(&sentinel, b"").unwrap();
            assert!(
                super::super::launch_artifacts::read_launch_sentinel(state.path(), "ended-boot", 0)
                    .await
                    .is_err(),
                "premise: a repeated read would fail"
            );
            assert!(observe_entry(&sup, &entry).await.is_ok());
            std::fs::remove_file(&sentinel).unwrap();
        }
    }

    /// Boot interruption is final without an owned terminal: the previous boot's
    /// shim cannot write more evidence. Use the store's actual conversion so
    /// the fixture does not invent another meaning for Interrupted.
    #[farhelm_testtrace::test]
    async fn boot_interrupted_launch_reads_settle_without_a_terminal() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let terminal = spawn_host(&sup, "boot-settled", "exit 0").await;
        let entry = install_durable_running_entry(&sup, "boot-settled", terminal.clone()).await;
        wait_for_dead_terminal(&terminal).await;
        sup.store
            .record_boot(
                "new-test-boot",
                true,
                std::collections::HashMap::new(),
                None,
            )
            .await
            .unwrap();
        let outcome = stored_outcome(&sup, "boot-settled").await;
        assert_eq!(outcome, LastOutcome::Interrupted);
        sup.mirror_committed_outcome(&entry, &outcome);
        let absent = on_terminal(&entry, gone_terminal(&sup, "boot-settled"));
        observe_entries(&sup, std::slice::from_ref(&absent)).await;
        assert!(entry.run.launch_reads_settled.load(Ordering::Relaxed));
        let spec = crate::launch::spec_path_for_launch(state.path(), "boot-settled", 0);
        std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
        std::fs::write(crate::launch::status_path_for_spec(&spec), b"").unwrap();
        assert!(observe_entry(&sup, &absent).await.is_ok());
    }

    /// Artifact removal is retried until it succeeds, then stops for this Error.
    /// A directory at the sentinel path supplies a real read failure without
    /// relying on permissions (which privileged test runners can bypass).
    #[farhelm_testtrace::test]
    async fn error_cleanup_retries_failures_then_stops_after_success() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let terminal = spawn_host(&sup, "cleanup-once", "exit 0").await;
        let entry = install_durable_running_entry(&sup, "cleanup-once", terminal.clone()).await;
        wait_for_dead_terminal(&terminal).await;
        let outcome = sup
            .store
            .transition(
                "cleanup-once",
                0,
                Transition::SentinelError {
                    inferred: false,
                    detail: "failed launch".into(),
                    address: Some(terminal.recorded_address().to_string()),
                },
            )
            .await
            .unwrap()
            .expect("durable Error row");
        sup.mirror_committed_outcome(&entry, &outcome);
        assert!(matches!(
            stored_outcome(&sup, "cleanup-once").await,
            LastOutcome::Error { .. }
        ));
        let spec = crate::launch::spec_path_for_launch(state.path(), "cleanup-once", 0);
        std::fs::create_dir_all(spec.parent().unwrap()).unwrap();
        let sentinel = crate::launch::status_path_for_spec(&spec);
        std::fs::create_dir(&sentinel).unwrap();
        std::fs::write(&spec, b"leftover credentials").unwrap();
        observe_for_test(&sup).await;
        assert!(!entry.run.launch_cleanup_done.load(Ordering::Relaxed));
        assert!(
            spec.exists() && sentinel.is_dir(),
            "unreadable acceptance evidence must be retained"
        );
        std::fs::remove_dir(&sentinel).unwrap();
        std::fs::write(&sentinel, b"exec_failed argv0=agent errno=2").unwrap();
        std::fs::remove_file(&spec).unwrap();
        std::fs::create_dir(&spec).unwrap();
        observe_for_test(&sup).await;
        assert!(
            !entry.run.launch_cleanup_done.load(Ordering::Relaxed),
            "a failed unlink must remain retryable even after acceptance settled"
        );
        assert!(!sentinel.exists() && spec.is_dir());
        std::fs::remove_dir(&spec).unwrap();
        std::fs::write(&spec, b"leftover credentials").unwrap();
        observe_for_test(&sup).await;
        assert!(entry.run.launch_cleanup_done.load(Ordering::Relaxed));
        assert!(!spec.exists() && !sentinel.exists());
        // Replanting an artifact is only a read/cleanup detector: the real
        // finished shim cannot recreate it after successful cleanup.
        std::fs::write(&spec, b"cleanup detector").unwrap();
        observe_for_test(&sup).await;
        assert!(
            spec.exists(),
            "successful cleanup must not run on every pass"
        );
    }

    /// The sampling half, against real terminals: one that keeps printing
    /// accumulates observed CHANGE, one that prints nothing does not, and
    /// both are sampled.
    ///
    /// Both halves earn their place. Without the busy case the sampler
    /// could be doing nothing at all; without the quiet case it could be
    /// calling every terminal changed — a capture that carried styling noise,
    /// or a baseline that counted the first sample as output — which would
    /// have item 2's classifier report every session running forever. The
    /// still terminal is the negative evidence. Their clocks are deliberately
    /// decoupled: after the still terminal qualifies as quiet, the test waits
    /// for a LATER busy comparison that observes change. Sampling the busy
    /// terminal at the instant its peer reaches a threshold can legitimately
    /// catch one unchanged grid on a loaded runner.
    #[farhelm_testtrace::test]
    async fn samples_accumulate_for_a_busy_terminal_and_stay_quiet_for_a_still_one() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        // Distinct text on every line: a loop echoing a CONSTANT would
        // fill the screen and then scroll identical rows past it,
        // producing a grid that never changes — a busy terminal this test
        // would then call quiet.
        install_live_session(
            &sup,
            "busy",
            "i=0; while true; do i=$((i+1)); echo \"tick $i\"; sleep 0.05; done",
        )
        .await;
        install_live_session(&sup, "still", "sleep 300").await;

        let busy = sample_of(&sup, "busy").await;
        let still = sample_of(&sup, "still").await;
        let ticker = start_ticker(&sup);
        wait_until(
            "the still terminal's quiet streak passed the classifier's threshold",
            || still.lock().expect("activity mutex").unchanged_streak >= 3,
        )
        .await;
        let busy_samples_after_still_qualified = busy.lock().expect("activity mutex").samples;
        wait_until(
            "the busy terminal observed a change after its quiet peer qualified",
            || {
                let sample = busy.lock().expect("activity mutex");
                sample.samples > busy_samples_after_still_qualified && sample.unchanged_streak == 0
            },
        )
        .await;
        ticker.shutdown().await;

        assert_eq!(classify(&sup, "busy").await, SessionStatus::Running);
        assert_eq!(classify(&sup, "still").await, SessionStatus::Idle);

        let busy = busy.lock().expect("activity mutex");
        assert!(
            busy.samples > 1,
            "change can only be established by comparing two samples"
        );
        assert!(
            busy.comparison
                .as_deref()
                .is_some_and(|tail| tail.contains("tick")),
            "the tail is what the screen readers read, so it has to carry the terminal's real \
             text; got {:?}",
            busy.comparison
        );
        let still = still.lock().expect("activity mutex");
        assert_eq!(
            still.unchanged_streak,
            still.samples - 1,
            "every comparison on a terminal that printed nothing is an unchanged one — the streak \
             must count them all rather than resetting on capture noise"
        );
    }

    /// Shutdown is deterministic: once `shutdown` returns, no tick can
    /// still be in flight.
    ///
    /// The property every other ticker test leans on. They all assert
    /// against state a stray pass could still be mutating, and a
    /// `shutdown` that returned while a tick was mid-pass would make those
    /// assertions race a writer — intermittently, and only under load,
    /// which is the worst way for a test suite to be wrong.
    ///
    /// Not a leak test, whatever the sleep below might suggest: each
    /// `#[tokio::test]` gets its own runtime, which is torn down with the
    /// test, so a task this file forgot to stop could not outlive it
    /// anyway. What the sleep checks is the real property — that samples
    /// stop accumulating and STAY stopped, rather than one more pass
    /// landing after the handle said it was done.
    #[farhelm_testtrace::test]
    async fn shutdown_stops_the_ticker_and_waits_for_it() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        install_live_session(&sup, "one", "sleep 300").await;
        let sample = sample_of(&sup, "one").await;

        let ticker = start_ticker(&sup);
        wait_until("the ticker sampled at least once", || {
            sample.lock().expect("activity mutex").samples > 0
        })
        .await;
        ticker.shutdown().await;

        let settled = sample.lock().expect("activity mutex").samples;
        // This full window proves shutdown prevents later ticks rather than
        // merely waiting for the one already in flight.
        observe_unchanged_for(TEST_INTERVAL * 6).await;
        assert_eq!(
            sample.lock().expect("activity mutex").samples,
            settled,
            "a stopped ticker must not still be sampling several intervals later"
        );
    }

    /// Shutdown waits for report reconciliation already inside a tick.
    /// Hold the drain at its directory snapshot, before the refresh and silent-hook
    /// warning. Periodic refresh skips busy capture claims, so a held claim cannot
    /// establish this boundary anymore. Disable the independent watcher so only
    /// the ticker can reach the gate; the warning latch afterwards proves that
    /// same pass finished rather than being cancelled when stop was requested.
    #[farhelm_testtrace::test]
    async fn shutdown_waits_out_a_report_refresh_already_in_flight() {
        let state = StateDir::new();
        let entered = Arc::new(tokio::sync::Notify::new());
        let release = Arc::new(tokio::sync::Notify::new());
        let watch_failed = Arc::new(AtomicBool::new(false));
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                faults: crate::service::FaultHooks {
                    report_watch_creation: Some(Arc::new({
                        let watch_failed = Arc::clone(&watch_failed);
                        move || {
                            watch_failed.store(true, Ordering::Relaxed);
                            anyhow::bail!("ticker-only cooperative stop fixture")
                        }
                    })),
                    report_drain_listed: Some(Arc::new({
                        let entered = Arc::clone(&entered);
                        let release = Arc::clone(&release);
                        move || {
                            let release = Arc::clone(&release);
                            entered.notify_one();
                            Box::pin(async move { release.notified().await })
                        }
                    })),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .await;
        // Startup must finish before the directory exists: otherwise its own
        // reconciliation would wait at the gate before a ticker could be started.
        let root = state.path().join(crate::hook_report::REPORTS_DIR);
        assert!(
            !root.exists(),
            "startup did not enter the report drain gate"
        );
        std::fs::create_dir(&root).expect("make the ticker's drain reach its snapshot");
        let mut entry = entry_with(None, crate::store::LastOutcome::Running);
        entry.info.id = "silent-hook".into();
        entry.snapshot.kind = farhelm_proto::AgentKind::Claude;
        entry.run.hooked.store(true, Ordering::Relaxed);
        *entry.run.first_input.lock().unwrap() =
            Some(std::time::Instant::now() - Duration::from_secs(3600));
        let entry = Arc::new(entry);
        sup.sessions
            .lock()
            .await
            .insert(entry.info.id.clone(), Arc::clone(&entry));
        let ticker = start_ticker(&sup);
        assert!(
            watch_failed.load(Ordering::Relaxed),
            "only the ticker may drain"
        );
        tokio::time::timeout(TEST_DEADLINE, entered.notified())
            .await
            .unwrap_or_else(|error| {
                panic!(
                    "ticker must reach the held report drain: {error}; root_exists={}; hook_warned={}",
                    root.is_dir(),
                    entry.run.hook_warned.load(Ordering::Relaxed)
                )
            });
        let shutdown = ticker.shutdown();
        tokio::pin!(shutdown);
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(
                std::future::Future::poll(shutdown.as_mut(), cx).is_pending()
            ))
            .await,
            "shutdown must wait for the refresh already in flight"
        );
        assert!(!entry.run.hook_warned.load(Ordering::Relaxed));
        release.notify_one();
        tokio::time::timeout(TEST_DEADLINE, shutdown)
            .await
            .expect("shutdown after report drain release");
        assert!(
            entry.run.hook_warned.load(Ordering::Relaxed),
            "the in-flight pass must finish before shutdown returns"
        );
    }

    /// A ticker outliving its supervisor ends by itself.
    ///
    /// The `Weak` is not a stylistic choice: a task holding an `Arc` would
    /// keep the state directory's claim and the SQLite connection alive for as long as the runtime lived, so an embedder
    /// dropping a supervisor would silently keep one running against it.
    /// Proven WITHOUT sending the stop signal, because the stop signal
    /// would prove nothing about the upgrade.
    ///
    /// The drop deliberately waits for one tick to have COMPLETED first.
    /// Dropping immediately would let the loop end while still parked on
    /// its very first interval — a task that never reached the upgrade at
    /// all — and the assertion below would pass without the `Weak` being
    /// load-bearing in the slightest.
    #[farhelm_testtrace::test]
    async fn the_task_ends_when_its_supervisor_is_dropped() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        install_live_session(&sup, "one", "sleep 300").await;
        let sample = sample_of(&sup, "one").await;
        let ticker = start_ticker(&sup);
        wait_until(
            "the ticker completed a pass against this supervisor",
            || sample.lock().expect("activity mutex").samples > 0,
        )
        .await;
        drop(sup);
        wait_until("the ticker noticed its supervisor was gone", || {
            ticker.is_finished()
        })
        .await;
        // `is_finished` alone cannot tell "ended because the upgrade
        // failed" from "ended by PANICKING", and a panic on the very first
        // tick would satisfy the wait above perfectly. `shutdown` consumes
        // the `JoinError`, so only a clean end passes.
        ticker.shutdown().await;
    }

    /// The whole of what one cell records, in sequence: the first look is
    /// not evidence, repeats accumulate, and any change resets.
    ///
    /// A unit test rather than one on a real terminal because each mistake it guards
    /// against is one character wide with a large blast radius. Counting
    /// sample one as quiet would start every session's decay a step in —
    /// including every session on a supervisor that just restarted.
    /// Failing to RESET on a change is worse in the other direction: a
    /// session that went quiet once would be idle forever, however busy it
    /// became afterwards, which is the "always wrong in the same
    /// direction" failure that makes a status column worthless.
    #[farhelm_testtrace::test]
    fn the_first_sample_is_not_evidence_and_any_change_resets_the_streak() {
        let mut sample = ActivitySample::default();

        assert!(
            !sample.observe("hello".to_string()),
            "a baseline is not a change; reporting one here would date every session's \
             activity to the moment it was first looked at"
        );
        assert_eq!(sample.samples, 1);
        assert_eq!(
            sample.unchanged_streak, 0,
            "one observation cannot establish that anything stood still"
        );

        assert!(!sample.observe("hello".to_string()));
        assert_eq!(
            sample.unchanged_streak, 1,
            "the first COMPARISON is the first evidence of quiet"
        );
        assert!(!sample.observe("hello".to_string()));
        assert_eq!(sample.unchanged_streak, 2, "and they accumulate");

        assert!(
            sample.observe("hello world".to_string()),
            "the reported change is what dates `SessionCells::last_activity_at`, so it must \
             track the same comparison the streak reset does"
        );
        assert_eq!(
            sample.unchanged_streak, 0,
            "a change resets the decay outright; the classifier reads this as 'how many times \
             running have I seen nothing new'"
        );
        assert_eq!(sample.comparison.as_deref(), Some("hello world"));

        assert!(sample.observe("hello there".to_string()));
        assert_eq!(sample.unchanged_streak, 0);
        assert_eq!(sample.samples, 5);
    }

    /// A size, for tests that only care whether it changed.
    fn columns(cols: u16) -> Size {
        Size { cols, rows: 24 }
    }

    /// An idle generic session with a known size. Starting from idle
    /// lets the next sample test both recency and work-start ordering.
    fn idle_before_resize() -> ActivitySample {
        let mut sample = ActivitySample::default();
        sample.note_size(columns(80), 0, 0);
        for _ in 0..=QUIET_SAMPLES_BEFORE_IDLE {
            sample.observe("$ ".to_owned());
        }
        assert_eq!(sample.reading.state, ScreenState::Idle);
        sample
    }

    /// A short command after attach can finish before the next sample.
    /// Count its output whether or not that sample sees the requested
    /// size yet, including when the first redraw already happened.
    #[farhelm_testtrace::test]
    fn input_ends_the_resize_window_even_before_the_size_changes() {
        let reader = reader_for(AgentKind::Generic);
        for (redrawn, cols) in [(false, 80), (false, 40), (true, 40)] {
            let mut sample = idle_before_resize();
            sample.note_resize(columns(40), Some(columns(80)), 1);
            if redrawn {
                sample.note_size(columns(40), 1, 1);
                assert!(!sample.observe("redraw".to_owned()));
            }
            sample.note_user_input();
            let applied = u64::from(cols == 40);
            sample.note_size(columns(cols), applied, applied);
            let output = sample.observe_screen(reader, "ls", "");
            assert!(output.starts_work());
            assert!(output.dates_activity());
            sample.note_size(columns(40), 1, 1);
            assert!(sample.observe("ls\nfile".to_owned()));
        }
    }

    /// On reload the viewer can reattach and type before the first
    /// capture. That capture still only establishes the baseline, but
    /// seeing the requested size later must not hide the command's reply.
    /// During replay we have no reliable previous size, even when the
    /// historical screen happens to be at the requested width.
    #[farhelm_testtrace::test]
    fn input_before_the_first_sample_clears_the_attach_resize() {
        for previous in [None, Some(columns(80))] {
            let activity = ActivitySample::reloaded();
            let mut sample = activity.lock().unwrap();
            sample.note_resize(columns(40), previous, 1);
            sample.note_user_input();
            sample.note_size(columns(80), 0, 0);
            assert!(!sample.observe("$ ".to_owned()));
            assert!(sample.startup_provisional);
            sample.note_size(columns(40), 1, 1);
            let output = sample.observe_screen(reader_for(AgentKind::Generic), "ls", "");
            assert!(output.dates_activity());
            assert!(!sample.startup_provisional);
        }
    }

    /// A reloaded shell can still be drawing its prompt at the new
    /// width when sampled for the first time. Its finished redraw must
    /// leave the session provisional. Typing ends that grace period,
    /// and an attach known to leave the size unchanged gets none to
    /// begin with. During replay the old size is unknown, so allow
    /// for a redraw even at the original width.
    #[farhelm_testtrace::test]
    async fn an_attach_resize_before_the_first_sample_protects_the_second() {
        let reader = reader_for(AgentKind::Generic);
        let terminal = a_terminal();
        let known = Some(columns(80));
        for (previous, width, typed) in [
            (known, 40, false),
            (known, 40, true),
            (known, 80, false),
            (None, 80, false),
            (None, 80, true),
        ] {
            let activity = ActivitySample::reloaded();
            let target = columns(width);
            ActivitySample::queue_resize(&activity, &terminal, target, previous, || {
                assert!(
                    activity.try_lock().is_err(),
                    "a sample could race the resize"
                );
                Ok(1)
            })
            .unwrap();
            let mut sample = activity.lock().unwrap();
            let resizes = u64::from(width != 80);
            sample.note_size(target, 1, resizes);
            assert!(
                !sample
                    .observe_screen(reader, "baseline", "")
                    .dates_activity()
            );
            assert!(sample.startup_provisional);
            drop(sample);
            if typed {
                ActivitySample::queue_user_input(&activity, &terminal, || {
                    assert!(activity.try_lock().is_err(), "a sample could race the echo");
                    Ok(())
                })
                .unwrap();
            } else {
                // Failed delivery must not clear a real resize window.
                let failed = ActivitySample::queue_user_input(&activity, &terminal, || {
                    anyhow::bail!("closed")
                });
                assert!(failed.is_err());
            }
            let mut sample = activity.lock().unwrap();
            sample.note_size(target, 1, resizes);
            let second = sample.observe_screen(reader, "changed", "");
            let redraw = !typed && (previous.is_none() || width != 80);
            assert_eq!(second.dates_activity(), !redraw);
            assert_eq!(sample.startup_provisional, redraw);
            sample.note_size(target, 1, resizes);
            assert!(sample.observe_screen(reader, "output", "").dates_activity());
        }
    }

    /// A short answer can already be on screen at re-adoption. Count
    /// it on the first recovered sample, even if a viewer reattaches
    /// at that width before replay finishes. A later passive resize
    /// back to this width must still get its two redraw samples.
    #[farhelm_testtrace::test]
    fn readoption_counts_output_at_the_confirmed_resize_target() {
        let wide = columns(80);
        let narrow = columns(40);
        let reader = reader_for(AgentKind::Generic);
        for (reattach, previous) in [(false, None), (true, None), (true, Some(narrow))] {
            let mut sample = idle_before_resize();
            sample.note_resize(narrow, Some(wide), 5);
            sample.note_user_input();
            sample.readopted(Some(narrow));
            if reattach {
                sample.note_resize(narrow, previous, 1);
            }
            sample.note_size(narrow, 0, 0);
            let answer = sample.observe_screen(reader, "answer", "");
            assert!(answer.dates_activity());
            assert!(answer.starts_work());

            // No local request has completed yet. The first capture
            // alone must suffice to retire the old clearance.
            sample.note_size(wide, 0, 1);
            assert!(!sample.observe("wide".to_owned()));
            sample.note_size(narrow, 0, 2);
            assert!(!sample.observe("narrow".to_owned()));
            assert!(!sample.observe("settled".to_owned()));
            assert!(sample.observe("new output".to_owned()));
        }

        // The host had already narrowed at adoption. A return to the
        // old width before the first sample is a fresh resize too.
        let mut sample = idle_before_resize();
        sample.note_resize(narrow, Some(wide), 5);
        sample.note_user_input();
        sample.readopted(Some(narrow));
        sample.note_size(wide, 0, 1);
        assert!(!sample.observe("wide".to_owned()));
        assert!(!sample.observe("settled".to_owned()));
    }

    /// The first redraw retired the request before the user typed.
    /// Reattaching during replay at that same size must neither hide
    /// the answer nor extend a passive window past its remaining sample.
    #[farhelm_testtrace::test]
    async fn reattaching_during_replay_keeps_only_the_remaining_redraw_sample() {
        use crate::hosts::terminal::test_host::adopt_test_host_recovering;
        use crate::service::core::tests::host_terminals::wait_for;

        let reader = reader_for(AgentKind::Generic);
        let wide = columns(80);
        let narrow = columns(40);
        for typed in [true, false] {
            let mut sample = idle_before_resize();
            sample.note_resize(narrow, Some(wide), 1);
            sample.note_size(narrow, 1, 1);
            assert!(!sample.observe("narrow".to_owned()));
            sample.note_resize(wide, Some(narrow), 2);
            sample.note_size(wide, 2, 2);
            assert!(!sample.observe("first redraw".to_owned()));
            assert!(sample.pending_resize.is_none());
            assert_eq!(sample.reading.state, ScreenState::Idle);
            if typed {
                sample.note_user_input();
            }

            let text = if typed { "answer" } else { "second redraw" };
            let (terminal, host) = adopt_test_host_recovering(None, text.as_bytes().to_vec()).await;
            assert_eq!(terminal.adopted_size(), Some(wide));
            assert!(!terminal.status().caught_up);
            sample.readopted(terminal.adopted_size());
            let activity = std::sync::Mutex::new(sample);
            ActivitySample::queue_resize(&activity, &terminal, wide, None, || {
                terminal.resize(wide)
            })
            .unwrap();
            host.replay_journaled(text.len());
            wait_for(&terminal, "replay", |t| t.status().caught_up).await;

            let tail = terminal.screen_tail(SAMPLE_TAIL_BYTES);
            assert!(tail.contains(text));
            let (size, completed, resizes) = terminal.sampled_size();
            assert_eq!((size, resizes), (wide, 0));
            let mut sample = activity.lock().unwrap();
            sample.note_size(size, completed, resizes);
            let recovered = sample.observe_screen(reader, &tail, "");
            assert_eq!(recovered.dates_activity(), typed);
            assert_eq!(recovered.starts_work(), typed);
            assert!(sample.observe("more output".to_owned()));
        }
    }

    /// An attachment can outlast its runtime. Neither a late resize nor
    /// a key accepted by its pump can affect the new runtime's redraw.
    /// The host is still wide, so the old request to narrow it never
    /// took effect. A new request for that width gets no clearance.
    #[farhelm_testtrace::test]
    async fn readoption_leaves_old_resize_requests_and_input_behind() {
        let old = HostTerminal::fixed_for_test(crate::hosts::Liveness::Unavailable {
            reason: crate::hosts::Unavailability::Busy,
            peer: None,
        });
        let new = a_terminal();
        let wide = columns(80);
        let narrow = columns(40);
        let mut sample = idle_before_resize();
        sample.note_resize(narrow, Some(wide), 5);
        sample.note_user_input();
        sample.readopted(Some(wide));
        assert!(!sample.accepts(&old), "a stale capture must be discarded");
        let activity = std::sync::Mutex::new(sample);
        ActivitySample::queue_resize(&activity, &new, narrow, Some(wide), || Ok(1)).unwrap();
        ActivitySample::queue_user_input(&activity, &old, || Ok(())).unwrap();
        let mut sample = activity.lock().unwrap();
        sample.note_size(narrow, 1, 1);
        assert!(!sample.observe("redraw".to_owned()));
        assert!(!sample.observe("settled".to_owned()));
        drop(sample);
        ActivitySample::queue_resize(&activity, &old, wide, Some(narrow), || Ok(6)).unwrap();
        assert!(activity.lock().unwrap().observe("work".to_owned()));
    }

    /// A sample in flight can use up one redraw sample before either
    /// resize takes effect. If both reflow the screen before the next
    /// capture, ignore two more samples even at the original width.
    /// A coalesced drag or duplicate request must not buy extra time,
    /// and typing must still clear the whole window.
    #[farhelm_testtrace::test]
    fn a_drag_back_between_samples_protects_only_actual_redraws() {
        let reader = reader_for(AgentKind::Generic);
        let wide = columns(80);
        for (resizes, typed) in [(2, false), (0, false), (2, true)] {
            let mut sample = idle_before_resize();
            sample.note_resize(columns(40), Some(wide), 1);
            sample.note_resize(wide, Some(wide), 2);
            if typed {
                sample.note_user_input();
            }
            sample.note_size(wide, 0, 0);
            assert!(!sample.observe("$ ".to_owned()));
            sample.note_size(wide, 2, resizes);
            let first = sample.observe_screen(reader, "first", "");
            assert_eq!(first.dates_activity(), typed);
            assert_eq!(first.starts_work(), typed);

            // A reconnect repeats the width but causes no further reflow.
            sample.note_resize(wide, Some(wide), 3);
            sample.note_size(wide, 3, resizes);
            let second = sample.observe_screen(reader, "second", "");
            assert_eq!(second.dates_activity(), typed || resizes == 0);
            assert_eq!(second.starts_work(), resizes == 0);
            sample.note_size(wide, 3, resizes);
            let third = sample.observe_screen(reader, "third", "");
            assert!(third.dates_activity());
            assert_eq!(third.starts_work(), !typed && resizes == 2);
        }
    }

    /// A drag away and back can leave an old sample in flight even
    /// at the original width. It must not consume the clearance owed
    /// to the final width and hide a short command's output there.
    #[farhelm_testtrace::test]
    fn input_clears_a_resize_back_to_the_last_sampled_size() {
        let mut sample = idle_before_resize();
        sample.note_resize(columns(40), Some(columns(80)), 1);
        sample.note_resize(columns(80), Some(columns(80)), 2);
        sample.note_user_input();
        sample.note_size(columns(80), 0, 0);
        assert!(!sample.observe("$ ".to_owned()));
        sample.note_size(columns(40), 0, 1);
        assert!(!sample.observe("intermediate redraw".to_owned()));
        sample.note_size(columns(80), 2, 2);
        let output = sample.observe_screen(reader_for(AgentKind::Generic), "output", "");
        assert!(output.starts_work());
        assert!(output.dates_activity());

        // After that return, a later passive resize back to 80 gets
        // its usual redraw window.
        sample.note_size(columns(40), 2, 3);
        assert!(!sample.observe("narrow".to_owned()));
        sample.note_size(columns(80), 2, 4);
        assert!(!sample.observe("wide".to_owned()));
    }

    /// Reattaching at the same size keeps the window cleared even when
    /// the sampler has yet to see the first request. Dragging back to
    /// the original width starts a new window, and a later resize to
    /// the narrow width (requested or just observed) gets both redraw
    /// samples again.
    #[farhelm_testtrace::test]
    fn input_clears_only_the_pending_resize() {
        let mut sample = idle_before_resize();
        sample.note_resize(columns(40), Some(columns(80)), 1);
        sample.note_user_input();
        sample.note_resize(columns(40), Some(columns(80)), 2);
        sample.note_size(columns(40), 2, 1);
        assert!(sample.observe("output after reattach".to_owned()));

        for request_again in [false, true] {
            let mut sample = idle_before_resize();
            sample.note_resize(columns(40), Some(columns(80)), 1);
            sample.note_user_input();
            sample.note_resize(columns(80), Some(columns(80)), 2);
            assert!(!sample.observe("dragged back".to_owned()));
            if request_again {
                sample.note_resize(columns(40), Some(columns(80)), 3);
                assert!(!sample.observe("before size catches up".to_owned()));
            }
            sample.note_size(columns(40), if request_again { 3 } else { 2 }, 1);
            assert!(!sample.observe("redraw".to_owned()));
            assert!(!sample.observe("redrawn".to_owned()));
            assert_eq!(sample.reading.state, ScreenState::Idle);
            assert!(sample.observe("output".to_owned()));
        }

        // A drag through another size can be sampled on the way to the
        // requested size. Only the latter has already seen input.
        let mut sample = idle_before_resize();
        sample.note_resize(columns(40), Some(columns(80)), 1);
        sample.note_user_input();
        sample.note_size(columns(60), 0, 1);
        assert!(!sample.observe("intermediate redraw".to_owned()));
        sample.note_size(columns(40), 1, 2);
        assert!(sample.observe("output".to_owned()));
    }

    /// A resize's redraw is not work. An idle session on change counting
    /// whose text is rewrapped in the two samples from a size change on stays
    /// idle, its activity is not dated and no work starts, and the quiet
    /// streak stands. The third differing sample counts as ever, and another
    /// size change starts the two samples over.
    ///
    /// Why it matters: opening a session or resizing its window made an idle
    /// Grok, Pi or shell session read running, move to the front of its group
    /// and turn unread (R-R1Z4Y, R-XBHY2). Ignoring more than two samples
    /// would hide real work instead.
    #[farhelm_testtrace::test]
    fn a_resize_s_redraw_neither_dates_nor_starts_work_but_the_third_sample_does() {
        let reader = reader_for(AgentKind::Generic);
        let mut sample = ActivitySample::default();
        let mut observe = |cols: u16, text: &str| {
            sample.note_size(columns(cols), 0, 0);
            let observed = sample.observe_screen(reader, text, "");
            (
                observed.dates_activity(),
                observed.starts_work(),
                sample.reading.state,
                sample.unchanged_streak,
            )
        };
        for _ in 0..=QUIET_SAMPLES_BEFORE_IDLE {
            observe(80, "one two three");
        }
        let idle = (false, false, ScreenState::Idle, QUIET_SAMPLES_BEFORE_IDLE);
        assert_eq!(observe(40, "one two\nthree"), idle, "the first sample");
        assert_eq!(observe(20, "one\ntwo\nthree"), idle, "a dragged window");
        assert_eq!(
            observe(20, "one\ntwo\nthree $"),
            idle,
            "the second sample after the last change"
        );
        assert_eq!(
            observe(20, "one\ntwo\nthree $ ls"),
            (true, true, ScreenState::Working, 0),
            "the third differing sample is output"
        );
    }

    /// The sampler applies that to a real terminal: a shell session at rest,
    /// whose long line is rewrapped when the terminal gets narrower, still
    /// lists as idle after the next sample and its activity time stands.
    ///
    /// Why it matters: this is the case users meet, and it depends on the
    /// sampler noting each terminal's size before it compares the text, which
    /// the tests on a bare sample cannot see. The activity quantum is zero so
    /// that a sample taken for output would show in the time.
    #[farhelm_testtrace::test]
    async fn a_resized_terminal_at_rest_stays_idle_and_undated() {
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                activity_quantum: Duration::ZERO,
                ..SupervisorSeams::default()
            },
        )
        .await;
        let terminal = spawn_host(&sup, "still", "printf '%060d' 0; sleep 600").await;
        install_entry_of_kind(&sup, "still", terminal.clone(), AgentKind::Generic).await;
        let wide = wait_for_terminal_frame(&sup, "still", &"0".repeat(60)).await;
        let mut cursor = None;
        let (_stop_tx, mut stop) = oneshot::channel();
        for _ in 0..=QUIET_SAMPLES_BEFORE_IDLE {
            sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        }
        assert_eq!(classify(&sup, "still").await, SessionStatus::Idle);
        // Put the time into the past, so that dating it now would show.
        let before = stamp_of(&sup, "still").await - 1000;
        let entry = sup.sessions.lock().await.get("still").cloned().unwrap();
        entry
            .session
            .last_activity_at
            .store(before, Ordering::Relaxed);

        let narrow = Size { cols: 40, rows: 24 };
        terminal.resize(narrow).expect("resize the terminal");
        wait_until("the terminal took the new size", || {
            terminal.size() == narrow
        })
        .await;
        assert_ne!(
            terminal.screen_tail(SAMPLE_TAIL_BYTES),
            wide,
            "fixture premise: the narrower terminal rewraps the line"
        );
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        assert_eq!(classify(&sup, "still").await, SessionStatus::Idle);
        assert_eq!(stamp_of(&sup, "still").await, before);
    }

    /// The first recognized work after the launch's first submitted line is
    /// remembered with its time and not moved by later work; changed text,
    /// a rest and a sample taken before the line are passed over.
    ///
    /// Why it matters: this time starts the wait for a report that Codex and
    /// Muse send only with a prompt. `/model` also changes the screen, so
    /// counting changes would bring the false warning back (R-JWRWJ).
    #[farhelm_testtrace::test]
    fn only_recognized_work_after_a_submitted_line_starts_the_report_wait() {
        const IDLE: &str = "output\n› Ask Codex to do anything\n  status line\n  ? for shortcuts";
        const SPINNER: &str = "⠋ task | codex";
        let at = Instant::now();
        let mut sample = ActivitySample::default();
        let codex = reader_for(AgentKind::Codex);
        let generic = reader_for(AgentKind::Generic);
        for (second, reader, text, title, submitted, expected, what) in [
            (0, codex, IDLE, SPINNER, false, None, "work before the line"),
            (1, codex, IDLE, "codex", true, None, "a composer at rest"),
            (2, generic, "a menu", "", true, None, "changed text"),
            (
                3,
                generic,
                "a menu moves",
                "",
                true,
                None,
                "more changed text",
            ),
            (4, codex, IDLE, SPINNER, true, Some(4), "recognized work"),
            (5, codex, IDLE, SPINNER, true, Some(4), "later work"),
        ] {
            let observed = sample.observe_screen(reader, text, title);
            sample.note_work_after_input(submitted, &observed, at + Duration::from_secs(second));
            assert_eq!(
                sample.work_after_input,
                expected.map(|second| at + Duration::from_secs(second)),
                "{what}: {observed:?}"
            );
        }
        let activity = std::sync::Mutex::new(sample);
        let next = ActivitySample::replacement(&activity);
        assert_eq!(
            next.lock().unwrap().work_after_input,
            None,
            "a relaunch waits anew"
        );
    }

    /// A changing prompt or replay would otherwise date a restart over
    /// and over. The first idle reading, question or key ends that window,
    /// and a reloaded supervisor has no such window to begin with.
    #[farhelm_testtrace::test]
    fn startup_redraws_do_not_date_a_restarted_terminal() {
        let restarting = || {
            let mut sample = ActivitySample {
                restart_settling: true,
                ..ActivitySample::default()
            };
            let reader = reader_for(AgentKind::Generic);
            for screen in ["starting", "loading", "history"] {
                let observation = sample.observe_screen(reader, screen, "");
                assert_eq!(sample.reading.state, ScreenState::Working);
                assert!(sample.restart_settling);
                assert!(!observation.dates_activity());
            }
            sample
        };
        let mut typed = restarting();
        assert!(typed.note_user_input());
        assert!(
            !typed.note_user_input(),
            "only the first key changes the listing"
        );
        let generic = reader_for(AgentKind::Generic);
        assert!(typed.observe_screen(generic, "output", "").dates_activity());

        let mut asking = restarting();
        let question =
            asking.observe_screen(reader_for(AgentKind::Claude), CLAUDE_APPROVAL_DIALOG, "");
        assert_eq!(asking.reading.state, ScreenState::Waiting);
        assert!(!asking.restart_settling);
        assert!(question.dates_activity());

        let mut quiet = restarting();
        for _ in 0..QUIET_SAMPLES_BEFORE_IDLE {
            assert!(quiet.restart_settling);
            assert!(
                !quiet
                    .observe_screen(generic, "history", "")
                    .dates_activity()
            );
        }
        assert_eq!(quiet.reading.state, ScreenState::Idle);
        assert!(!quiet.restart_settling);
        assert!(quiet.observe_screen(generic, "output", "").dates_activity());
        assert!(!ActivitySample::reloaded().lock().unwrap().restart_settling);
    }

    /// Give the next sample a complete, recognizable working screen so
    /// a half-drawn frame can't make the test fall back to change counting.
    async fn install_working_codex(sup: &Arc<Supervisor>) -> Arc<SessionEntry> {
        install_live_session_of_kind(
            sup,
            "codex",
            "printf '\\033]0;⠋ task | codex\\007output\\n› Ask Codex to do anything\\n  footer'; sleep 600",
            AgentKind::Codex,
        )
        .await;
        wait_for_terminal_frame(sup, "codex", "output\n› Ask Codex to do anything\n  footer").await;
        sup.sessions.lock().await["codex"].clone()
    }

    /// The first recognized work after Restart must publish and hint
    /// in that same pass. The status alone stays Running throughout.
    #[farhelm_testtrace::test]
    async fn recognizing_work_ends_restart_startup_and_publishes() {
        use crate::service::status::entry_info;
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let entry = install_working_codex(&sup).await;
        let seeded = now_unix() - 3_600;
        entry
            .session
            .last_activity_at
            .store(seeded, Ordering::Relaxed);
        {
            let mut sample = entry.run.activity.lock().unwrap();
            sample.restart_settling = true;
            sample.observe("loading".into());
            assert!(!sample.observe("replaying".into()));
        }
        let before = entry_info(&entry);
        assert!(before.restart_settling);
        assert_eq!(before.status, SessionStatus::Running);
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        let (_stop_tx, mut stop) = never_stopped();
        // Omit the periodic flush so only the change itself can publish.
        sample_terminals(&sup, &mut None, SAMPLE_TAIL_BUDGET, &mut stop).await;
        let after = entry_info(&entry);
        assert_eq!(after.status, SessionStatus::Running);
        assert!(!after.restart_settling);
        assert!(after.last_activity_at > seeded);
        hints.expect_hint("the listing now shows real work").await;
    }

    /// A Codex screen at work starts the wait only in a pass after the
    /// launch's first submitted line was noted. The sampler must read that
    /// from the session itself or the warning would go missing.
    #[farhelm_testtrace::test]
    async fn a_sampled_codex_at_work_starts_the_report_wait_once_a_line_was_submitted() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let entry = install_working_codex(&sup).await;
        let mut cursor = None;
        let (_stop_tx, mut stop) = oneshot::channel();
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        {
            let sample = entry.run.activity.lock().unwrap();
            assert!(
                sample.reading.anchored && sample.reading.state == ScreenState::Working,
                "fixture premise: the sampler recognizes work: {:?}",
                sample.reading
            );
            assert_eq!(sample.work_after_input, None);
        }
        *entry.run.first_input.lock().unwrap() = Some(Instant::now());
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        assert!(
            entry
                .run
                .activity
                .lock()
                .unwrap()
                .work_after_input
                .is_some()
        );
    }

    /// A resize silences only change counting: a rewrapped screen that the
    /// agent's reader recognizes as working dates its activity and starts work
    /// in the very sample that notes the new size.
    ///
    /// Why it matters: such a reading comes from what the screen says, not
    /// from the text having moved, so setting it aside would hide work that
    /// Farhelm can see (R-R1Z4Y).
    #[farhelm_testtrace::test]
    fn a_recognized_working_screen_counts_during_a_resize() {
        let reader = reader_for(AgentKind::Codex);
        let idle = "output\n› Ask Codex to do anything\n  status line\n  ? for shortcuts";
        let mut sample = ActivitySample::default();
        sample.note_size(columns(80), 0, 0);
        sample.observe_screen(reader, idle, "codex");
        assert_eq!(sample.reading.state, ScreenState::Idle, "fixture premise");
        sample.note_size(columns(40), 0, 1);
        let rewrapped = "out\nput\n› Ask Codex to do anything\n  status line\n  ? for shortcuts";
        let observed = sample.observe_screen(reader, rewrapped, "⠋ task | codex");
        assert!(observed.dates_activity() && observed.starts_work());
    }

    /// A redraw frame that the agent's own reader does not recognize leaves
    /// an idle agent idle, dates nothing and starts no work, although the
    /// agent's screen moved just before; the same kind of frame outside a
    /// resize falls back to change counting and reads working.
    ///
    /// Why it matters: Claude, Codex and Muse are recognized as idle at once,
    /// also with a quiet streak of zero, from which change counting concludes
    /// work. A frame caught half drawn during a resize would then move the
    /// session to the front of its group (R-R1Z4Y).
    #[farhelm_testtrace::test]
    fn an_unrecognized_frame_during_a_resize_leaves_an_idle_agent_idle() {
        let reader = reader_for(AgentKind::Codex);
        let mut sample = ActivitySample::default();
        sample.note_size(columns(80), 0, 0);
        for draft in ["Ask Codex to do anything", "edited draft"] {
            let idle = format!("output\n› {draft}\n  status line\n  ? for shortcuts");
            sample.observe_screen(reader, &idle, "codex");
        }
        assert_eq!(
            (
                sample.reading.state,
                sample.reading.anchored,
                sample.unchanged_streak
            ),
            (ScreenState::Idle, true, 0),
            "fixture premise: recognized idle, with no quiet streak"
        );
        sample.note_size(columns(40), 0, 1);
        let torn = sample.observe_screen(reader, "output", "codex");
        assert!(!torn.dates_activity() && !torn.starts_work());
        assert_eq!(sample.reading.state, ScreenState::Idle);
        let again = sample.observe_screen(reader, "output", "codex");
        assert!(
            !again.dates_activity() && !again.starts_work(),
            "the frame did not change, so nothing was output"
        );
        assert_eq!(sample.reading.state, ScreenState::Idle);

        let output = sample.observe_screen(reader, "output 3", "codex");
        assert!(
            output.dates_activity() && output.starts_work(),
            "the premise: this reader does not recognize such a frame"
        );
    }

    /// After a supervisor restart, the redraw that a reattaching window's
    /// size causes does not end the time in which a session's status is not
    /// known, and quiet samples then end it as idle.
    ///
    /// Why it matters: the app reattaches and resizes right after a restart.
    /// Ending that time on the redraw would show an idle session as running,
    /// where the list should keep the status it last had (R-GPJJR).
    #[farhelm_testtrace::test]
    fn a_resize_s_redraw_does_not_end_the_startup_gap() {
        let activity = ActivitySample::reloaded();
        let mut sample = activity.lock().expect("activity mutex");
        sample.note_size(columns(80), 0, 0);
        sample.observe("one two three".to_string());
        sample.note_size(columns(40), 0, 1);
        assert!(!sample.observe("one two\nthree".to_string()));
        assert!(sample.startup_provisional, "a rewrap is not evidence");
        for _ in 0..QUIET_SAMPLES_BEFORE_IDLE {
            sample.note_size(columns(40), 0, 1);
            sample.observe("one two\nthree".to_string());
        }
        assert!(!sample.startup_provisional);
        assert_eq!(sample.reading.state, ScreenState::Idle);
    }

    /// Codex composer redraws and draft edits change the screen but read
    /// idle, and neither date the session nor start a work burst; the
    /// title's spinner then reads working and does both.
    ///
    /// Why it matters: this pins the booleans that decide whether
    /// `last_activity_at` and `last_work_started_at` move, at the seam the
    /// sampler consumes, for exactly the idle redraws that caused the
    /// stale-activity bug.
    #[farhelm_testtrace::test]
    fn codex_idle_redraws_neither_date_nor_start_work_but_a_running_title_does() {
        let reader = reader_for(AgentKind::Codex);
        let frames = [
            "output\n\n› Ask Codex to do anything\n\n  footer",
            "output\n⠁\n› ⠂Ask Codex to do anything\n⠄\n  footer",
            "output\n⠈\n› edited draft\n⠐\n  footer",
            "output\n⠠\n› another draft\n⡀\n  footer",
            "output\n\n› 1. Fix the bug\n  2. Then the docs\n\n  footer",
            "output\n⠁\n› 1. Fix the bug\n  2. Then the docs\n⠂\n  footer",
            "output\n\n› a long draft\n  row 2\n  row 3\n  row 4\n  row 5\n  row 6\n\n  footer",
            "output\n⠄\n› a long draft\n  row 2\n  row 3\n  row 4\n  row 5\n  row 6\n⠈\n  footer",
        ];
        let mut sample = ActivitySample::default();
        for frame in frames {
            let observed = sample.observe_screen(reader, frame, "codex");
            assert!(
                !observed.dates_activity() && !observed.starts_work(),
                "an idle composer redraw must not date or promote: {frame:?}"
            );
            assert_eq!(sample.reading.state, ScreenState::Idle, "{frame:?}");
        }

        let running = sample.observe_screen(reader, frames[7], "⠋ task | codex");
        assert_eq!(sample.reading.state, ScreenState::Working);
        assert!(running.dates_activity() && running.starts_work());
    }

    /// A reloaded run stays provisional through "can't tell" screens,
    /// whether they sit still or change, and a recognized screen then ends
    /// the gap on its first sample.
    ///
    /// Why it matters: while provisional, the helm keeps the status it had
    /// before the supervisor restarted. Ending the gap on a menu the user
    /// left open would replace that with the default working reading, which
    /// nothing observed.
    #[farhelm_testtrace::test]
    fn cant_tell_screens_do_not_end_the_startup_gap_but_a_recognized_one_does() {
        let reader = reader_for(AgentKind::Codex);
        let picker = |selected: &str| {
            format!(
                "  Select Model and Effort\n› 1. {selected}\n  2. Other\n  enter select · esc back"
            )
        };
        let activity = ActivitySample::reloaded();
        let mut sample = activity.lock().expect("activity mutex");
        for _ in 0..=QUIET_SAMPLES_BEFORE_IDLE {
            sample.observe_screen(reader, &picker("A"), "codex");
        }
        assert!(sample.startup_provisional, "a still picker is not evidence");
        sample.observe_screen(reader, &picker("B"), "codex");
        assert!(sample.startup_provisional, "nor is a changing one");

        let idle = "output\n› Ask Codex to do anything\n  status line\n  ? for shortcuts";
        sample.observe_screen(reader, idle, "codex");
        assert!(!sample.startup_provisional);
        assert_eq!(sample.reading.state, ScreenState::Idle);
    }

    /// The drift log fires once per run, and only after a streak of
    /// fallback samples in a row; every recognized sample, "can't tell"
    /// included, resets the streak.
    ///
    /// Why it matters: the log is the signal that a vendor changed its UI.
    /// A half-drawn frame while an agent starts up must not raise it, and a
    /// real change must raise it exactly once rather than every two seconds.
    #[farhelm_testtrace::test]
    fn fallback_is_logged_once_after_a_streak_of_unrecognized_samples() {
        let reading = |state, anchored| Some(Reading { state, anchored });
        let observed = |fresh| Observation {
            changed: true,
            prior: None,
            fresh,
        };
        let fallback = observed(reading(ScreenState::Working, false));
        let recognized = observed(reading(ScreenState::Idle, true));
        let cant_tell = observed(None);
        let mut sample = ActivitySample::default();

        assert!(
            !sample.note_fallback(&fallback, true),
            "a first frame is not drift"
        );
        assert!(!sample.note_fallback(&recognized, true));
        assert!(!sample.note_fallback(&fallback, true));
        assert!(
            !sample.note_fallback(&cant_tell, true),
            "can't tell is recognized: it resets the streak"
        );
        for _ in 1..QUIET_SAMPLES_BEFORE_IDLE {
            assert!(!sample.note_fallback(&fallback, true));
        }
        assert!(
            sample.note_fallback(&fallback, true),
            "the streak is reached"
        );
        assert!(
            !sample.note_fallback(&fallback, true),
            "and logged only once per run"
        );

        let mut generic = ActivitySample::default();
        for _ in 0..=QUIET_SAMPLES_BEFORE_IDLE {
            assert!(
                !generic.note_fallback(&fallback, false),
                "a reader with no screen rules never falls back"
            );
        }
    }

    /// The transitions that start a work burst and the samples that date
    /// activity, as a table over every pair of readings.
    ///
    /// Why it matters: these two booleans order the session list and decide
    /// the age and unseen dot; each row is a case the user reported or the
    /// goal named (entering waiting promotes, answering promotes, idle
    /// redraws do not, a long-standing question keeps its age).
    #[farhelm_testtrace::test]
    fn work_starts_and_activity_dates_follow_the_reading_transitions() {
        use ScreenState::{Idle, Waiting, Working};
        let reading = |state, anchored| Reading { state, anchored };
        let observation = |prior: Option<Reading>, fresh: Option<Reading>, changed| Observation {
            changed,
            prior,
            fresh,
        };
        for (prior, fresh, starts) in [
            (Idle, Working, true),
            (Waiting, Working, true),
            (Idle, Waiting, true),
            (Working, Waiting, true),
            (Working, Working, false),
            (Waiting, Waiting, false),
            (Working, Idle, false),
            (Waiting, Idle, false),
            (Idle, Idle, false),
        ] {
            let seen = observation(Some(reading(prior, true)), Some(reading(fresh, true)), true);
            assert_eq!(seen.starts_work(), starts, "{prior:?} -> {fresh:?}");
        }

        let anchored_work = observation(
            Some(reading(Working, true)),
            Some(reading(Working, true)),
            false,
        );
        assert!(
            anchored_work.dates_activity(),
            "recognized work dates without a change"
        );
        let counted_quiet = observation(
            Some(reading(Working, false)),
            Some(reading(Working, false)),
            false,
        );
        assert!(
            !counted_quiet.dates_activity(),
            "change counting's quiet working samples are not activity"
        );
        let counted_change = observation(
            Some(reading(Idle, false)),
            Some(reading(Working, false)),
            true,
        );
        assert!(counted_change.dates_activity() && counted_change.starts_work());
        let entered_waiting = observation(
            Some(reading(Working, true)),
            Some(reading(Waiting, true)),
            false,
        );
        assert!(
            entered_waiting.dates_activity(),
            "waiting dates when it begins"
        );
        let still_waiting = observation(
            Some(reading(Waiting, true)),
            Some(reading(Waiting, true)),
            true,
        );
        assert!(!still_waiting.dates_activity(), "and not while it persists");
        let idle_redraw = observation(Some(reading(Idle, true)), Some(reading(Idle, true)), true);
        assert!(!idle_redraw.dates_activity() && !idle_redraw.starts_work());

        let baseline = observation(None, Some(reading(Waiting, true)), false);
        assert!(!baseline.dates_activity() && !baseline.starts_work());
        let cant_tell = observation(Some(reading(Idle, true)), None, true);
        assert!(!cant_tell.dates_activity() && !cant_tell.starts_work());
    }

    /// Equal and backward wall-clock readings still reserve distinct keys
    /// after the greatest durable key loaded by this supervisor.
    #[farhelm_testtrace::test]
    async fn work_start_allocator_is_seeded_and_monotonic_across_clock_steps() {
        let state = StateDir::new();
        let clock = Arc::new(AtomicI64::new(500));
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                work_start_clock: {
                    let clock = Arc::clone(&clock);
                    Arc::new(move || clock.load(Ordering::Relaxed))
                },
                ..SupervisorSeams::default()
            },
        )
        .await;

        sup.seed_work_start_allocator(700);
        assert_eq!(sup.reserve_work_start(), 701);
        assert_eq!(
            sup.reserve_work_start(),
            702,
            "same-millisecond bursts stay ordered"
        );
        clock.store(100, Ordering::Relaxed);
        assert_eq!(
            sup.reserve_work_start(),
            703,
            "a backward wall clock cannot move this supervisor's sequence backward"
        );
        sup.seed_work_start_allocator(i64::MAX);
        assert_eq!(
            sup.reserve_work_start(),
            i64::MAX,
            "the sequence saturates rather than overflowing at the integer boundary"
        );
    }

    /// Construction seeds from durable rows, including rows with no live
    /// terminal, before the first new observation can reserve a key.
    #[farhelm_testtrace::test]
    async fn work_start_allocator_reloads_the_persisted_maximum() {
        let state = StateDir::new();
        let first = supervisor_with(&state, SupervisorSeams::default()).await;
        session_with_stale_activity(&first, "ended", 100).await;
        first
            .store
            .record_work_started("ended", 0, 9_000)
            .await
            .expect("seed the authoritative maximum");
        drop(first);

        let reloaded = supervisor_with(
            &state,
            SupervisorSeams {
                work_start_clock: Arc::new(|| 50),
                ..SupervisorSeams::default()
            },
        )
        .await;
        assert_eq!(
            reloaded.reserve_work_start(),
            9_001,
            "an ended row still sets the allocator floor after restart"
        );
    }

    /// The periodic flush's threshold, with no clock and no runtime.
    ///
    /// A pure function precisely so this can be asserted rather than
    /// timed: the production quantum is a whole minute, and the only other
    /// way to observe the boundary is a test that sleeps through one. The
    /// rule it encodes is not a rounding nicety — see
    /// [`ACTIVITY_STAMP_QUANTUM`] for the fleet-wide UI wake it bounds —
    /// so the boundary itself (exactly one quantum later advances; one
    /// second short of it does not) is worth pinning by value.
    ///
    /// The backwards cases are the ones with a real-world trigger: a host
    /// clock stepped back by NTP or a suspend/resume hands this an earlier
    /// `now` than the value already stored, and advancing on it would walk
    /// a session's displayed activity age backward and undo unseen evidence.
    ///
    /// The boundary cases are DERIVED from [`ACTIVITY_STAMP_QUANTUM`]
    /// rather than from a second copy of the number, so a change to the
    /// production value moves the whole table with it and this test goes
    /// on asserting the rule instead of a stale arithmetic fact. The value
    /// itself is pinned separately, once, below — including on
    /// `SupervisorSeams`, since production reads the constant only through
    /// that default and a seam that drifted would silently give every
    /// supervisor a quantum nothing documents.
    #[farhelm_testtrace::test]
    fn the_periodic_flush_requires_a_full_quantum() {
        assert_eq!(
            ACTIVITY_STAMP_QUANTUM,
            Duration::from_secs(60),
            "a minute is the value the fleet-wake argument in the constant's own docs is about"
        );
        assert_eq!(
            SupervisorSeams::default().activity_quantum,
            ACTIVITY_STAMP_QUANTUM,
            "the seam exists for tests to override; its DEFAULT is what production runs"
        );
        let quantum = i64::try_from(ACTIVITY_STAMP_QUANTUM.as_secs())
            .expect("a quantum of whole seconds fits an i64");

        const STORED: i64 = 1_700_000_000;

        for (now, expected) in [
            (STORED, None),
            (STORED + 1, None),
            (STORED + quantum - 1, None),
            (STORED + quantum, Some(STORED + quantum)),
            (STORED + quantum + 1, Some(STORED + quantum + 1)),
            // Far beyond the quantum: the advance is to NOW, never to
            // stored-plus-one-quantum. A session quiet for a day and then
            // busy again must report today, not yesterday plus a minute.
            (STORED + 86_400, Some(STORED + 86_400)),
            // Clock stepped backwards.
            (STORED - 1, None),
            (STORED - 86_400, None),
            (i64::MIN, None),
        ] {
            assert_eq!(
                advanced_activity_stamp(STORED, now, quantum),
                expected,
                "stored {STORED}, now {now}, quantum {quantum}"
            );
        }

        // A zero quantum is what the tests inject to make every observed
        // change advance the value, so it has to mean exactly that —
        // including for an observation landing in the same second.
        assert_eq!(
            advanced_activity_stamp(STORED, STORED, 0),
            Some(STORED),
            "a disabled quantum must not accidentally require a full second"
        );
    }

    /// A session with BOTH halves of the activity state — a durable row
    /// and a map entry — seeded to the same deliberately-stale `at`.
    ///
    /// The tests below are all about the two halves disagreeing, so a
    /// fixture that planted only one of them could not express the
    /// question. The seed must be genuinely OLD: with the quantum injected
    /// as zero an advance lands on the current second, which a
    /// freshly-minted seed would already equal, and "it moved" would be
    /// indistinguishable from "it never moved".
    ///
    /// No terminal, because none of these drive a sampling pass — they
    /// call [`hold_activity`] and [`publish_held_activity`] directly,
    /// which is where the durable decision is made.
    async fn session_with_stale_activity(
        sup: &Arc<Supervisor>,
        id: &str,
        at: i64,
    ) -> Arc<SessionEntry> {
        sup.store
            .insert_session(
                StoredSession {
                    agent_instance: None,
                    tracking_skip: None,
                    persistent_hook_setup: Default::default(),
                    setup_persistent_hooks_on_create: false,
                    conversation_source: None,
                    capture_ownership_version: 0,
                    omp_reporter_asset: None,
                    omp_launch_program: None,
                    launch_hooked: false,
                    handoff_marker_expected: false,
                    launch_boot_ended: false,
                    failed_before_host: false,
                    id: id.to_string(),
                    title: id.to_string(),
                    created_at: at,
                    last_activity_at: at,
                    last_work_started_at: 0,
                    creation_seq: 0,
                    cwd: "/tmp".to_string(),
                    launch: farhelm_proto::SessionLaunch::Legacy {
                        invocation: "agent".to_string(),
                        agent_kind: AgentKind::Generic,
                        resume_template: None,
                    },
                    terminal_address: String::new(),
                    terminal_kind: crate::store::TerminalKind::Host,
                    outcome: LastOutcome::Running,
                    canonical_cwd: None,
                    captured_conversation: None,
                    generation: 0,
                    launch_scoped: false,
                },
                None,
            )
            .await
            .expect("insert the row the durable write targets");
        let mut entry = entry_with(None, LastOutcome::Running);
        entry.info.id = id.to_string();
        entry.info.last_activity_at = at;
        entry.session.last_activity_at = crate::service::core::activity_stamp(at);
        let entry = Arc::new(entry);
        sup.sessions
            .lock()
            .await
            .insert(id.to_string(), Arc::clone(&entry));
        entry
    }

    /// Failed durable writes retain one exact key, while a second proven
    /// burst is allowed to replace that pending fact with the newer one.
    #[farhelm_testtrace::test]
    async fn work_start_retry_reuses_the_key_and_a_new_burst_supersedes_it() {
        let state = StateDir::new();
        let clock = Arc::new(AtomicI64::new(10_000));
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                work_start_clock: {
                    let clock = Arc::clone(&clock);
                    Arc::new(move || clock.load(Ordering::Relaxed))
                },
                ..SupervisorSeams::default()
            },
        )
        .await;
        let entry = session_with_stale_activity(&sup, "retry", 100).await;
        entry
            .session
            .last_work_started_at
            .store(0, std::sync::atomic::Ordering::Relaxed);
        {
            let conn = rusqlite::Connection::open(state.path().join("supervisor.db"))
                .expect("open store alongside supervisor");
            conn.execute_batch(
                "CREATE TRIGGER reject_work_start
                 BEFORE UPDATE OF last_work_started_at ON sessions
                 BEGIN SELECT RAISE(FAIL, 'injected work-start failure'); END;",
            )
            .expect("install a checked write failure");
        }

        persist_work_started(&sup, &entry, true).await;
        let first = entry
            .run
            .activity
            .lock()
            .expect("activity mutex")
            .pending_work_started_at
            .expect("the failed write stays pending");
        assert_eq!(
            sup.store
                .session("retry")
                .await
                .expect("read row")
                .expect("row")
                .last_work_started_at,
            0,
            "test premise: the trigger rejected the first durable write"
        );

        clock.store(50_000, Ordering::Relaxed);
        persist_work_started(&sup, &entry, false).await;
        assert_eq!(
            entry
                .run
                .activity
                .lock()
                .expect("activity mutex")
                .pending_work_started_at,
            Some(first),
            "a retry must not consult the now-different clock"
        );

        persist_work_started(&sup, &entry, true).await;
        let newer = entry
            .run
            .activity
            .lock()
            .expect("activity mutex")
            .pending_work_started_at
            .expect("the newer failed burst remains pending");
        assert!(newer > first, "a genuine later burst receives a newer key");
        {
            let conn = rusqlite::Connection::open(state.path().join("supervisor.db"))
                .expect("open store alongside supervisor");
            conn.execute_batch("DROP TRIGGER reject_work_start;")
                .expect("restore writes");
        }
        assert_eq!(
            entry
                .run
                .activity
                .lock()
                .expect("activity mutex")
                .pending_work_started_at,
            Some(newer)
        );
        persist_work_started(&sup, &entry, false).await;

        assert_eq!(
            sup.store
                .session("retry")
                .await
                .expect("read row")
                .expect("row")
                .last_work_started_at,
            newer,
            "the durable retry writes the newest authoritative burst"
        );
        let reloaded = crate::store::SessionStore::open(&state.path().join("supervisor.db"), false)
            .await
            .expect("reopen the durable store");
        assert_eq!(
            reloaded
                .session("retry")
                .await
                .expect("reload row")
                .expect("row")
                .last_work_started_at,
            newer,
            "reload must retain the accepted burst"
        );
        assert_eq!(
            entry
                .run
                .activity
                .lock()
                .expect("activity mutex")
                .pending_work_started_at,
            None,
            "a successful write retires only the key it persisted"
        );
    }

    /// An observation retained from an old generation cannot advance the
    /// session-wide cell or the replacement row.
    #[farhelm_testtrace::test]
    async fn stale_generation_work_observations_are_discarded_before_allocation() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let old = session_with_stale_activity(&sup, "restarted", 100).await;
        old.session
            .last_work_started_at
            .store(123_000, std::sync::atomic::Ordering::Relaxed);
        let mut replacement = entry_with(None, LastOutcome::Running);
        replacement.info = old.info.clone();
        replacement.generation = old.generation + 1;
        replacement.session.last_work_started_at = Arc::clone(&old.session.last_work_started_at);
        let replacement = Arc::new(replacement);
        sup.sessions
            .lock()
            .await
            .insert("restarted".to_string(), replacement);
        let before_allocator = sup.work_start_allocator.load(Ordering::Relaxed);

        persist_work_started(&sup, &old, true).await;

        assert_eq!(
            old.session.last_work_started_at.load(Ordering::Relaxed),
            123_000,
            "the shared session cell must not take an old run's late observation"
        );
        assert_eq!(
            sup.work_start_allocator.load(Ordering::Relaxed),
            before_allocator,
            "a stale observation is rejected before it consumes an ordering key"
        );
        assert_eq!(
            sup.store
                .session("restarted")
                .await
                .expect("read row")
                .expect("row")
                .last_work_started_at,
            0
        );
    }

    /// A claimless supervisor may answer from what it just observed but may
    /// neither write it nor retain a deferred write for later authority.
    #[farhelm_testtrace::test]
    async fn claimless_work_start_is_in_memory_only() {
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                work_start_clock: Arc::new(|| 8_000),
                ..SupervisorSeams::default()
            },
        )
        .await;
        let entry = session_with_stale_activity(&sup, "claimless", 100).await;
        entry
            .session
            .last_work_started_at
            .store(0, std::sync::atomic::Ordering::Relaxed);
        sup.may_record.store(false, Ordering::SeqCst);

        persist_work_started(&sup, &entry, true).await;

        assert_eq!(
            entry.session.last_work_started_at.load(Ordering::Relaxed),
            8_000
        );
        assert_eq!(
            entry
                .run
                .activity
                .lock()
                .expect("activity mutex")
                .pending_work_started_at,
            None,
            "gaining ownership later must not retroactively authorize this observation"
        );
        assert_eq!(
            sup.store
                .session("claimless")
                .await
                .expect("read row")
                .expect("row")
                .last_work_started_at,
            0
        );
    }

    /// The sampler never waits for a session's lifecycle claim; a work start
    /// seen while the claim is busy is parked and completed on a later pass.
    ///
    /// Why it matters: the sample pass walks every session serially, and
    /// Stop, Restart and Delete hold the claim for seconds. Waiting here froze
    /// status for every session on the host whenever one of them ran
    /// (R-1QVQG). Specified: with the claim
    /// held elsewhere, the call returns without writing or advancing anything
    /// and leaves the start deferred; once the claim is free, the ordinary
    /// retry call records it as a fresh start, durably and in memory.
    #[farhelm_testtrace::test]
    async fn busy_lifecycle_claim_defers_the_work_start_instead_of_waiting() {
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                work_start_clock: Arc::new(|| 9_000),
                ..SupervisorSeams::default()
            },
        )
        .await;
        let entry = session_with_stale_activity(&sup, "busy", 100).await;
        entry
            .session
            .last_work_started_at
            .store(0, std::sync::atomic::Ordering::Relaxed);
        let holder = sup.lifecycle_locks.claim("busy").await;
        assert!(
            sup.lifecycle_locks.claimed_for_test("busy"),
            "test premise: another operation holds the session's lifecycle claim"
        );

        tokio::time::timeout(
            std::time::Duration::from_secs(10),
            persist_work_started(&sup, &entry, true),
        )
        .await
        .expect("the sampler must not wait for a busy lifecycle claim");

        {
            let activity = entry.run.activity.lock().expect("activity mutex");
            assert!(
                activity.deferred_work_start,
                "the start is parked for a later pass"
            );
            assert_eq!(activity.pending_work_started_at, None);
        }
        assert_eq!(
            entry.session.last_work_started_at.load(Ordering::Relaxed),
            0,
            "nothing is attributed to the run before the current-run check"
        );

        drop(holder);
        persist_work_started(&sup, &entry, false).await;

        assert_eq!(
            entry.session.last_work_started_at.load(Ordering::Relaxed),
            9_000
        );
        assert_eq!(
            sup.store
                .session("busy")
                .await
                .expect("read row")
                .expect("row")
                .last_work_started_at,
            9_000,
            "the deferred start is written once the claim is free"
        );
        let activity = entry.run.activity.lock().expect("activity mutex");
        assert!(!activity.deferred_work_start);
        assert_eq!(activity.pending_work_started_at, None);
    }

    /// A supervisor that may not RECORD still dates activity for its own
    /// replies, and writes nothing.
    ///
    /// The same standing rule the capture pass and the first-input anchor
    /// follow, and it is worth pinning separately for each writer because
    /// the failure is silent in both directions. A supervisor without a
    /// claim on the state directory — a handoff candidate, or one whose
    /// boot-id read failed — is a second process looking at sessions that
    /// are not its to own: writing there would have it contradicting the
    /// supervisor that does own them. But it still answers `ListSessions`,
    /// and answering with a value it knows to be stale would be a worse
    /// lie than not writing. So the in-memory cell moves and the row does
    /// not.
    #[farhelm_testtrace::test]
    async fn a_supervisor_that_may_not_record_dates_activity_in_memory_only() {
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                activity_quantum: Duration::ZERO,
                ..SupervisorSeams::default()
            },
        )
        .await;
        let seeded = now_unix() - 3_600;
        let entry = session_with_stale_activity(&sup, "s1", seeded).await;
        sup.may_record.store(false, Ordering::SeqCst);

        hold_activity(&entry, now_unix());
        publish_held_activity(&sup, &entry).await;

        assert!(
            stamp_of(&sup, "s1").await > seeded,
            "a supervisor with no standing to write still has standing to answer from what it \
             just observed"
        );
        assert_eq!(
            sup.store
                .session("s1")
                .await
                .expect("read the row")
                .expect("the row is there")
                .last_activity_at,
            seeded,
            "and it must not write a fact about a session another supervisor owns"
        );
    }

    /// A short answer needs a time to publish when it goes idle.
    /// A clock step must lose neither that time nor an earlier publish.
    #[test]
    fn activity_to_hold_keeps_the_newest_observation() {
        assert_eq!(activity_to_hold(1_000, 0, 1_030), Some(1_030));
        assert_eq!(activity_to_hold(1_000, 1_030, 1_031), Some(1_031));
        assert_eq!(activity_to_hold(1_000, 1_030, 1_029), None);
        assert_eq!(activity_to_hold(1_000, 1_030, 1_030), None);
        assert_eq!(activity_to_hold(1_000, 0, 1_000), None);
        assert_eq!(activity_to_hold(1_000, 0, 900), None);
    }

    /// The durable row's `last_activity_at`, read from the store.
    async fn row_stamp(sup: &Arc<Supervisor>, id: &str) -> i64 {
        sup.store
            .session(id)
            .await
            .expect("read the row")
            .expect("the row is there")
            .last_activity_at
    }

    /// Keep [`flush_held_activity`] from publishing for the rest of the test,
    /// by recording a flush an hour in the FUTURE: tokio's `duration_since`
    /// saturates to zero, so the gate holds however long a pass takes on a
    /// loaded machine. Tests that must tell "published by a hinting sample or
    /// an end" apart from "published by the flush" call this once.
    fn gate_the_flush(sup: &Supervisor) {
        *sup.activity_flushed_at.lock().unwrap() =
            Some(tokio::time::Instant::now() + Duration::from_secs(3_600));
    }

    /// The fleet-wide flush end to end, with a real minute-long quantum and
    /// the hints a connected helm would get. Why it matters: this is the
    /// mechanism that turns a working fleet's per-tick stream of activity
    /// changes into one helm refresh per quantum
    /// (`lore/2026-11-26-desktop-idle-cpu.md`). Specified: a held crossing
    /// moves neither the published cell nor the row and sends no hint; the
    /// flush publishes crossings at their observed time and leaves
    /// smaller advances held. A flush inside the quantum of the
    /// previous one publishes nothing; one a quantum later does. The flush
    /// instant is set directly rather than waited out, so nothing here
    /// depends on elapsed time but the hint windows.
    ///
    /// What the hint check can and cannot show: marks made before the hint
    /// sender wakes collapse into one `Notify` permit, so "one hint, not one
    /// per session" is only observable when the sender happens to run
    /// between two sessions' writes. The flush marks once by construction
    /// (`flush_held_activity`); this test pins that a hint arrives, and no
    /// second one after it.
    #[farhelm_testtrace::test]
    async fn held_activity_is_published_by_the_flush_once_per_quantum() {
        let state = StateDir::new();
        let quantum = Duration::from_secs(60);
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                activity_quantum: quantum,
                ..SupervisorSeams::default()
            },
        )
        .await;
        let seeded = now_unix() - 3_600;
        let first = session_with_stale_activity(&sup, "s1", seeded).await;
        let second = session_with_stale_activity(&sup, "s2", seeded).await;
        let small = session_with_stale_activity(&sup, "s3", seeded).await;
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        let window = Duration::from_secs(1);
        hints
            .expect_no_hint(
                window,
                "the premise: setting up the sessions marked nothing",
            )
            .await;

        hold_activity(&first, now_unix());
        hold_activity(&second, now_unix());
        hold_activity(&small, seeded + 40);
        let held = first.session.held_activity_at.load(Ordering::Relaxed);
        assert!(held > seeded, "a crossing is held: {held}");
        assert_eq!(stamp_of(&sup, "s1").await, seeded, "held, not published");
        assert_eq!(row_stamp(&sup, "s1").await, seeded, "and not written");
        hints
            .expect_no_hint(
                window,
                "steady drift reaches the helm only through the flush",
            )
            .await;

        let (_keep_running, mut stop) = oneshot::channel::<()>();
        flush_held_activity(&sup, &mut stop).await;
        assert_eq!(
            stamp_of(&sup, "s1").await,
            held,
            "the observed time is published"
        );
        assert_eq!(row_stamp(&sup, "s1").await, held, "and written");
        assert!(
            stamp_of(&sup, "s2").await > seeded,
            "both crossings are published"
        );
        assert_eq!(stamp_of(&sup, "s3").await, seeded);
        assert_eq!(row_stamp(&sup, "s3").await, seeded);
        assert_eq!(
            small.session.held_activity_at.load(Ordering::Relaxed),
            seeded + 40
        );
        assert_eq!(
            first.session.held_activity_at.load(Ordering::Relaxed),
            0,
            "nothing held"
        );
        hints.expect_hint("the flush hints").await;
        hints.expect_no_hint(window, "and only once").await;

        let later = held + 120;
        first
            .session
            .held_activity_at
            .store(later, Ordering::Relaxed);
        flush_held_activity(&sup, &mut stop).await;
        assert_eq!(
            stamp_of(&sup, "s1").await,
            held,
            "a flush inside the quantum waits"
        );

        *sup.activity_flushed_at.lock().unwrap() = Some(
            tokio::time::Instant::now()
                .checked_sub(quantum)
                .expect("the monotonic clock is past one quantum"),
        );
        flush_held_activity(&sup, &mut stop).await;
        assert_eq!(
            stamp_of(&sup, "s1").await,
            later,
            "a quantum later it publishes"
        );
        hints.expect_hint("and hints again").await;
    }

    /// Publishing what a session holds moves the published cell and the row
    /// at once, hints, and leaves nothing held; with nothing held it does
    /// nothing at all. Why it matters: this is what a sample that already
    /// hints (a status change) and an ended session go through, the moments
    /// a user looks at a row's age and unseen state.
    #[farhelm_testtrace::test]
    async fn publishing_held_activity_moves_the_stamp_at_once_and_hints() {
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                activity_quantum: Duration::from_secs(60),
                ..SupervisorSeams::default()
            },
        )
        .await;
        let seeded = now_unix() - 3_600;
        let entry = session_with_stale_activity(&sup, "s1", seeded).await;
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        let window = Duration::from_secs(1);
        hints
            .expect_no_hint(window, "the premise: setting up the session marked nothing")
            .await;

        publish_held_activity(&sup, &entry).await;
        assert_eq!(
            stamp_of(&sup, "s1").await,
            seeded,
            "nothing held, nothing published"
        );
        hints.expect_no_hint(window, "and nothing hinted").await;

        hold_activity(&entry, now_unix());
        let held = entry.session.held_activity_at.load(Ordering::Relaxed);
        assert!(held > seeded, "the premise: a crossing is held");
        publish_held_activity(&sup, &entry).await;
        assert_eq!(
            stamp_of(&sup, "s1").await,
            held,
            "the held value is published"
        );
        assert_eq!(row_stamp(&sup, "s1").await, held, "and written");
        assert_eq!(entry.session.held_activity_at.load(Ordering::Relaxed), 0);
        hints.expect_hint("publishing what was held hints").await;
    }

    /// A quick answer inside the minute needs its last working sample
    /// published on the idle pass. Drive the sampler directly so no
    /// periodic flush can account for the change.
    #[farhelm_testtrace::test]
    async fn a_session_going_idle_publishes_what_it_held_while_it_worked() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        install_live_session(&sup, "s1", "printf output; sleep 600").await;
        wait_for_terminal_frame(&sup, "s1", "output").await;
        let entry = sup.sessions.lock().await["s1"].clone();
        let seeded = now_unix() - 5;
        entry
            .session
            .last_activity_at
            .store(seeded, Ordering::Relaxed);
        entry
            .run
            .activity
            .lock()
            .unwrap()
            .observe("previous".into());
        assert_eq!(live_status(&entry), SessionStatus::Running);

        let (_keep, mut stop) = never_stopped();
        sample_terminals(&sup, &mut None, SAMPLE_TAIL_BUDGET, &mut stop).await;
        let held = entry.session.held_activity_at.load(Ordering::Relaxed);
        assert!((seeded + 1..seeded + 60).contains(&held));
        assert_eq!(stamp_of(&sup, "s1").await, seeded);
        for _ in 0..QUIET_SAMPLES_BEFORE_IDLE {
            sample_terminals(&sup, &mut None, SAMPLE_TAIL_BUDGET, &mut stop).await;
        }
        assert_eq!(live_status(&entry), SessionStatus::Idle);
        assert_eq!(stamp_of(&sup, "s1").await, held);
        assert_eq!(entry.session.held_activity_at.load(Ordering::Relaxed), 0);
    }

    /// The sample after input can see the same startup frame. It must
    /// leave the first real output eligible for immediate publication
    /// even though both readings still say Running.
    #[farhelm_testtrace::test]
    async fn input_during_restart_publishes_the_first_output_after_a_quiet_sample() {
        let state = StateDir::new();
        let phase = state.path().join("output");
        let path = shell_words::quote(phase.to_str().unwrap());
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let command = format!(
            "printf loading; while [ ! -f {path} ]; do sleep 0.02; done; printf output; sleep 600"
        );
        install_live_session(&sup, "s1", &command).await;
        wait_for_terminal_frame(&sup, "s1", "loading").await;
        let entry = sup.sessions.lock().await["s1"].clone();
        entry.run.activity.lock().unwrap().restart_settling = true;
        let (_keep, mut stop) = never_stopped();
        sample_terminals(&sup, &mut None, SAMPLE_TAIL_BUDGET, &mut stop).await;
        let seeded = now_unix() - 5;
        entry
            .session
            .last_activity_at
            .store(seeded, Ordering::Relaxed);
        assert!(entry.run.activity.lock().unwrap().note_user_input());
        sample_terminals(&sup, &mut None, SAMPLE_TAIL_BUDGET, &mut stop).await;
        assert_eq!(live_status(&entry), SessionStatus::Running);
        assert_eq!(stamp_of(&sup, "s1").await, seeded);

        std::fs::write(&phase, "go").unwrap();
        wait_for_terminal_frame(&sup, "s1", "loadingoutput").await;
        sample_terminals(&sup, &mut None, SAMPLE_TAIL_BUDGET, &mut stop).await;
        assert_eq!(live_status(&entry), SessionStatus::Running);
        assert!(stamp_of(&sup, "s1").await > seeded);
        assert!(!entry.run.activity.lock().unwrap().publish_next_activity);
    }

    /// A session that ENDS publishes what it held while it worked, through
    /// the exit wake's `reap_pass`, with the flush kept from running. Why it
    /// matters: no later sample sees an ended session, so without this path
    /// its row could permanently show an age older than its last output
    /// at exactly the moment it stopped (`lore/2026-11-26-desktop-idle-cpu.md`).
    /// Specified: after the program exits, one reap publishes exactly the
    /// value held before the exit and clears it.
    #[farhelm_testtrace::test]
    async fn a_session_that_exits_publishes_what_it_held_while_it_worked() {
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                activity_quantum: Duration::from_secs(1),
                ..SupervisorSeams::default()
            },
        )
        .await;
        install_live_session(
            &sup,
            "s1",
            "i=0; while [ $i -lt 150 ]; do i=$((i+1)); echo \"line $i\"; sleep 0.02; done",
        )
        .await;
        let entry = sup
            .sessions
            .lock()
            .await
            .get("s1")
            .cloned()
            .expect("the session is in the map");
        let seeded = now_unix() - 3_600;
        entry
            .session
            .last_activity_at
            .store(seeded, Ordering::Relaxed);
        gate_the_flush(&sup);

        let mut cursor = None;
        let (_keep_running, mut stop) = oneshot::channel::<()>();
        let deadline = tokio::time::Instant::now() + TEST_DEADLINE;
        // The premise: a held crossing above what is published, while the
        // program still runs.
        let held = loop {
            sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
            let held = entry.session.held_activity_at.load(Ordering::Relaxed);
            let published = entry.session.last_activity_at.load(Ordering::Relaxed);
            if held > published {
                break held;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "the working session never held a crossing (held {held}, published {published})"
            );
            // sleep-ok: the gap between sampler passes is this test's stimulus; crossings need a second of wall time.
            tokio::time::sleep(TEST_HOST_POLL_INTERVAL).await;
        };
        let published_before_exit = entry.session.last_activity_at.load(Ordering::Relaxed);
        assert!(held > published_before_exit);

        wait_for_dead_terminal(
            entry
                .terminal
                .as_ref()
                .expect("a live session has a terminal"),
        )
        .await;
        reap_pass(&sup, &mut stop).await;
        assert_eq!(
            entry.session.last_activity_at.load(Ordering::Relaxed),
            held,
            "the exit publishes what the session held"
        );
        assert_eq!(entry.session.held_activity_at.load(Ordering::Relaxed), 0);
    }

    /// A durable write that FAILS costs sort precision and nothing else:
    /// the in-memory advance stands and the sampling loop carries on.
    ///
    /// This is the failure mode `note_activity` is explicitly built to
    /// swallow, so the alternative behaviors are the ones worth ruling
    /// out. Unwinding the in-memory advance would trade a
    /// certainly-correct live answer for a marginally fresher durable one.
    /// Propagating the error would let a broken row — or a database on a
    /// full disk — stop the pass that classifies every session's status,
    /// turning a cosmetic sort key into an outage of the thing
    /// `CONTRACT/session-status-row.md` actually promises.
    ///
    /// The failure is injected by removing the column the write names,
    /// through a second connection to the same file. That is not a
    /// contrived shape: it is exactly what a database written by a NEWER
    /// build and opened by an older one looks like from this statement's
    /// point of view, and it fails the one statement under test while
    /// leaving the rest of the supervisor working.
    #[farhelm_testtrace::test]
    async fn a_failed_activity_write_leaves_the_in_memory_advance_and_the_pass_standing() {
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                activity_quantum: Duration::ZERO,
                ..SupervisorSeams::default()
            },
        )
        .await;
        install_live_session(
            &sup,
            "busy",
            "i=0; while :; do i=$((i+1)); echo \"line $i\"; sleep 0.05; done",
        )
        .await;
        {
            let conn = rusqlite::Connection::open(state.path().join("supervisor.db"))
                .expect("open the store's file alongside the supervisor");
            conn.execute_batch("ALTER TABLE sessions DROP COLUMN last_activity_at;")
                .expect("take the activity column away from under the write");
        }
        // The injection, checked rather than assumed. Without this the
        // test passes just as happily against a write that still succeeds
        // — and would then be asserting nothing at all about failure.
        assert!(
            sup.store.record_activity("busy", now_unix()).await.is_err(),
            "the durable write must actually be failing for the rest of this test to mean \
             anything"
        );

        let before = stamp_of(&sup, "busy").await;
        let mut cursor = None;
        let (_stop_tx, mut stop) = never_stopped();
        // A pass that propagated the write's failure would never return,
        // so reaching the helper's next iteration is half the assertion.
        sample_until_activity_stamp_advances(
            &sup,
            "busy",
            before,
            &mut cursor,
            &mut stop,
            "a failing durable write must not stop the in-memory stamp from moving",
        )
        .await;
    }

    /// The scheduling rule, exhaustively, with no clock and no runtime:
    /// [`next_deadline`] is a pure function of three values, so the two
    /// properties it exists for can be asserted rather than timed.
    ///
    /// Timing them is what this replaces, and the replacement is the point.
    /// The previous version of this test counted how many passes a real
    /// ticker completed inside a two-second wall-clock window and compared
    /// that against a threshold — which measures the CI runner as much as
    /// the code. Roughly 600ms of descheduling (ordinary on a shared
    /// runner) was enough to fail it, and no amount of widening the
    /// threshold fixes that without also admitting the bug it was written
    /// to catch.
    ///
    /// The two properties, and the failure each one exists for:
    ///
    /// - ANCHORED. A pass that takes part of its interval must not push the
    ///   next tick out by however long it took. A `sleep(interval)` at the
    ///   end of each pass makes the real period `interval + work`, so a
    ///   supervisor whose passes take a moment quietly samples less often
    ///   than anyone configured, and the error compounds with the work
    ///   rather than staying bounded.
    /// - NEVER IMMEDIATE. A pass that overruns its interval must not be
    ///   followed instantly by the next one. Every deadline is already in
    ///   the past once work exceeds the period, so an anchor-only rule
    ///   schedules back-to-back passes forever — a supervisor sampling as
    ///   fast as it can, on precisely the host already too loaded to keep
    ///   up.
    #[farhelm_testtrace::test]
    fn next_deadline_anchors_when_on_cadence_and_backs_off_when_overrunning() {
        const INTERVAL: Duration = Duration::from_millis(100);
        // A fixed origin, so every case below is arithmetic rather than an
        // observation: `Instant::now()` is read once and only DIFFERENCES
        // from it are ever asserted.
        let fired = tokio::time::Instant::now();
        let at = |millis: u64| fired + Duration::from_millis(millis);

        // On cadence, whatever fraction of the interval the pass used —
        // including a pass slow enough to cross the minimum-gap threshold,
        // which must NOT stretch a ticker that is keeping up.
        for work in [0, 1, 50, 90, 99] {
            assert_eq!(
                next_deadline(fired, at(work), INTERVAL),
                at(100),
                "a pass finishing {work}ms into a 100ms interval must keep the anchor"
            );
        }

        // Exactly at the deadline is already late: the anchor has arrived,
        // so the next one is a whole interval further on rather than now.
        assert_eq!(next_deadline(fired, at(100), INTERVAL), at(200));

        // Overrun, with the anchored candidate comfortably ahead: the phase
        // is kept and the gap needs no help.
        assert_eq!(next_deadline(fired, at(101), INTERVAL), at(200));
        // Overrun by several periods: the phase still survives — the next
        // tick lands on a multiple of the original anchor, not on
        // "now plus an interval".
        assert_eq!(next_deadline(fired, at(250), INTERVAL), at(300));

        // The case the minimum gap exists for: an overrunning pass that
        // finishes just before the next anchor would leave no pause at all.
        assert_eq!(
            next_deadline(fired, at(199), INTERVAL),
            at(199) + INTERVAL / MIN_TICK_GAP_DIVISOR,
            "a pass ending 1ms before its next anchor must still get a recovery pause"
        );
        // Sustained overrun, stated as the property rather than as a
        // number: however far behind the loop falls, the next pass is never
        // scheduled back to back with the one that just ended.
        for overrun in [100, 150, 199, 200, 201, 999, 1_000] {
            let now = at(overrun);
            let next = next_deadline(fired, now, INTERVAL);
            assert!(
                next >= now + INTERVAL / MIN_TICK_GAP_DIVISOR,
                "a pass ending {overrun}ms after its deadline was followed too closely"
            );
        }
    }

    /// The loop waits out the INJECTED interval, not the production one.
    ///
    /// A cadence seam that is read once and then ignored is a specific,
    /// plausible bug — the constant is right there, and every other test in
    /// this file passes with the seam wired or not, since they only ever
    /// wait for work to happen rather than for it not to. This is the
    /// negative: an interval well above the production
    /// [`TICKER_INTERVAL`], with an observation window comfortably past
    /// that constant, so a loop sleeping the production cadence samples
    /// here and fails.
    ///
    /// Real time rather than a paused clock, deliberately. Pausing makes
    /// tokio auto-advance to the next timer whenever the runtime is idle,
    /// which for a "nothing should have happened yet" assertion is exactly
    /// backwards: the clock would jump straight to the tick this test
    /// exists to prove has not arrived.
    #[farhelm_testtrace::test]
    async fn the_loop_waits_out_the_injected_interval_rather_than_the_production_one() {
        let state = StateDir::new();
        let sup = Supervisor::new_with_seams(
            state.path(),
            dummy_exe(),
            SupervisorTimeouts::default(),
            SupervisorSeams {
                // Far above `TICKER_INTERVAL`, so the window below can be
                // longer than the production cadence and shorter than this.
                ticker_interval: Duration::from_secs(30),
                ..SupervisorSeams::default()
            },
        )
        .await
        .expect("supervisor");
        install_live_session(&sup, "one", "sleep 300").await;
        let sample = sample_of(&sup, "one").await;

        let ticker = start_ticker(&sup);
        // This negative observation outlasts production cadence while
        // remaining below the injected interval.
        observe_unchanged_for(TICKER_INTERVAL * 2).await;
        let samples = sample.lock().expect("activity mutex").samples;
        ticker.shutdown().await;
        assert_eq!(
            samples,
            0,
            "a ticker configured with a 30-second interval sampled within {:?}",
            TICKER_INTERVAL * 2
        );
    }

    /// A pass that finds no live terminals leaves every previous sample
    /// exactly as it was, and the capture half of the tick runs anyway.
    ///
    /// The tempting bug is treating "no terminal to read" as "these sessions
    /// are quiet". Blanking or re-observing the cells here would make a
    /// supervisor whose terminals all ended report its entire fleet as
    /// freshly sampled and unchanged — which decays to `Idle` within a few
    /// ticks, for every session, on the strength of no observation at all.
    /// Leaving the cells untouched means the classification simply stops
    /// moving, which is the honest answer for a pass that saw nothing.
    ///
    /// The capture half is asserted separately because the two halves of a
    /// tick are independent: report refresh and its diagnostic timer must
    /// keep running when no terminal is live.
    #[farhelm_testtrace::test]
    async fn a_pass_that_finds_no_live_terminals_preserves_every_sample_and_still_captures() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        install_live_session(&sup, "one", "sleep 300").await;
        let sample = sample_of(&sup, "one").await;

        let (_stop, mut stop) = never_stopped();
        let mut cursor: SampleCursor = None;
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        let (samples, tail) = {
            let sample = sample.lock().expect("activity mutex");
            (sample.samples, sample.comparison.clone())
        };
        assert_eq!(samples, 1, "premise: the pass before the failure worked");
        assert_eq!(cursor.as_deref(), Some("one"));

        // The session's host, ended out from under the supervisor. A
        // shutdown that silently failed would leave the pass below succeeding
        // for the wrong reason.
        let terminal = sup.sessions.lock().await["one"]
            .terminal
            .clone()
            .expect("premise: the session has a terminal");
        let report = terminal.shutdown().await.expect("end the session's host");
        assert!(report.ended, "premise: the host has ended: {report:?}");
        assert!(
            !matches!(
                terminal.evidence(),
                crate::hosts::HostEvidence::Owned { dead: false, .. }
            ),
            "premise: nothing reads the terminal as live any more"
        );
        let warning_entry = {
            let mut entry = entry_with(None, crate::store::LastOutcome::Running);
            entry.run.hooked.store(true, Ordering::Relaxed);
            *entry.run.first_input.lock().unwrap() =
                Some(std::time::Instant::now() - Duration::from_secs(3600));
            entry.info.id = "silent-hook".to_string();
            Arc::new(entry)
        };
        sup.sessions
            .lock()
            .await
            .insert("silent-hook".to_string(), Arc::clone(&warning_entry));
        tick(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;

        {
            let after = sample.lock().expect("activity mutex");
            assert_eq!(
                after.samples, samples,
                "a pass that found no live terminal must not record an observation"
            );
            assert_eq!(
                after.comparison, tail,
                "and must leave the previous screen in place rather than blanking it"
            );
            assert_eq!(
                after.unchanged_streak, 0,
                "least of all may it count as a quiet look; that is how a fleet of ended \
                 terminals would decay to idle"
            );
        }
        assert!(
            warning_entry.run.hook_warned.load(Ordering::Relaxed),
            "report diagnostics still run when no terminal is live"
        );
    }

    /// Rotation covers an OVER-budget population across successive
    /// passes, and starts a replacement population from its head.
    ///
    /// The budget is a parameter precisely so this is reachable: pinning
    /// it through the production constant would mean standing up
    /// seventeen real terminal hosts, a cost out of all proportion to the
    /// property. Driving three sessions at a budget of one is the same
    /// arithmetic with the same failure modes — a cursor that never
    /// advances (every pass resampling the head, starving the tail
    /// forever) or one that advances without wrapping. The churn half is
    /// the population-replacement bug: a cursor carried across a session
    /// set that no longer exists would make the first pass over its
    /// replacement start partway in.
    #[farhelm_testtrace::test]
    async fn an_over_budget_population_is_covered_by_rotation_across_passes() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        for id in ["a", "b", "c"] {
            install_live_session(&sup, id, "sleep 300").await;
        }
        let samples = |id: &str| {
            let sup = Arc::clone(&sup);
            let id = id.to_string();
            async move { sample_of(&sup, &id).await }
        };
        let (a, b, c) = (samples("a").await, samples("b").await, samples("c").await);

        // A budget of one against three sessions: the interesting case,
        // and one that would otherwise need seventeen real terminal hosts
        // to reach through the production constant.
        let (_stop, mut stop) = never_stopped();
        let mut cursor: SampleCursor = None;
        for expected in ["a", "b", "c"] {
            sample_pass(&sup, &mut cursor, 1, &mut stop).await;
            // The cursor names the session just sampled, so a rotation that
            // stalled would repeat a name here rather than advancing
            // through the id order. The per-session counts below are what
            // prove the wrap; this is what localizes a failure to the
            // rotation rather than to the sampling.
            assert_eq!(
                cursor.as_deref(),
                Some(expected),
                "the cursor must name the session this pass sampled"
            );
        }
        for (id, cell) in [("a", &a), ("b", &b), ("c", &c)] {
            assert_eq!(
                cell.lock().expect("activity mutex").samples,
                1,
                "three passes at a budget of one must have covered {id} exactly once — a \
                 rotation that stalled would resample the head and starve the tail"
            );
        }

        // PARTIAL churn, which is the case an index-based cursor gets
        // wrong and the reason this cursor is an id. Deleting a session
        // ordered BEFORE the resume point shifts every later session one
        // place toward the front of the sorted list, so an index would
        // resume one position too far in — and under steady churn ahead of
        // it, the tail of the order is stepped over indefinitely and simply
        // stops being sampled, with nothing anywhere reporting a problem.
        //
        // The population deliberately never empties here: the reset on an
        // empty map would paper over exactly the bug being tested.
        sup.sessions.lock().await.remove("a");
        sample_pass(&sup, &mut cursor, 1, &mut stop).await;
        assert_eq!(
            cursor.as_deref(),
            Some("b"),
            "after c, the rotation wraps to the head of what REMAINS — not to whatever session \
             now happens to sit at the old index"
        );
        assert_eq!(
            b.lock().expect("activity mutex").samples,
            2,
            "b is the head of the surviving order and must be the one sampled"
        );
        assert_eq!(
            c.lock().expect("activity mutex").samples,
            1,
            "and c must not be resampled ahead of it"
        );

        // Full REPLACEMENT still resets: an empty map has nothing to
        // rotate through, and a resume point carried into a fresh
        // population is not what its first pass should use.
        sup.sessions.lock().await.clear();
        sample_pass(&sup, &mut cursor, 1, &mut stop).await;
        assert_eq!(
            cursor, None,
            "an empty map resets the rotation; carrying the old resume point would make the \
             first pass over a REPLACEMENT population start somewhere arbitrary"
        );
        install_live_session(&sup, "z", "sleep 300").await;
        let z = sample_of(&sup, "z").await;
        sample_pass(&sup, &mut cursor, 1, &mut stop).await;
        assert_eq!(
            z.lock().expect("activity mutex").samples,
            1,
            "the first session of a fresh population must be sampled by the first pass over it"
        );
    }

    /// The cursor names a POSITION IN THE ID ORDER, not a session that has
    /// to still be there: a resume point whose session disappeared resumes
    /// at the next greater id, never at the head.
    ///
    /// This is the branch the `partition_point` search exists for, and it is
    /// invisible in the ordinary rotation test because there the cursor
    /// always names a live session. The wrong implementation it excludes is
    /// the tempting one — look the id up, and start over from the front when
    /// it is gone — which under steady churn restarts the rotation every
    /// time a sampled session is deleted, and never reaches the tail of the
    /// order at all.
    ///
    /// The cursor is deliberately parked in the MIDDLE of the population
    /// before the deletion. Parking it at the head would make "resume after
    /// the missing id" and "start over from the head" the same answer, and
    /// the test would pass either way.
    #[farhelm_testtrace::test]
    async fn a_cursor_whose_session_vanished_resumes_at_the_next_greater_id() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        for id in ["a", "b", "c"] {
            install_live_session(&sup, id, "sleep 300").await;
        }
        let (a, b, c) = (
            sample_of(&sup, "a").await,
            sample_of(&sup, "b").await,
            sample_of(&sup, "c").await,
        );

        let (_stop, mut stop) = never_stopped();
        let mut cursor: SampleCursor = None;
        for expected in ["a", "b"] {
            sample_pass(&sup, &mut cursor, 1, &mut stop).await;
            assert_eq!(
                cursor.as_deref(),
                Some(expected),
                "premise: the rotation walks the id order one session per pass"
            );
        }

        // The session the cursor names goes away while everything ordered
        // after it stays.
        sup.sessions.lock().await.remove("b");
        sample_pass(&sup, &mut cursor, 1, &mut stop).await;

        assert_eq!(
            cursor.as_deref(),
            Some("c"),
            "the rotation resumes after the position b HELD, not at the head of what remains"
        );
        assert_eq!(
            c.lock().expect("activity mutex").samples,
            1,
            "c is the next session in the order and must be the one sampled"
        );
        assert_eq!(
            a.lock().expect("activity mutex").samples,
            1,
            "a must not be resampled: a missing cursor is not a reason to start over"
        );
        drop(b);
    }

    /// A Claude permission dialog as it renders at the bottom of a terminal,
    /// ending in the key-hint footer the Claude reader anchors on; the real
    /// captures live in `tests/fixtures/screens/claude/`.
    const CLAUDE_APPROVAL_DIALOG: &str = "\
 Bash command
   rm -rf build
 Do you want to proceed?
 ❯ 1. Yes
   2. No
 Esc to cancel · Tab to amend";

    /// A stop the ticker never receives, for tests that drive
    /// [`sample_pass`] directly.
    ///
    /// The SENDER is returned rather than dropped, and callers must bind
    /// it: dropping it closes the channel, which IS the stop signal, and a
    /// pass that believed it had been cancelled would sample nothing and
    /// fail every assertion below for the wrong reason.
    fn never_stopped() -> (oneshot::Sender<()>, oneshot::Receiver<()>) {
        oneshot::channel()
    }

    /// R-4MQ7F's status rule, at the one place it can actually be
    /// violated: a saturated SAMPLER must not delay a request.
    ///
    /// The regression this pins is subtle and was shipped once. The
    /// sampler originally drew its permit from the same
    /// `HANDLER_ADMISSION_PERMITS` semaphore the slow handlers use, which
    /// reads as prudent — it is the same kind of work being bounded —
    /// but a permit held by periodic work is a permit a REQUEST cannot
    /// have, and a request that parks inside `handle_control` parks
    /// `handle_connection`'s read loop, which is the loop that dispatches
    /// keystrokes. Status detection would then be delaying terminal input,
    /// which R-4MQ7F forbids outright.
    ///
    /// Exhausting the sampler's limiter and then driving a real request
    /// through `handle_control` is the smallest thing that tells the two
    /// designs apart: with a shared semaphore this deadlocks, with
    /// separate ones it replies.
    #[farhelm_testtrace::test]
    async fn a_saturated_sampler_cannot_delay_a_request() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        // Every sampling permit, held for the whole test: the sampler is
        // as wedged as it can be.
        let held = Arc::clone(&sup.sampling_admission)
            .acquire_many_owned(SAMPLING_ADMISSION_PERMITS as u32)
            .await
            .expect("sampling semaphore is never closed");

        // A tick cannot even start now, which is the premise.
        let (_stop, mut stop) = never_stopped();
        let mut cursor: SampleCursor = None;
        assert!(
            tokio::time::timeout(
                Duration::from_millis(200),
                tick(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop)
            )
            .await
            .is_err(),
            "test premise: with the sampling permits held, a tick must be unable to proceed"
        );

        // And a request served through the real control path is
        // completely unaffected.
        let (tx, mut rx) = mpsc::channel(CONNECTION_WRITER_QUEUE);
        let mut channels = ConnectionChannels::default();
        let mut tasks = tokio::task::JoinSet::new();
        tokio::time::timeout(
            Duration::from_secs(10),
            handle_control(
                &sup,
                ControlMsg::ListSessions { req_id: 1 },
                ConnectionCtx {
                    panics: &mpsc::channel(1).0,
                    tx: &tx,
                    priority: &tx,
                    channels: &mut channels,
                    tasks: &mut tasks,
                },
            ),
        )
        .await
        .expect("a request must not wait on the sampler's limiter");
        // `ListSessions` is SPAWNED, so the reply arrives on
        // the writer channel rather than from `handle_control` itself.
        let frame = tokio::time::timeout(Duration::from_secs(10), rx.recv())
            .await
            .expect("the reply must not wait on the sampler's limiter")
            .expect("a reply frame");
        let decoded: ControlMsg = serde_json::from_slice(&frame.body).expect("decode");
        assert!(
            matches!(decoded, ControlMsg::SessionList { .. }),
            "the request must be answered normally, got {decoded:?}"
        );
        drop(held);
    }

    /// `serve` really does start the ticker.
    ///
    /// Every other test in this file calls `start_ticker` directly, so all
    /// of them would keep passing if the one line wiring it into `serve`
    /// were deleted — and the feature would be entirely absent from
    /// production. This drives the real entry point and makes no requests
    /// at all, so the only thing that can move the sample is the ticker
    /// `serve` owns.
    #[farhelm_testtrace::test]
    async fn serve_starts_the_ticker_without_any_request_arriving() {
        let state = StateDir::new();
        // A launch shim that keeps the host's child running, so the session
        // has a live terminal for the ticker to sample.
        let launcher = state.path().join("launcher");
        std::fs::write(&launcher, "#!/bin/sh\nexec sleep 300\n").expect("write the launcher");
        std::fs::set_permissions(
            &launcher,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .expect("make the launcher executable");
        let sup = super::super::core::tests::host_supervisor(state.path(), launcher)
            .await
            .expect("supervisor");
        // `serve` reloads the map wholesale before it starts serving; the
        // reload keeps the host runtime the create published.
        let served_id = sup
            .create_session_without_overrides("/tmp", "sleep 300", None, 80, 24, None)
            .await
            .expect("create")
            .id;

        let serving = Arc::clone(&sup);
        // `serve` never returns, so the task is abandoned deliberately;
        // `StateDir`'s own drop is what ends the host afterwards.
        let served = tokio::spawn(async move { serving.serve().await });

        wait_until("serve's own ticker sampled the session", || {
            served.is_finished()
                || sup
                    .sessions
                    .try_lock()
                    .ok()
                    .and_then(|sessions| {
                        sessions.get(&served_id).map(|entry| {
                            entry.run.activity.lock().expect("activity mutex").samples > 0
                        })
                    })
                    .unwrap_or(false)
        })
        .await;
        assert!(
            !served.is_finished(),
            "serve must still be running; it failed with {:?}",
            served.await
        );
        served.abort();
    }

    /// The whole chain, against real terminals: a terminal that keeps printing
    /// classifies `Running`, and one that prints nothing decays from the
    /// unwatched default to `Idle` — both through the real sampler and the
    /// real [`session_status`], with nothing hand-fed.
    ///
    /// The DECAY is what earns this test its cost. `status`'s own unit
    /// tests pin the unchanged-streak arithmetic exactly, but they build the
    /// sample cell themselves; only here does the transition depend on the ticker
    /// having genuinely watched a terminal twice and concluded nothing moved.
    /// The pre-ticker assertion is what makes it a transition rather than
    /// a coincidence: before the first pass the same session classifies
    /// `Running`, so `Idle` below can only have come from being watched.
    /// Before the final classification, the busy terminal must expose a changed
    /// screen of its own; its quiet neighbour cannot prove that producer ran.
    #[farhelm_testtrace::test]
    async fn a_busy_terminal_classifies_running_and_a_quiet_one_decays_to_idle() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        // Distinct text per line, for the reason the sampling test above
        // spells out: a constant would scroll an unchanging grid past and
        // look quiet.
        install_live_session(
            &sup,
            "busy",
            "i=0; while true; do i=$((i+1)); echo \"tick $i\"; sleep 0.05; done",
        )
        .await;
        install_live_session(&sup, "still", "sleep 300").await;

        assert_eq!(
            classify(&sup, "still").await,
            SessionStatus::Running,
            "premise: a live session nothing has sampled yet is running, not idle"
        );

        let still = sample_of(&sup, "still").await;
        let ticker = start_ticker(&sup);
        wait_until(
            "the still terminal's quiet streak reached the threshold",
            || still.lock().expect("activity mutex").unchanged_streak >= 3,
        )
        .await;
        ticker.shutdown().await;
        wait_for_busy_terminal_to_change(&sup, "busy").await;
        let (_stop, mut stop) = never_stopped();
        sample_pass(&sup, &mut None, SAMPLE_TAIL_BUDGET, &mut stop).await;
        assert_eq!(
            classify(&sup, "busy").await,
            SessionStatus::Running,
            "a terminal printing continuously must still be running after the same number of \
             passes that made its quiet neighbour idle"
        );
        assert_eq!(
            classify(&sup, "still").await,
            SessionStatus::Idle,
            "a terminal watched repeatedly with nothing printed is at rest"
        );
    }

    /// The same decay, with more sessions than the budget can sample in
    /// one pass: the busy one stays `Running` even though several ticks
    /// pass between its own samples.
    ///
    /// The end-to-end half of the bug `QUIET_SAMPLES_BEFORE_IDLE` exists
    /// to prevent. Under a wall-clock window this is the shape that breaks:
    /// with the rotation stretching a session's effective sampling period,
    /// a continuously-changing terminal goes quiet for longer than the window
    /// BETWEEN ITS OWN SAMPLES and flips to idle — a status decided by how
    /// many other sessions the host is running.
    ///
    /// Driven at a budget of one so three sessions are enough to be
    /// over-budget; the production constant would need seventeen real terminal
    /// hosts to reach the same arithmetic. Passes are driven directly
    /// rather than by the ticker so the test controls how many samples each
    /// session gets, with a gap between them big enough that the busy terminal
    /// has genuinely printed since its previous look.
    #[farhelm_testtrace::test]
    async fn a_busy_terminal_stays_running_when_the_rotation_samples_it_rarely() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        install_live_session(
            &sup,
            "busy",
            "i=0; while true; do i=$((i+1)); echo \"tick $i\"; sleep 0.05; done",
        )
        .await;
        install_live_session(&sup, "quiet-a", "sleep 300").await;
        install_live_session(&sup, "quiet-b", "sleep 300").await;

        let (_stop, mut stop) = never_stopped();
        let mut cursor: SampleCursor = None;
        // Twelve passes at a budget of one: four samples each, which is one
        // more than the quiet sessions need to cross the threshold.
        for _ in 0..12 {
            sample_pass(&sup, &mut cursor, 1, &mut stop).await;
            wait_for_busy_terminal_to_change(&sup, "busy").await;
        }

        assert_eq!(
            classify(&sup, "busy").await,
            SessionStatus::Running,
            "a terminal that changed at every one of its own samples is working, however many \
             ticks its neighbours consumed in between"
        );
        for quiet in ["quiet-a", "quiet-b"] {
            assert_eq!(
                classify(&sup, quiet).await,
                SessionStatus::Idle,
                "{quiet} was watched four times and never changed"
            );
        }
    }

    /// A pending question on a real terminal reaches the per-kind screen
    /// reader and classifies `Waiting` — the end-to-end path PLAN_M6_75.md
    /// item 2's user-visible promise rides on.
    ///
    /// Deliberately not the fake agent: these tests start hosts directly
    /// (see [`spawn_host`]), so the shortest honest fixture is a shell that
    /// prints the dialog and then waits, exactly as an agent blocked on an
    /// approval does. What this adds over `agent_kind`'s recognition tests
    /// is every step between them — the emulator's screen text, the tail
    /// bound, the sample cell, the snapshot lookup that decides which
    /// screen reader applies.
    ///
    /// The terminal is SILENT after printing, so its unchanged-sample streak has
    /// carried the baseline to idle by the time it is classified: `Waiting`
    /// here can only be a promotion by the screen reader, never the generic
    /// classifier's answer wearing a different name.
    ///
    /// The fixture ends in the dialog footer Claude draws under every
    /// question, which is what the Claude reader anchors waiting on.
    /// Seed a working reading first so the question is a transition,
    /// and verify its time publishes even inside the minute (R-RRR6Z).
    /// Both footers must be visible before quiet samples count: an unchanged
    /// blank terminal would correctly classify Idle while its shell starts.
    #[farhelm_testtrace::test]
    async fn a_prompt_on_a_real_terminal_classifies_waiting_through_the_sampler() {
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        const DIALOG: &str = "printf 'Do you want to proceed?\\n ❯ 1. Yes\\n   2. No, and tell \
                              Claude what to do differently\\n Esc to cancel · Tab to amend\\n'; sleep 300";
        install_live_session_of_kind(&sup, "asking", DIALOG, AgentKind::Claude).await;
        // The same screen on a session with no integration: the negative
        // half, in the one place where "the tail really did reach the
        // classifier" is not in question.
        install_live_session(&sup, "unintegrated", DIALOG).await;

        for id in ["asking", "unintegrated"] {
            let terminal = sup
                .sessions
                .lock()
                .await
                .get(id)
                .expect("fixture session")
                .terminal
                .clone()
                .expect("fixture terminal");
            let deadline = tokio::time::Instant::now() + TEST_DEADLINE;
            loop {
                let capture = terminal.screen_tail(SAMPLE_TAIL_BYTES);
                if terminal.status().caught_up && capture.contains("Esc to cancel · Tab to amend")
                {
                    break;
                }
                if tokio::time::Instant::now() >= deadline {
                    panic!(
                        "{id} never drew the dialog footer; capture: {capture:?}; liveness: {:?}",
                        terminal.liveness()
                    );
                }
                // sleep-ok: poll the real terminal's dialog footer before starting quiet-streak sampling.
                tokio::time::sleep(TEST_HOST_POLL_INTERVAL).await;
            }
        }

        let asking = sample_of(&sup, "asking").await;
        let unintegrated = sample_of(&sup, "unintegrated").await;
        let entry = sup.sessions.lock().await["asking"].clone();
        asking.lock().unwrap().observe("working".into());
        assert_eq!(live_status(&entry), SessionStatus::Running);
        let seeded = now_unix() - 5;
        entry
            .session
            .last_activity_at
            .store(seeded, Ordering::Relaxed);
        let (_keep, mut stop) = never_stopped();
        sample_terminals(&sup, &mut None, SAMPLE_TAIL_BUDGET, &mut stop).await;
        assert_eq!(live_status(&entry), SessionStatus::Waiting);
        assert!((seeded + 1..seeded + 60).contains(&stamp_of(&sup, "asking").await));

        let ticker = start_ticker(&sup);
        for (what, sample) in [("asking", &asking), ("unintegrated", &unintegrated)] {
            wait_until(&format!("the {what} terminal decayed to quiet"), || {
                sample.lock().expect("activity mutex").unchanged_streak >= 3
            })
            .await;
        }
        ticker.shutdown().await;

        assert_eq!(
            classify(&sup, "asking").await,
            SessionStatus::Waiting,
            "a claude-kind session showing an approval prompt is waiting; tail was {:?}",
            asking.lock().expect("activity mutex").comparison
        );
        assert_eq!(
            classify(&sup, "unintegrated").await,
            SessionStatus::Idle,
            "the same screen without an integration keeps the generic baseline"
        );
    }

    /// A real terminal leaving a recognized waiting screen promotes and
    /// writes the authoritative session row in the same sampler visit.
    ///
    /// This is the owned integration boundary for recent-work ordering: it
    /// drives the emulator's screen text, the shared classifier, allocation, the
    /// generation fence, and SQLite. A sort-helper test cannot establish
    /// that the key users receive survives supervisor restart.
    #[farhelm_testtrace::test]
    async fn waiting_to_running_sample_persists_the_authoritative_work_start() {
        const START: i64 = 2_000_000_000_000;
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                work_start_clock: Arc::new(|| START),
                ..SupervisorSeams::default()
            },
        )
        .await;
        let terminal = spawn_host(&sup, "resuming", "printf 'work resumed\\n'; sleep 300").await;
        // The one sample below needs a caught-up host with the new screen.
        crate::service::core::tests::host_terminals::wait_for(
            &terminal,
            "the caught-up host's resumed screen",
            |host| host.status().caught_up && host.screen_tail(4096).contains("work resumed"),
        )
        .await;
        let base = install_durable_running_entry(&sup, "resuming", terminal).await;
        let mut integrated = entry_with(base.terminal.clone(), LastOutcome::Running);
        integrated.info = base.info.clone();
        integrated.snapshot = IntegrationSnapshot {
            custom_reporting: None,
            restart_compatibility_refusal: None,
            kind: AgentKind::Claude,
            wrapper_prefix_words: 0,
            resume_template: None,
        };
        integrated.session.last_activity_at = Arc::clone(&base.session.last_activity_at);
        integrated.session.last_work_started_at = Arc::clone(&base.session.last_work_started_at);
        integrated.generation = base.generation;
        let entry = Arc::new(integrated);
        {
            let mut activity = entry.run.activity.lock().expect("activity mutex");
            // Establish both raw status and comparison evidence through
            // the sampler's observation seam; a raw-tail-only seed would
            // correctly count the next capture as baseline recovery.
            for _ in 0..4 {
                activity.observe_screen(
                    reader_for(AgentKind::Claude),
                    CLAUDE_APPROVAL_DIALOG,
                    CLAUDE_APPROVAL_DIALOG,
                );
            }
        }
        sup.sessions
            .lock()
            .await
            .insert("resuming".to_string(), Arc::clone(&entry));
        assert_eq!(
            live_status(&entry),
            SessionStatus::Waiting,
            "premise: the retained screen is a known waiting boundary"
        );

        let (_stop, mut stop) = never_stopped();
        let mut cursor = None;
        sample_pass(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;

        assert_eq!(live_status(&entry), SessionStatus::Running);
        assert_eq!(
            entry
                .session
                .last_work_started_at
                .load(std::sync::atomic::Ordering::Relaxed),
            START
        );
        assert_eq!(
            sup.store
                .session("resuming")
                .await
                .expect("read authoritative row")
                .expect("row survives")
                .last_work_started_at,
            START,
            "the observed transition is durable, not only an in-memory sort hint"
        );
        assert_eq!(
            entry
                .run
                .activity
                .lock()
                .expect("activity mutex")
                .pending_work_started_at,
            None,
            "the immediate durable write leaves no retry behind"
        );
    }

    // ---- Directly integrated agents' activity -----------------------------------------

    /// Why: a direct agent has no terminal, so a check that reads only
    /// `entry.terminal` sees every live direct agent as ended. The ended-path
    /// publish then wrote each working direct agent's held activity on every
    /// tick, one durable write and one helm hint per session per quantum,
    /// which is exactly the per-session churn the fleet-wide flush exists to
    /// prevent (R-3YG7J).
    ///
    /// Specified: the ended-session publish leaves a
    /// live direct agent's held advance held and its published age alone;
    /// once the runtime reports the agent's exit, the same publish writes
    /// exactly the held value and clears it.
    #[farhelm_testtrace::test]
    async fn a_live_direct_agent_s_held_activity_waits_for_the_flush_and_its_exit_publishes_it() {
        use crate::direct_agent::checkpoint::ExitV1;
        use crate::direct_agent::driver::DriverPhase;
        let state = StateDir::new();
        let sup = supervisor_with(
            &state,
            SupervisorSeams {
                activity_quantum: Duration::from_secs(1),
                ..SupervisorSeams::default()
            },
        )
        .await;
        let now = now_unix();
        let at_ms = u64::try_from(now).expect("a positive clock") * 1000;
        let handle = crate::direct_agent::DirectAgentHandle::reporting(direct_status(
            DriverPhase::Starting,
            false,
            at_ms,
            None,
        ));
        let entry = install_durable_direct_entry(&sup, "s1", handle.clone()).await;
        let published = now - 3_600;
        entry
            .session
            .last_activity_at
            .store(published, Ordering::Relaxed);
        entry.session.held_activity_at.store(now, Ordering::Relaxed);
        let (_keep_running, mut stop) = oneshot::channel::<()>();

        publish_held_for_ended(&sup, std::slice::from_ref(&entry), &mut stop).await;
        assert_eq!(
            entry.session.last_activity_at.load(Ordering::Relaxed),
            published,
            "a live direct agent is not ended, so its advance waits for the flush"
        );
        assert_eq!(entry.session.held_activity_at.load(Ordering::Relaxed), now);

        handle.report(direct_status(
            DriverPhase::Ready,
            false,
            at_ms,
            Some(ExitV1 {
                code: Some(0),
                signal: None,
            }),
        ));
        publish_held_for_ended(&sup, std::slice::from_ref(&entry), &mut stop).await;
        assert_eq!(
            entry.session.last_activity_at.load(Ordering::Relaxed),
            now,
            "the exit publishes what the session held"
        );
        assert_eq!(entry.session.held_activity_at.load(Ordering::Relaxed), 0);
    }

    /// A runtime can report no settled pair while opening or clearing.
    /// The ticker must preserve the last durable choice and its position,
    /// without waking the helm for settings the session list never shows.
    #[farhelm_testtrace::test]
    async fn a_tick_without_settled_choices_keeps_the_saved_pair_silently() {
        use crate::direct_agent::driver::DriverPhase;
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let handle = crate::direct_agent::DirectAgentHandle::reporting(direct_status(
            DriverPhase::Starting,
            false,
            0,
            None,
        ));
        let entry = install_durable_direct_entry(&sup, "s1", handle.clone()).await;
        let pair = crate::store::DirectConfigOverrides {
            model: Some("pro".into()),
            effort: None,
            accepted_at: 1024,
        };
        assert!(
            sup.store
                .record_direct_config_overrides("s1", entry.generation, &pair)
                .await
                .unwrap()
        );
        assert_eq!(sup.saved_direct_config_for_test("s1").as_ref(), Some(&pair));
        assert_eq!(handle.settled_config_overrides(), None);
        let mut hints = crate::service::hints::test_support::HintProbe::attach(&sup).await;
        let (_keep_running, mut stop) = oneshot::channel::<()>();
        direct_agents_pass(&sup, &mut stop).await;
        assert_eq!(sup.saved_direct_config_for_test("s1"), Some(pair));
        hints
            .expect_no_hint(Duration::from_secs(1), "no listed value changed")
            .await;
    }

    /// An entire turn can fit between ticks. Further questions can
    /// arrive with the first still open or after an intervening answer.
    /// All three cases leave the ticker seeing the same status twice,
    /// so the newer time alone must reach the row (R-88N50).
    #[farhelm_testtrace::test]
    async fn quick_turns_and_further_questions_publish_without_a_status_change() {
        use crate::direct_agent::driver::DriverPhase::Ready;
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let handle =
            crate::direct_agent::DirectAgentHandle::reporting(direct_status(Ready, false, 0, None));
        let entry = install_durable_direct_entry(&sup, "s1", handle.clone()).await;
        let now = row_stamp(&sup, "s1").await;
        entry.session.last_activity_at.store(now, Ordering::Relaxed);
        let report = |offset: i64, waiting| {
            let ms = u64::try_from(now + offset).unwrap() * 1000;
            direct_status(Ready, waiting, ms, None)
        };
        let (_keep, mut stop) = never_stopped();
        direct_agents_pass(&sup, &mut stop).await;
        assert_eq!(stamp_of(&sup, "s1").await, now);
        handle.report(report(1, false));
        direct_agents_pass(&sup, &mut stop).await;
        assert_eq!(row_stamp(&sup, "s1").await, now + 1);
        for offset in [2, 3, 5] {
            if offset == 5 {
                // The first questions were answered between passes.
                handle.report(report(4, false));
            }
            handle.report(report(offset, true));
            direct_agents_pass(&sup, &mut stop).await;
            assert_eq!(stamp_of(&sup, "s1").await, now + offset);
            assert_eq!(row_stamp(&sup, "s1").await, now + offset);
        }
    }

    /// The last work and the exit can arrive between the same two ticks.
    /// The earlier check for ended sessions then has nothing held to
    /// publish. The tick that reads both must publish the work (R-88N50).
    #[farhelm_testtrace::test]
    async fn a_direct_exit_publishes_the_last_observation_in_the_same_pass() {
        use crate::direct_agent::checkpoint::ExitV1;
        use crate::direct_agent::driver::DriverPhase;
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        gate_the_flush(&sup);
        let running = direct_status(DriverPhase::Starting, false, 0, None);
        assert_eq!(running.session_status(), SessionStatus::Running);
        let handle = crate::direct_agent::DirectAgentHandle::reporting(running);
        let entry = install_durable_direct_entry(&sup, "s1", handle.clone()).await;
        let now = row_stamp(&sup, "s1").await;
        entry.session.last_activity_at.store(now, Ordering::Relaxed);
        let (_keep, mut stop) = never_stopped();
        let mut cursor = None;
        tick(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        assert_eq!(stamp_of(&sup, "s1").await, now);
        assert_eq!(entry.session.held_activity_at.load(Ordering::Relaxed), 0);

        let ms = u64::try_from(now + 5).unwrap() * 1000;
        let exited = direct_status(
            DriverPhase::Ready,
            false,
            ms,
            Some(ExitV1 {
                code: Some(0),
                signal: None,
            }),
        );
        assert!(matches!(
            exited.session_status(),
            SessionStatus::Exited { .. }
        ));
        handle.report(exited);
        tick(&sup, &mut cursor, SAMPLE_TAIL_BUDGET, &mut stop).await;
        assert_eq!(stamp_of(&sup, "s1").await, now + 5);
        assert_eq!(row_stamp(&sup, "s1").await, now + 5);
        assert_eq!(entry.session.held_activity_at.load(Ordering::Relaxed), 0);
    }

    /// A runtime failure can leave the agent process alive. Its last
    /// work must reach the row even when it falls inside the minute
    /// and no exit comes to publish it (R-RRR6Z).
    #[farhelm_testtrace::test]
    async fn a_direct_error_publishes_held_activity_before_exit() {
        use crate::direct_agent::driver::DriverPhase::Starting;
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let handle = crate::direct_agent::DirectAgentHandle::reporting(direct_status(
            Starting, false, 0, None,
        ));
        let entry = install_durable_direct_entry(&sup, "s1", handle.clone()).await;
        let now = row_stamp(&sup, "s1").await;
        entry.session.last_activity_at.store(now, Ordering::Relaxed);
        let (_keep, mut stop) = never_stopped();
        direct_agents_pass(&sup, &mut stop).await;
        let ms = u64::try_from(now + 5).unwrap() * 1000;
        let mut status = direct_status(Starting, false, ms, None);
        assert_eq!(status.session_status(), SessionStatus::Running);
        handle.report(status.clone());
        direct_agents_pass(&sup, &mut stop).await;
        assert_eq!(
            entry.session.held_activity_at.load(Ordering::Relaxed),
            now + 5
        );
        assert_eq!(stamp_of(&sup, "s1").await, now);
        status.core.as_mut().unwrap().error = Some("protocol failure".into());
        assert!(matches!(
            status.session_status(),
            SessionStatus::Error {
                agent_ended: false,
                ..
            }
        ));
        handle.report(status);
        direct_agents_pass(&sup, &mut stop).await;
        assert_eq!(stamp_of(&sup, "s1").await, now + 5);
        assert_eq!(row_stamp(&sup, "s1").await, now + 5);
        assert_eq!(entry.session.held_activity_at.load(Ordering::Relaxed), 0);
    }

    /// A prompt queued at Restart can go straight from startup to a
    /// turn. The cleared startup flag is the only change in the listing
    /// that tells the ticker to publish before the next flush.
    #[farhelm_testtrace::test]
    async fn a_queued_turn_after_restart_publishes_while_still_running() {
        use crate::direct_agent::driver::DriverPhase;
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let mut startup = direct_status(DriverPhase::Starting, false, 0, None);
        startup.core.as_mut().unwrap().restart_settling = true;
        assert_eq!(startup.session_status(), SessionStatus::Running);
        let handle = crate::direct_agent::DirectAgentHandle::reporting(startup);
        let entry = install_durable_direct_entry(&sup, "s1", handle.clone()).await;
        let now = row_stamp(&sup, "s1").await;
        entry.session.last_activity_at.store(now, Ordering::Relaxed);
        let (_keep, mut stop) = never_stopped();
        direct_agents_pass(&sup, &mut stop).await;
        assert_eq!(stamp_of(&sup, "s1").await, now);
        let at = now + 5;
        let ms = u64::try_from(at).unwrap() * 1000;
        let mut working = direct_status(DriverPhase::Ready, false, ms, None);
        working.core.as_mut().unwrap().turn = Some(farhelm_proto::direct_agent::ActiveTurn {
            turn: 1,
            started_at_ms: ms,
            uncertain: false,
        });
        assert_eq!(working.session_status(), SessionStatus::Running);
        handle.report(working);
        direct_agents_pass(&sup, &mut stop).await;
        assert_eq!(stamp_of(&sup, "s1").await, at);
        assert_eq!(row_stamp(&sup, "s1").await, at);
    }

    /// Work a few seconds after the last publish stays held while
    /// Running and publishes in full on going idle (R-88N50).
    #[farhelm_testtrace::test]
    async fn a_direct_agent_going_idle_publishes_what_it_held_while_it_worked() {
        use crate::direct_agent::driver::DriverPhase;
        let state = StateDir::new();
        let sup = supervisor_with(&state, SupervisorSeams::default()).await;
        let now = now_unix();
        let ms = |at: i64| u64::try_from(at).expect("a positive clock") * 1000;
        let handle = crate::direct_agent::DirectAgentHandle::reporting(direct_status(
            DriverPhase::Starting,
            false,
            ms(now),
            None,
        ));
        let entry = install_durable_direct_entry(&sup, "s1", handle.clone()).await;
        entry
            .session
            .last_activity_at
            .store(now - 3_600, Ordering::Relaxed);
        let (_keep_running, mut stop) = oneshot::channel::<()>();
        // The first reading establishes the working baseline (a status
        // change, so it publishes what it holds).
        direct_agents_pass(&sup, &mut stop).await;
        let published_while_working = entry.session.last_activity_at.load(Ordering::Relaxed);
        assert_eq!(published_while_working, now);

        // Still working, with activity a few seconds on: held, not published.
        let later = now + 5;
        handle.report(direct_status(DriverPhase::Starting, false, ms(later), None));
        direct_agents_pass(&sup, &mut stop).await;
        assert_eq!(
            entry.session.last_activity_at.load(Ordering::Relaxed),
            published_while_working,
            "while it keeps working, advances stay held"
        );
        assert_eq!(
            entry.session.held_activity_at.load(Ordering::Relaxed),
            later
        );

        handle.report(direct_status(DriverPhase::Ready, false, ms(later), None));
        direct_agents_pass(&sup, &mut stop).await;
        assert_eq!(
            entry.session.last_activity_at.load(Ordering::Relaxed),
            later,
            "the idle pass publishes what was held"
        );
        assert_eq!(entry.session.held_activity_at.load(Ordering::Relaxed), 0);
    }
}
