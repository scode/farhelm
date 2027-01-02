//! The transcript a direct-agent view draws, as a pure model: what the stream's events add up to, and which rows they
//! make, with no GPUI in it.
//!
//! The stream's catch-up is a snapshot followed by events, and its live events are the same kinds
//! (`farhelm_proto::direct_agent`), so one [`Transcript::apply`] takes both: a snapshot rebuilds the model from nothing
//! (every attach, a reconnect's too, starts over from the supervisor's own record), and every other event adds to it.
//! The view keeps the model across reattaches only for what is the user's rather than the session's: the manual fold
//! state ([`Transcript::toggle`]), keyed by the supervisor's item IDs even across a cut.

//!
//! ## Rows
//!
//! [`Transcript::rows`] leaves spacing and wrapping to the view. Each row is one logical line
//! of monospace text with a 2-cell gutter mark, an optional right-aligned stat, and a [`Tone`] the view colors
//! from the terminal's ANSI slots. Prose is split at its line breaks and its tabs are expanded to spaces before a row
//! holds it, because the host-text escaping (R-07RYQ) shows every control character, the line feed and the tab among
//! them, as a visible `<U+…>` escape: a reply's paragraphs must stay paragraphs, and only the characters that are not
//! layout are escaped. Every row's text is still host text and is drawn only through the host-text element; this
//! module never escapes anything itself.
//!
//! ## Time
//!
//! The supervisor dates observations (R-MG4R6). A replay may lack dates altogether, or retain only
//! one end of a span. The viewer never substitutes its own receipt time (R-3WY57). An active turn
//! and a waiting ask outlive a transcript cut, but a tool has only its drawer to remember its start. Rows carry
//! [`Timing`] so the view can format ages and running spans without rebuilding them on each tick.
//!
//! ## Markdown
//!
//! Replies interpret Markdown (R-Z6HX9). A quote uses the drawer body's rule, a heading loses its leading
//! hashes, and a fenced block keeps its contents literally. Inline code and link destinations likewise keep
//! their punctuation. Emphasis can surround either. A label differing from its destination carries both spellings
//! until the view builds the escaped sentence. This keeps the fold independent of the arrival of later lines.
//! The same line fold reveals shortened paths in replies and attachment rows. A tool title follows its drawer.
//! Keep the model's paths exact so a disclosure always goes back to the original text.
//!
//! Thoughts share inline emphasis and code with replies. They keep the agent's link syntax and fences
//! intact. Their preview starts at the first visible line, even when the first chunk was all whitespace.
//!
//! ## Tables
//!
//! A pipe table in a reply ([`super::table`]) is a run of [`Row`]s like any other lines, one per line of the table
//! without its delimiter, so scrolling, selecting and the new-lines count need to know nothing about it. What the rows
//! share (which columns there are, whether more can come) is beside them in [`TableRows`], for the view to draw
//! them as a grid. A delimiter that is still arriving is a row of its own until it is complete. [`Layout::pending`]
//! points that row out, because it going away is not output going away.
//!
//! ## Folding
//!
//! What the agent does between two things worth reading folds into one row: a stretch of thoughts and tool calls
//! ([`work`]), under a heading that counts it and settles on the turn's time. Everything below happens inside it once
//! the user opens it. A closed one is one row whatever it holds, so nothing inside it is laid out or can change the row
//! count.
//!
//! Inside, successful reads and searches fold together until a non-member interrupts them. Grouping only affects
//! layout. An expanded group exposes individual drawers, and opening one takes it out of the group. A thought starts
//! folded to a dim one-line preview. A recording opens to its entire instruction and path (R-MQKCY).
//! [`Preview`] chooses which end of the retained body to show (R-F20D9). The fold choice applies to both ends.
//! A tool call's header holds its title's first line, and the rest of the title (a command over several
//! lines) leads the body and counts toward [`DRAWER_LINES`]. A drawer keeps the user's choice ([`Transcript::toggle`])
//! even as its call finishes and through a reattach's rebuild, so the defaults never fight the user.
//!
//! Whatever counts, moves or anchors rows goes through both levels ([`Transcript::pieces`]). They keep their choices
//! apart, so opening the outer row again shows the drawers as the user left them.
//!
//! The outer row is quiet, so a drawer inside it starts closed unless it holds what the user would look for there: a
//! failure, a cancelled command, or a call they refused, whatever the agent goes on to report for that
//! ([`Transcript::refuse`]). When completion carries no code, a command says `exit unknown` (R-F20D9).

//!
//! Opening anything inside work marks the enclosing group as being read ([`Transcript::inspecting`], R-Q76YA).
//! That lets the reader close individual drawers without the next output taking them away from the group.
//!
//! ## A refusal of what this viewer sent
//!
//! When the host refuses an input, only the viewer that sent it is told, at any point of the stream, so also in the
//! middle of a word the agent is writing (R-HCKBW). The refusal is an item like any other notice
//! ([`NoticeKind::InputRefused`]), but the host doesn't keep it and the next snapshot comes without it (R-6A50T). What
//! the agent writes keeps its ID across a refusal. Nothing that asks what follows a reply counts one
//! ([`Transcript::after`]), or the rest of a code block could read as prose until the next reattach.

//!
//! ## The phase, runs and startup output
//!
//! The model keeps the agent's phase ([`DirectAgentPhase`]): the snapshot's on every rebuild, then each live
//! `PhaseChanged`. Before the first snapshot it has none, which the view reads as still connecting.
//!
//! A Restart carries the earlier run's transcript into the new one, below a separator notice
//! ([`RESTART_SEPARATOR`]); the items after the last separator are the current run's ([`Transcript::run_start`]).
//! Checkout-preparation notices (a clone's progress, the post-clone command's output, the shell's startup messages) are
//! there for a start that is under way or failed, and only noise once the agent is ready (R-20EX4, R-P0G71), so the
//! rows leave them out by run: an earlier run's always, and the current run's once the phase is `Ready` or
//! `SessionLost`. They stay items, so a phase that would show them again brings them back as they were. Leaving rows
//! out is a change no event appended, so the rows a phase change hides or shows count with the fold changes
//! ([`Transcript::fold_rows`]), which keeps the view's new-lines count honest.
//!
//! An attached viewer keeps some startup notices seen after the last separator ([`KEPT_STARTUP_ITEMS`], R-20EX4).
//! After a long replay it can show notices missing on reattachment (R-6A50T).
//!
//! ## Bounds and the view's cache
//!
//! A live attachment can keep adding to the model, and the supervisor's own transcript bound (`TRANSCRIPT_EVENTS` and
//! `TRANSCRIPT_BYTES` in the supervisor's `direct_agent::transcript`) limits only what a snapshot carries. So the model
//! holds itself to the same two budgets ([`MAX_ITEMS`], [`MAX_ITEM_BYTES`]): past either, it drops its oldest items
//! until it is back under three quarters of both ([`TRIM_ITEMS`], [`TRIM_BYTES`]), saying so above the first row as a
//! cut snapshot does (`earlier_omitted`). The slack is what keeps a trim rare: dropping only down to the budget would
//! cut again on every later delta once a long session reached it, sliding the rows under a reader who scrolled up and
//! shifting every row's index, which the view's per-row cache keys on. The model counts the rows it dropped
//! ([`Transcript::trimmed_rows`]) so the view can tell new rows from a trim's shrinking.
//!
//! The bounds are the history's alone. A permission request still waiting is no item: the model keeps it whole beside
//! the items, from its arrival until the supervisor resolves it (or a Restart separator ends the run that asked), and
//! the ask bar draws and answers it from that copy alone ([`Transcript::ask`], [`detail_rows`]). So output that trims away the call a request is about, before the bar
//! first draws it or while the user reads it, changes neither what the bar shows nor what an answer approves (R-2G0T3).
//!
//! A form waiting for the user is kept the same way ([`Transcript::questions`]), and what stays of it is one row
//! ([`Item::Question`]) built from the event that settled it. That row stands outside the work around it, since it is
//! something the user said. The call an agent asked through usually ends without a word of its own, and then the row
//! already says all there is to say: such a call is left out ([`ToolCall::absorbed`]). Leaving it out is a fold change
//! like the ones below.
//!
//! A fold changes the row count too, without anything arriving: a drawer the user opens adds its body's rows, and in
//! open work a call that fails opens its drawer by default, as a refusal does that arrives after its call completed.
//! The model keeps the net rows such fold changes added ([`Transcript::fold_rows`]), so the view can take them out of
//! its count of new rows as it takes a trim's. The row that ends an empty turn is counted with them, both when it comes
//! and when a prompt right after it takes it away: it only settles the turn and is nothing new to read (R-Q76YA).
//!
//! Every change that can change the rows (an event, a fold) bumps [`Transcript::generation`], which is what the view
//! keys its cache of laid-out rows by, so a frame that changed nothing here (a clock tick, a hover, a scroll) lays out
//! nothing again.
//!
//! ## Rows that leave
//!
//! The view marks each draw with the rows each item contributed. A trim deletes those entries in lockstep with the
//! items, leaving the old row numbers intact. That lets the next draw find a surviving row even if a tool finished,
//! the user expanded a drawer and startup notices disappeared in between. A withdrawal removes a slot the same way. Replay matches surviving text slots by ID.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use farhelm_grid_model::within_link_limit;
#[cfg(test)]
use farhelm_proto::FailedRun;
use farhelm_proto::direct_agent::{
    ActiveTurn, After, AnsweredField, CUT_DIFF_TEXT, DIRECT_AGENT_MAX_UNDELIVERED,
    DIRECT_AGENT_MAX_UNDELIVERED_BYTES, DirectAgentOutput, DirectAgentPhase, DirectAgentSnapshot,
    NoticeKind, PatchKind, PatchStatus, PermissionOptionKind, PermissionOutcome, PermissionRequest,
    PlanEntry, PlanStatus, PromptRecording, QuestionFieldKind, QuestionOption, QuestionOutcome,
    QuestionRequest, QuestionValue, QueuedPrompt, RESTART_SEPARATOR, SessionMeta, StopReason,
    ToolBody, ToolDiffTotals, ToolKind, ToolLocation, ToolOutcome, Undelivered, UnreadPrompt,
    diff_common_lines, diff_line_counts, patch_line_counts, undelivered_bytes,
};

use super::pan::TableId;
use super::question::value_text;
use super::table::{self, Align};
use super::tally::{self, Stage};

mod work;

pub(super) use work::Summary;
use work::is_work;

/// How many body lines an open drawer shows before it says how many more there are: the design's "edits capped at ~12
/// lines".
pub(crate) const DRAWER_LINES: usize = 12;

/// The most items the model keeps: the supervisor's transcript event budget (`TRANSCRIPT_EVENTS`), so a long live
/// attachment holds no more than a snapshot could have (see "Bounds and the view's cache" in the module docs).
pub(crate) const MAX_ITEMS: usize = 8192;

/// The most text the model's items hold, in bytes: the supervisor's transcript byte budget (`TRANSCRIPT_BYTES`). The
/// newest item is kept whatever its size, and so is one that only refusals of this viewer's input follow, so a reply being
/// streamed is never dropped from under the reader.
pub(crate) const MAX_ITEM_BYTES: usize = 2 * 1024 * 1024;

/// How many items a trim leaves at most: three quarters of [`MAX_ITEMS`], so the next trim is a quarter of the budget
/// away (see "Bounds and the view's cache" in the module docs).
pub(crate) const TRIM_ITEMS: usize = MAX_ITEMS / 4 * 3;

/// How much item text a trim leaves at most, in bytes: three quarters of [`MAX_ITEM_BYTES`], for the same reason as
/// [`TRIM_ITEMS`]. What [`MAX_ITEM_BYTES`] always keeps stays even past it.
pub(crate) const TRIM_BYTES: usize = MAX_ITEM_BYTES / 4 * 3;

/// While startup output shows, keep up to this many current-run notices across a trim.
/// Match `PINNED_NOTICE_EVENTS` (R-ZE9PQ). A viewer attached through a long
/// `session/load` replay can keep notices missing after reattachment (R-PS4ZX).
pub(crate) const KEPT_STARTUP_ITEMS: usize = 64;

/// The most text of the notices [`KEPT_STARTUP_ITEMS`] counts, in bytes: the supervisor's `PINNED_NOTICE_BYTES`.
pub(crate) const KEPT_STARTUP_BYTES: usize = 128 * 1024;

/// Tool calls and thoughts have stable IDs across cuts and restarts (R-5B6V2). A recording has its path.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FoldKey {
    Tool(String),
    /// Key by the published path (R-YWXPG) so two sends of the same file share a choice (R-W4Y0S).
    Recording(String),
    /// Identical source lines disclose together, even across replay. Appending text changes the key.
    Line(String),
    /// The heading belongs to this live occurrence of its first member. Replay restores choices separately.
    Group(u64),
    /// The work group whose first member is this live occurrence. Named like an exploration group and kept apart from
    /// it, since both can start at the same call.
    WorkGroup(u64),
    /// Full body vs. preview, independent of the drawer being open.
    Full(Box<FoldKey>),
    Thought(String),

    /// A settled form, by its ID and when it was settled. After lost output the ID alone can come back for another form
    /// (R-FW5K0).
    Question {
        request_id: String,
        resolved_at_ms: Option<u64>,
    },
}

/// A run can reuse a turn number. Include the supervisor's start time when matching a prompt to its turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct TurnKey {
    pub(crate) turn: u64,
    pub(crate) started_at_ms: u64,
}

impl From<ActiveTurn> for TurnKey {
    fn from(turn: ActiveTurn) -> Self {
        TurnKey {
            turn: turn.turn,
            started_at_ms: turn.started_at_ms,
        }
    }
}

/// One tool call as the transcript holds it: the latest title, locations and body, and how it ended once it has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ToolCall {
    pub(crate) id: String,
    pub(crate) kind: ToolKind,
    pub(crate) title: String,
    pub(crate) locations: Vec<ToolLocation>,
    pub(crate) body: Vec<ToolBody>,
    /// The totals and omitted count describe this body only. A report without a body leaves all three alone,
    /// even on completion.
    diff_totals: Option<ToolDiffTotals>,
    omitted_parts: u32,
    pub(crate) outcome: Option<ToolOutcome>,
    /// Only an observed exit code can distinguish exit zero from an unknown result.
    exit_code: Option<i32>,
    /// Only the newest drawer for a running call owns its start. A repeated report moves it there.
    started_at_ms: Option<u64>,
    /// The first finish settles the duration, including when either endpoint was missing.
    elapsed: Option<Duration>,
    /// Position of the latest start or update in event order. The drawer stays where the start put it.
    reported: u64,
    /// This start reported a call that was already running, whose earlier drawer stays where it was. Remember it here:
    /// a Restart closes both drawers, after which they'd look like two calls that finished.
    repeated: bool,
    /// The user rejected this call's permission request. It stays with the call when a Restart lets the new run use
    /// the ID for another. Within a run the ID is all there is to go by, so where an older supervisor gave two calls
    /// one ID (R-5B6V2) a rejection of either marks both.
    refused: bool,
    /// A form the agent asked through this call was settled, so the transcript has a row for it ([`Item::Question`]).
    asked: bool,
}

impl ToolCall {
    /// Old checkpoints mark the entire drawer, without identifying a file.
    /// Only the exact closing sentence is evidence of a cut (R-F20D9).
    fn legacy_cut(&self) -> bool {
        matches!(self.body.last(), Some(ToolBody::Text { text }) if text == CUT_DIFF_TEXT)
    }

    /// Whether the call has nothing to show that the row of the form it asked doesn't: it completed without output.
    ///
    /// Only the supervisor's own word ties the two together, never a likeness of their texts (R-K9N6P). Anything else
    /// the call came to stays on screen: output, a file it named, a failure, a cancellation, and a start that was
    /// reported again, whose earlier drawer would be left without the one that says how it ended. A body left out
    /// in its entirety still has something to show, even if it's just the number of missing parts.
    fn absorbed(&self) -> bool {
        self.asked
            && self.outcome == Some(ToolOutcome::Completed)
            && self.body.is_empty()
            && self.omitted_parts == 0
            && self.diff_totals.is_none()
            && self.locations.is_empty()
            && !self.refused
            && !self.repeated
    }

    /// When the host first reported this call as open, for the time beside its title on the activity line. `None` once
    /// the call finished, when a loss of output cost us the start, and on an older drawer whose call was reported
    /// again: the newest drawer holds the start then. An update that arrives after such a loss doesn't bring it back.
    pub(super) fn started_at_ms(&self) -> Option<u64> {
        self.started_at_ms
    }
}

/// What the agent has reported about the work in progress. An announced call may still be pending.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Operation<'a> {
    Waiting,
    Tool { call: &'a ToolCall, more: usize },
    Thinking,
    Working,
}

/// How a permission request ended, for its one-line record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    /// Someone chose this option; its label as the request offered it, or the bare ID when the label is unknown.
    Chose(String),
    /// Withdrawn without an answer.
    Withdrawn,
}

/// Borrow a prompt's fields together so merging the undelivered list can't detach
/// a recording from its path. Only the list can omit text or replace paths with a count.
#[derive(Clone, Copy)]
pub(super) struct RecallPrompt<'a> {
    pub synthetic: bool,
    pub id: Option<&'a str>,
    pub text: Option<&'a str>,
    pub attachments: &'a [String],
    pub recordings: &'a [PromptRecording],
    pub missing_files: u8,
}

impl<'a> From<&'a QueuedPrompt> for RecallPrompt<'a> {
    fn from(prompt: &'a QueuedPrompt) -> Self {
        Self {
            id: Some(&prompt.prompt_id),
            synthetic: prompt.synthetic,
            text: Some(&prompt.text),
            attachments: &prompt.attachments,
            recordings: &prompt.recordings,
            missing_files: 0,
        }
    }
}

impl<'a> From<&'a Undelivered> for RecallPrompt<'a> {
    fn from(prompt: &'a Undelivered) -> Self {
        Self {
            id: Some(&prompt.prompt_id),
            synthetic: prompt.synthetic,
            text: prompt.text.as_deref(),
            attachments: &prompt.attachments,
            recordings: &[],
            missing_files: prompt.missing_files,
        }
    }
}

/// One thing the transcript shows, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    /// A prompt the supervisor sent the agent.
    Prompt {
        synthetic: bool,
        text: String,
        attachments: Vec<String>,
        recordings: Vec<PromptRecording>,
        /// Only a live echo with a target ID can arm a stop. Replay and older idless rows can't.
        live: bool,
        /// Replayed history and rows from older checkpoints can lack an ID.
        prompt_id: Option<String>,
    },
    /// One reply, including updates that arrived after another item started.
    Reply {
        text: String,
        observed_at_ms: Option<u64>,
    },
    /// One thought. Its fold key survives an edit to its contents.
    Thought { key: FoldKey, text: String },
    /// A tool call.
    Tool(ToolCall),
    /// A permission request's one-line record, left once it was answered or withdrawn.
    Permission {
        title: String,
        answer: Answer,
        /// Time to an answer or withdrawal, if both observations survived.
        waited: Option<Duration>,
        /// The stream ID of the call this answer refused. It keeps the ID in [`Transcript::refused`] for as long as
        /// this line stays, since a refused call may never have a drawer of its own.
        refused: Option<String>,
    },
    /// A form that stopped waiting: what it asked and what came of it, whole, so opening the row can show what the
    /// answers meant. It never brings the form back.
    Question {
        key: FoldKey,
        message: String,
        outcome: QuestionOutcome,
        resolved_at_ms: Option<u64>,
        /// The text it holds, for [`item_bytes`], which is asked for it often and would have to walk every option.
        bytes: usize,
    },
    /// A line from Farhelm or the agent outside the conversation.
    Notice { kind: NoticeKind, text: String },
    /// Events lost to the supervisor's bound.
    Gap { omitted: Option<u64> },
    /// Breaks up adjacent reads and thoughts across turns without adding a row to scrollback. The turn is named so that
    /// its end is only ever paired with its own start.
    TurnStarted { turn: u64 },
    /// The end of a turn, with why it ended.
    TurnFinished {
        turn: u64,
        stop_reason: StopReason,
        /// A gap can invalidate a span even when the turn's original start is known.
        elapsed: Option<Duration>,
        /// Output was lost while the turn ran, so what the transcript holds of it may not be all it did. A viewer that
        /// attached before the end can know that after the gap or the notice about it is gone from the history
        /// (R-6A50T).
        uncertain: bool,
    },
    /// The agent process ended.
    Exited {
        code: Option<i32>,
        signal: Option<i32>,
    },
}

/// Only a reply carries the observation time of the last chunk.
enum TextKind {
    Reply(Option<u64>),
    Thought,
}

/// The direct-agent session as its events describe it.
#[derive(Debug, Default)]
pub(crate) struct Transcript {
    items: Vec<Item>,
    /// One token per item. A replacement invalidates every old control and table in that item,
    /// even if a new table happens to start on the same line. Trims leave surviving tokens alone.
    occurrences: Vec<u64>,
    next_occurrence: u64,
    /// What `items` hold, in bytes of text ([`item_bytes`]), against [`MAX_ITEM_BYTES`].
    bytes: usize,
    /// Earlier events exist that the model does not hold: the snapshot said so, or the model dropped its own oldest
    /// items past its bounds.
    earlier_omitted: bool,
    plan: Vec<PlanEntry>,
    /// The turn in progress.
    turn: Option<ActiveTurn>,
    /// Order within the stream, counting replayed events individually (one generation covers the whole snapshot).
    event_number: u64,
    /// Calls last seen before this gap may have ended in the missing output.
    last_gap: u64,
    /// The slot of the most recent reasoning activity. A later chunk can continue an earlier
    /// thought, and a tool finish can end reasoning without adding a row.
    thinking: Option<usize>,
    /// Each retained reply or thought owns a slot and its greatest accepted revision.
    /// Work can interleave, so even the next append can belong to a much earlier slot.
    text_slots: HashMap<String, (usize, u64)>,
    /// A withdrawn item has no slot. Remember its last revision without keeping its text,
    /// for at most one transcript's worth of withdrawals in this attachment.
    withdrawn: VecDeque<(String, u64)>,

    /// Permission requests still waiting, oldest first, each whole as it arrived: the one copy of its action the ask
    /// bar draws and answers from (R-N40W8, R-2G0T3). They are not items, so no trim ([`MAX_ITEMS`],
    /// [`MAX_ITEM_BYTES`]) reaches them, however much output follows while one waits; each leaves only when the
    /// supervisor resolves it, a snapshot replaces the list, or a Restart separator ends the run that asked (with its
    /// record in `seen_asks`).
    asks: Vec<PermissionRequest>,
    /// The record of each request seen in this attachment and not yet resolved, by ID, so a resolution can name the
    /// option label it chose: each without its action ([`resolution_record`]). While requests wait, an ID names the
    /// first waiting request with it, the one the ask bar would show, even when a later request reuses the ID. A
    /// resolution takes its record away with it: past that, it would name nothing still asked, and kept until the
    /// attachment ends, the records would grow with every request a long session makes, beyond the items' bounds. A
    /// Restart separator clears them all: the earlier run's requests can no longer be answered, and the new run reuses
    /// their IDs.
    seen_asks: HashMap<String, PermissionRequest>,
    /// Forms still waiting, in the order the agent asked them, each whole. No items, for the reason `asks` are none.
    questions: Vec<QuestionRequest>,
    /// The calls whose permission request the user answered with a reject option, by stream ID, as folds are keyed
    /// (R-5B6V2). They are kept apart from the drawers because the answer can come before the call's first start, and
    /// because a repeated start makes a new drawer. They are the current run's alone, since the next one can use the
    /// IDs again. A trim forgets an ID once no item holds it any more ([`Transcript::prune_refusals`]).
    refused: HashSet<String>,
    /// Prompts the supervisor accepted and holds until the agent can take them, oldest first, with their ids: the
    /// snapshot's `queued_prompts`, then the whole list each live `QueueUpdated` gives (R-6A50T, R-ACCKR). The
    /// supervisor sends one for every change, a prompt sent to the agent included, and sends it before that prompt's
    /// `UserPrompt`, so no prompt is ever matched by its text: a replayed or launch prompt with the same text as a held
    /// one leaves the held one alone. The agent ending, or its run failing or losing its session, also empties it
    /// here, since nothing held can reach the agent then; the supervisor's own update says so in the same step.
    /// Steers the agent already accepted are in the same listings but go to [`Self::accepted`].
    held: Vec<QueuedPrompt>,
    /// Steers the agent accepted but hasn't added to the conversation, oldest first. Nobody can take one back any
    /// more, so it is no queued prompt to Escape, the strip or `/clear` (R-F20D9). It has no row of its own in the
    /// conversation until its `UserPrompt` comes, and it still counts toward the host's queue limits (R-ACCKR).
    accepted: Vec<QueuedPrompt>,
    /// Prompts that have their row and show no sign that the agent read them: the snapshot's `unread_prompts`, then the
    /// whole list each live `UnreadUpdated` gives. They only ever add a line under a row or words on the activity line,
    /// so nothing that settles or takes back a prompt may look here (R-PXT0D).
    unread: Vec<UnreadPrompt>,
    /// The host ranks these independently of the root conversation. No child row is a transcript
    /// item, so a changed assignment or elapsed time can't disturb selection or count as new output.
    pub(super) subagents: farhelm_proto::direct_agent::Subagents,
    /// Lives outside the row budget. Trimming a warning must never trim the message it names.
    undelivered: Vec<Undelivered>,
    meta: SessionMeta,
    /// Where the agent's protocol session stands: the last snapshot's, then each live change. `None` before the
    /// first snapshot.
    phase: Option<DirectAgentPhase>,
    /// The index of the current run's first item: just past the last Restart separator, or 0 with none (see "The
    /// phase, runs and startup output" in the module docs). Moved down with the items a trim drops.
    run_start: usize,
    /// The current run's agent process ended. A Restart separator clears it: an earlier run's `Exited`, carried into
    /// the new run's transcript, says nothing about the process that runs now.
    exited: bool,
    /// The user's own fold choices, which beat the defaults. Kept across [`Transcript::apply`]'s snapshot rebuilds.
    /// Keep tool choices separate so scanning for exploration members borrows each ID without cloning it.
    tool_folds: HashMap<String, bool>,
    folds: HashMap<FoldKey, bool>,
    /// Bumped by every change that can change the rows: see [`Transcript::generation`].
    generation: u64,
    /// The rows the model's own trims have dropped, in all: see [`Transcript::trimmed_rows`]. Kept across rebuilds.
    trimmed_rows: usize,
    /// The net rows fold changes have added, in all: see [`Transcript::fold_rows`]. Kept across rebuilds, like
    /// `trimmed_rows`.
    fold_rows: isize,
    /// The user's choices about exploration groups, on every member.
    groups: SlotFolds,
    /// The user's choices about work groups, on every member. Separate from `groups` because the same call is in one of
    /// each, and closing the outer one must leave the inner one as it was.
    work_folds: SlotFolds,
    /// The work the user opened to read, marked on its members so that it stays the same work through a trim and a
    /// rebuild, as `work_folds` does. Empty while they read none ([`Transcript::inspecting`]).
    inspected: SlotFolds,
    /// Replay has no intermediate draws. Measure only live finishes and propagate group choices once after replay.
    replaying: bool,
    since_draw: SinceDraw,
}

/// The last draw's row numbers for each item, marker included. Group members share their headings, the work group's and
/// the exploration group's inside it, but have their own rows when disclosed. A hidden item still has a slot, so the
/// indices always line up with the flat model.
#[derive(Clone, Debug, Default)]
pub(super) struct SinceDraw(Rc<Vec<ItemRows>>);

/// A member can keep its own drawer when the group disappears, or keep the group when the drawer disappears.
/// Track these separately so neither can take the other's place as a scroll anchor.
#[derive(Clone, Debug, Default)]
struct ItemRows {
    /// The work group's heading. It is on every member, those hidden under it included.
    outer_heading: Option<usize>,
    /// The exploration group's heading, if it is drawn.
    heading: Option<usize>,
    rows: Range<usize>,
    /// A prompt can have several drawers. Each attachment keeps its own offset from its header
    /// even if a preceding recording opens or closes (R-Q76YA).
    attachments: Vec<Range<usize>>,
    /// The body toggle is in `rows`, but can move from one end of the body to the other.
    toggle: Option<usize>,
    /// The first body line's offset in the retained output, even as a running preview advances.
    earlier: usize,
}

impl ItemRows {
    /// An item that a closed work group hides.
    fn hidden(outer_heading: usize) -> Self {
        let next = outer_heading + 1;
        Self {
            outer_heading: Some(outer_heading),
            heading: None,
            rows: next..next,
            attachments: Vec::new(),
            toggle: None,
            earlier: 0,
        }
    }

    /// The first of the item's own rows at or below `top`, exploration heading included. They all go when the work
    /// group around the item closes.
    fn inside(&self, top: usize) -> Option<usize> {
        self.heading.filter(|&row| row >= top).or_else(|| {
            (self.rows.start.max(top) < self.rows.end).then(|| self.rows.start.max(top))
        })
    }

    /// A tail toggle sits immediately after the header. All other toggles follow the last body line.
    fn tail(&self) -> bool {
        self.toggle == Some(self.rows.start + 1)
    }

    /// Exclusive end of the body lines. A trailing toggle occupies the row where the next line would go.
    fn body_end(&self) -> usize {
        self.rows.end - usize::from(self.toggle.is_some() && !self.tail())
    }

    /// Match body lines by their offsets in the retained output, independent of the toggle (R-Q76YA).
    /// The caller handles the header, attachments and items without a body toggle in either layout.
    fn body_survivor(&self, new: &Self, top: usize) -> Option<Survivor> {
        let first = self.rows.start + 1 + usize::from(self.tail());
        let next = new.rows.start + 1 + usize::from(new.tail());
        if self.toggle == Some(top)
            && let Some(toggle) = new.toggle
            && self.tail() == new.tail()
            && top - self.rows.start == toggle - new.rows.start
        {
            return Some(Survivor::kept(top, toggle));
        }
        // On success a leading toggle moves below the body. Hold the line beside
        // it at its own inset instead of scrolling to the end of the command.
        let old = top.max(first);
        let line = self.earlier + (old - first);
        let old_end = self.body_end();
        let end = new.body_end();
        // Expanding a head preview puts the first hidden line at the old toggle.
        // When a late failure moves the toggle above the body, let the next item hold its place.
        if old == old_end && !new.tail() && next + line < end {
            return Some(Survivor::kept(old, next + line));
        }
        // Output can advance the tail past the top line. In that case keep
        // the first line below it that both previews still show.
        let from = old + new.earlier.saturating_sub(line);
        let to = next + line.saturating_sub(new.earlier);
        if from < old_end && to < end {
            return Some(Survivor::kept(from, to));
        }
        // If collapsing hides the top line, the toggle below it can be the
        // first surviving row. Keep it under the pointer and the reply below
        // it in place, unless the toggle changed ends (R-Q76YA).
        if self.tail() == new.tail()
            && let Some((before, after)) = self.toggle.zip(new.toggle)
            && before >= top
        {
            return Some(Survivor::kept(before, after));
        }
        // Disjoint previews can still hold the same depth.
        if old < old_end
            && (self.tail() != new.tail() || self.rows.len() == new.rows.len())
            && next + (old - first) < end
        {
            return Some(Survivor::stand_in(old, next + (old - first)));
        }
        // Nothing took the reader's row. The output can have shrunk, or a completed command can
        // have been reported failed, which moves the toggle they had on top above its output.
        // The caller lets the next item hold the place. Following a toggle above the output would
        // throw the reader back to the start of it (R-Q76YA).
        None
    }
}

/// Fold choices about stretches of the flat transcript, on the slot of every item in them.
///
/// A stretch isn't an item of its own and has no name to keep a choice under. Its items do, so each carries the choice:
/// a trim moves the slots along with the items, a snapshot matches them again by identity, and whichever member is left
/// brings the choice back. What makes an item a member is the caller's business, so that different kinds of group can
/// keep their choices the same way without sharing them.
#[derive(Debug, Default)]
struct SlotFolds(HashMap<usize, bool>);

impl SlotFolds {
    /// The uninterrupted stretch starting at `start` and what the user chose for it. Conflicting choices keep separate
    /// headings even if an intervening call finishes late. An item that is no member is a stretch of its own.
    fn stretch(
        &self,
        start: usize,
        limit: usize,
        member: impl Fn(usize) -> bool,
    ) -> (Range<usize>, Option<bool>) {
        let mut choice = None;
        let mut end = start;
        while end < limit && member(end) {
            if let Some(&open) = self.0.get(&end) {
                if choice.is_some_and(|previous| previous != open) {
                    break;
                }
                choice = Some(open);
            }
            end += 1;
        }
        (start..end.max(start + 1), choice)
    }

    /// A stretch must have either one choice on every member or none on any. Otherwise cutting its first
    /// member could pull the undecided tail into a neighbor with the opposite choice. Restore this invariant
    /// after every operation that changes membership, including replay, before trimming.
    fn inherit(&mut self, mut range: Range<usize>, member: impl Fn(usize) -> bool) {
        if self.0.is_empty() {
            return;
        }
        while !range.is_empty() {
            let (run, choice) = self.stretch(range.start, range.end, &member);
            range.start = run.end;
            if let Some(open) = choice {
                self.set(run, open);
            }
        }
    }

    fn set(&mut self, run: Range<usize>, open: bool) {
        self.0.extend(run.map(|index| (index, open)));
    }

    /// Whether any item in `run` carries a choice.
    fn touches(&self, run: &Range<usize>) -> bool {
        run.clone().any(|index| self.0.contains_key(&index))
    }

    /// The item just added at `index` is a member and so belongs to the stretch before it, if there is one. With a
    /// choice on every member or on none, the last one speaks for them all, so a long stretch isn't read again for
    /// every item that joins it.
    fn join(&mut self, index: usize) {
        if let Some(&open) = index.checked_sub(1).and_then(|last| self.0.get(&last)) {
            self.0.insert(index, open);
        }
    }

    /// Drop the slots in `doomed`, which is sorted, and move the later ones down as their items move.
    fn trim(&mut self, doomed: &[usize]) {
        self.0 = self
            .0
            .drain()
            .filter_map(|(index, open)| {
                // A surviving item's new slot is its old one less the number removed before it.
                doomed
                    .binary_search(&index)
                    .err()
                    .map(|removed| (index - removed, open))
            })
            .collect();
    }

    /// Keep each occurrence separately for old tool IDs that can repeat.
    fn by_identity(&self, items: &[Item]) -> HashMap<FoldKey, Vec<Option<bool>>> {
        let mut choices = HashMap::<FoldKey, Vec<Option<bool>>>::new();
        if !self.0.is_empty() {
            for (index, item) in items.iter().enumerate() {
                if let Some(key) = identity(item) {
                    choices
                        .entry(key)
                        .or_default()
                        .push(self.0.get(&index).copied());
                }
            }
        }
        choices
    }

    /// Put the choices of [`SlotFolds::by_identity`] on the items of a replay. Legacy IDs can occur in more than one
    /// group (R-5B6V2), and a snapshot keeps a suffix, so match repeated starts from the newest end: a cut before the
    /// last occurrence then never hands it the choice from a different group under the same ID.
    fn rematched(mut choices: HashMap<FoldKey, Vec<Option<bool>>>, items: &[Item]) -> Self {
        let mut folds = Self::default();
        if choices.is_empty() {
            return folds;
        }
        for (index, item) in items.iter().enumerate().rev() {
            if let Some(open) = identity(item)
                .and_then(|key| choices.get_mut(&key)?.pop())
                .flatten()
            {
                folds.0.insert(index, open);
            }
        }
        folds
    }
}

/// The identity under which a work member carries its choices through a replay.
fn identity(item: &Item) -> Option<FoldKey> {
    match item {
        Item::Tool(call) => Some(FoldKey::Tool(call.id.clone())),
        Item::Thought { key, .. } => Some(key.clone()),

        _ => None,
    }
}

/// The retained slots of all three vectors must agree. Items added since the last draw have no drawn slot yet.
fn remove_slots<T>(slots: &mut Vec<T>, doomed: &[usize]) {
    let mut index = 0;
    let mut next = doomed.iter().peekable();
    slots.retain(|_| {
        let gone = next.next_if_eq(&&index).is_some();
        index += 1;
        !gone
    });
}

/// The transcript as rows, with what the rows alone don't say.
#[derive(Debug, Default)]
pub(super) struct Layout {
    pub(super) rows: Vec<Row>,
    pub(super) positions: SinceDraw,
    pub(super) tables: Vec<TableRows>,
    /// The last row of a reply that is still arriving may turn out to be a table's delimiter, which isn't drawn once it
    /// is complete. Only refusals of this viewer's input can be below that row.
    pub(super) pending: bool,
}

/// One table of a reply, as rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TableRows {
    pub(super) id: TableId,
    /// A settled but unterminated body line may still grow on an interleaved append.
    pub(super) tail: Option<usize>,
    /// Its rows in [`Layout::rows`]: the heading, then the body.
    pub(super) rows: Range<usize>,
    pub(super) columns: Vec<Align>,
    /// It is all here.
    pub(super) complete: bool,
    /// More of it can still come. A table that lost output cut off does not grow any more, but nobody knows whether it
    /// is complete.
    pub(super) growing: bool,
    /// Its last row can still change.
    pub(super) arriving: bool,
    /// How many columns it is indented by, with its tabs expanded as in any other line. Its rows don't have it.
    pub(super) indent: usize,
}

/// What is known about the end of a reply ([`Transcript::reply_end`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReplyEnd {
    /// It can still grow.
    Open,
    /// Output was lost right after it. Whatever comes next is another reply, so it doesn't grow any more, but its last
    /// line may be only the start of what the agent wrote.
    Cut,
    /// It is all there, so a last line without a line break is a whole line.
    Over,
}

/// A layout as it is being built.
#[derive(Default)]
struct Laid {
    /// The items that are the end of a turn with nothing to show, in order.
    empty_ends: Vec<usize>,
    rows: Vec<Row>,
    positions: Vec<ItemRows>,
    tables: Tables,
}

/// Which row holds the reader's place in a new layout ([`SinceDraw::survivor`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Survivor {
    pub(super) old: usize,
    pub(super) new: usize,
    /// The old row is gone and this is another one in its place. It has a height of its own, so how much of the old
    /// one was above the view says nothing about where it belongs: it has to be in view.
    pub(super) stands_in: bool,
}

impl Survivor {
    fn kept(old: usize, new: usize) -> Self {
        Self {
            old,
            new,
            stands_in: false,
        }
    }

    fn stand_in(old: usize, new: usize) -> Self {
        Self {
            stands_in: true,
            ..Self::kept(old, new)
        }
    }
}

impl SinceDraw {
    /// Whether this is the very layout `other` is, not one that came out alike.
    pub(super) fn same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// The first surviving row at or below `top`. A group heading survives a cut as long as any member still
    /// contributes to a group. A drawer's own rows can move independently of that heading.
    ///
    /// If the row at `top` went because the work around it closed, that work's heading stands in for it. The next row
    /// to survive could be screens further down, and holding on to it would leave the reader far from what they read.
    /// Likewise a heading that went because its group joined the one above is not that one's heading, which can be as
    /// far up. The first row of what it headed stands in for it.
    pub(super) fn survivor(&self, next: &Self, top: usize) -> Option<Survivor> {
        if self.same(next) {
            return None;
        }
        // The headings of the work around the previous item, then and now.
        let mut above = (None, None);
        // The end of an output that lost the reader's row, for when no later item can hold the place.
        let mut end = None;
        for (old, new) in self.0.iter().zip(next.0.iter()) {
            tally::count(Stage::ItemsMatched, 1);
            let joined = above.0.is_some()
                && above.0 != old.outer_heading
                && above.1.is_some()
                && above.1 == new.outer_heading;
            above = (old.outer_heading, new.outer_heading);
            if let Some((a, b)) = old.outer_heading.zip(new.outer_heading)
                && a >= top
            {
                return Some(if joined {
                    // Its own row before the exploration's, which can have joined one above as well.
                    let first = new.inside(new.rows.start).or_else(|| new.inside(b));
                    Survivor::stand_in(a, first.unwrap_or(b))
                } else {
                    Survivor::kept(a, b)
                });
            }
            if let Some((a, b)) = old.heading.zip(new.heading)
                && a >= top
            {
                return Some(Survivor::kept(a, b));
            }
            if let Some(heading) = new.outer_heading
                && new.inside(heading).is_none()
                && let Some(row) = old.inside(top)
            {
                return Some(Survivor::stand_in(row, heading));
            }
            if old.rows.contains(&top)
                && top > old.rows.start
                && (old.toggle.is_some() || new.toggle.is_some())
            {
                if let Some(place) = old.body_survivor(new, top) {
                    return Some(place);
                }
                // Without this, a command that finishes in a hidden pane and is followed by a long
                // reply would leave the reader somewhere in that reply.
                end = (!new.rows.is_empty()).then(|| Survivor::stand_in(top, new.rows.end - 1));
                continue;
            }
            for (a, b) in std::iter::once((&old.rows, &new.rows))
                .chain(old.attachments.iter().zip(&new.attachments))
            {
                let offset = top.saturating_sub(a.start);
                if offset < a.len().min(b.len()) {
                    return Some(Survivor::kept(a.start + offset, b.start + offset));
                }
            }
        }
        end
    }
}

impl Transcript {
    /// A snapshot replaces the transcript apart from fold choices. Live metadata and the pinned
    /// subagents still count in stream order, but frequent updates leave the row cache alone.
    /// Return the occurrence extended by an accepted live append, if any.
    /// Selection needs the same revision and kind checks as the text itself.
    pub(crate) fn apply(&mut self, event: DirectAgentOutput) -> Option<u64> {
        // A viewer's Compact refusal belongs beside its own editor. It doesn't
        // change the transcript or invalidate selections and cached rows.
        if matches!(event, DirectAgentOutput::CompactRefused { .. }) {
            return None;
        }
        if matches!(
            event,
            DirectAgentOutput::SessionMetaUpdated(_) | DirectAgentOutput::SubagentsUpdated(_)
        ) {
            self.add(event);
            return None;
        }
        self.generation += 1;
        let appended = match event {
            DirectAgentOutput::Snapshot(snapshot) => {
                self.rebuild(*snapshot);
                None
            }
            other => self.add(other),
        };
        self.trim();
        appended
    }

    /// Replace all session state. Carry fold choices and row anchors by identity, never by slot.
    fn rebuild(&mut self, snapshot: DirectAgentSnapshot) {
        let choices = self.groups.by_identity(&self.items);
        let work_choices = self.work_folds.by_identity(&self.items);
        let inspected = self.inspected.by_identity(&self.items);
        let old_slots = std::mem::take(&mut self.text_slots);
        let old_draw = std::mem::take(&mut self.since_draw);

        *self = Transcript {
            folds: std::mem::take(&mut self.folds),
            tool_folds: std::mem::take(&mut self.tool_folds),
            replaying: true,
            generation: self.generation,
            next_occurrence: self.next_occurrence,
            trimmed_rows: self.trimmed_rows,
            fold_rows: self.fold_rows,
            earlier_omitted: snapshot.earlier_omitted,
            plan: snapshot.plan.clone(),
            meta: snapshot.meta.clone(),
            // The snapshot's phase is the authority on every attach: a change made while this view was away reached
            // only the viewers attached then (R-6A50T).
            phase: Some(snapshot.phase),
            ..Transcript::default()
        };
        // Replayed in order; the snapshot's own state (the turn, the plan, the metadata, the pending asks, the held
        // prompts) wins over whatever the replay left, since the replay may be cut at its front and a Restart carried by
        // an earlier supervisor still holds the earlier run's plan and metadata updates (a current one drops them).

        // A finish during replay is already reflected in the old fold count. Applying its delta again on every
        // reattach would make the pill count history as new output.
        for event in snapshot.transcript {
            self.add(event);
        }
        self.replaying = false;
        // A cleared conversation can leave no trace of a thought. Its ID won't be
        // reused, so there is no reason to keep its drawer or full-body choice.
        self.folds.retain(|key, _| {
            let owner = match key {
                FoldKey::Full(inner) => inner.as_ref(),
                other => other,
            };
            !matches!(owner, FoldKey::Thought(id) if !self.text_slots.contains_key(id))
        });
        // A cut can drop any prefix. Keep the old coordinates of surviving items for the next
        // frame, leaving unmatched slots empty so they can't take over the reader's place.
        if !old_draw.0.is_empty() && !old_slots.is_empty() {
            let mut matched = vec![ItemRows::default(); self.items.len()];
            for (id, &(index, _)) in &self.text_slots {
                if let Some(rows) = old_slots
                    .get(id)
                    .and_then(|&(slot, _)| old_draw.0.get(slot))
                {
                    matched[index] = rows.clone();
                }
            }
            self.since_draw = SinceDraw(Rc::new(matched));
        }
        self.work_folds = SlotFolds::rematched(work_choices, &self.items);
        self.inspected = SlotFolds::rematched(inspected, &self.items);
        self.groups = SlotFolds::rematched(choices, &self.items);
        self.regroup();

        self.plan = snapshot.plan;
        self.meta = snapshot.meta;
        self.list_queue(snapshot.queued_prompts);
        self.unread = snapshot.unread_prompts;
        self.subagents = snapshot.subagents;
        self.turn = snapshot.turn;
        // The waiting requests' records go in only now, after the replay. The replay can hold an earlier request under
        // an ID a waiting one reuses (IDs can repeat after a recovery), and its record must not stand for the waiting
        // request when that is resolved. Nor may the waiting request's record stand for a replayed resolution whose
        // request the replay's cut front dropped: that line falls back to the bare request and option IDs instead of
        // naming an action the user has not answered. The first waiting request with an ID wins, as on a live
        // arrival.
        for request in snapshot.pending_permissions.iter().rev() {
            self.seen_asks
                .insert(request.request_id.clone(), resolution_record(request));
        }
        self.asks = snapshot.pending_permissions;
        self.questions = snapshot.pending_questions;
    }

    /// Once the model is past either bound, drop the oldest items until it is under three quarters of both, keeping the
    /// newest whatever its size and the startup notices [`Transcript::kept_startup_items`] names; count the rows they
    /// made and say that earlier events are gone (see "Bounds and the view's cache" in the module docs).
    ///
    /// The item above any refusals at the end stays as well. A reply or a thought can still be arriving there, and what
    /// comes next has to find it.
    fn trim(&mut self) {
        if self.items.len() <= 1 || (self.items.len() <= MAX_ITEMS && self.bytes <= MAX_ITEM_BYTES)
        {
            return;
        }
        let kept = self.kept_startup_items();
        let mut kept = kept.iter().peekable();
        let newest = self.newest();
        let mut doomed = Vec::new();
        let mut remaining = self.items.len();
        let mut bytes = self.bytes;
        for (index, item) in self.items.iter().enumerate().take(self.items.len() - 1) {
            if remaining <= TRIM_ITEMS && bytes <= TRIM_BYTES {
                break;
            }
            if kept.next_if_eq(&&index).is_some() || newest == Some(index) {
                continue;
            }
            bytes -= item_bytes(item);
            remaining -= 1;
            doomed.push(index);
        }
        if doomed.is_empty() {
            return;
        }
        // Count everything on both sides. What a cut changes doesn't end with the items it takes: a heading goes only
        // with the last of its members, however far down that is. This costs about what two layouts do, which the
        // slack between the bounds and what a trim leaves keeps rare. Neither side counts the marker as output.
        let before = self.output_len();
        self.remove_items(&doomed);

        let after = self.output_len();
        self.trimmed_rows = self
            .trimmed_rows
            .saturating_add_signed(row_delta(after, before));
        self.bytes = bytes;
        self.earlier_omitted = true;
        self.prune_refusals();
    }

    /// Forget the refusals of calls the trim took away, so the record stays as bounded as the items (R-9AFFA). The
    /// drawer and the answer's own line each keep one: either can outlive the other, and while the line stays a late or
    /// repeated start can still give the call a drawer.
    fn prune_refusals(&mut self) {
        if self.refused.is_empty() {
            return;
        }
        let held: HashSet<&str> = self
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Tool(call) => Some(call.id.as_str()),
                Item::Permission { refused, .. } => refused.as_deref(),
                _ => None,
            })
            .collect();
        self.refused.retain(|id| held.contains(id.as_str()));
    }

    /// Both a trim and a withdrawal shift every later slot, including the previous frame's
    /// anchors. A withdrawal can also remove the boundary between two groups.
    fn remove_items(&mut self, doomed: &[usize]) {
        remove_slots(Rc::make_mut(&mut self.since_draw.0), doomed);
        remove_slots(&mut self.items, doomed);
        remove_slots(&mut self.occurrences, doomed);
        self.run_start -= doomed.partition_point(|&at| at < self.run_start);
        self.thinking = self
            .thinking
            .and_then(|slot| doomed.binary_search(&slot).err().map(|shift| slot - shift));
        self.groups.trim(doomed);
        self.work_folds.trim(doomed);
        self.inspected.trim(doomed);
        self.text_slots
            .retain(|_, (slot, _)| match doomed.binary_search(slot) {
                Ok(_) => false,
                Err(shift) => {
                    *slot -= shift;
                    true
                }
            });
    }

    /// Restore the choices on stretches that gained a neighbor or lost a boundary.
    /// The outer choices decide where an exploration group can reach.
    fn regroup(&mut self) {
        self.work_folds
            .inherit(0..self.items.len(), |index| is_work_at(&self.items, index));
        // The members that couldn't be matched, or that came while this viewer was away, are being read as well. Its
        // neighbors aren't: one with the opposite choice is a group of its own.
        let read: Vec<_> = self
            .pieces(0..self.items.len())
            .map(|(piece, _)| piece)
            .filter(|piece| self.inspected.touches(piece))
            .collect();
        for piece in read {
            self.inspected.set(piece, true);
        }
        self.inherit_groups(0..self.items.len());
    }

    /// Replace, append or withdraw one stream item without changing its place among later items.
    /// The first event in a cut snapshot can already be at a later revision. Replays never count
    /// history as new output. A live correction changes the row count like a fold does.
    fn amend(
        &mut self,
        id: String,
        revision: u64,
        replace: bool,
        text: String,
        kind: TextKind,
    ) -> Option<u64> {
        let known = self.text_slots.get(&id).copied();
        if let Some((slot, seen)) = known
            && (revision <= seen
                || matches!(self.items[slot], Item::Thought { .. })
                    != matches!(kind, TextKind::Thought))
        {
            return None;
        }
        // The wire orders revisions. A duplicate withdrawal or a stale append must
        // not recreate a slot after the original text has gone.
        if known.is_none()
            && let Some(index) = self.withdrawn.iter().position(|(key, _)| key == &id)
        {
            if self.withdrawn[index].1 >= revision {
                return None;
            }
            self.withdrawn.remove(index);
        }
        let withdraw = replace && text.is_empty();
        if withdraw {
            if self.withdrawn.len() == MAX_ITEMS {
                self.withdrawn.pop_front();
            }
            self.withdrawn.push_back((id.clone(), revision));
        }
        self.thinking = (matches!(kind, TextKind::Thought) && !withdraw)
            .then_some(known.map_or(self.items.len(), |(slot, _)| slot));
        let Some((slot, _)) = known else {
            if !withdraw {
                self.text_slots
                    .insert(id.clone(), (self.items.len(), revision));
                self.push(match kind {
                    TextKind::Reply(observed_at_ms) => Item::Reply {
                        text,
                        observed_at_ms,
                    },
                    TextKind::Thought => Item::Thought {
                        key: FoldKey::Thought(id),
                        text,
                    },
                });
            }
            return None;
        };
        // Removing a boundary can change grouping and even leave a turn empty.
        // A nonempty edit can affect only its own item.
        let measure = |t: &Self| {
            if withdraw {
                t.counted_rows()
            } else {
                t.text_rows(slot)
            }
        };
        let before = (!self.replaying && replace).then(|| measure(self));
        if withdraw {
            self.bytes -= item_bytes(&self.items[slot]);
            if let Item::Thought { key, .. } = &self.items[slot] {
                self.folds.remove(key);
                self.folds.remove(&FoldKey::Full(Box::new(key.clone())));
            }
            self.remove_items(&[slot]);
            if !self.replaying {
                self.regroup();
            }
        } else {
            self.text_slots.insert(id, (slot, revision));
            let body = match (&mut self.items[slot], kind) {
                (
                    Item::Reply {
                        text,
                        observed_at_ms,
                    },
                    TextKind::Reply(at),
                ) => {
                    // An undated tail makes the age of the whole block unknown.
                    *observed_at_ms = at;
                    text
                }
                (Item::Thought { text, .. }, TextKind::Thought) => text,
                _ => unreachable!("text slot changed kind"),
            };
            self.bytes += text.len();
            if replace {
                self.bytes -= body.len();
                *body = text;
            } else {
                body.push_str(&text);
            }
            // An append preserves both the text and table identities. The
            // last line's measurement can expire without losing a held drag.
            if replace {
                self.occurrences[slot] = self.next_occurrence;
                self.next_occurrence += 1;
            }
        }
        if let Some(before) = before {
            self.fold_rows += row_delta(before, measure(self));
        }
        (!replace).then(|| self.occurrences[slot])
    }

    /// A closed work group stays one row whatever the thought inside it says. A reply
    /// may have a pending delimiter that counts only once it settles as prose.
    fn text_rows(&self, index: usize) -> usize {
        if matches!(self.items[index], Item::Thought { .. }) {
            return self.projected_len(index..index + 1);
        }
        let mut rows = Vec::new();
        let mut tables = Tables::default();
        self.laid_out(index, false, &mut rows, &mut tables);
        rows.len() - usize::from(tables.pending)
    }

    /// The indices of the items a trim keeps however old: while startup output shows, the current run's
    /// checkout-preparation notices, oldest first, as many as [`KEPT_STARTUP_ITEMS`] and [`KEPT_STARTUP_BYTES`] allow.
    /// A `session/load` replay opens with them and can be far longer than the model's bound, and a viewer attached
    /// through it gets no new snapshot when the start then fails, so the trim must not drop what says why (R-20EX4).
    /// None once the agent is ready, when the notices are hidden anyway.
    fn kept_startup_items(&self) -> Vec<usize> {
        if self.startup_hidden() {
            return Vec::new();
        }
        let mut kept = Vec::new();
        let mut bytes = 0;
        for (index, item) in self.items.iter().enumerate().skip(self.run_start) {
            if !is_checkout_prep(item) {
                continue;
            }
            bytes += item_bytes(item);
            if kept.len() >= KEPT_STARTUP_ITEMS || bytes > KEPT_STARTUP_BYTES {
                break;
            }
            kept.push(index);
        }
        kept
    }

    /// Push a new item, counting its text. A thought or a call goes on with the work before it, open or closed as that
    /// is.
    fn push(&mut self, item: Item) {
        self.bytes += item_bytes(&item);
        if is_work(&item) {
            self.work_folds.join(self.items.len());
            self.inspected.join(self.items.len());
        }
        self.items.push(item);
        self.occurrences.push(self.next_occurrence);
        self.next_occurrence += 1;
    }

    /// The item a trim protects when a local refusal follows it. Local refusals never settle a reply.
    fn newest(&self) -> Option<usize> {
        self.items.iter().rposition(|item| !is_refusal(item))
    }

    /// What comes after the item at `index`, not counting refusals of this viewer's input. With `None` the item is the
    /// newest, and may still grow.
    fn after(&self, index: usize) -> Option<&Item> {
        self.items[index + 1..]
            .iter()
            .find(|item| !is_refusal(item))
    }

    /// Add one non-snapshot event. A snapshot inside a snapshot's transcript is refused by the codec, and is ignored
    /// here. A phase change adds no item, but can hide or show the current run's startup notices.
    fn add(&mut self, event: DirectAgentOutput) -> Option<u64> {
        self.event_number += 1;
        // In a snapshot, use the loss marker to invalidate earlier activity even after the turn ends
        // (R-MG4R6, R-6A50T).
        let lost = matches!(
            &event,
            DirectAgentOutput::Notice {
                kind: NoticeKind::OutputLost,
                ..
            } | DirectAgentOutput::TurnUncertain { .. }
        );
        if lost {
            self.last_gap = self.event_number;
            self.forget_tool_starts();
        }
        // The supervisor sends this notice with a `TurnUncertain`, which only the viewers attached at the time get. The
        // notice stays in the history, so take it for both, or a viewer that attaches once the turn is over would
        // trust an end the others don't.
        if matches!(
            &event,
            DirectAgentOutput::Notice {
                kind: NoticeKind::OutputLost,
                ..
            }
        ) && let Some(active) = &mut self.turn
        {
            active.uncertain = true;
        }
        let separator = matches!(&event, DirectAgentOutput::Notice { kind: NoticeKind::Info, text } if text == RESTART_SEPARATOR);
        // A launch turn can start reasoning before the transition to ready. Neither that transition nor a plan
        // refresh or ordinary notice says anything about the agent's current work. Classify new events here too.
        self.thinking = match &event {
            DirectAgentOutput::ThoughtDelta { .. }
            | DirectAgentOutput::AssistantTextDelta { .. }
            | DirectAgentOutput::PhaseChanged { .. }
            | DirectAgentOutput::PendingChanged { .. }
            | DirectAgentOutput::QueueUpdated { .. }
            | DirectAgentOutput::UnreadUpdated { .. }
            | DirectAgentOutput::Prompts { .. }
            | DirectAgentOutput::PromptsSaved { .. }
            | DirectAgentOutput::PromptRefused { .. }
            | DirectAgentOutput::ClearRefused { .. }
            | DirectAgentOutput::CompactRefused { .. }
            | DirectAgentOutput::QuestionResponseRefused { .. }
            | DirectAgentOutput::SessionMetaUpdated(_)
            | DirectAgentOutput::SubagentsUpdated(_)
            | DirectAgentOutput::PlanUpdated { .. } => self.thinking,
            DirectAgentOutput::Notice { .. } => self.thinking.filter(|_| !separator && !lost),
            DirectAgentOutput::TurnUncertain { .. }
            | DirectAgentOutput::Snapshot(_)
            | DirectAgentOutput::UserPrompt { .. }
            | DirectAgentOutput::ToolCallStarted { .. }
            | DirectAgentOutput::ToolCallUpdated { .. }
            | DirectAgentOutput::ToolCallFinished { .. }
            | DirectAgentOutput::PermissionRequested(_)
            | DirectAgentOutput::PermissionResolved { .. }
            | DirectAgentOutput::QuestionRequested(_)
            | DirectAgentOutput::QuestionResolved { .. }
            | DirectAgentOutput::TurnStarted { .. }
            | DirectAgentOutput::TurnFinished { .. }
            | DirectAgentOutput::OutputGap { .. }
            | DirectAgentOutput::Exited { .. } => None,
        };
        match event {
            DirectAgentOutput::Snapshot(_)
            | DirectAgentOutput::Prompts { .. }
            | DirectAgentOutput::PromptsSaved { .. } => {}
            // No row of the transcript: the activity line shows it, from the view's own copy (`view`).
            DirectAgentOutput::PendingChanged { .. } => {}
            // No row of its own: each prompt it names has one, and the view draws the wait under that.
            DirectAgentOutput::UnreadUpdated { prompts } => self.unread = prompts,
            DirectAgentOutput::PhaseChanged { phase } => {
                // The notices it hides or shows are no output that arrived: they count as a fold change, as a read
                // folding as it finishes does (see "The phase, runs and startup output" in the module docs).
                let shown = self.startup_rows();
                self.phase = Some(phase);
                // A run that failed or lost its session takes no more prompts, and what the supervisor held is dropped
                // (R-D4659) while the process lives on: as on an exit, none of it can reach the agent, so none of it
                // stays drawn as queued.
                if matches!(
                    phase,
                    DirectAgentPhase::Failed | DirectAgentPhase::SessionLost
                ) {
                    self.list_queue(Vec::new());
                    self.unread.clear();
                }
                self.fold_rows += row_delta(shown, self.startup_rows());
            }
            DirectAgentOutput::UserPrompt {
                synthetic,
                text,
                attachments,
                recordings,
                prompt_id,
            } => {
                // Only a queue update changes the held list here (R-6A50T).
                // The prompt takes away the row of an empty turn right before it. That is no output that left.
                if !self.replaying && self.newest().is_some_and(|last| self.ends_empty(last)) {
                    self.fold_rows -= 1;
                }
                self.push(Item::Prompt {
                    synthetic,
                    text,
                    attachments,
                    recordings,
                    live: !self.replaying && prompt_id.is_some(),
                    prompt_id,
                });
            }
            DirectAgentOutput::AssistantTextDelta {
                item_id,
                revision,
                replace,
                text,
                observed_at_ms,
            } => {
                return self.amend(
                    item_id,
                    revision,
                    replace,
                    text,
                    TextKind::Reply(observed_at_ms),
                );
            }
            DirectAgentOutput::ThoughtDelta {
                item_id,
                revision,
                replace,
                text,
            } => return self.amend(item_id, revision, replace, text, TextKind::Thought),

            DirectAgentOutput::ToolCallStarted {
                id,
                kind,
                title,
                locations,
                body,
                started_at_ms,
                diff_totals,
                omitted_parts,
            } => {
                // The supervisor leaves repeats undated. A supplied start belongs to a new call
                // even if it shares an ID with a legacy drawer (R-5B6V2).
                let mut start = started_at_ms.filter(|&ms| ms != 0);
                let mut repeated = false;
                if let Some(index) = self.latest_tool(&id)
                    && let Item::Tool(previous) = &mut self.items[index]
                    && previous.outcome.is_none()
                {
                    start = start.or(previous.started_at_ms.take());
                    repeated = true;
                }
                self.push(Item::Tool(ToolCall {
                    repeated,
                    refused: self.refused.contains(&id),
                    asked: false,
                    id,
                    kind,
                    title,
                    locations,
                    body,
                    diff_totals,
                    omitted_parts,
                    started_at_ms: start,
                    elapsed: None,
                    outcome: None,
                    exit_code: None,
                    reported: self.event_number,
                }));
            }
            DirectAgentOutput::ToolCallUpdated {
                id,
                title,
                locations,
                body,
                diff_totals,
                omitted_parts,
            } => {
                let reported = self.event_number;
                self.update_tool(&id, false, |call| {
                    call.reported = reported;
                    if let Some(title) = title {
                        call.title = title;
                    }
                    if let Some(locations) = locations {
                        call.locations = locations;
                    }
                    if let Some(body) = body {
                        call.body = body;
                        call.diff_totals = diff_totals;
                        call.omitted_parts = omitted_parts;
                    }
                });
            }
            DirectAgentOutput::ToolCallFinished {
                id,
                outcome,
                exit_code,
                body,
                finished_at_ms,
                diff_totals,
                omitted_parts,
            } => self.update_tool(&id, true, |call| {
                // Even an undated completion settles the span. Later reports can still amend the result.
                if call.outcome.is_none() {
                    call.elapsed = duration(call.started_at_ms.take(), finished_at_ms);
                }
                call.exit_code = exit_code;
                // A transport completion can still describe a failed command. Use that failure
                // everywhere, including the work count and the drawer's initial fold.
                call.outcome = Some(
                    if outcome == ToolOutcome::Completed && exit_code.is_some_and(|code| code != 0)
                    {
                        ToolOutcome::Failed
                    } else {
                        outcome
                    },
                );
                if let Some(body) = body {
                    call.body = body;
                    call.diff_totals = diff_totals;
                    call.omitted_parts = omitted_parts;
                }
            }),
            DirectAgentOutput::PlanUpdated { entries } => self.plan = entries,
            DirectAgentOutput::PermissionRequested(request) => {
                // A second waiting request under an ID already waiting keeps the first one's record: the bar shows
                // the first, and its answers are refused as ambiguous, so the line a resolution leaves must not name a
                // request the user never saw (`Transcript::ask_unique`).
                if !self
                    .asks
                    .iter()
                    .any(|ask| ask.request_id == request.request_id)
                {
                    self.seen_asks
                        .insert(request.request_id.clone(), resolution_record(&request));
                }
                self.asks.push(request);
            }
            DirectAgentOutput::PermissionResolved {
                request_id,
                outcome,
                resolved_at_ms,
            } => {
                // Every waiting request under the ID goes, and its record with it, so nothing of a resolved request
                // outlives its resolution but the record line below, which the item bounds trim like any other. A
                // later resolution under the same ID with no request between names the bare IDs, never this one's
                // title.
                self.asks.retain(|ask| ask.request_id != request_id);
                let request = self.seen_asks.remove(&request_id);
                let request = request.as_ref();
                let title = request.map_or_else(|| request_id.clone(), |r| r.title.clone());
                // Only the retained request says which kind of option was chosen and which call it was about. Without
                // it the call's reported outcome decides the default.
                let mut refused = None;
                let answer = match outcome {
                    PermissionOutcome::Selected { option_id } => {
                        let chosen =
                            request.and_then(|r| r.options.iter().find(|o| o.id == option_id));
                        if chosen.is_some_and(|option| {
                            matches!(
                                option.kind,
                                PermissionOptionKind::RejectOnce
                                    | PermissionOptionKind::RejectAlways
                            )
                        }) {
                            refused = request.and_then(|r| r.tool_call.clone());
                        }
                        Answer::Chose(chosen.map_or(option_id, |option| option.label.clone()))
                    }
                    PermissionOutcome::Cancelled => Answer::Withdrawn,
                };
                let waited = duration(request.and_then(|r| r.requested_at_ms), resolved_at_ms);
                if let Some(id) = &refused {
                    self.refuse(id);
                }
                self.push(Item::Permission {
                    title,
                    answer,
                    waited,
                    refused,
                });
            }
            DirectAgentOutput::TurnStarted {
                turn,
                started_at_ms,
            } => {
                self.turn = Some(ActiveTurn {
                    turn,
                    started_at_ms,
                    uncertain: false,
                });

                self.push(Item::TurnStarted { turn });
            }
            DirectAgentOutput::TurnUncertain { turn } => {
                // Continuity can be lost without a visible gap. Keep the original start for fold identity.
                if let Some(active) = &mut self.turn
                    && active.turn == turn
                {
                    active.uncertain = true;
                }
            }
            DirectAgentOutput::TurnFinished {
                turn,
                stop_reason,
                finished_at_ms,
            } => {
                let active = self.turn.take_if(|active| active.turn == turn);
                let uncertain = active.is_some_and(|active| active.uncertain);
                let start = active
                    // A newer prompt dates its own start. It says nothing about when the earlier work ended,
                    // even if a host supplied a finish time (R-MG4R6).
                    .filter(|_| !uncertain && stop_reason != StopReason::Superseded)
                    .map(|active| active.started_at_ms);
                let elapsed = duration(start, finished_at_ms);

                self.push(Item::TurnFinished {
                    turn,
                    stop_reason,
                    elapsed,
                    uncertain,
                });
                // The row that says so is no output that arrived.
                if !self.replaying && self.ends_empty(self.items.len() - 1) {
                    self.fold_rows += 1;
                }
            }
            DirectAgentOutput::SessionMetaUpdated(meta) => self.meta = meta,
            DirectAgentOutput::CompactRefused { .. } => {}
            DirectAgentOutput::SubagentsUpdated(rows) => self.subagents = rows,
            DirectAgentOutput::Notice { kind, text } => {
                if separator {
                    self.cancel_open_tools();
                }
                self.push(Item::Notice { kind, text });
                // A Restart's separator: what follows is the new run's, and so is the lifecycle. The earlier run's
                // exit and turn records stay in the model but say nothing of the process that runs now. A
                // snapshot's own turn, applied after its replay, still wins (see `rebuild`). Nor can the earlier
                // run's waiting requests be answered now, and the new run can reuse their IDs, so their records go
                // too: kept, they would name the earlier request in the line a new run's answer leaves (R-F20D9).
                // The same goes for the calls the user rejected, each of which has its rejection marked on it by now.
                // A snapshot's waiting requests are the new run's, recorded after its replay.
                if separator {
                    self.run_start = self.items.len();
                    self.exited = false;
                    self.turn = None;

                    self.asks.clear();
                    self.seen_asks.clear();
                    self.questions.clear();
                    self.refused.clear();
                }
            }
            // The user reads why their prompt or `/clear` was refused where the refusal of any other input shows. As an
            // item it is the same thing: the view settles the prompt it names, and gives the command back.
            DirectAgentOutput::PromptRefused { text, .. }
            | DirectAgentOutput::ClearRefused { text } => self.push(Item::Notice {
                kind: NoticeKind::InputRefused,
                text,
            }),
            DirectAgentOutput::OutputGap { omitted } => {
                if let Some(turn) = &mut self.turn {
                    turn.uncertain = true;
                }
                self.forget_tool_starts();
                self.last_gap = self.event_number;
                self.push(Item::Gap { omitted });
            }
            DirectAgentOutput::Exited { code, signal } => {
                self.exited = true;
                self.turn = None;
                // Nothing the supervisor still held can reach the agent now, and the agent reads nothing more.
                self.list_queue(Vec::new());
                self.unread.clear();
                self.push(Item::Exited { code, signal });
            }
            // The supervisor's queue, whole. It adds no item, so it changes no row count: the view draws the
            // waiting prompts below the conversation, from `accepted` and `held`. `retracted` names a prompt a viewer
            // took back, which only the view that asked would act on.
            DirectAgentOutput::QueueUpdated { prompts, .. } => self.list_queue(prompts),
            DirectAgentOutput::QuestionRequested(request) => self.questions.push(request),
            DirectAgentOutput::QuestionResolved {
                request_id,
                message,
                outcome,
                tool_call,
                resolved_at_ms,
            } => {
                self.questions
                    .retain(|question| question.request_id != request_id);
                if let Some(id) = tool_call {
                    self.asked(&id);
                }
                let bytes = message.len() + outcome_bytes(&outcome);
                self.push(Item::Question {
                    key: FoldKey::Question {
                        request_id,
                        resolved_at_ms,
                    },
                    message,
                    outcome,
                    resolved_at_ms,
                    bytes,
                });
            }
            // It is about an attempt, not the conversation: the view that made it shows the reason at the form.
            DirectAgentOutput::QuestionResponseRefused { .. } => {}
        }
        None
    }

    /// A form asked through call `id` was settled, so the call may have nothing left to show ([`ToolCall::absorbed`]).
    /// It usually ends only after this, since the answer is what it waits for.
    fn asked(&mut self, id: &str) {
        let Some(index) = self.latest_tool(id).filter(|&at| at >= self.run_start) else {
            return;
        };
        let stretch = self.work_stretch(index);
        let before = (!self.replaying).then(|| self.projected_len(stretch.clone()));
        let Item::Tool(call) = &mut self.items[index] else {
            return;
        };
        call.asked = true;
        if call.absorbed()
            && let Some(before) = before
        {
            self.inherit_groups(stretch.clone());
            self.fold_rows += row_delta(before, self.projected_len(stretch));
        }
    }

    /// A call could have ended in the missing output. A later update can establish activity again
    /// but it can't tell us how long the call ran. Already measured durations survive the gap.
    fn forget_tool_starts(&mut self) {
        for item in &mut self.items {
            if let Item::Tool(call) = item {
                call.started_at_ms = None;
            }
        }
    }

    /// A repeated start moves subsequent reports to the newest drawer. A cut can leave no drawer at all.
    fn latest_tool(&self, id: &str) -> Option<usize> {
        self.items
            .iter()
            .rposition(|item| matches!(item, Item::Tool(call) if call.id == id))
    }

    /// Change the tool call with `id` (its latest drawer, when the agent reported the call's start again) through
    /// `change`, keeping the model's byte count in step with what the call now holds.
    ///
    /// Among a call's own reports only a finish can change a drawer's default or join two exploration groups. The
    /// user's refusal can change its default too ([`Transcript::refuse`]). Ordinary updates that add visible
    /// rows to the body count as new output.
    fn update_tool(&mut self, id: &str, finishes: bool, change: impl FnOnce(&mut ToolCall)) {
        let Some(index) = self.latest_tool(id) else {
            return;
        };
        self.update_tool_at(index, finishes, change);
    }

    /// Close every tool call of the ending run that never finished, as cancelled, ahead of a Restart's separator.
    ///
    /// The process that ran them is gone, so none of them can still be running; left open, they would draw as running
    /// above the separator for as long as the transcript keeps them. A supervisor that carries a Restart's transcript
    /// already closes them before the separator, but a checkpoint written by an earlier build still holds them open
    /// (R-AE47K), so the view closes them too. Only the current run's rows are scanned: an earlier run's were closed at
    /// its own separator.
    fn cancel_open_tools(&mut self) {
        for index in self.run_start.min(self.items.len())..self.items.len() {
            if matches!(&self.items[index], Item::Tool(call) if call.outcome.is_none()) {
                self.update_tool_at(index, true, |call| {
                    call.outcome = Some(ToolOutcome::Cancelled)
                });
            }
        }
    }

    /// [`Transcript::update_tool`] for the tool call at `index`, which must be an [`Item::Tool`].
    fn update_tool_at(&mut self, index: usize, finishes: bool, change: impl FnOnce(&mut ToolCall)) {
        let absorbed = |item: &Item| matches!(item, Item::Tool(call) if call.absorbed());
        let asked = matches!(&self.items[index], Item::Tool(call) if call.asked);
        let was_absorbed = absorbed(&self.items[index]);
        let item = &self.items[index];
        let before = item_bytes(item);
        let was_open = self.open(item);
        let was_member = self.member(index).is_some();
        let measure = (finishes && !self.replaying).then(|| {
            // An out-of-order finish can bridge two groups. Include both even if the user folded the call already. A
            // call that asked a form can leave the work around it, whose heading goes with its last member.
            let run = if asked {
                self.work_stretch(index)
            } else {
                self.affected_run(index)
            };
            let rows = self.projected_len(run.clone());
            (run, rows)
        });
        if let Item::Tool(call) = &mut self.items[index] {
            change(call);
        }
        let item = &self.items[index];
        self.bytes = self.bytes + item_bytes(item) - before;
        if let Some((run, rows)) = measure
            && (absorbed(item) != was_absorbed
                || self.open(item) != was_open
                || was_member != self.member(index).is_some())
        {
            self.inherit_groups(run.clone());
            self.fold_rows += row_delta(rows, self.projected_len(run));
        }
    }

    /// The user answered call `id`'s permission request with a reject option, so its drawer starts open from now on
    /// (R-F20D9). ACP doesn't say which outcome a refused call ends with, so one reported as completed must not pass
    /// for one that ran. Nothing takes a refusal back, not even a later request for the same call that is allowed: an
    /// open drawer is the safe side.
    ///
    /// Mark every drawer the call has in this run, and remember the ID for one that hasn't started yet. An earlier run's
    /// call under the same ID was another call.
    ///
    /// The answer can arrive after the call completed, while its drawer is folded. The rows that brings back are a fold
    /// change, not new output (R-Q76YA). A replay measures nothing, as with a finish ([`Transcript::rebuild`]).
    fn refuse(&mut self, id: &str) {
        let runs = if self.replaying {
            Vec::new()
        } else {
            self.drawer_runs(&FoldKey::Tool(id.to_owned()))
        };
        self.refold(runs, |this| {
            let run_start = this.run_start.min(this.items.len());
            for item in &mut this.items[run_start..] {
                if let Item::Tool(call) = item
                    && call.id == id
                {
                    call.refused = true;
                }
            }
            this.refused.insert(id.to_owned());
        });
    }

    // ---- What the view reads ----------------------------------------------------------------------------------------

    /// The transcript's items, in order.
    pub(crate) fn items(&self) -> &[Item] {
        &self.items
    }

    /// The turn in progress, if any.
    pub(crate) fn turn(&self) -> Option<ActiveTurn> {
        self.turn
    }

    /// Every fold and every event except a live metadata replacement bumps this number. Equal numbers mean equal
    /// rows, which lets the view keep its laid-out rows between frames.
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// Items created from here on cannot own a row in the current layout.
    /// Replacement gets a fresh number even when the text is unchanged.
    pub(super) fn next_occurrence(&self) -> u64 {
        self.next_occurrence
    }

    /// How many rows the model's own trims have dropped since it was made (from its front, or from just after the
    /// startup notices a trim keeps), rebuilds included. The rows a view has seen appended are its rows plus this count,
    /// less the size-limit notice, which a trim can add but never drops. A snapshot's own cut is not counted.
    pub(crate) fn trimmed_rows(&self) -> usize {
        self.trimmed_rows
    }

    /// The net rows that fold changes have added to [`Transcript::rows`] since the model was made, rebuilds included: a
    /// drawer or work the user opened, folded or expanded, a group that formed or split, a finish or a refusal that
    /// changed a default, notices a phase change hid or showed again, and the row of an empty turn's end as it came or
    /// went ([`Transcript::ends_empty`]). Negative when more rows were folded away than opened. The view takes it out of
    /// the rows it counts as appended, so opening a drawer reads as nothing new and two reads joining as the second
    /// finishes, or startup output hiding once the agent is ready, hide nothing that arrives after.
    pub(crate) fn fold_rows(&self) -> isize {
        self.fold_rows
    }

    /// Whether [`Transcript::rows`] starts with the size-limit notice because the snapshot was cut or the
    /// model trimmed itself.
    pub(crate) fn earlier_omitted(&self) -> bool {
        self.earlier_omitted
    }

    /// The prompts the supervisor holds for the agent, oldest first, as its latest snapshot or queue update listed them.
    /// All of these can still be taken back. Steers the agent accepted are in [`Self::accepted`] instead.
    pub(crate) fn held(&self) -> &[QueuedPrompt] {
        &self.held
    }

    /// The steers the agent accepted and hasn't added to the conversation yet, oldest first.
    pub(crate) fn accepted(&self) -> &[QueuedPrompt] {
        &self.accepted
    }

    /// Everything the host lists, accepted steers first since they reach the conversation first. For what needs every
    /// prompt without a row: the limits the host applies to both, Up, and the copies kept for a host that goes away.
    pub(crate) fn listed(&self) -> impl Iterator<Item = &QueuedPrompt> + Clone {
        self.accepted.iter().chain(&self.held)
    }

    /// Whether the open turn's prompt still waits for an agent that would say it read it. The host lists such a prompt
    /// only for the turn it opened.
    pub(super) fn awaits_pickup(&self) -> bool {
        self.turn.is_some() && self.unread.iter().any(|prompt| prompt.reports_reads)
    }

    /// The occurrence of each unread prompt's item, which its rows carry as their source. A prompt the trims dropped has
    /// no row to say anything under.
    pub(super) fn unread_occurrences(&self) -> HashMap<u64, &UnreadPrompt> {
        if self.unread.is_empty() {
            return HashMap::new();
        }
        let mut found = HashMap::new();
        // From the end: nearly always the newest prompts, and a long conversation has thousands of items.
        for (item, occurrence) in self.items.iter().zip(&self.occurrences).rev() {
            if let Item::Prompt {
                prompt_id: Some(id),
                ..
            } = item
                && let Some(unread) = self.unread.iter().find(|unread| unread.prompt_id == *id)
            {
                found.insert(*occurrence, unread);
                if found.len() == self.unread.len() {
                    break;
                }
            }
        }
        found
    }

    /// Take the host's whole listing and keep what can be taken back apart from what the agent accepted.
    fn list_queue(&mut self, prompts: Vec<QueuedPrompt>) {
        (self.accepted, self.held) = prompts.into_iter().partition(QueuedPrompt::accepted);
    }

    /// A stop between drawing a live echo and drawing TurnStarted still needs the prompt ID (R-6A50T).
    pub(super) fn starting(&self) -> Option<&str> {
        // A steering agent echoes inside its turn. Waiting for a second start would
        // leave the prompt id as a stop target after that turn finished.
        if self.turn().is_some()
            && self.meta().mid_turn_behavior == farhelm_proto::direct_agent::MidTurnBehavior::Steer
        {
            return None;
        }
        let Item::Prompt {
            live: true,
            prompt_id,
            ..
        } = &self.items[self.newest()?]
        else {
            return None;
        };
        prompt_id.as_deref()
    }

    /// Every prompt whose turn hasn't started on screen, newest first. Prompts that waited together are echoed one after
    /// another ahead of their one TurnStarted (R-6A50T), and a stop may have named any of them.
    pub(super) fn starting_all(&self) -> impl Iterator<Item = &str> {
        let any = self.starting().is_some();
        self.items
            .iter()
            .rev()
            .filter(|item| !is_refusal(item))
            .map_while(move |item| match item {
                Item::Prompt {
                    live: true,
                    prompt_id,
                    ..
                } if any => prompt_id.as_deref(),
                _ => None,
            })
    }

    /// A local copy of this ID would duplicate an entry in Up. Absence says nothing about delivery.
    pub(crate) fn has_prompt(&self, id: &str) -> bool {
        self.listed().any(|p| p.prompt_id == id)
            || self.undelivered.iter().any(|p| p.prompt_id == id)
            || self.items.iter().any(
                |item| matches!(item, Item::Prompt { prompt_id: Some(sent), .. } if sent == id),
            )
    }

    /// The most recent known action for the running turn. A prompt can start a new turn while earlier commands
    /// continue (R-7SXR6), so look back to the start of the run. Only the newest drawer for each ID receives
    /// updates and finishes. Counting older copies would bring a finished call back to life (R-5B6V2).
    pub(super) fn operation(&self) -> Operation<'_> {
        if self.ask().is_some() {
            return Operation::Waiting;
        }
        let mut seen = HashSet::new();
        let mut count = 0;
        let latest = self.items[self.run_start..]
            .iter()
            .rev()
            .filter_map(|item| {
                let Item::Tool(call) = item else { return None };
                if seen.insert(&call.id) && call.outcome.is_none() && call.reported > self.last_gap
                {
                    count += 1;
                    Some(call)
                } else {
                    None
                }
            })
            .max_by_key(|call| call.reported);
        match latest {
            Some(call) => Operation::Tool {
                call,
                more: count - 1,
            },
            None if self.thinking.is_some() => Operation::Thinking,
            None => Operation::Working,
        }
    }

    /// The plan's progress as `(completed, total)`, or `None` without a plan: the activity line's `plan n/m`.
    pub(crate) fn plan_progress(&self) -> Option<(usize, usize)> {
        (!self.plan.is_empty()).then(|| {
            let done = self
                .plan
                .iter()
                .filter(|entry| entry.status == PlanStatus::Completed)
                .count();
            (done, self.plan.len())
        })
    }

    /// The oldest permission request still waiting: the one the ask bar shows, with its whole action, whatever the
    /// trims have since dropped from the items (the call's drawer included). `None` once the supervisor resolved it.
    pub(crate) fn ask(&self) -> Option<&PermissionRequest> {
        self.asks.first()
    }

    /// The first request owns the bar, but any request from the main agent can hold its prompts.
    pub(super) fn root_permission_waits(&self) -> bool {
        self.asks.iter().any(|request| !request.child)
    }

    /// Whether the request the ask bar shows is the only one waiting under its ID. The supervisor answers the first
    /// waiting request with the ID an answer names, which need not be the one shown, so an answer to an ID two waiting
    /// requests share is ambiguous and the view sends none (R-N40W8). `true` with nothing waiting.
    pub(crate) fn ask_unique(&self) -> bool {
        self.ask().is_none_or(|shown| {
            self.asks
                .iter()
                .filter(|ask| ask.request_id == shown.request_id)
                .count()
                == 1
        })
    }

    /// Apply one batch from R-6A50T to this attachment's history. Evict
    /// from the front by the same encoded size as the host. In particular an escaped
    /// byte can cost more than one byte and files count even when the text didn't fit.
    /// A duplicate would make placement and the viewer's local fallback ambiguous.
    pub(super) fn remember(&mut self, additions: Vec<Undelivered>) -> bool {
        let mut ids = HashSet::new();
        if self
            .undelivered
            .iter()
            .chain(&additions)
            .any(|item| !ids.insert(item.prompt_id.as_str()))
        {
            return false;
        }
        self.undelivered.extend(additions);
        let mut start = self
            .undelivered
            .len()
            .saturating_sub(DIRECT_AGENT_MAX_UNDELIVERED);
        let mut bytes = undelivered_bytes(&self.undelivered[start..]);
        while bytes > DIRECT_AGENT_MAX_UNDELIVERED_BYTES {
            // One entry always fits (the wire checked). Removing the first of
            // several drops its JSON object and a comma, leaving both brackets.
            bytes -= undelivered_bytes(&self.undelivered[start..=start]) - 1;
            start += 1;
        }
        self.undelivered.drain(..start);
        true
    }

    /// Keep the host's list verbatim. Local supplements would change its byte budget.
    pub(super) fn undelivered(&self) -> &[Undelivered] {
        &self.undelivered
    }

    /// Recall order in a fresh view, with no local copy available.
    #[cfg(test)]
    pub(crate) fn prompts(&self) -> impl Iterator<Item = &str> {
        self.recall_prompts().filter_map(|prompt| prompt.text)
    }

    /// Merge the list into the surviving conversation at recall time. A reattach
    /// or trim can remove any anchor. Replayed rows have no ID, so all of them
    /// together provide a single anchor, the last such row.
    pub(super) fn recall_prompts(&self) -> impl Iterator<Item = RecallPrompt<'_>> {
        let mut rows = Vec::new();
        let mut after = HashMap::new();
        let mut last_without_id = 0;
        for item in &self.items {
            if let Item::Prompt {
                synthetic,
                text,
                prompt_id,
                attachments,
                recordings,
                ..
            } = item
            {
                rows.push(RecallPrompt {
                    synthetic: *synthetic,
                    id: prompt_id.as_deref(),
                    text: Some(text),
                    attachments,
                    recordings,
                    missing_files: 0,
                });
                if let Some(id) = prompt_id {
                    after.insert(id.as_str(), rows.len());
                } else {
                    last_without_id = rows.len();
                }
            }
        }
        // Group by slot before inserting so messages sharing an anchor keep
        // their order. An echoed message already has a place of its own.
        let mut slots: HashMap<usize, Vec<RecallPrompt<'_>>> = HashMap::new();
        for item in &self.undelivered {
            if after.contains_key(item.prompt_id.as_str()) {
                continue;
            }
            let slot = match &item.after {
                After::First => 0,
                After::LastWithoutId => last_without_id,
                After::Prompt(id) => after.get(id.as_str()).copied().unwrap_or(0),
            };
            slots.entry(slot).or_default().push(item.into());
        }
        let mut history = slots.remove(&0).unwrap_or_default();
        for (index, prompt) in rows.into_iter().enumerate() {
            history.push(prompt);
            if let Some(group) = slots.remove(&(index + 1)) {
                history.extend(group);
            }
        }
        history.into_iter()
    }

    /// The session's advertised modes, configuration options and commands: the prompt strip's settings.
    pub(crate) fn meta(&self) -> &SessionMeta {
        &self.meta
    }

    /// Whether the agent process ended.
    pub(crate) fn exited(&self) -> bool {
        self.exited
    }

    /// Where the agent's protocol session stands, as the last snapshot or live change said; `None` before the first
    /// snapshot.
    pub(crate) fn phase(&self) -> Option<DirectAgentPhase> {
        self.phase
    }

    /// The forms still waiting, in the order the agent asked them. A form leaves when the supervisor says it was
    /// settled, and nothing in the history ever puts one back.
    pub(super) fn questions(&self) -> &[QuestionRequest] {
        &self.questions
    }

    /// Count only requests that need an answer. An optional question keeps its Answer button
    /// but shouldn't put a waiting count on a working agent.
    pub(super) fn waiting(&self) -> usize {
        self.asks.len() + self.questions.iter().filter(|q| q.blocking).count()
    }

    // ---- Startup output ---------------------------------------------------------------------------------------------

    /// Whether the item at `index` is drawn: everything is, but a checkout-preparation notice of an earlier run, or of
    /// the current run once its startup output is hidden (see "The phase, runs and startup output" in the module docs),
    /// and a call whose form says all there is to say ([`ToolCall::absorbed`]).
    fn shown(&self, index: usize, item: &Item) -> bool {
        if matches!(item, Item::Tool(call) if call.absorbed()) {
            return false;
        }
        !is_checkout_prep(item) || (index >= self.run_start && !self.startup_hidden())
    }

    /// Whether the current run's startup output is hidden: once the agent is ready, or its session was lost after it
    /// was. A start under way or failed keeps it, since it is what says how the start is going or why it failed.
    fn startup_hidden(&self) -> bool {
        match self.phase {
            Some(DirectAgentPhase::Ready | DirectAgentPhase::SessionLost) => true,
            Some(DirectAgentPhase::Starting | DirectAgentPhase::Failed) | None => false,
        }
    }

    /// The rows the current run's checkout-preparation notices make as the phase now has them shown: the rows a phase
    /// change can hide or bring back.
    fn startup_rows(&self) -> usize {
        if self.startup_hidden() {
            return 0;
        }
        (self.run_start.min(self.items.len())..self.items.len())
            .filter(|&index| is_checkout_prep(&self.items[index]))
            .map(|index| self.row_count(index, false))
            .sum()
    }

    /// Hand the view the last layout's surviving positions and remember this draw. A snapshot resets the record.
    pub(super) fn mark_drawn(&mut self, layout: SinceDraw) -> SinceDraw {
        std::mem::replace(&mut self.since_draw, layout)
    }

    // ---- Work groups -----------------------------------------------------------------------------------------------

    /// Whether the user is reading work they opened. Following new output would then take away what they opened it for
    /// (R-Q76YA). It lasts until they close that work, open other work instead, or ask for the newest rows
    /// ([`Transcript::stop_inspecting`]), and no longer than its last item is retained.
    pub(super) fn inspecting(&self) -> bool {
        !self.inspected.0.is_empty()
    }

    /// The user went back to the newest rows. The work they opened stays open.
    pub(super) fn stop_inspecting(&mut self) {
        self.inspected = SlotFolds::default();
    }

    /// Divide `range` at the edges of the work groups. A piece of a group says whether that group is open, and one
    /// outside any says `None`. `range` can start or end inside a group, whose piece then stands for all of it, since
    /// every member carries the same choice. These are the groups [`Transcript::work`] finds, without their headings.
    fn pieces(
        &self,
        mut range: Range<usize>,
    ) -> impl Iterator<Item = (Range<usize>, Option<bool>)> + '_ {
        let work = |index: usize| is_work_at(&self.items, index);
        std::iter::from_fn(move || {
            if range.is_empty() {
                return None;
            }
            let (piece, open) = if work(range.start) {
                let (group, choice) = self.work_folds.stretch(range.start, range.end, work);
                (group, Some(choice == Some(true)))
            } else {
                let next = range.clone().find(|&index| work(index));
                (range.start..next.unwrap_or(range.end), None)
            };
            range.start = piece.end;
            Some((piece, open))
        })
    }

    /// The item at `index` with all the work on either side of it: what its joining or leaving that work can regroup.
    fn work_stretch(&self, index: usize) -> Range<usize> {
        let mut stretch = index..index + 1;
        while stretch.start > 0 && is_work_at(&self.items, stretch.start - 1) {
            stretch.start -= 1;
        }
        while is_work_at(&self.items, stretch.end) {
            stretch.end += 1;
        }
        stretch
    }

    /// The work group with the item of occurrence `first`, and the whole stretch of work around it, which another
    /// choice can divide. A click whose heading's first member left is discarded, as for an exploration group
    /// ([`Transcript::group`]).
    fn work_group(&self, first: u64) -> Option<(Range<usize>, Range<usize>)> {
        let index = self.occurrences.iter().position(|&token| token == first)?;
        let stretch = self.work_stretch(index);
        let (group, _) = self
            .pieces(stretch.clone())
            .find(|(piece, open)| open.is_some() && piece.contains(&index))?;
        Some((group, stretch))
    }

    /// The fold of the work that the newest call `id` is part of, for a test to click on.
    #[cfg(test)]
    pub(super) fn work_of(&self, id: &str) -> Option<FoldKey> {
        let at = self.latest_tool(id)?;
        let mut groups = self.work().groups.into_iter();
        let group = groups.find(|group| group.items.contains(&at))?;
        Some(FoldKey::WorkGroup(self.occurrences[group.items.start]))
    }

    // ---- Exploration groups ----------------------------------------------------------------------------------------

    /// Membership depends on adjacency in the flat transcript. A manually opened drawer always stands alone,
    /// even between two groups the user opened. So does a call the user refused, whose drawer starts open.
    fn member(&self, index: usize) -> Option<&ToolCall> {
        let Item::Tool(call) = self.items.get(index)? else {
            return None;
        };
        (matches!(call.kind, ToolKind::Read | ToolKind::Search)
            && call.outcome == Some(ToolOutcome::Completed)
            && !call.refused
            && !call.absorbed()
            && self.tool_folds.get(&call.id) != Some(&true))
        .then_some(call)
    }

    /// A call joining or leaving can regroup the exploration on either side. Include even stretches currently
    /// separated by conflicting choices, since a click can make them agree.
    fn affected_run(&self, index: usize) -> Range<usize> {
        let mut start = index;
        while start > 0 && self.member(start - 1).is_some() {
            start -= 1;
        }
        let mut end = index + 1;
        while self.member(end).is_some() {
            end += 1;
        }
        start..end
    }

    /// The exploration group starting here with its choice. A singleton contributes just its ordinary drawer, retaining
    /// any choice for future growth. `limit` is where the work group around it ends, if one does.
    fn stretch(&self, start: usize, limit: usize) -> (Range<usize>, Option<bool>) {
        self.groups
            .stretch(start, limit, |index| self.member(index).is_some())
    }

    /// [`SlotFolds::inherit`] for exploration groups. None reaches from one work group into the next.
    fn inherit_groups(&mut self, range: Range<usize>) {
        if self.groups.0.is_empty() {
            return;
        }
        // Membership is read off the items and never off the choices, so they can be set aside while they change.
        let mut groups = std::mem::take(&mut self.groups);
        for (piece, _) in self.pieces(range) {
            groups.inherit(piece, |index| self.member(index).is_some());
        }
        self.groups = groups;
    }

    /// The member may have moved since the click. If it left, even a unique remaining match by
    /// stream ID could be a different occurrence, so discard the click.
    fn group(&self, first: u64) -> Option<Range<usize>> {
        let index = self.occurrences.iter().position(|&token| token == first)?;
        let (mut remaining, _) = self
            .pieces(self.affected_run(index))
            .find(|(piece, _)| piece.contains(&index))?;
        while !remaining.is_empty() {
            let (run, _) = self.stretch(remaining.start, remaining.end);
            if run.contains(&index) {
                return (run.len() > 1).then_some(run);
            }
            remaining.start = run.end;
        }
        None
    }

    // ---- Folding ----------------------------------------------------------------------------------------------------

    /// Whether the drawer for `item` is open now: the user's choice if they made one, otherwise the design's default.
    /// `None` for an item that is not a drawer.
    pub(crate) fn open(&self, item: &Item) -> Option<bool> {
        match item {
            Item::Tool(call) => Some(
                self.tool_folds
                    .get(&call.id)
                    .copied()
                    .unwrap_or_else(|| default_open(call)),
            ),
            Item::Thought { key, .. } | Item::Question { key, .. } => {
                Some(self.folds.get(key).copied().unwrap_or(false))
            }
            _ => None,
        }
    }

    /// Tell the view to stop following when a click opens work, even inside an already open group.
    /// A shared tool ID can open several drawers, but only the one clicked identifies the group being read.
    pub(super) fn toggle_drawer(&mut self, drawer: &DrawerHead) -> bool {
        let before = self.generation;
        self.toggle(&drawer.key, drawer.open);
        if drawer.open || self.generation == before {
            return false;
        }
        match drawer.key {
            FoldKey::WorkGroup(_) => true, // The toggle itself rematches groups that joined.
            FoldKey::Group(_) | FoldKey::Tool(_) | FoldKey::Thought(_) | FoldKey::Full(_) => {
                let Some((group, _)) = self.work_group(drawer.occurrence) else {
                    return false;
                };
                self.stop_inspecting();
                self.inspected.set(group, true);
                true
            }
            FoldKey::Recording(_) | FoldKey::Question { .. } | FoldKey::Line(_) => false,
        }
    }

    /// The user clicked the head of a drawer `key` that was drawn open (`drawn_open`) or folded: it goes to the other
    /// state and keeps it (R-P2FZ3), and every other drawer sharing the key (the same call, its start reported again)
    /// takes the same state. The rows that adds or takes away, over all of them, count as a fold change
    /// ([`Transcript::fold_rows`]). A key no item holds any more (its drawer trimmed away) changes nothing.
    ///
    /// The clicked drawer's own drawn state decides, not any other drawer's under the key: with no choice made yet,
    /// drawers sharing a key can differ: only a call's latest drawer is updated, so a call whose start was reported
    /// again and that then failed is open below its earlier drawer, which is folded as running. Under R-5B6V2's
    /// exception for calls a supervisor from before checkpoint format 3 wrote, a failed call can also sit open above a
    /// later one under the same `id`. Flipping another drawer's state would leave the clicked drawer as it was while
    /// opening or folding the other.
    ///
    /// Use [`Self::toggle_drawer`] for clicks on work so the clicked occurrence can hold the reading position.
    /// Reply lines share a key when their source text is identical (R-Z6HX9). They open together
    /// without adding rows, even when the revealed text wraps.
    pub(crate) fn toggle(&mut self, key: &FoldKey, drawn_open: bool) {
        if matches!(key, FoldKey::Line(_)) {
            // Wrapping can change the height but never the row count or the grouping.
            if drawn_open {
                self.folds.remove(key);
            } else {
                self.folds.insert(key.clone(), true);
            }
        } else if let FoldKey::Group(first) = key {
            let Some(group) = self.group(*first) else {
                return;
            };
            let run = self.affected_run(group.start);
            let before = self.projected_len(run.clone());
            // Group disclosure never changes the folds of the individual drawers.
            self.groups.set(group, !drawn_open);
            self.fold_rows += row_delta(before, self.projected_len(run));
        } else if let FoldKey::WorkGroup(first) = key {
            let Some((group, stretch)) = self.work_group(*first) else {
                return;
            };
            let before = self.projected_len(stretch.clone());
            if !drawn_open || self.inspected.touches(&group) {
                self.stop_inspecting();
            }
            self.work_folds.set(group, !drawn_open);
            // All of what the click made one group is being read, also a neighbor that was open already.
            if !drawn_open && let Some((opened, _)) = self.work_group(*first) {
                self.inspected.set(opened, true);
            }
            // A neighbor that had the opposite choice is now part of the same group, and so are the explorations on
            // either side of what divided them.
            self.inherit_groups(stretch.clone());
            self.fold_rows += row_delta(before, self.projected_len(stretch));
        } else {
            let owner = match key {
                FoldKey::Full(inner) => inner.as_ref(),
                _ => key,
            };
            let runs = self.drawer_runs(owner);
            if runs.is_empty() {
                return;
            }
            self.refold(runs, |this| {
                if let FoldKey::Tool(id) = key {
                    this.tool_folds.insert(id.clone(), !drawn_open);
                } else {
                    this.folds.insert(key.clone(), !drawn_open);
                }
            });
        }
        self.generation += 1;
    }

    /// The stretches of items a change to the drawers under `owner` can lay out anew. A repeated start can give one
    /// call separated drawers, so overlapping or adjacent stretches are merged to be measured only once. They include
    /// the neighbors a drawer can group with once it folds.
    fn drawer_runs(&self, owner: &FoldKey) -> Vec<Range<usize>> {
        let mut runs: Vec<Range<usize>> = Vec::new();
        for (index, item) in self.items.iter().enumerate() {
            let matches = match (item, owner) {
                (Item::Tool(call), FoldKey::Tool(id)) => &call.id == id,
                (
                    Item::Prompt {
                        attachments,
                        recordings,
                        ..
                    },
                    FoldKey::Recording(path),
                ) => recordings
                    .iter()
                    .any(|entry| attachments.get(entry.attachment) == Some(path)),
                (Item::Thought { key, .. } | Item::Question { key, .. }, _) => key == owner,
                _ => false,
            };
            if !matches {
                continue;
            }
            let run = self.affected_run(index);
            if let Some(last) = runs.last_mut()
                && last.end >= run.start
            {
                last.end = last.end.max(run.end);
            } else {
                runs.push(run);
            }
        }
        runs
    }

    /// Make `change`, which decides whether the drawers in `runs` ([`Transcript::drawer_runs`]) are open, and count the
    /// rows it adds or takes away as a fold change ([`Transcript::fold_rows`]).
    fn refold(&mut self, runs: Vec<Range<usize>>, change: impl FnOnce(&mut Self)) {
        let before: usize = runs.iter().map(|run| self.projected_len(run.clone())).sum();
        change(self);
        let mut after = 0;
        for run in runs {
            self.inherit_groups(run.clone());
            after += self.projected_len(run);
        }
        self.fold_rows += row_delta(before, after);
    }

    // ---- Rows -------------------------------------------------------------------------------------------------------

    /// The transcript laid out as rows (see "Rows" in the module docs), oldest first.
    #[cfg(test)]
    pub(crate) fn rows(&self) -> Vec<Row> {
        self.layout().rows
    }

    /// How many of the rows count as output (R-Q76YA). That is all but a delimiter that is still arriving, whose row goes
    /// away once it completes a table.
    pub(super) fn counted_rows(&self) -> usize {
        let layout = self.layout();
        layout.rows.len() - usize::from(layout.pending)
    }

    /// Build the rows and their positions together. Hidden notices remain boundaries even when they draw nothing.
    pub(super) fn layout(&self) -> Layout {
        tally::count(Stage::ItemsRead, self.items.len());
        let mut laid = Laid::default();
        laid.positions.reserve(self.items.len());
        if self.earlier_omitted {
            laid.rows.push(Row::app(
                Mark::None,
                Tone::Dim,
                "Earlier messages were omitted to stay within the transcript size limit",
            ));
        }
        let work = self.work();
        laid.empty_ends = work.empty_ends;
        let mut at = 0;
        for group in work.groups {
            self.lay_out(at..group.items.start, None, &mut laid);
            at = group.items.end;
            let open = group.open == Some(true);
            let occurrence = self.occurrences[group.items.start];
            let heading = laid.rows.len();
            let text = RowText::Work(group.summary);
            laid.rows
                .push(Row::with(Mark::Fold { open }, Tone::Dim, text).drawer(
                    FoldKey::WorkGroup(occurrence),
                    open,
                    occurrence,
                ));
            if open {
                self.lay_out(group.items, Some(heading), &mut laid);
                for row in &mut laid.rows[heading + 1..] {
                    row.nested = true;
                }
            } else {
                let hidden = ItemRows::hidden(heading);
                laid.positions
                    .extend(std::iter::repeat_n(hidden, group.items.len()));
            }
        }
        self.lay_out(at..self.items.len(), None, &mut laid);
        Layout {
            rows: laid.rows,
            positions: SinceDraw(Rc::new(laid.positions)),
            tables: laid.tables.found,
            pending: laid.tables.pending,
        }
    }

    /// Lay out the items of `range` with the exploration groups among them: an open work group's members, under its
    /// heading `outer_heading`, or a stretch outside any.
    fn lay_out(&self, range: Range<usize>, outer_heading: Option<usize>, laid: &mut Laid) {
        let Laid {
            rows,
            positions,
            tables,
            empty_ends,
        } = laid;
        let mut at = range.start;
        while at < range.end {
            let (run, choice) = self.stretch(at, range.end);
            at = run.end;
            let open = choice.unwrap_or(false);
            let heading = if run.len() > 1 {
                let reads = self.items[run.clone()]
                    .iter()
                    .filter(|item| matches!(item, Item::Tool(call) if call.kind == ToolKind::Read))
                    .count();
                let searches = run.len() - reads;
                let rs = if reads == 1 { "read" } else { "reads" };
                let ss = if searches == 1 { "search" } else { "searches" };
                let label = match (reads, searches) {
                    (0, _) => format!("{searches} searches"),
                    (_, 0) => format!("{reads} reads"),
                    _ => format!("{reads} {rs}, {searches} {ss}"),
                };
                let occurrence = self.occurrences[run.start];
                rows.push(Row::app(Mark::Fold { open }, Tone::Tool, label).drawer(
                    FoldKey::Group(occurrence),
                    open,
                    occurrence,
                ));
                Some(rows.len() - 1)
            } else {
                None
            };
            for index in run {
                let start = rows.len();
                let item = &self.items[index];
                let mut attachments: Vec<Range<usize>> = Vec::new();
                let mut toggle = None;
                let mut earlier = 0;
                if (heading.is_none() || open) && self.shown(index, item) {
                    let open = self.open(item).unwrap_or(false);
                    self.laid_out(index, open, rows, tables);
                    if let Item::TurnFinished { elapsed, .. } = item
                        && empty_ends.binary_search(&index).is_ok()
                    {
                        rows.push(Row::app(Mark::None, Tone::Dim, empty_end(*elapsed)));
                    }
                    // Keep a line attached to its item when earlier groups open or leave the transcript.
                    // In a prompt with recordings each attachment contributes a contiguous run in chip
                    // order, at least its header or path. The first line always has offset zero in that run.
                    for (line, row) in rows[start..].iter_mut().enumerate() {
                        if let Some(head) = &row.drawer
                            && matches!(head.key, FoldKey::Full(_))
                        {
                            toggle = Some(start + line);
                            earlier = head.tail.unwrap_or(0);
                        }
                        if let Some(slot) = row.attachment {
                            let at = start + line;
                            if slot == attachments.len() {
                                attachments.push(at..at);
                            }
                            let span = &mut attachments[slot];
                            row.source = Some((self.occurrences[index], span.len()));
                            span.end += 1;
                        } else {
                            // Keep each body line's identity as a moving preview reveals
                            // different lines. The control has its own ID in the view.
                            let offset = if toggle == Some(start + 1) && line > 1 {
                                line - 1 + earlier
                            } else {
                                line
                            };
                            row.source = Some((self.occurrences[index], offset));
                        }
                    }
                }
                positions.push(ItemRows {
                    outer_heading,
                    heading,
                    rows: start..attachments.first().map_or(rows.len(), |span| span.start),
                    attachments,
                    toggle,
                    earlier,
                });
            }
        }
    }

    /// How many rows of output the whole layout has, which leaves out the cut marker.
    fn output_len(&self) -> usize {
        self.projected_len(0..self.items.len()) + self.work().empty_ends.len()
    }

    /// How many rows layout makes of `range`, without building the text of a closed group. A piece of a work group
    /// counts its heading even when the first member is elsewhere. To measure a change inside a group that is one row
    /// too many on both sides of it. The row of a turn that ended empty isn't counted, since it takes the whole turn to
    /// know of it ([`Transcript::output_len`]).
    fn projected_len(&self, range: Range<usize>) -> usize {
        self.pieces(range)
            .map(|(piece, open)| match open {
                None => self.inner_len(piece),
                Some(false) => 1,
                Some(true) => 1 + self.inner_len(piece),
            })
            .sum()
    }

    /// Count the same stretches as layout without rebuilding folded tools' stats for every finish. Members
    /// are necessarily folded, so each contributes one row when disclosed, no matter how large its output.
    fn inner_len(&self, mut range: Range<usize>) -> usize {
        let mut count = 0;
        while !range.is_empty() {
            let (run, choice) = self.stretch(range.start, range.end);
            range.start = run.end;
            if run.len() > 1 {
                count += 1 + if choice == Some(true) { run.len() } else { 0 };
            } else {
                let item = &self.items[run.start];
                if self.shown(run.start, item) {
                    count += self.row_count(run.start, self.open(item).unwrap_or(false));
                }
            }
        }
        count
    }

    /// How the reply at `index` ends, as far as is known. Any later item says that it is over, an interrupted turn's
    /// end included, except a refusal of this viewer's input, which the reply goes on above. Lost output doesn't,
    /// whether it left a gap or only the notice about it, since the rest of the reply may have been in it. Nor does a
    /// snapshot's end, which is just where the stream was when it was taken.
    fn reply_end(&self, index: usize) -> ReplyEnd {
        match self.after(index) {
            Some(
                Item::Gap { .. }
                | Item::Notice {
                    kind: NoticeKind::OutputLost,
                    ..
                },
            ) => ReplyEnd::Cut,
            Some(_) => ReplyEnd::Over,
            None if self.closed() => ReplyEnd::Over,
            None => ReplyEnd::Open,
        }
    }

    /// Whether nothing more can come from the current run's agent, so whatever it left open stays without an end.
    fn closed(&self) -> bool {
        self.exited
            || matches!(
                self.phase,
                Some(DirectAgentPhase::Failed | DirectAgentPhase::SessionLost)
            )
    }

    /// A gap after this call may have swallowed its finish. Even if the agent is still running,
    /// there is no reason to promise the reader more details from that call (R-F20D9).
    fn empty_tool_note(&self, index: usize, call: &ToolCall) -> &'static str {
        if call.outcome.is_some() {
            "No details to show"
        } else if self.closed()
            || index < self.run_start
            || self.items[index + 1..].iter().any(|item| {
                matches!(
                    item,
                    Item::Exited { .. }
                        | Item::Gap { .. }
                        | Item::Notice {
                            kind: NoticeKind::OutputLost,
                            ..
                        }
                )
            })
        {
            "No details received"
        } else {
            "No details to show yet"
        }
    }

    /// Count the rows at one slot on either side of a fold change.
    fn row_count(&self, index: usize, open: bool) -> usize {
        let mut rows = Vec::new();
        self.laid_out(index, open, &mut rows, &mut Tables::default());
        rows.len()
    }

    /// The rows one item makes, appended to `rows`, with a drawer open or folded as `open` says. The tables among them
    /// are added to `tables`.
    fn laid_out(&self, index: usize, open: bool, rows: &mut Vec<Row>, tables: &mut Tables) {
        let occurrence = self.occurrences[index];
        match &self.items[index] {
            Item::Prompt {
                synthetic,
                text,
                attachments,
                recordings,
                ..
            } => {
                let first = rows.len();
                if *synthetic {
                    lines_into(rows, layout_lines("Agent prompt"), Mark::None, Tone::Prompt);
                }
                for part in prompt_parts(text, recordings) {
                    lines_into(rows, layout_lines(part), Mark::None, Tone::Prompt);
                }
                for (slot, path) in attachments.iter().enumerate() {
                    let start = rows.len();
                    if let Some(recording) = recordings.iter().find(|r| r.attachment == slot) {
                        let key = FoldKey::Recording(path.clone());
                        let open = self.folds.get(&key).copied().unwrap_or(false);
                        rows.push(
                            Row::with(
                                Mark::Fold { open },
                                Tone::Prompt,
                                RowText::Recording {
                                    path: path.clone(),
                                    duration_ms: recording.duration_ms,
                                },
                            )
                            .drawer(key, open, occurrence),
                        );
                        if open {
                            if let Some(range) = &recording.instruction {
                                lines_into(
                                    rows,
                                    layout_lines(&text[range.clone()]),
                                    Mark::None,
                                    Tone::Dim,
                                );
                            }
                            rows.push(Row::path(path));
                            for row in &mut rows[start + 1..] {
                                row.indented = true;
                            }
                        }
                    } else {
                        let mut row = Row::path(path).prefixed("attached ");
                        row.disclosable(path, &self.folds);
                        rows.push(row);
                    }
                    if !recordings.is_empty() {
                        for row in &mut rows[start..] {
                            row.attachment = Some(slot);
                            if let Some(head) = &mut row.drawer {
                                head.attachment = Some(slot);
                            }
                        }
                    }
                }
                // A recording can head the band itself. Keep the mark even when there's no typed text.
                if let Some(head) = rows.get_mut(first) {
                    head.mark = Mark::Prompt;
                }
                for row in &mut rows[first..] {
                    row.block = Block::Prompt;
                }
            }
            Item::Reply {
                text,
                observed_at_ms,
            } => {
                let first = rows.len();
                let end = self.reply_end(index);
                let pending = reply_into(rows, text, &self.folds, end, occurrence, tables);
                let over = self.after(index).is_some();
                tables.pending = pending && !over;
                // A background tool can keep the turn open long after the last words arrived.
                // Date those words as soon as the reply has a visible row, even if more can follow.
                if let Some(row) = rows.get_mut(first) {
                    row.timing = observed_at_ms.map(Timing::Reply);
                }
            }
            Item::Thought { key, text } => {
                let lines = layout_lines(text);
                let stat = count_lines(lines.len());
                // Start the fence reader at the beginning. The preview itself can open a
                // fence whose contents are only visible once the user opens the drawer.
                let mut blocks = ReplyBlocks::default();
                let mut lines = lines
                    .into_iter()
                    .map(|line| {
                        let place = blocks.read(&line).2;
                        (line, place)
                    })
                    .skip_while(|(line, _)| !has_visible_text(line))
                    .map(|(line, place)| thought_line(line, place));
                let first = lines
                    .next()
                    .map_or_else(|| RowText::Host(String::new()), |line| body_row(line).text);
                rows.push(
                    Row::with(Mark::Fold { open }, Tone::Dim, first)
                        .prefixed("thinking: ")
                        .stat(RowStat {
                            counts: stat,
                            ..RowStat::default()
                        })
                        .drawer(key.clone(), open, occurrence),
                );
                if open {
                    drawer_into(
                        rows,
                        key.clone(),
                        occurrence,
                        &self.folds,
                        lines.collect(),
                        Preview::Head,
                        None,
                    );
                }
            }
            Item::Tool(call) => {
                let tone = match call.outcome {
                    Some(ToolOutcome::Failed) => Tone::Error,
                    Some(ToolOutcome::Cancelled) => Tone::Dim,
                    Some(ToolOutcome::Completed) | None => Tone::Tool,
                };
                let mark = match call.outcome {
                    None => Mark::Running { open },
                    Some(ToolOutcome::Failed) => Mark::Failed { open },
                    Some(_) => Mark::Fold { open },
                };
                // A title can run over lines (an execute call's command, say). The header is one row, so it shows the
                // title's first line laid out like any agent text (R-67S0N), and the open drawer's body starts with the
                // rest. Those lines count toward the preview and are available in full on expansion. The ask bar
                // never reads this drawer. It shows the request's own title and details whole.
                let mut title_lines = layout_lines(&call.title).into_iter();
                let title = title_lines.next().unwrap_or_default();
                // A lost session can leave a drawer without a finish. No live clock survives it.
                let timing = match call.outcome {
                    Some(_) => call.elapsed.map(Timing::Tool),
                    None if self.closed() => None,
                    None => call.started_at_ms.map(Timing::ToolStarted),
                };
                let stat = tool_stat(call);
                let cue = stat.cue;
                rows.push(
                    Row::host(mark, tone, &title)
                        .prefixed(tool_word(call.kind))
                        .stat(stat)
                        .timed(timing)
                        .drawer(FoldKey::Tool(call.id.clone()), open, occurrence),
                );
                if open {
                    let mut body: Vec<BodyLine> = title_lines.map(BodyLine::Plain).collect();
                    for location in &call.locations {
                        body.push(BodyLine::Plain(match location.line {
                            Some(line) => format!("{}:{line}", location.path),
                            None => location.path.clone(),
                        }));
                    }
                    let legacy = call.legacy_cut();
                    for part in &call.body {
                        body_lines(part, legacy, &mut body);
                        // Only a transcript drawer can be shortened. The ask bar shares body_lines and shows
                        // the request as it was made, even when this drawer already lost some of the same edit.
                        if matches!(
                            part,
                            ToolBody::Diff {
                                truncated: true,
                                ..
                            } | ToolBody::Patch {
                                truncated: true,
                                ..
                            }
                        ) {
                            body.push(BodyLine::Note(
                                "Shortened to fit: some of this file's changed text is not shown."
                                    .into(),
                            ));
                        }
                    }
                    if call.omitted_parts > 0 {
                        body.push(BodyLine::Note(parts_not_shown(call.omitted_parts)));
                    }
                    if !body.iter().any(BodyLine::visible) {
                        body.clear();
                        body.push(BodyLine::Note(self.empty_tool_note(index, call).into()));
                    }
                    drawer_into(
                        rows,
                        FoldKey::Tool(call.id.clone()),
                        occurrence,
                        &self.folds,
                        body,
                        Preview::for_call(call),
                        cue,
                    );
                }
            }
            Item::Permission {
                title,
                answer,
                waited,
                refused: _,
            } => {
                let first = layout_lines(title).into_iter().next().unwrap_or_default();
                let row = Row::host(Mark::Answered, Tone::Dim, &first)
                    .prefixed("asked: ")
                    .timed(waited.map(Timing::Waited));
                rows.push(match answer {
                    Answer::Chose(label) => row.suffixed_host(" → ", label),
                    Answer::Withdrawn => row.suffixed_app(" → withdrawn"),
                });
            }
            Item::Question {
                key,
                message,
                outcome,
                resolved_at_ms,
                bytes: _,
            } => {
                rows.push(
                    question_head(message, outcome, open)
                        .timed(resolved_at_ms.map(Timing::Settled))
                        .drawer(key.clone(), open, occurrence),
                );
                if open {
                    question_body(message, outcome, rows);
                }
            }
            Item::Notice { kind, text } => {
                let tone = match kind {
                    NoticeKind::Info | NoticeKind::CheckoutPrep => Tone::Dim,
                    NoticeKind::Warning | NoticeKind::OutputLost | NoticeKind::InputRefused => {
                        Tone::Warning
                    }
                    NoticeKind::Error => Tone::Error,
                };
                lines_into(rows, layout_lines(text), Mark::Notice, tone);
            }
            Item::Gap { omitted } => rows.push(Row::app(
                Mark::None,
                Tone::Warning,
                match omitted {
                    Some(n) => {
                        format!("{n} updates missed here — earlier transcript is incomplete")
                    }
                    None => {
                        "Some updates missed here — earlier transcript is incomplete".to_owned()
                    }
                },
            )),
            Item::TurnStarted { .. } => {}
            Item::TurnFinished {
                stop_reason,
                elapsed,
                ..
            } => {
                if let Some((tone, words)) = stop_line(*stop_reason) {
                    rows.push(Row::app(Mark::None, tone, words).timed(elapsed.map(Timing::Turn)));
                }
            }
            Item::Exited { code, signal } => rows.push(Row::app(
                Mark::None,
                Tone::Warning,
                match (code, signal) {
                    (Some(code), _) => format!("The agent ended (exit code {code})"),
                    // The session row may already describe a later run. Only this event
                    // can tell us how the agent ended at this point in the transcript.
                    (None, Some(signal)) => {
                        crate::terminal::chrome::signal_exit("The agent", *signal)
                            .unwrap_or_else(|| format!("The agent ended (signal {signal})"))
                    }
                    (None, None) => "The agent ended".to_owned(),
                },
            )),
        }
    }
}

/// Whether there is an item at `index` and it is work ([`is_work`]).
fn is_work_at(items: &[Item], index: usize) -> bool {
    items.get(index).is_some_and(is_work)
}

/// Whether `item` says that the host refused something this viewer sent. No snapshot brings it back.
fn is_refusal(item: &Item) -> bool {
    matches!(
        item,
        Item::Notice {
            kind: NoticeKind::InputRefused,
            ..
        }
    )
}

/// Whether `item` is a checkout-preparation notice.
fn is_checkout_prep(item: &Item) -> bool {
    matches!(
        item,
        Item::Notice {
            kind: NoticeKind::CheckoutPrep,
            ..
        }
    )
}

/// The rows a fold change added, from the row counts before and after it: negative when it folded rows away.
fn row_delta(before: usize, after: usize) -> isize {
    after.cast_signed() - before.cast_signed()
}

/// Whether a call's drawer is open, once the work around it is, until the user chooses otherwise (R-F20D9). Someone who
/// opens the work wants the outline first, and next to that only what went wrong. The activity line already says what
/// runs.
///
/// A completed command with no reported code says `exit unknown` ([`tool_stat`]). A nonzero exit counts as
/// failure. Never infer a status from the title or the output (R-K9N6P). A cancelled command can have
/// done half its work, so it starts open. A cancelled read or edit has nothing more to show.
fn default_open(call: &ToolCall) -> bool {
    call.refused
        || match call.outcome {
            None | Some(ToolOutcome::Completed) => false,
            Some(ToolOutcome::Failed) => true,
            Some(ToolOutcome::Cancelled) => call.kind == ToolKind::Execute,
        }
}

/// The app's word before a tool call's title.
pub(super) fn tool_word(kind: ToolKind) -> &'static str {
    match kind {
        ToolKind::Read => "read ",
        ToolKind::Edit => "edit ",
        ToolKind::Delete => "delete ",
        ToolKind::Move => "move ",
        ToolKind::Search => "search ",
        ToolKind::Execute => "run ",
        ToolKind::Think => "think ",
        ToolKind::Fetch => "fetch ",
        ToolKind::Other => "tool ",
    }
}

/// The right side of a drawer heading, apart from its clock. Keep the pieces separate so a narrow pane
/// can leave out the counts before it loses the word that qualifies them (R-F20D9).
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(super) struct RowStat {
    pub(super) counts: String,
    pub(super) cue: Option<&'static str>,
    pub(super) omitted_parts: u32,
    pub(super) status: String,
}

impl RowStat {
    /// The drawer explains this label only when the agent reported completion without an exit status.
    pub(super) const EXIT_UNKNOWN: &'static str = "exit unknown";

    /// The full label goes to the clipboard and screen reader even if the view draws a shorter one.
    pub(super) fn text(&self) -> String {
        let omitted = (self.omitted_parts > 0).then(|| parts_not_shown(self.omitted_parts));
        [
            self.counts.as_str(),
            self.cue.unwrap_or_default(),
            omitted.as_deref().unwrap_or_default(),
            self.status.as_str(),
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
    }
}

/// Several parts can name the same file, so neither the heading nor the drawer calls this a file count.
fn parts_not_shown(count: u32) -> String {
    if count == 1 {
        "1 part not shown".into()
    } else {
        format!("{count} parts not shown")
    }
}

/// Count edits in preference to text output, even if all the diffs were left out. Without totals we can
/// count only what's still here. Older checkpoints have just a closing sentence to tell us that happened.
/// It stays in the drawer as host text, since an agent can also write those words. Only the last part
/// can be that marker. Nothing identifies parts an older build dropped silently.
fn tool_stat(call: &ToolCall) -> RowStat {
    let mut totals = call.diff_totals;
    let mut text = 0;
    let mut cut = call.omitted_parts > 0;
    for (i, part) in call.body.iter().enumerate() {
        match part {
            ToolBody::Diff {
                old_text,
                new_text,
                truncated,
                ..
            } => {
                cut |= *truncated;
                if call.diff_totals.is_none() {
                    let counts = diff_line_counts(old_text.as_deref(), new_text);
                    let total = totals.get_or_insert_default();
                    total.added += counts.added;
                    total.removed += counts.removed;
                }
            }
            ToolBody::Patch {
                kind,
                patch,
                truncated,
                ..
            } => {
                cut |= *truncated;
                if call.diff_totals.is_none() {
                    let counts = patch_line_counts(kind, patch);
                    let total = totals.get_or_insert_default();
                    total.added += counts.added;
                    total.removed += counts.removed;
                }
            }
            ToolBody::Text { .. } if i + 1 == call.body.len() && call.legacy_cut() => cut = true,
            ToolBody::Text { text: body } => text += layout_lines(body).len(),
        }
    }
    let status = match call.outcome {
        None => "running",
        // Completion says the command ended, not how. Without these words the quiet row would read as success.
        Some(ToolOutcome::Completed) if call.kind == ToolKind::Execute => RowStat::EXIT_UNKNOWN,
        Some(ToolOutcome::Completed) => "",
        Some(ToolOutcome::Failed) => "failed",
        Some(ToolOutcome::Cancelled) => "cancelled",
    };
    let counts = if let Some(ToolDiffTotals { added, removed }) = totals {
        format!("+{added} −{removed}")
    } else if text > 0 {
        count_lines(text)
    } else {
        String::new()
    };
    RowStat {
        counts,
        cue: cut.then_some(if call.diff_totals.is_some() {
            "shortened"
        } else {
            "partial"
        }),
        omitted_parts: call.omitted_parts,
        status: match (call.kind, call.exit_code) {
            (ToolKind::Execute, Some(code)) if call.outcome == Some(ToolOutcome::Completed) => {
                format!("exit {code}")
            }
            (ToolKind::Execute, Some(code)) => format!("{status} · exit {code}"),
            _ => status.into(),
        },
    }
}

/// The changed region of a diff: the lines between the longest common prefix and suffix of the old and new text
/// ([`diff_common_lines`]). This is all a diff draws, by R-BGGMT: the supervisor sends a diff
/// without the byte-identical lines around this region (`farhelm_proto::direct_agent::diff_as_drawn`), so drawing
/// anything more of a diff (context, line numbers) needs that reduction changed with it, under a protocol bump.
///
/// The region is found over the lines as written ([`diff_lines`]), never as laid out: laying out expands tabs and drops
/// a `\r` before a line break and the final line break, so a change of only a tab against spaces, a line ending or the
/// final line break would compare equal and leave the drawer and the ask bar showing no change at all (R-N40W8).
/// Laying out applies only to the lines drawn ([`diff_line_shown`]).
fn changed_region<'a, 'b>(
    old: &'a [&'b str],
    new: &'a [&'b str],
) -> (&'a [&'b str], &'a [&'b str]) {
    let (prefix, suffix) = diff_common_lines(old, new);
    (
        &old[prefix..old.len() - suffix],
        &new[prefix..new.len() - suffix],
    )
}

/// One side of a diff as the lines it was written in, each with its line break, for [`changed_region`] to compare. An
/// empty text has no lines, so a new line in an empty file is one added line and nothing removed, and a final line
/// that gained or lost its line break differs from what it was.
///
/// The supervisor's reduction of a diff (`diff_as_drawn`, R-BGGMT) keeps every line that differs in any
/// byte and only drops lines identical to the byte around them, so this comparison finds the same changed lines in the
/// reduced diff as in the whole one.
fn diff_lines(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

/// A line of [`diff_lines`] as a row shows it: laid out like any agent text ([`layout_lines`]), its line break and a
/// `\r` before it gone and its tabs expanded. Such a line holds at most one line break, at its end, so it lays out as
/// exactly one line.
fn diff_line_shown(line: &str) -> String {
    layout_lines(line).concat()
}

/// Keep content lines as slices including their original line break until we draw them.
/// The ask bar needs those same lines before layout for Copy (R-N40W8). A path,
/// unlike content, is a single host value even when it contains a newline.
enum BodyLine<'a> {
    /// Farhelm's own words. They never participate in link detection.
    Note(String),
    Plain(String),
    /// Thought prose only. Tool details and the ask bar keep their original punctuation.
    Styled(Vec<Span>),
    Text(&'a str),
    /// With a shortened patch a URL can cross the cut. Check these lines as excerpts.
    Fragment(&'a str),
    Removed(&'a str, bool),
    Added(&'a str, bool),
}

impl BodyLine<'_> {
    /// Test what the drawer will show. A blank line of command output includes its line
    /// break here, whereas a line break in a file name is a visible escape (R-67S0N).
    fn visible(&self) -> bool {
        match self {
            Self::Note(text) | Self::Plain(text) => has_visible_text(text),
            Self::Styled(spans) => spans.iter().any(|span| has_visible_text(&span.text)),
            Self::Text(line) | Self::Fragment(line) => has_visible_text(&diff_line_shown(line)),
            // Even an empty changed line shows its sign.
            Self::Removed(..) | Self::Added(..) => true,
        }
    }
}

/// A thought has no line disclosure. Keep a link's label and destination together
/// as written, and leave the fences themselves visible along with their contents.
fn thought_line(line: String, place: Place) -> BodyLine<'static> {
    if place != Place::Text {
        return BodyLine::Plain(line);
    }
    let mut runs = Vec::new();
    inline(&line, Inline::default(), false, &mut runs);
    BodyLine::Styled(runs)
}

/// The body lines of one tool body part: a diff's path and changed lines, or text output's lines.
fn body_lines<'a>(part: &'a ToolBody, legacy: bool, out: &mut Vec<BodyLine<'a>>) {
    match part {
        ToolBody::Patch {
            path,
            kind,
            status,
            patch,
            truncated,
        } => {
            // Only the status and operation names come from Farhelm. Keep both paths and
            // the unified patch itself on the host-text path, including any diff headers.
            let state = match status {
                PatchStatus::Proposed => "Proposed",
                PatchStatus::Applied => "Applied",
                PatchStatus::Failed => "Failed",
            };
            let action = match kind {
                PatchKind::Add => "add file",
                PatchKind::Delete => "delete file",
                PatchKind::Update { move_path: Some(_) } => "move and update file",
                PatchKind::Update { move_path: None } => "update file",
            };
            out.push(BodyLine::Note(format!("{state} · {action}")));
            out.push(BodyLine::Plain(path.clone()));
            if let PatchKind::Update {
                move_path: Some(destination),
            } = kind
            {
                out.push(BodyLine::Note("Destination".into()));
                out.push(BodyLine::Plain(destination.clone()));
            }
            for line in diff_lines(patch) {
                out.push(match kind {
                    PatchKind::Add => BodyLine::Added(line, *truncated),
                    PatchKind::Delete => BodyLine::Removed(line, *truncated),
                    PatchKind::Update { .. } if *truncated => BodyLine::Fragment(line),
                    PatchKind::Update { .. } => BodyLine::Text(line),
                });
            }
        }
        ToolBody::Diff {
            path,
            old_text,
            new_text,
            truncated,
        } => {
            out.push(BodyLine::Plain(path.clone()));
            // Only link recognition needs to consider a possible older cut.
            // The closing sentence can't justify a note under a particular file.
            let cut = *truncated || legacy;
            let old = old_text.as_deref().map(diff_lines).unwrap_or_default();
            let new = diff_lines(new_text);
            let (removed, added) = changed_region(&old, &new);
            out.extend(
                removed
                    .iter()
                    .enumerate()
                    .map(|(i, line)| BodyLine::Removed(line, cut && i == 0)),
            );
            out.extend(
                added
                    .iter()
                    .enumerate()
                    .map(|(i, line)| BodyLine::Added(line, cut && i == 0)),
            );
        }
        // An empty part is a blank row, as in layout_lines. A diff's empty side has no rows.
        ToolBody::Text { text } if text.is_empty() => out.push(BodyLine::Text("")),
        ToolBody::Text { text } => out.extend(text.split_inclusive('\n').map(BodyLine::Text)),
    }
}

/// Keep the request title, options and request time for the resolution row.
/// A request carries its action whole (a diff can run to the supervisor's pending budget), and the waiting request
/// already holds that whole copy for the ask bar, so the record, kept beside it until the resolution, holds none of it.
fn resolution_record(request: &PermissionRequest) -> PermissionRequest {
    PermissionRequest {
        child: request.child,
        requested_at_ms: request.requested_at_ms,
        request_id: request.request_id.clone(),
        tool_call: request.tool_call.clone(),
        title: request.title.clone(),
        locations: Vec::new(),
        body: Vec::new(),
        options: request.options.clone(),
    }
}

/// The whole of a permission request's locations and body as rows, uncapped, for the ask bar: the request shows exactly
/// what would run or change (R-N40W8's "untruncated command, path or diff"), regardless of the drawer's preview.
///
/// The rows come from the request itself, never from the transcript's drawer for its call (R-2G0T3): that drawer is cut
/// to the supervisor's event bound, can be trimmed away, and can show an earlier state of the call than the one asked
/// about, while the request carries its action whole and unchanged for as long as it waits.
pub(crate) fn detail_rows(request: &PermissionRequest) -> Vec<Row> {
    request_lines(request).into_iter().map(body_row).collect()
}

/// The bar and Copy must agree on which changes to show and where to put
/// the operation labels, including a move's destination (R-BGGMT).
fn request_lines(request: &PermissionRequest) -> Vec<BodyLine<'_>> {
    let mut body = Vec::new();
    for location in &request.locations {
        body.push(BodyLine::Plain(match location.line {
            Some(line) => format!("{}:{line}", location.path),
            None => location.path.clone(),
        }));
    }
    for part in &request.body {
        body_lines(part, false, &mut body);
    }
    body
}

/// Copy the action before display escaping. Warn only about characters
/// the bar spells out, so a tab in a path warns and a layout tab doesn't.
pub(super) fn request_copy(request: &PermissionRequest) -> (String, bool) {
    use super::view::needs_disclosure;
    let mut text = request.title.clone();
    let mut hidden = needs_disclosure(&text);
    let mut ended = text.ends_with('\n');
    for line in request_lines(request) {
        let (prefix, raw) = match &line {
            BodyLine::Note(note) => ("", note.as_str()),
            BodyLine::Plain(path) => ("", path.as_str()),
            BodyLine::Styled(_) => unreachable!("a permission request cannot contain a thought"),
            BodyLine::Text(raw) | BodyLine::Fragment(raw) => ("", *raw),
            BodyLine::Removed(raw, _) => ("- ", *raw),
            BodyLine::Added(raw, _) => ("+ ", *raw),
        };
        hidden = hidden
            || match line {
                BodyLine::Plain(_) => farhelm_proto::text::needs_spelling_out(raw),
                BodyLine::Note(_) => false,
                _ => needs_disclosure(raw),
            };
        // Look at the preceding row alone. After an empty part the accumulated
        // text still ends in the line break from the row before it.
        if !ended {
            text.push('\n');
        }
        text.push_str(prefix);
        text.push_str(raw);
        // A newline in a path belongs to the name. The next row still needs its own separator.
        ended = !matches!(line, BodyLine::Plain(_)) && raw.ends_with('\n');
    }
    (text, hidden)
}

/// One body line as an indented row. Thought prose keeps its inline styles in the
/// drawer's dim text. Diff lines carry a sign and color of their own.
fn body_row(line: BodyLine<'_>) -> Row {
    match line {
        BodyLine::Note(text) => Row::app(Mark::None, Tone::Dim, text).indented(),
        BodyLine::Fragment(text) => Row {
            excerpt: true,
            ..Row::host(Mark::None, Tone::Dim, &diff_line_shown(text)).indented()
        },
        BodyLine::Text(text) => Row::host(Mark::None, Tone::Dim, &diff_line_shown(text)).indented(),
        BodyLine::Plain(text) => Row::host(Mark::None, Tone::Dim, &text).indented(),
        BodyLine::Styled(spans) => {
            Row::with(Mark::None, Tone::Dim, RowText::Markdown(spans)).indented()
        }
        BodyLine::Removed(text, excerpt) => Row {
            excerpt,
            ..Row::host(Mark::None, Tone::Removed, &diff_line_shown(text))
                .prefixed("- ")
                .indented()
        },
        BodyLine::Added(text, excerpt) => Row {
            excerpt,
            ..Row::host(Mark::None, Tone::Added, &diff_line_shown(text))
                .prefixed("+ ")
                .indented()
        },
    }
}

/// What the user wants to see first can change as the call finishes (R-F20D9).
/// Keep this separate from the full-body choice, which belongs to the user.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Preview {
    Head,
    Tail,
}

impl Preview {
    /// The last lines usually say how a command is going or what went wrong.
    /// A refused command never ran, whatever outcome the agent sent afterwards.
    fn for_call(call: &ToolCall) -> Self {
        if call.kind == ToolKind::Execute
            && !call.refused
            && matches!(
                call.outcome,
                None | Some(ToolOutcome::Failed | ToolOutcome::Cancelled)
            )
        {
            Self::Tail
        } else {
            Self::Head
        }
    }
}

/// The toggle belongs at the end that holds the hidden lines. Leave it there
/// when expanded so a reader can undo the click without crossing a long body.
/// Like the body, the toggle is selectable and copies as drawn (R-Z6HX9).
fn drawer_into(
    rows: &mut Vec<Row>,
    key: FoldKey,
    occurrence: u64,
    folds: &HashMap<FoldKey, bool>,
    body: Vec<BodyLine>,
    preview: Preview,
    cue: Option<&'static str>,
) {
    let total = body.len();
    if total <= DRAWER_LINES {
        rows.extend(body.into_iter().map(body_row));
        return;
    }
    let key = FoldKey::Full(Box::new(key));
    let full = folds.get(&key) == Some(&true);
    let omitted = if full { 0 } else { total - DRAWER_LINES };
    let mut label = match (preview, omitted) {
        (Preview::Head, 0) => format!("Show first {DRAWER_LINES} lines"),
        (Preview::Tail, 0) => format!("Show last {DRAWER_LINES} lines"),
        (Preview::Head, 1) => "… 1 more line".to_owned(),
        (Preview::Tail, 1) => "… 1 earlier line".to_owned(),
        (Preview::Head, n) => format!("… {n} more lines"),
        (Preview::Tail, n) => format!("… {n} earlier lines"),
    };
    // The toggle counts retained lines. Opening it can't recover what was cut upstream.
    if !full && let Some(cue) = cue {
        label.push_str(&format!(" ({cue})"));
    }
    let mut toggle = Row::app(Mark::None, Tone::Dim, label)
        .indented()
        .drawer(key, full, occurrence);
    match preview {
        Preview::Head => {
            rows.extend(body.into_iter().take(total - omitted).map(body_row));
            rows.push(toggle);
        }
        Preview::Tail => {
            if let Some(head) = &mut toggle.drawer {
                head.tail = Some(omitted);
            }
            rows.push(toggle);
            rows.extend(body.into_iter().skip(omitted).map(body_row));
        }
    }
}

/// A settled form's one line: the question and its answer, the answers alone when there were several, or what became of
/// a form nobody answered. The view cuts it to the pane, and opening it brings back everything.
///
/// A form that was not answered shows nothing of what the user had entered. They may have turned it down because of
/// that, and the agent never got it.
fn question_head(message: &str, outcome: &QuestionOutcome, open: bool) -> Row {
    let first = |text: &str| layout_lines(text).into_iter().next().unwrap_or_default();
    let mark = Mark::Fold { open };
    let unanswered =
        |words: &'static str| Row::host(mark, Tone::Dim, &first(message)).prefixed(words);
    match outcome {
        QuestionOutcome::Answered { fields, .. } => {
            let answered: Vec<(&AnsweredField, String)> = fields
                .iter()
                .filter_map(|field| Some((field, first(&answer(field)?))))
                .collect();
            match answered.as_slice() {
                [(field, answer)] => Row::host(mark, Tone::Plain, &first(&field.field.title))
                    .suffixed_host(" → ", answer),
                several => {
                    let answers: Vec<&str> =
                        several.iter().map(|(_, answer)| answer.as_str()).collect();
                    Row::host(mark, Tone::Plain, &answers.join(" · "))
                }
            }
        }
        QuestionOutcome::Declined => unanswered("Question declined: "),
        QuestionOutcome::Cancelled => unanswered("Question dismissed: "),
        QuestionOutcome::Withdrawn => unanswered("Question withdrawn, no answer sent: "),
    }
}

/// What was submitted for a field, in the words the review showed, or `None` for one that was skipped.
fn answer(field: &AnsweredField) -> Option<String> {
    let value = field.value.as_ref()?;
    Some(value_text(&field.field, value))
}

/// The rows under a settled form's line: all it asked and offered, and for each question what was sent. Unlike a tool's
/// drawer it is never cut to a preview, since the user opened it to read what their answer was an answer to.
fn question_body(message: &str, outcome: &QuestionOutcome, rows: &mut Vec<Row>) {
    let say = |rows: &mut Vec<Row>, tone: Tone, prefix: &'static str, text: &str| {
        for (index, line) in layout_lines(text).iter().enumerate() {
            // A continuation lines up below what the prefix introduced.
            let prefix = match (index, prefix) {
                (0, prefix) => prefix,
                (_, "") => "",
                _ => "  ",
            };
            rows.push(
                Row::host(Mark::None, tone, line)
                    .prefixed(prefix)
                    .indented(),
            );
        }
    };
    let QuestionOutcome::Answered {
        title,
        description,
        fields,
    } = outcome
    else {
        return say(rows, Tone::Dim, "", message);
    };
    if let Some(title) = title {
        say(rows, Tone::Plain, "", title);
    }
    say(rows, Tone::Dim, "", message);
    if let Some(description) = description {
        say(rows, Tone::Dim, "", description);
    }
    for field in fields {
        say(rows, Tone::Plain, "", &field.field.title);
        if let Some(description) = &field.field.description {
            say(rows, Tone::Dim, "", description);
        }
        for option in options(&field.field.kind) {
            let (one, chosen) = match &field.value {
                Some(QuestionValue::Choice { option: id }) => (true, *id == option.id),
                Some(QuestionValue::MultiChoice { options }) => {
                    (false, options.contains(&option.id))
                }
                _ => (
                    matches!(field.field.kind, QuestionFieldKind::Choice { .. }),
                    false,
                ),
            };
            let mark = match (one, chosen) {
                (true, true) => "● ",
                (true, false) => "○ ",
                (false, true) => "■ ",
                (false, false) => "□ ",
            };
            say(rows, Tone::Dim, mark, &option.label);
            if let Some(description) = &option.description {
                for line in layout_lines(description) {
                    say(rows, Tone::Dim, "  ", &line);
                }
            }
        }
        match answer(field) {
            Some(answer) => say(rows, Tone::Plain, "→ ", &answer),
            None => rows.push(Row::app(Mark::None, Tone::Dim, "→ skipped").indented()),
        }
    }
}

/// `count` lines, in words: "1 line", "2 lines".
fn count_lines(count: usize) -> String {
    match count {
        1 => "1 line".to_owned(),
        count => format!("{count} lines"),
    }
}

/// The text an item holds, in bytes, which the model's byte bound counts ([`MAX_ITEM_BYTES`]). An item with no text of
/// its own (a turn's start, a gap) counts as nothing: the item bound limits how many there are.
fn item_bytes(item: &Item) -> usize {
    match item {
        Item::Prompt {
            text, attachments, ..
        } => text.len() + attachments.iter().map(String::len).sum::<usize>(),
        Item::Reply { text, .. } | Item::Thought { text, .. } | Item::Notice { text, .. } => {
            text.len()
        }
        Item::Tool(call) => {
            call.title.len()
                + call
                    .locations
                    .iter()
                    .map(|location| location.path.len())
                    .sum::<usize>()
                + call
                    .body
                    .iter()
                    .map(|part| match part {
                        ToolBody::Diff {
                            path,
                            old_text,
                            new_text,
                            ..
                        } => path.len() + old_text.as_ref().map_or(0, String::len) + new_text.len(),
                        ToolBody::Patch {
                            path, kind, patch, ..
                        } => {
                            path.len()
                                + patch.len()
                                + match kind {
                                    PatchKind::Update {
                                        move_path: Some(to),
                                    } => to.len(),
                                    _ => 0,
                                }
                        }
                        ToolBody::Text { text } => text.len(),
                    })
                    .sum::<usize>()
        }
        Item::Permission { title, answer, .. } => {
            title.len()
                + match answer {
                    Answer::Chose(label) => label.len(),
                    Answer::Withdrawn => 0,
                }
        }
        Item::Question { bytes, .. } => *bytes,
        Item::Gap { .. }
        | Item::TurnStarted { .. }
        | Item::TurnFinished { .. }
        | Item::Exited { .. } => 0,
    }
}

/// The options a field offers, none for one the user types into or answers with yes or no.
fn options(kind: &QuestionFieldKind) -> &[QuestionOption] {
    match kind {
        QuestionFieldKind::Choice { options, .. }
        | QuestionFieldKind::MultiChoice { options, .. } => options,
        QuestionFieldKind::Text { .. }
        | QuestionFieldKind::Integer { .. }
        | QuestionFieldKind::Number { .. }
        | QuestionFieldKind::Boolean { .. } => &[],
    }
}

/// The text a settled form's outcome holds, in bytes ([`item_bytes`]).
fn outcome_bytes(outcome: &QuestionOutcome) -> usize {
    let QuestionOutcome::Answered {
        title,
        description,
        fields,
    } = outcome
    else {
        return 0;
    };
    let length = |text: &Option<String>| text.as_ref().map_or(0, String::len);
    let field_bytes = |answered: &AnsweredField| {
        let field = &answered.field;
        field.title.len()
            + length(&field.description)
            + options(&field.kind)
                .iter()
                .map(|option| option.id.len() + option.label.len() + length(&option.description))
                .sum::<usize>()
            + answer(answered).map_or(0, |answer| answer.len())
    };
    length(title) + length(description) + fields.iter().map(field_bytes).sum::<usize>()
}

/// Some whitespace, including U+0085, appears as a visible escape (R-67S0N), so a line holding only that is not blank.
/// Check after layout so tabs and line breaks still count as separators.
fn has_visible_text(line: &str) -> bool {
    farhelm_proto::text::shown_chars(line)
        .any(|(ch, spelled_out)| spelled_out || !ch.is_whitespace())
}

/// The first line worth showing as a prompt preview, with its indentation intact.
pub(super) fn first_prompt_line(text: &str) -> Option<String> {
    layout_lines(text)
        .into_iter()
        .find(|line| has_visible_text(line))
}

/// Sort the ranges from R-Q6JN1 before slicing the prompt. Keep the stretches between
/// them separate so removing an instruction can't splice together a new link.
/// Skip a line break after an instruction so the next line starts flush. A trailing break
/// before an instruction already drops out in `layout_lines`. Keep spacing around visible text.
pub(super) fn prompt_parts<'a>(text: &'a str, recordings: &[PromptRecording]) -> Vec<&'a str> {
    if recordings
        .iter()
        .all(|recording| recording.instruction.is_none())
    {
        return vec![text];
    }
    let mut ranges: Vec<_> = recordings
        .iter()
        .filter_map(|r| r.instruction.clone())
        .collect();
    ranges.sort_unstable_by_key(|r| r.start);
    let mut parts = Vec::new();
    let mut start = 0;
    // The empty final range lets the text after the last instruction follow the same rule.
    ranges.push(text.len()..text.len());
    for range in ranges {
        let mut part = &text[start..range.start];
        if start > 0 {
            // Pasted text can have Windows line breaks. A `\r` on its own is text and stays.
            part = part
                .strip_prefix("\r\n")
                .or_else(|| part.strip_prefix('\n'))
                .unwrap_or(part);
        }
        // Separators around a folded instruction don't warrant a blank prompt row.
        if first_prompt_line(part).is_some() {
            parts.push(part);
        }
        start = range.end;
    }
    parts
}

/// Only the first line of a prompt or notice carries its mark.
fn lines_into(rows: &mut Vec<Row>, lines: Vec<String>, mark: Mark, tone: Tone) {
    for (index, line) in lines.iter().enumerate() {
        let mark = if index == 0 { mark } else { Mark::None };
        rows.push(Row::host(mark, tone, line));
    }
}

/// What the fences around a reply line make of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// A line opening or closing a code block. Replies omit it, thoughts keep it.
    Fence,
    /// Inside a code block, so nothing in it is markup.
    Code,
    Text,
}

/// Which quote and code block each line of a reply is in, read in order from its first line.
///
/// One owner for both readers: the rows take a line with its tabs expanded, while the table scan
/// ([`super::table::find`]) needs it as written. If they disagreed about where a block ends, a table could swallow
/// lines the rows draw as code. A tab before a quote mark is layout here exactly because expansion turns it into spaces.
///
/// A fence isn't drawn, so mistaking a command fenced on one line for an opener would hide the command (R-Z6HX9).
/// An opening line can name the language, but can't repeat the fence character after the opening run. A closing
/// line holds only the run and optional whitespace.
#[derive(Default)]
pub(super) struct ReplyBlocks {
    /// The open code block.
    fence: Option<Fence>,
}

/// What a line has to match to end a code block.
struct Fence {
    /// The quote depth the block is in. A line with fewer quote marks ends it too.
    depth: usize,
    /// A tilde fence can show a backtick fence literally and vice versa.
    marker: char,
    /// The opening run sets the minimum length of the closing run, so a longer fence can hold a shorter one.
    run: usize,
}

impl ReplyBlocks {
    /// The next line's quote depth, its text without the quote marks, and its place.
    pub(super) fn read<'a>(&mut self, line: &'a str) -> (usize, &'a str, Place) {
        // An ordinary fence owns even a leading '>'. In a quoted fence only the enclosing
        // quote marks are layout, so a shell redirection inside it still reads literally.
        let mut body = line;
        let mut depth = 0;
        while self.fence.as_ref().is_none_or(|open| depth < open.depth)
            && let Some(after) = body.trim_start_matches([' ', '\t']).strip_prefix('>')
        {
            body = after.strip_prefix(' ').unwrap_or(after);
            depth += 1;
        }
        if self.fence.as_ref().is_some_and(|open| depth < open.depth) {
            self.fence = None;
        }
        let text = body.trim_start();
        // A line starting with neither marker gives a run of zero, which can't open or close a block.
        let marker = if text.starts_with('~') { '~' } else { '`' };
        let after = text.trim_start_matches(marker);
        let run = text.len() - after.len();
        let place = match &self.fence {
            Some(open) if marker == open.marker && run >= open.run && after.trim().is_empty() => {
                self.fence = None;
                Place::Fence
            }
            Some(_) => Place::Code,
            // Leave a command fenced on one line to the inline reader. Tildes there are literal.
            None if run >= 3 && !after.contains(marker) => {
                self.fence = Some(Fence { depth, marker, run });
                Place::Fence
            }
            None => Place::Text,
        };
        (depth, body, place)
    }
}

/// The tables found while the rows are laid out, for [`Layout`].
#[derive(Default)]
struct Tables {
    found: Vec<TableRows>,
    pending: bool,
}

/// A reply's rows, the first with the reply's mark: its markdown read as the module docs' "Markdown" says. A fence line
/// ([`ReplyBlocks`]) opens or closes a code block and is not drawn. An unclosed block runs to the end of its enclosing
/// quote or, outside a quote, the end of the reply. A reply consisting only of leading padding
/// contributes no rows, even once complete (R-Z072P).
///
/// Its tables go into `tables`. `end` is [`Transcript::reply_end`]'s answer. Returns whether the last row may still
/// become a table's delimiter.
fn reply_into(
    rows: &mut Vec<Row>,
    text: &str,
    folds: &HashMap<FoldKey, bool>,
    end: ReplyEnd,
    occurrence: u64,
    tables: &mut Tables,
) -> bool {
    tally::count(Stage::ReplyBytesParsed, text.len());
    let found = table::find(text, end == ReplyEnd::Over);
    let mut coming = found.tables.iter().peekable();
    let mut blocks = ReplyBlocks::default();
    let mut first = true;
    let breaks = text.matches('\n').count();
    for (number, (source, line)) in text.split('\n').zip(layout_lines(text)).enumerate() {
        let (depth, body, place) = blocks.read(&line);
        if place == Place::Fence {
            continue;
        }
        while coming.next_if(|table| table.lines.end <= number).is_some() {}
        let table = coming.peek().filter(|table| table.lines.contains(&number));
        let within = table.map(|table| number - table.lines.start);
        if within == Some(1) {
            // The delimiter. All it says is in the table's columns.
            continue;
        }
        // A newline can arrive before the first word. Skip padding here so the table scan and
        // the rows still agree on source offsets. Layout already expanded tabs. A wider trim
        // would hide characters such as U+0085 that the host text renderer spells out.
        if first
            && depth == 0
            && place == Place::Text
            && table.is_none()
            && body.bytes().all(|b| b == b' ')
        {
            continue;
        }
        let mark = if std::mem::take(&mut first) {
            Mark::Reply
        } else {
            Mark::None
        };
        let mut row = if let Some(table) = table {
            if within == Some(0) {
                let growing = !table.complete && end == ReplyEnd::Open;
                tables.found.push(TableRows {
                    id: TableId {
                        occurrence,
                        at: table.at,
                    },
                    // Every line but the delimiter is a row, since none of them can be a fence.
                    rows: rows.len()..rows.len() + table.lines.len() - 1,
                    columns: table.columns.clone(),
                    complete: table.complete,
                    growing,
                    arriving: growing && table.lines.end == breaks + 1,
                    tail: (!growing && table.lines.len() > 2 && table.lines.end == breaks + 1)
                        .then_some(text.len()),
                    indent: if table.lead == 0 {
                        0
                    } else {
                        body.len() - body.trim_start_matches(' ').len()
                    },
                });
            }
            // As in `layout_lines`, a `\r` goes only with the `\n` right after it. One that ends the text is shown.
            let shown = if number < breaks {
                source.strip_suffix('\r').unwrap_or(source)
            } else {
                source
            };
            let mut row = table_row(mark, shown, table, within == Some(0));
            // A literal line has nothing to open.
            // Keyed by the whole line, as below, so a line opened before its table formed stays open.
            if matches!(row.text, RowText::Cells { .. }) {
                row.disclosable(source, folds);
            }
            row
        } else if place == Place::Code {
            Row {
                block: Block::Code,
                ..Row::host(mark, Tone::Plain, body)
            }
        } else {
            let heading = heading(body);
            let spans = spans(heading.map_or(body, |(_, text)| text));
            let mut row = if let Some((level, _)) = heading {
                Row {
                    block: Block::Heading(level),
                    ..Row::with(
                        mark,
                        if level == 3 {
                            Tone::Plain
                        } else {
                            Tone::Heading
                        },
                        RowText::Markdown(spans),
                    )
                }
            } else if spans.is_empty()
                || matches!(spans.as_slice(), [span] if span.text == body && !span.literal_link)
            {
                Row::host(mark, Tone::Plain, body)
            } else {
                Row::with(mark, Tone::Plain, RowText::Markdown(spans))
            };
            row.disclosable(source, folds);
            row
        };
        row.indented = depth != 0;
        rows.push(row);
    }
    found.pending
}

/// The row of one line of `table`, read from the reply as it was written: unlike in prose a tab isn't layout here, and
/// shows as the escape it would be anywhere else in host text (R-67S0N). Only the table's own indentation is layout. The
/// view draws that beside the rows, so it isn't in them and no copy has it.
///
/// A line with more cells than there are columns has nowhere to put the rest. It stays as the agent typed it, because
/// dropping cells would hide output and moving them would misplace it.
fn table_row(mark: Mark, line: &str, table: &table::Table, heading: bool) -> Row {
    // A table never holds a code block, so its lines' quote marks don't depend on the lines above.
    let (_, body, _) = ReplyBlocks::default().read(line);
    let body = &body[table.lead..];
    let cells = table::cells(body);
    let text = if cells.len() > table.columns.len() {
        RowText::Host(body.to_owned())
    } else {
        RowText::Cells {
            cells: cells
                .into_iter()
                .map(|cell| cell_spans(&body[cell]))
                .collect(),
            links: within_link_limit(line),
        }
    };
    Row {
        block: if heading {
            Block::TableHead
        } else {
            Block::Table
        },
        ..Row::with(mark, Tone::Plain, text)
    }
}

/// A cell's text as [`spans`]. The backslash that kept a pipe in the cell is no part of it, inside code too, which is
/// how a cell can show a shell pipeline.
fn cell_spans(cell: &str) -> Vec<Span> {
    let mut runs = Vec::new();
    inline(
        &cell.replace("\\|", "|"),
        Inline {
            cell: true,
            ..Inline::default()
        },
        true,
        &mut runs,
    );
    runs
}

/// A Markdown heading's level and text without its markers. One to six `#` followed by a space
/// count as a heading. A hashtag and a seven-`#` line don't. The space may be a tab, which only a line read
/// before its tabs are expanded still has. Only the spaces and tabs around the text go: other whitespace, a lone `\r`
/// say, is not layout and has to reach the escaping (R-67S0N).
pub(super) fn heading(line: &str) -> Option<(u8, &str)> {
    let level = line.bytes().take_while(|&byte| byte == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    line[level..]
        .strip_prefix([' ', '\t'])
        .map(|text| (level as u8, text.trim_matches([' ', '\t'])))
}

/// Interpret only closed markup on this line. In particular, an incomplete destination in a
/// streaming reply mustn't be eaten by an emphasis marker or offered under its label.
fn spans(line: &str) -> Vec<Span> {
    let mut runs = Vec::new();
    inline(line, Inline::default(), true, &mut runs);
    runs
}

/// What surrounds a piece of text that [`inline`] reads.
#[derive(Clone, Copy, Default)]
struct Inline {
    strong: bool,
    italic: bool,
    /// It is in a table's cell.
    cell: bool,
}

/// Which delimiters of a line belong together, found once per line.
///
/// [`inline`] and [`emphasis_end`] have to agree on what a code span or a link covers, so both ask here. Everything is
/// keyed by its distance from the line's end, because both only ever hold a suffix of the line. Looking a partner up
/// also bounds the work: a crafted line full of openers without one would otherwise be searched to its end for each.
struct Pairs {
    /// From a `[` to the length of the text before its `]`.
    labels: HashMap<usize, usize>,
    /// The same for `(` and `)`. Parentheses inside a URL nest, so they belong to the destination around them.
    destinations: HashMap<usize, usize>,
    /// From the start of a run of backticks to the start of the next run of the same length.
    code: HashMap<usize, usize>,
}

impl Pairs {
    fn read(line: &str) -> Self {
        let mut code = HashMap::new();
        // Backwards, so that the last run seen of each length is the nearest one that can close.
        let mut nearest = HashMap::new();
        let mut before = line;
        while let Some(last) = before.rfind('`') {
            let start = before[..last].trim_end_matches('`').len();
            let run = last + 1 - start;
            if let Some(close) = nearest.insert(run, line.len() - start) {
                code.insert(line.len() - start, close);
            }
            before = &line[..start];
        }
        Self {
            labels: brackets(line, '[', ']'),
            destinations: brackets(line, '(', ')'),
            code,
        }
    }

    /// The length of the label whose `[` starts `rest`.
    fn label(&self, rest: &str) -> Option<usize> {
        self.labels.get(&rest.len()).copied()
    }

    /// The destination whose `(` starts `rest`, and what follows its `)`. The closing one may still arrive in a later
    /// chunk, and until then the whole link stays literal.
    fn destination<'a>(&self, rest: &'a str) -> Option<(&'a str, &'a str)> {
        let len = *self.destinations.get(&rest.len())?;
        Some((&rest[1..1 + len], &rest[len + 2..]))
    }

    /// The code between the run of backticks that starts `rest` and the next one of the same length, and what follows.
    /// Code that itself holds backticks is written between longer runs. Without a partner the whole run is text, and
    /// only what comes after it is returned.
    ///
    /// One space at each end is padding, which is how code can start or end with a backtick.
    fn code<'a>(&self, rest: &'a str) -> (Option<&'a str>, &'a str) {
        let after = rest.trim_start_matches('`');
        let Some(&close) = self.code.get(&rest.len()) else {
            return (None, after);
        };
        let run = rest.len() - after.len();
        let code = &after[..after.len() - close];
        let unpadded = code
            .strip_prefix(' ')
            .and_then(|code| code.strip_suffix(' '))
            .filter(|_| !code.trim_matches(' ').is_empty());
        (Some(unpadded.unwrap_or(code)), &after[code.len() + run..])
    }
}

/// Pair brackets by their distance from the end, with the length of what is between them. An unmatched opener (as in a
/// half-open range) mustn't hide a later pair.
fn brackets(line: &str, open: char, close: char) -> HashMap<usize, usize> {
    let mut stack = Vec::new();
    let mut lengths = HashMap::new();
    for (at, bracket) in line.match_indices([open, close]) {
        if bracket.starts_with(open) {
            stack.push(at);
        } else if let Some(start) = stack.pop() {
            lengths.insert(line.len() - start, at - start - 1);
        }
    }
    lengths
}

/// What follows a link that never closes, given what comes after its label. A space ends a possible destination, so
/// only the text up to there keeps its spelling, and the rest of the line reads as usual.
fn after_unfinished_link(dest: &str) -> &str {
    &dest[dest.find(char::is_whitespace).unwrap_or(dest.len())..]
}

/// Whether a lone `*` or `_` between `prev` and `inner` can start italics. A slash or query
/// separator before `_` is common in printed addresses, so only a few characters qualify.
fn opens_italic(prev: Option<char>, inner: &str, marker: &str) -> bool {
    prev.is_none_or(|c| c.is_whitespace() || "([{‘“'\"—".contains(c))
        && !inner.is_empty()
        && !inner.starts_with(char::is_whitespace)
        && !inner.starts_with(marker)
}

/// A marker inside code or a link belongs to that span. Looking for it in the raw
/// destination could cut a path in two, changing the text offered to the link recognizer.
/// For the same reason a stray `*` or `_`, as in `*.rs files *only*`, must not take the
/// closing marker of a later word.
///
/// An error means the opener is text. It holds the offset where the search gave up: another
/// opener, which any later closing marker belongs to, or the end of `inner`.
fn emphasis_end(inner: &str, marker: &str, pairs: &Pairs) -> Result<usize, usize> {
    let mut rest = inner;
    while let Some(at) = rest.find(['`', '[', '*', '_']) {
        rest = &rest[at..];
        let after = &rest[1..];
        if rest.starts_with('`') {
            rest = pairs.code(rest).1;
        } else if rest.starts_with('[')
            && let Some(len) = pairs.label(rest)
        {
            let tail = &after[len + 1..];
            rest = if tail.starts_with('(') {
                pairs
                    .destination(tail)
                    .map_or_else(|| after_unfinished_link(tail), |(_, tail)| tail)
            } else if marker == "**" {
                // As in `inline`, bold sees into brackets that start no link and italics don't.
                after
            } else {
                tail
            };
        } else if marker == "*" && rest.starts_with("**") {
            rest = &rest[2..];
        } else if let Some(tail) = rest.strip_prefix(marker) {
            let end = inner.len() - rest.len();
            let boundary = tail
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || ")]}’”'\"!?,:;—".contains(c))
                || tail
                    .strip_prefix('.')
                    .is_some_and(|s| s.is_empty() || s.starts_with(char::is_whitespace));
            if end > 0
                && (marker == "**" || (boundary && !inner[..end].ends_with(char::is_whitespace)))
            {
                return Ok(end);
            }
            if marker != "**" && opens_italic(inner[..end].chars().next_back(), tail, marker) {
                return Err(end);
            }
            rest = tail;
        } else {
            rest = after;
        }
    }
    Err(inner.len())
}

/// At most one level of each weight and slant. This bounds recursion independently of agent text.
/// Backticks and link syntax consume their contents as a unit, punctuation and all.
/// With `links` off, keep even a well-formed link literal, including any emphasis inside its label.
fn inline(line: &str, within: Inline, links: bool, runs: &mut Vec<Span>) {
    let Inline {
        strong,
        italic,
        cell,
    } = within;
    let mut rest = line;
    let plain = |s: &str| Span {
        text: s.into(),
        strong,
        italic,
        ..Default::default()
    };
    let mut start = 0;
    let pairs = Pairs::read(line);
    // A lone `*` or `_` in a subscript such as `a[_]` is text, often part of an address, so
    // italics never start before this offset, the end of the last bracket that starts no link.
    let mut bracket_end = 0;
    // A search that fails covers every opener of the same kind up to where it stopped, so none
    // before these offsets is tried. Otherwise a crafted line could be rescanned for each star.
    let (mut skip_bold, mut skip_star, mut skip_underscore) = (0, 0, 0);
    while let Some(ch) = rest.chars().next() {
        let at = line.len() - rest.len();
        let after = &rest[ch.len_utf8()..];
        let prev = line[..at].chars().next_back();
        let mut emit = |span: Span| {
            if start < at {
                runs.push(plain(&line[start..at]));
            }
            runs.push(span);
        };
        if ch == '`' {
            let (code, tail) = pairs.code(rest);
            rest = tail;
            let Some(code) = code else {
                continue;
            };
            emit(Span {
                code: true,
                ..plain(code)
            });
        } else if ch == '['
            && let Some(len) = pairs.label(rest)
        {
            let label = &after[..len];
            // Only a destination makes this a link. Agents also bracket severities and lists of
            // code, whose own bold and code still count, so step past the bracket alone.
            let dest = &after[len + 1..];
            if !dest.starts_with('(') {
                bracket_end = bracket_end.max(at + 1 + len);
                rest = after;
                continue;
            }
            let Some((target, tail)) = pairs.destination(dest) else {
                rest = after_unfinished_link(dest);
                let end = line.len() - rest.len();
                emit(Span {
                    literal_link: true,
                    ..plain(&line[at..end])
                });
                start = end;
                continue;
            };
            rest = tail;
            if !links || prev == Some('!')
                || label.trim().is_empty()
                || label.contains('[')
                || target.is_empty()
                || target.contains(char::is_whitespace)
                || target.contains(['<', '>'])
                // The agent wrote a backslash there, so this isn't the address it wrote.
                || (cell && target.contains('|'))
            {
                emit(Span {
                    literal_link: true,
                    ..plain(&line[at..line.len() - rest.len()])
                });
                start = line.len() - rest.len();
                continue;
            }
            // Compare what the label shows. A backtick-quoted file name often already
            // spells out the entire target, so there is nothing for a click to reveal.
            let mut span = plain(label);
            for marker in ["`", "**", "*", "_"] {
                if let Some(text) = label
                    .strip_prefix(marker)
                    .and_then(|s| s.strip_suffix(marker))
                    && !text.trim().is_empty()
                    && !text.contains(marker)
                {
                    span.text = text.into();
                    span.code = marker == "`";
                    span.strong |= marker == "**";
                    span.italic |= matches!(marker, "*" | "_");
                    break;
                }
            }
            span.target = (span.text != target).then(|| target.into());
            emit(span);
        } else if matches!(ch, '*' | '_') {
            let bold = rest.starts_with("**");
            let (marker, skip_to) = if bold {
                ("**", &mut skip_bold)
            } else if ch == '*' {
                ("*", &mut skip_star)
            } else {
                ("_", &mut skip_underscore)
            };
            let inner = &rest[marker.len()..];
            let can_open = if bold {
                !strong
            } else {
                !italic && at >= bracket_end && opens_italic(prev, inner, marker)
            };
            if !can_open || at < *skip_to || inner.starts_with(marker) {
                rest = inner;
                continue;
            }
            let end = match emphasis_end(inner, marker, &pairs) {
                Ok(end) => end,
                Err(stopped) => {
                    *skip_to = at + marker.len() + stopped;
                    rest = inner;
                    continue;
                }
            };
            if start < at {
                runs.push(plain(&line[start..at]));
            }
            let within = Inline {
                strong: strong || bold,
                italic: italic || !bold,
                cell,
            };
            inline(&inner[..end], within, links, runs);
            rest = &inner[end + marker.len()..];
        } else {
            rest = after;
            continue;
        }
        start = line.len() - rest.len();
    }
    if start < line.len() {
        runs.push(plain(&line[start..]));
    }
}

/// The lines of agent text as a row shows them: the stream's own layout ([`layout_lines`]), shared with the
/// supervisor so a diff it reduces to what is drawn splits its lines exactly as rows do. The host-text
/// escaping only ever meets characters that are not layout (see "Rows" in the module docs).
pub(crate) use farhelm_proto::direct_agent::layout_lines;

/// Only exceptional endings need a line unconditionally. Layout adds one for an empty normal turn
/// ([`Transcript::ends_empty`]). A superseded turn stays quiet even if empty, and so does a blocked one, whose warning
/// already says why nothing came of it (R-P2FZ3).
fn stop_line(reason: StopReason) -> Option<(Tone, &'static str)> {
    match reason {
        StopReason::EndTurn | StopReason::Superseded | StopReason::Blocked => None,
        StopReason::MaxTokens => {
            Some((Tone::Warning, "The turn ended at the model's output limit"))
        }
        StopReason::MaxTurnRequests => {
            Some((Tone::Warning, "The turn ended at the agent's request limit"))
        }
        StopReason::Refusal => Some((Tone::Error, "The model refused to continue")),
        // Antigravity can end commands left running across turns (R-7SXR6). A cancellation
        // tells us the turn ended, but it doesn't identify which commands stopped.
        StopReason::Cancelled => Some((
            Tone::Warning,
            "Turn cancelled. Commands started in earlier turns may have stopped too.",
        )),
        StopReason::Error => Some((Tone::Error, "The turn failed")),
    }
}

/// The line for a turn that ended normally with nothing to show for it, which says that it is over.
fn empty_end(elapsed: Option<Duration>) -> String {
    let words = "Turn complete";
    match elapsed {
        Some(span) => format!("{words} · {}", work::compact(span)),
        None => words.to_owned(),
    }
}

// ---- Rows ----------------------------------------------------------------------------------------------------------

/// What a row's 2-cell gutter shows: the design's status column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    None,
    /// The user's prompt (`›`).
    Prompt,
    /// The agent's reply (`●`).
    Reply,
    /// Running and failed calls use both gutter cells so the disclosure remains visible.
    Running {
        open: bool,
    },
    Failed {
        open: bool,
    },
    /// A drawer, open (`▾`) or folded (`▸`).
    Fold {
        open: bool,
    },
    /// An answered permission request's record (`✓`).
    Answered,
    /// A notice (`·`).
    Notice,
}

impl Mark {
    /// The mark fits the two-cell gutter independently of the length of the title.
    pub(crate) fn glyph(self) -> &'static str {
        match self {
            Mark::None => " ",
            Mark::Prompt => "›",
            Mark::Reply => "●",
            Mark::Running { open: true } => "▾◔",
            Mark::Running { open: false } => "▸◔",
            Mark::Failed { open: true } => "▾×",
            Mark::Failed { open: false } => "▸×",
            Mark::Fold { open: true } => "▾",
            Mark::Fold { open: false } => "▸",
            Mark::Answered => "✓",
            Mark::Notice => "·",
        }
    }
}

/// A row's color role, which the view maps onto the terminal's palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    Plain,
    Dim,
    Prompt,
    Tool,
    Added,
    Removed,
    Warning,
    Error,
    /// A markdown heading in a reply.
    Heading,
}

/// A sent prompt's lines and attachments share a band. Replies can have headings, code blocks and tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Block {
    Text,
    Prompt,
    /// The heading level sets weight and spacing without putting the hashes in the copied text.
    Heading(u8),
    Code,
    TableHead,
    /// A row of a table's body.
    Table,
}

/// A run of a Markdown line with its markers removed. Only app punctuation
/// separating a label from its destination can split the escaped host value (R-Z6HX9).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Span {
    pub(super) text: String,
    pub(super) strong: bool,
    pub(super) italic: bool,
    pub(super) code: bool,
    /// Unfinished and unsupported links retain their spelling through the later path pass.
    pub(super) literal_link: bool,
    /// Only a differing destination needs a disclosure. An address naming itself is ordinary printed text.
    pub(super) target: Option<String>,
}

/// Whether a label among `runs` stands for a destination it doesn't show.
pub(super) fn hides_target(runs: &[Span]) -> bool {
    runs.iter().any(|span| span.target.is_some())
}

/// A real subsecond span can read 0:00. An absent or backwards measurement must stay distinguishable.
fn duration(start: Option<u64>, finish: Option<u64>) -> Option<Duration> {
    let start = start.filter(|&ms| ms != 0)?;
    finish?.checked_sub(start).map(Duration::from_millis)
}

/// The clock-independent part of a row's timing. Unix milliseconds for instants that age as the
/// viewer's clock advances, fixed durations for work that ended. A clock tick never changes a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Timing {
    Reply(u64),
    /// When a form stopped waiting. It ages like a reply.
    Settled(u64),
    ToolStarted(u64),
    Tool(Duration),
    Turn(Duration),
    Waited(Duration),
}

/// One drawn row. Its text is host text (`host`) unless the app wrote it (`app`); `prefix` and `suffix` are the app's
/// own words around it, and `suffix_host` a host value after the suffix (an answer's option label).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    /// Live item and line within it. The cut marker has no item and controls have their own identities.
    pub(super) source: Option<(u64, usize)>,
    /// Within a prompt with recordings, the line in `source` restarts at each attachment.
    pub(super) attachment: Option<usize>,
    pub(crate) mark: Mark,
    pub(crate) tone: Tone,
    pub(crate) prefix: &'static str,
    pub(crate) text: RowText,
    /// Only the first changed line on each side can be cut inside (R-BGGMT).
    /// A path at either edge could point at an unrelated file (R-NFHM0).
    pub(super) excerpt: bool,
    pub(crate) suffix: Option<(&'static str, Option<String>)>,
    /// A right-aligned stat, dim unless it reports a failure.
    pub(super) stat: Option<RowStat>,
    /// A separate label, omitted when the measurement is unavailable. It never moves a selection.
    pub(super) timing: Option<Timing>,
    /// The drawer this row heads, which a press on it folds or opens.
    pub(crate) drawer: Option<DrawerHead>,
    /// A possible disclosure changes this line in place. Keep its item and line identity for scroll anchoring.
    pub(crate) line: Option<(FoldKey, bool)>,
    /// Drawn one gutter further in for drawer bodies and reply quotes.
    pub(crate) indented: bool,
    /// Part of open work, so the view sets it off from the conversation around it.
    pub(super) nested: bool,
    /// The block the row is part of.
    pub(crate) block: Block,
}

/// The drawer a row heads, as that row drew it: a press on the head hands both to [`Transcript::toggle`], so the
/// click flips the drawer the user saw from the state they saw it in, even where another drawer shares its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DrawerHead {
    /// Stable across live layout changes, even when multiple items share this fold key.
    pub(crate) occurrence: u64,
    /// Two recordings can head drawers in the same occurrence.
    pub(super) attachment: Option<usize>,
    /// On a tail toggle, the number of body lines above the preview.
    /// Zero keeps the collapse control at the top of an expanded tail.
    pub(super) tail: Option<usize>,
    pub(crate) key: FoldKey,
    /// The choice the reader saw, even if a finish arrives before the click.
    pub(crate) open: bool,
}

/// A row's main text and who wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowText {
    /// The app's own words.
    App(String),
    /// The heading of a stretch of work, in parts, since how much of it shows depends on the pane's width.
    Work(Summary),
    /// Host or agent text, drawn escaped.
    Host(String),
    /// An attachment's host path, spaces and all. Only the whole of it may offer a link (R-NFHM0).
    Path(String),
    /// The basename belongs to a label. Only the separate full path may offer a link.
    Recording { path: String, duration_ms: u64 },
    /// The spans style one reply line. Escape the line as a whole so changing emphasis inside a link cannot
    /// separate it from an adjacent escape.
    Markdown(Vec<Span>),
    /// A table row, each cell its own line of spans. Nothing in one cell can affect how another is read. Cells the
    /// agent left out at the end aren't here, so a row costs what it holds however many columns the table has.
    Cells {
        cells: Vec<Vec<Span>>,
        /// The whole line was short enough to look for printed links in. Its cells may be, one by one, when it wasn't.
        links: bool,
    },
}

impl Row {
    /// Mark candidates cheaply. Whether a path actually qualifies depends on the whole
    /// escaped line. Only the cached sentence does that work, once per changed row.
    fn disclosable(&mut self, source: &str, folds: &HashMap<FoldKey, bool>) {
        if source.contains('/')
            || match &self.text {
                RowText::Markdown(runs) => hides_target(runs),
                RowText::Cells { cells, .. } => cells.iter().any(|runs| hides_target(runs)),
                RowText::App(_)
                | RowText::Work(_)
                | RowText::Host(_)
                | RowText::Path(_)
                | RowText::Recording { .. } => false,
            }
        {
            let key = FoldKey::Line(source.to_owned());
            let open = folds.contains_key(&key);
            self.line = Some((key, open));
        }
    }

    /// An attachment's own path. Alone it always draws in full, as in an opened recording (R-MQKCY).
    /// The `attached` row can shorten it once it is made [`Self::disclosable`].
    fn path(path: &str) -> Row {
        Row::with(Mark::None, Tone::Dim, RowText::Path(path.to_owned()))
    }

    /// A row of the app's own words.
    fn app(mark: Mark, tone: Tone, words: impl Into<String>) -> Row {
        Row::with(mark, tone, RowText::App(words.into()))
    }

    /// A row of host text.
    fn host(mark: Mark, tone: Tone, text: &str) -> Row {
        Row::with(mark, tone, RowText::Host(text.to_owned()))
    }

    fn with(mark: Mark, tone: Tone, text: RowText) -> Row {
        Row {
            source: None,
            attachment: None,
            mark,
            tone,
            prefix: "",
            text,
            suffix: None,
            stat: None,
            timing: None,
            drawer: None,
            line: None,
            indented: false,
            nested: false,
            excerpt: false,
            block: Block::Text,
        }
    }

    fn prefixed(mut self, prefix: &'static str) -> Row {
        self.prefix = prefix;
        self
    }

    fn suffixed_app(mut self, words: &'static str) -> Row {
        self.suffix = Some((words, None));
        self
    }

    fn suffixed_host(mut self, words: &'static str, host: &str) -> Row {
        self.suffix = Some((words, Some(host.to_owned())));
        self
    }

    /// A completed call without output needs no space between its title and clock.
    fn stat(mut self, stat: RowStat) -> Row {
        self.stat = (stat != RowStat::default()).then_some(stat);
        self
    }

    /// Check the complete label separately from the selected text and clipboard.
    #[cfg(test)]
    pub(super) fn stat_text(&self) -> Option<String> {
        self.stat.as_ref().map(RowStat::text)
    }

    fn timed(mut self, timing: Option<Timing>) -> Row {
        self.timing = timing;
        self
    }

    fn drawer(mut self, key: FoldKey, open: bool, occurrence: u64) -> Row {
        self.drawer = Some(DrawerHead {
            attachment: None,
            tail: None,
            key,
            open,
            occurrence,
        });
        self
    }

    fn indented(mut self) -> Row {
        self.indented = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::direct_agent::{PermissionOption, PermissionOptionKind};

    /// A space or blank line after dictation mustn't add an empty row. Keep whitespace
    /// around real text so expanding the recording leaves the user's words alone.
    #[test]
    fn recording_separators_get_no_prompt_row() {
        let recordings = [PromptRecording {
            attachment: 0,
            duration_ms: 6000,
            instruction: Some(0..6),
        }];
        assert!(prompt_parts("Listen \n\n", &recordings).is_empty());
        assert_eq!(prompt_parts("Listen\u{85}", &recordings), ["\u{85}"]);
        assert_eq!(prompt_parts("Listen\n  mine ", &recordings), ["  mine "]);
        assert_eq!(prompt_parts("Listen\r\nmine", &recordings), ["mine"]);
        assert_eq!(prompt_parts("Listen\rmine", &recordings), ["\rmine"]);
    }

    /// A fold can put a control at a new line end. It must still separate a
    /// file name from a clickable path, even if it is the only visible text.
    #[test]
    fn recording_boundary_keeps_a_bare_carriage_return() {
        let recordings = [PromptRecording {
            attachment: 0,
            duration_ms: 6000,
            instruction: Some(1..7),
        }];
        assert_eq!(prompt_parts("\rListen", &recordings), ["\r"]);
        assert_eq!(layout_lines("notes.md\r"), ["notes.md\r"]);
        assert_eq!(layout_lines("notes.md\r\n"), ["notes.md"]);
    }

    /// A list entry with its own ID even when two neighboring texts happen to match.
    fn lost_prompt(index: usize, text: String) -> Undelivered {
        Undelivered {
            prompt_id: index.to_string(),
            synthetic: false,
            text: Some(text),
            attachments: Vec::new(),
            missing_files: 0,
            uncertain: false,
            after: After::First,
        }
    }

    /// Live updates can spill the list without a new snapshot. Count the oldest
    /// entries out by ID, including when every one of them has the same text.
    #[test]
    fn the_129th_undelivered_prompt_evicts_only_the_oldest() {
        let mut transcript = Transcript::default();
        let full = (0..128).map(|i| lost_prompt(i, "repeat".into())).collect();
        assert!(transcript.remember(full));
        assert_eq!(transcript.undelivered().len(), 128);
        assert!(transcript.remember(vec![lost_prompt(128, "repeat".into())]));
        let ids = transcript
            .undelivered()
            .iter()
            .map(|entry| entry.prompt_id.clone())
            .collect::<Vec<_>>();
        assert_eq!(ids, (1..=128).map(|id| id.to_string()).collect::<Vec<_>>());
        assert!(!transcript.remember(vec![lost_prompt(1, "other".into())]));
        assert_eq!(transcript.undelivered().len(), 128);
    }

    /// Nineteen ordinary submissions consume less than a MiB as raw text.
    /// Their escaped JSON crosses the limit on the last addition. The GUI
    /// must evict exactly the oldest, matching the host's byte accounting.
    #[test]
    fn recall_eviction_counts_encoded_bytes() {
        let mut entries = (0..19)
            .map(|i| lost_prompt(i, "\n".repeat(29_000)))
            .collect::<Vec<_>>();
        assert!(undelivered_bytes(&entries[..18]) <= DIRECT_AGENT_MAX_UNDELIVERED_BYTES);
        assert!(undelivered_bytes(&entries[1..]) <= DIRECT_AGENT_MAX_UNDELIVERED_BYTES);
        assert!(undelivered_bytes(&entries) > DIRECT_AGENT_MAX_UNDELIVERED_BYTES);
        let last = entries.pop().unwrap();
        let mut transcript = Transcript::default();
        assert!(transcript.remember(entries));
        assert!(transcript.remember(vec![last]));
        assert_eq!(transcript.undelivered().len(), 18);
        assert_eq!(transcript.undelivered()[0].prompt_id, "1");
        assert_eq!(transcript.undelivered()[17].prompt_id, "18");
    }

    /// Every snapshot shows the same run, so applying one after another is an ordinary reattach.
    fn snapshot(transcript: Vec<DirectAgentOutput>) -> DirectAgentOutput {
        DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
            phase: DirectAgentPhase::Ready,
            run: FailedRun::Id([7; 16]),
            conversation: 0,
            unexpected_reset: false,
            meta: SessionMeta::default(),
            plan: Vec::new(),
            turn: None,
            pending_permissions: Vec::new(),
            pending_questions: Vec::new(),
            unread_prompts: Vec::new(),
            queued_prompts: Vec::new(),
            subagents: Default::default(),
            pending: None,
            transcript,
            earlier_omitted: false,
        }))
    }

    /// The supervisor's relay of a prompt `text` with no attachments, as it sends the prompt to the agent.
    fn prompt(text: &str) -> DirectAgentOutput {
        DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: text.into(),
            attachments: Vec::new(),
            recordings: Vec::new(),
            prompt_id: None,
        }
    }

    /// Each call represents a distinct thought. Use thought_chunk when simulating streaming.
    fn thought(text: &str) -> DirectAgentOutput {
        thought_chunk(
            &format!("t{}", crate::direct_agent::tests::next_revision()),
            text,
        )
    }

    /// Two chunks with the same ID belong together, even across notices.
    fn thought_chunk(id: &str, text: &str) -> DirectAgentOutput {
        DirectAgentOutput::ThoughtDelta {
            item_id: id.into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: text.into(),
        }
    }

    fn read_call(id: &str) -> DirectAgentOutput {
        DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: id.into(),
            kind: ToolKind::Read,
            title: "src/main.rs".into(),
            locations: Vec::new(),
            body: vec![ToolBody::Text {
                text: "fn main() {}\n".into(),
            }],
        }
    }

    fn finished(id: &str) -> DirectAgentOutput {
        DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: None,
            id: id.into(),
            outcome: ToolOutcome::Completed,
            body: None,
        }
    }

    /// Inspect the timed rows in reading order, including repeated drawers and excluding folded members.
    fn timings(t: &mut Transcript) -> Vec<Timing> {
        inside(t).into_iter().filter_map(|row| row.timing).collect()
    }

    /// The rows with all work open and its own headings left out, for a test of what is inside work and not of how that
    /// folds ([`work`] has those). It opens the work the way a click does, so calls that join later show too.
    fn inside(t: &mut Transcript) -> Vec<Row> {
        let work = |row: &Row| {
            let head = row.drawer.clone()?;
            matches!(head.key, FoldKey::WorkGroup(_)).then_some(head)
        };
        for head in t.rows().iter().filter_map(work) {
            if !head.open {
                t.toggle(&head.key, false);
            }
        }
        let mut rows = t.rows();
        rows.retain(|row| work(row).is_none());
        rows
    }

    /// Use a stop with a visible record even when the measurement is missing.
    fn cancelled_turn(finished_at_ms: Option<u64>) -> DirectAgentOutput {
        DirectAgentOutput::TurnFinished {
            turn: 1,
            stop_reason: StopReason::Cancelled,
            finished_at_ms,
        }
    }

    /// Why: an end the user can't see looks like a turn that still runs. Only a row that tells the reader something they
    /// don't know may count as new output, and `Turn complete` doesn't (R-Q76YA).
    ///
    /// Spec: a turn that ended normally with nothing to show has one quiet row, with its time if that is known. After a
    /// reply it has none. A cancellation, refusal, limit or error always has one, whatever is known of its time. No
    /// start has a row. The quiet row is left out of the count of new lines, and the others are in it.
    /// With or without a time, cancellation names the risk to earlier commands without claiming they stopped.
    #[test]
    fn turn_boundaries_only_draw_an_empty_or_an_exceptional_end() {
        use StopReason::*;
        for (reason, end, tone) in [
            (EndTurn, None, Tone::Dim),
            (EndTurn, Some(1010), Tone::Dim),
            (MaxTokens, None, Tone::Warning),
            (MaxTurnRequests, None, Tone::Warning),
            (Cancelled, None, Tone::Warning),
            (Cancelled, Some(1010), Tone::Warning),
            (Refusal, None, Tone::Error),
            (Error, None, Tone::Error),
        ] {
            let mut t = Transcript::default();
            t.apply(DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 10,
            });
            assert!(t.rows().is_empty());
            t.apply(DirectAgentOutput::TurnFinished {
                turn: 1,
                stop_reason: reason,
                finished_at_ms: end,
            });
            let rows = t.rows();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].tone, tone);
            let span = end.map(|_| Timing::Turn(Duration::from_secs(1)));
            if reason == EndTurn {
                let words = ["Turn complete", "Turn complete · 1s"][usize::from(end.is_some())];
                assert_eq!(texts(&rows), [words]);
                assert_eq!(rows[0].timing, None, "the words say it");
            } else {
                assert_eq!(rows[0].timing, span);
            }
            if reason == Cancelled {
                assert_eq!(
                    texts(&rows),
                    ["Turn cancelled. Commands started in earlier turns may have stopped too."]
                );
            }
            assert_eq!(t.fold_rows(), isize::from(reason == EndTurn));
        }
        let mut answered = Transcript::default();
        for event in [
            DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 10,
            },
            DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: "reply".into(),
            },
            DirectAgentOutput::TurnFinished {
                turn: 1,
                stop_reason: EndTurn,
                finished_at_ms: Some(1010),
            },
        ] {
            answered.apply(event);
        }
        assert_eq!(texts(&answered.rows()), ["reply"]);
    }

    /// A tool can keep a turn open long past the first answer. Each block ages from its latest
    /// text, and an undated chunk clears only its own block's age.
    #[test]
    fn a_reply_ages_from_its_latest_chunk_even_during_the_turn() {
        let delta = |id: &str, observed_at_ms| DirectAgentOutput::AssistantTextDelta {
            item_id: id.into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: "line\n".into(),
            observed_at_ms,
        };
        let mut t = Transcript::default();
        t.apply(DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 1,
        });
        t.apply(delta("reply1", Some(5)));
        assert_eq!(timings(&mut t), [Timing::Reply(5)]);
        t.apply(delta("reply1", Some(9)));
        assert_eq!(timings(&mut t), [Timing::Reply(9)]);
        t.apply(read_call("a"));
        assert_eq!(timings(&mut t), [Timing::Reply(9)]);
        t.apply(delta("reply2", Some(14)));
        t.apply(delta("reply2", None));
        assert_eq!(timings(&mut t), [Timing::Reply(9)]);
        t.apply(read_call("b"));
        t.apply(delta("reply3", Some(22)));
        assert_eq!(timings(&mut t), [Timing::Reply(9), Timing::Reply(22)]);
        t.apply(cancelled_turn(Some(30)));
        assert_eq!(
            timings(&mut t),
            [
                Timing::Reply(9),
                Timing::Reply(22),
                Timing::Turn(Duration::from_millis(29))
            ]
        );
    }

    /// The start and gap notice can both fall outside a snapshot. Only the supervisor knows whether
    /// the retained turn ran continuously. Its original time still names the turn in either case.
    #[test]
    fn the_same_cut_history_can_have_a_continuous_or_an_uncertain_turn() {
        for uncertain in [false, true] {
            let DirectAgentOutput::Snapshot(mut cut) = snapshot(vec![thought("suffix")]) else {
                unreachable!()
            };
            cut.earlier_omitted = true;
            cut.turn = Some(ActiveTurn {
                turn: 1,
                started_at_ms: 25,
                uncertain,
            });
            let mut t = Transcript::default();
            t.apply(DirectAgentOutput::Snapshot(cut));
            let current = t.turn().expect("active after the cut");
            assert_eq!((current.started_at_ms, current.uncertain), (25, uncertain));
            t.apply(cancelled_turn(Some(30)));
            assert_eq!(
                t.rows().last().unwrap().timing,
                (!uncertain).then_some(Timing::Turn(Duration::from_millis(5)))
            );
        }
    }

    /// Losing a possible answer needn't leave a gap row. Both loss signals must survive a local
    /// trim, whereas a warning alone leaves an otherwise continuous turn measurable.
    #[test]
    fn a_trim_does_not_change_whether_a_turn_can_be_timed() {
        for (event, uncertain) in [
            (DirectAgentOutput::OutputGap { omitted: None }, true),
            (DirectAgentOutput::TurnUncertain { turn: 1 }, true),
            (notice(NoticeKind::Warning, "warning"), false),
        ] {
            let mut t = Transcript::default();
            t.apply(DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 10,
            });
            t.apply(event);
            t.apply(thought(&"x".repeat(MAX_ITEM_BYTES + 1)));
            assert!(t.earlier_omitted());
            assert!(matches!(t.items(), [Item::Thought { .. }]));
            assert_eq!(t.turn().unwrap().uncertain, uncertain);
            t.apply(cancelled_turn(Some(20)));
            assert_eq!(
                t.rows().last().unwrap().timing,
                (!uncertain).then_some(Timing::Turn(Duration::from_millis(10)))
            );
        }
    }

    /// An undated synthetic cancellation and a clock going backwards must both differ from two
    /// genuine observations in the same millisecond.
    #[test]
    fn only_measured_nonnegative_turn_spans_are_shown() {
        for (started_at_ms, end, elapsed) in [
            (0, Some(10), None),
            (10, None, None),
            (10, Some(9), None),
            (10, Some(10), Some(Duration::ZERO)),
        ] {
            let mut t = Transcript::default();
            t.apply(DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms,
            });
            t.apply(cancelled_turn(end));
            assert_eq!(t.rows().last().unwrap().timing, elapsed.map(Timing::Turn));
        }
    }

    /// Repeated start reports make more drawers, but only one clock. A cut before the original
    /// start loses the measurement, and a duplicate finish can't supply or revise one.
    #[test]
    fn a_running_tool_keeps_its_first_start_and_first_finish() {
        let mut first = read_call("x");
        let DirectAgentOutput::ToolCallStarted { started_at_ms, .. } = &mut first else {
            unreachable!()
        };
        *started_at_ms = Some(100);
        let end = |ms| DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            id: "x".into(),
            outcome: ToolOutcome::Completed,
            body: None,
            finished_at_ms: Some(ms),
        };
        let mut t = Transcript::default();
        t.apply(first.clone());
        t.apply(read_call("x"));
        assert_eq!(timings(&mut t), [Timing::ToolStarted(100)]);
        t.apply(end(123));
        t.apply(DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            id: "x".into(),
            outcome: ToolOutcome::Failed,
            body: None,
            finished_at_ms: Some(200),
        });
        assert!(
            matches!(t.items().last(), Some(Item::Tool(call)) if call.outcome == Some(ToolOutcome::Failed))
        );
        assert_eq!(timings(&mut t), [Timing::Tool(Duration::from_millis(23))]);
        t.apply(snapshot(vec![read_call("x"), end(123)]));
        assert!(timings(&mut t).is_empty());
        t.apply(snapshot(vec![read_call("x"), finished("x")]));
        assert!(timings(&mut t).is_empty(), "first reported complete");
        t.apply(snapshot(vec![first.clone(), finished("x"), end(123)]));
        assert!(timings(&mut t).is_empty(), "undated finish came first");
        t.apply(snapshot(vec![read_call("x"), first.clone(), end(123)]));
        assert_eq!(timings(&mut t), [Timing::Tool(Duration::from_millis(23))]);
        t.apply(snapshot(vec![
            first.clone(),
            DirectAgentOutput::OutputGap { omitted: None },
            end(123),
        ]));
        assert!(
            timings(&mut t).is_empty(),
            "the call could have ended in the gap"
        );
        for loss in [
            DirectAgentOutput::TurnUncertain { turn: 1 },
            DirectAgentOutput::Exited {
                code: Some(0),
                signal: None,
            },
        ] {
            let mut live = Transcript::default();
            live.apply(DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 1,
            });
            live.apply(first.clone());
            live.apply(loss);
            assert!(timings(&mut live).is_empty());
        }
    }

    /// Replaying a loss marker must retire earlier activity and open timers without erasing
    /// finished measurements or later calls (R-MG4R6, R-6A50T).
    #[test]
    fn a_replayed_loss_warning_invalidates_only_work_open_at_the_loss() {
        let timed = |id: &str| {
            let mut event = read_call(id);
            if let DirectAgentOutput::ToolCallStarted { started_at_ms, .. } = &mut event {
                *started_at_ms = Some(10);
            }
            event
        };
        let mut t = Transcript::default();
        let mut events = vec![
            timed("old"),
            DirectAgentOutput::ToolCallFinished {
                exit_code: None,
                diff_totals: None,
                omitted_parts: 0,
                id: "old".into(),
                outcome: ToolOutcome::Completed,
                body: None,
                finished_at_ms: Some(20),
            },
            timed("open"),
            thought("thinking"),
            notice(NoticeKind::Warning, "ordinary"),
        ];
        t.apply(snapshot(events.clone()));
        assert!(matches!(t.operation(), Operation::Tool { .. }));
        assert!(timings(&mut t).contains(&Timing::ToolStarted(10)));
        events.push(notice(NoticeKind::OutputLost, "lost"));
        t.apply(snapshot(events.clone()));
        assert_eq!(t.operation(), Operation::Working);
        assert_eq!(timings(&mut t), [Timing::Tool(Duration::from_millis(10))]);
        events.push(timed("later"));
        t.apply(snapshot(events));
        assert!(matches!(t.operation(), Operation::Tool { call, more: 0 } if call.id == "later"));
        assert_eq!(
            timings(&mut t),
            [
                Timing::Tool(Duration::from_millis(10)),
                Timing::ToolStarted(10)
            ]
        );
    }

    /// A pending request survives a cut independently of the transcript. Its withdrawal ends the
    /// wait without implying that the user selected an answer.
    #[test]
    fn a_withdrawn_approval_can_time_the_wait_across_a_cut() {
        let mut request = asked("r", "run", "allow");
        request.requested_at_ms = Some(15);
        let mut live = Transcript::default();
        live.apply(DirectAgentOutput::PermissionRequested(request.clone()));
        live.apply(DirectAgentOutput::PermissionResolved {
            request_id: "r".into(),
            outcome: PermissionOutcome::Selected {
                option_id: "allow".into(),
            },
            resolved_at_ms: Some(30),
        });
        assert_eq!(
            timings(&mut live),
            [Timing::Waited(Duration::from_millis(15))]
        );
        for (resolved_at_ms, expected) in [(Some(25), Some(10)), (Some(14), None), (None, None)] {
            let DirectAgentOutput::Snapshot(mut cut) = snapshot(vec![]) else {
                unreachable!()
            };
            cut.earlier_omitted = true;
            cut.pending_permissions.push(request.clone());
            let mut t = Transcript::default();
            t.apply(DirectAgentOutput::Snapshot(cut));
            assert_eq!(t.ask(), Some(&request));
            t.apply(DirectAgentOutput::PermissionResolved {
                request_id: "r".into(),
                outcome: PermissionOutcome::Cancelled,
                resolved_at_ms,
            });
            assert!(matches!(
                t.items(),
                [Item::Permission {
                    answer: Answer::Withdrawn,
                    ..
                }]
            ));
            assert_eq!(
                t.rows()
                    .last()
                    .expect("resolution follows the cut marker")
                    .timing,
                expected.map(|ms| Timing::Waited(Duration::from_millis(ms)))
            );
        }
    }

    /// Click the row the model actually offers, including the drawn state a late click carries back.
    fn toggle_row(transcript: &mut Transcript, index: usize) {
        let head = inside(transcript)[index]
            .drawer
            .clone()
            .expect("clickable row");
        transcript.toggle(&head.key, head.open);
    }

    /// Command `id`, running. Its title and its one line of output both look like an exit status, which nothing may
    /// read as one (R-K9N6P).
    fn command(id: &str) -> DirectAgentOutput {
        DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: Some(10),
            id: id.into(),
            kind: ToolKind::Execute,
            title: "exit 0".into(),
            locations: vec![],
            body: vec![ToolBody::Text {
                text: "exit code: 0".into(),
            }],
        }
    }

    fn ended(id: &str, outcome: ToolOutcome) -> DirectAgentOutput {
        DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: Some(20),
            id: id.into(),
            outcome,
            body: None,
        }
    }

    /// The same events as they arrive live and as a snapshot replays them. The defaults must agree (R-F20D9).
    fn live_and_replayed(events: &[DirectAgentOutput]) -> [Transcript; 2] {
        let mut live = Transcript::default();
        for event in events {
            live.apply(event.clone());
        }
        let mut replayed = Transcript::default();
        replayed.apply(snapshot(events.to_vec()));
        [live, replayed]
    }

    /// Whether each drawer is open, in reading order.
    fn drawers(t: &Transcript) -> Vec<bool> {
        t.items().iter().filter_map(|item| t.open(item)).collect()
    }

    /// Without a reported exit code, folding a finished command must not turn into a claim that it succeeded,
    /// and nothing in the title or output may change that (R-F20D9, R-K9N6P).
    ///
    /// Spec: a completed command titled `exit 0` that printed `exit code: 0` is one row with the stat `1 line · exit
    /// unknown` in the ordinary tone, and its duration. Without output the stat is `exit unknown`. Opened, it shows
    /// the output. One that runs, or lost its finish to a gap or an exit, starts closed as well, and one that failed or
    /// was cancelled, also by a Restart, starts open. None of them says `exit unknown`, and neither does a completed
    /// edit. Live and replayed agree.
    #[test]
    fn a_completed_command_folds_and_says_its_exit_is_unknown() {
        for mut t in live_and_replayed(&[command("x"), ended("x", ToolOutcome::Completed)]) {
            let rows = inside(&mut t);
            assert_eq!(texts(&rows), ["run exit 0"]);
            assert_eq!(
                rows[0].stat_text().as_deref(),
                Some("1 line · exit unknown")
            );
            assert_eq!(rows[0].tone, Tone::Tool);
            assert_eq!(rows[0].mark, Mark::Fold { open: false });
            assert_eq!(timings(&mut t), [Timing::Tool(Duration::from_millis(10))]);
            toggle_row(&mut t, 0);
            assert_eq!(texts(&inside(&mut t)), ["run exit 0", "exit code: 0"]);
        }
        let silent = [
            tool("x", ToolKind::Execute),
            ended("x", ToolOutcome::Completed),
        ];
        for mut t in live_and_replayed(&silent) {
            assert_eq!(
                inside(&mut t)[0].stat_text().as_deref(),
                Some("exit unknown")
            );
        }
        for (rest, status, open) in [
            (vec![], "running", false),
            (vec![ended("x", ToolOutcome::Failed)], "failed", true),
            (vec![ended("x", ToolOutcome::Cancelled)], "cancelled", true),
            (
                vec![DirectAgentOutput::OutputGap { omitted: None }],
                "running",
                false,
            ),
            (
                vec![DirectAgentOutput::Exited {
                    code: Some(0),
                    signal: None,
                }],
                "running",
                false,
            ),
            (vec![restarted()], "cancelled", true),
        ] {
            let events: Vec<_> = std::iter::once(command("x")).chain(rest).collect();
            for mut t in live_and_replayed(&events) {
                assert_eq!(drawers(&t), [open], "{status}");
                assert_eq!(
                    inside(&mut t)[0].stat_text().as_deref(),
                    Some(format!("1 line · {status}").as_str())
                );
            }
        }
        for mut t in live_and_replayed(&[
            tool("e", ToolKind::Edit),
            ended("e", ToolOutcome::Completed),
        ]) {
            assert_eq!(drawers(&t), [false]);
            assert_eq!(inside(&mut t)[0].stat, None);
        }
    }

    /// Why: a default gives way to the user's own choice, whatever the call goes on to do (R-W4Y0S).
    ///
    /// Spec: a command the user opened while it ran stays open when it completes, and so does one they opened after
    /// that. One they opened and folded again while it ran stays folded when it fails. All three survive a rebuild.
    #[test]
    fn a_manual_choice_outlasts_a_commands_completion_and_a_reattach() {
        let events = [
            command("before"),
            ended("before", ToolOutcome::Completed),
            command("after"),
            ended("after", ToolOutcome::Completed),
            command("folded"),
            ended("folded", ToolOutcome::Failed),
        ];
        let mut t = Transcript::default();
        t.apply(events[0].clone());
        toggle_row(&mut t, 0);
        t.apply(events[1].clone());
        assert_eq!(drawers(&t), [true]);
        t.apply(events[2].clone());
        t.apply(events[3].clone());
        assert_eq!(drawers(&t), [true, false], "the premise: it starts closed");
        toggle_row(&mut t, 2);
        t.apply(events[4].clone());
        toggle_row(&mut t, 4);
        toggle_row(&mut t, 4);
        t.apply(events[5].clone());
        assert_eq!(drawers(&t), [true, true, false]);
        t.apply(snapshot(events.to_vec()));
        assert_eq!(drawers(&t), [true, true, false]);
    }

    /// Request `r` about call `x`, offering one option of each kind under the ID [`answer`] uses.
    fn ask_about_x() -> DirectAgentOutput {
        let option = |id: &str, kind| PermissionOption {
            id: id.into(),
            label: id.into(),
            kind,
        };
        DirectAgentOutput::PermissionRequested(PermissionRequest {
            tool_call: Some("x".into()),
            options: vec![
                option("allow", PermissionOptionKind::AllowOnce),
                option("always", PermissionOptionKind::AllowAlways),
                option("reject", PermissionOptionKind::RejectOnce),
                option("never", PermissionOptionKind::RejectAlways),
            ],
            ..asked("r", "exit 0", "")
        })
    }

    /// Request `r` answered with `option`, or withdrawn.
    fn answer(option: Option<&str>) -> DirectAgentOutput {
        DirectAgentOutput::PermissionResolved {
            resolved_at_ms: None,
            request_id: "r".into(),
            outcome: option.map_or(PermissionOutcome::Cancelled, |id| {
                PermissionOutcome::Selected {
                    option_id: id.into(),
                }
            }),
        }
    }

    /// Why: ACP doesn't say which status a refused call ends with. An agent that reports a refused command as
    /// completed would otherwise have it pass for one that ran (R-F20D9).
    ///
    /// Spec: with the answer before the command's start, between its start and finish, after its finish, and followed
    /// by a repeated start, a command answered with either reject option has every drawer open, live and replayed. One
    /// that was allowed, or whose request was withdrawn, starts closed as any other. A refused read or edit opens as a
    /// command does, and such a read isn't grouped with the ones that succeeded. The user's own fold still wins, and a
    /// replay that lost the request goes by the reported outcome.
    #[test]
    fn a_refused_call_starts_open_whatever_the_agent_reports() {
        let done = || ended("x", ToolOutcome::Completed);
        for (option, refused) in [
            (Some("reject"), true),
            (Some("never"), true),
            (Some("allow"), false),
            (Some("always"), false),
            (None, false),
        ] {
            for (events, drawn) in [
                (
                    vec![ask_about_x(), answer(option), command("x"), done()],
                    vec![refused],
                ),
                (
                    vec![command("x"), ask_about_x(), answer(option), done()],
                    vec![refused],
                ),
                (
                    vec![command("x"), done(), ask_about_x(), answer(option)],
                    vec![refused],
                ),
                (
                    vec![
                        command("x"),
                        ask_about_x(),
                        answer(option),
                        command("x"),
                        done(),
                    ],
                    vec![refused, refused],
                ),
                (
                    vec![
                        ask_about_x(),
                        answer(option),
                        command("x"),
                        command("x"),
                        done(),
                    ],
                    vec![refused, refused],
                ),
            ] {
                for t in live_and_replayed(&events) {
                    assert_eq!(drawers(&t), drawn, "{option:?} {events:?}");
                }
            }
        }
        for kind in [ToolKind::Read, ToolKind::Edit] {
            let start = tool("x", kind);
            for t in live_and_replayed(&[start, ask_about_x(), answer(Some("reject")), done()]) {
                assert_eq!(drawers(&t), [true], "{kind:?}");
            }
        }
        let beside = [
            tool("a", ToolKind::Read),
            ended("a", ToolOutcome::Completed),
            tool("x", ToolKind::Read),
            ask_about_x(),
            answer(Some("reject")),
            done(),
        ];
        for mut t in live_and_replayed(&beside) {
            let keys = inside(&mut t).into_iter().filter_map(|row| row.drawer);
            let keys: Vec<_> = keys.map(|head| head.key).collect();
            let alone = ["a", "x"].map(|id| FoldKey::Tool(id.into()));
            assert_eq!(keys, alone, "it joins no other read");
        }
        let events = [command("x"), ask_about_x(), answer(Some("reject")), done()];
        for mut t in live_and_replayed(&events) {
            toggle_row(&mut t, 0);
            assert_eq!(drawers(&t), [false], "the user's own fold wins");
            t.apply(snapshot(events.to_vec()));
            assert_eq!(drawers(&t), [false], "and survives a rebuild");
        }
        let mut cut = Transcript::default();
        cut.apply(snapshot(vec![command("x"), answer(Some("reject")), done()]));
        assert_eq!(drawers(&cut), [false], "the lost request can't say");
    }

    /// Why: an answer that arrives after its command folded opens the drawer again. Counted as output, the returning
    /// rows would announce something new to a reader who had scrolled up, and a replay counting them again would do it
    /// on every reattach (R-Q76YA).
    ///
    /// Spec: with two drawers for the command `x` in open work, both completed and folded, a live refusal opens both
    /// and leaves the answer's own line as the only appended row. A rebuild from the same events changes neither the
    /// rows nor the fold count.
    #[test]
    fn a_late_refusal_opens_a_folded_command_without_new_output() {
        let done = || ended("x", ToolOutcome::Completed);
        let events = [
            command("x"),
            done(),
            command("x"),
            done(),
            ask_about_x(),
            answer(Some("reject")),
        ];
        let appended = |t: &Transcript| t.rows().len().cast_signed() - t.fold_rows();
        let mut t = Transcript::default();
        for event in &events[..5] {
            t.apply(event.clone());
        }
        assert_eq!(drawers(&t), [false, false], "the premise: both folded");
        inside(&mut t);
        let before = appended(&t);
        t.apply(events[5].clone());
        assert_eq!(drawers(&t), [true, true]);
        assert_eq!(appended(&t), before + 1);
        let (rows, folds) = (t.rows().len(), t.fold_rows());
        t.apply(snapshot(events.to_vec()));
        assert_eq!((t.rows().len(), t.fold_rows()), (rows, folds));
    }

    /// Why: the refusals sit outside the items, so without a bound of their own they would grow for as long as the view
    /// stays attached (R-9AFFA). Dropped too early, a call refused before its start would fold as if it had run.
    ///
    /// Spec: a refusal outlives a trim that takes the call's drawer but leaves the answer's line, so a repeated start
    /// is still refused. It also outlives one that leaves only the drawer. Once a trim takes both, the model holds no
    /// refusal at all.
    #[test]
    fn a_trim_forgets_a_refusal_once_nothing_holds_it() {
        // One item past the bound makes a trim take the oldest quarter.
        let gone = MAX_ITEMS + 1 - TRIM_ITEMS;
        let fill = |t: &mut Transcript, to: usize| {
            while t.items().len() < to {
                t.apply(prompt("p"));
            }
        };
        let reject = |t: &mut Transcript| {
            t.apply(ask_about_x());
            t.apply(answer(Some("reject")));
        };
        let done = ended("x", ToolOutcome::Completed);

        let mut t = Transcript::default();
        t.apply(command("x"));
        fill(&mut t, gone);
        reject(&mut t);
        fill(&mut t, MAX_ITEMS);
        t.apply(prompt("p"));
        assert!(matches!(t.items()[0], Item::Permission { .. }));
        t.apply(command("x"));
        t.apply(done.clone());
        assert_eq!(drawers(&t), [true], "the answer's line kept the refusal");

        let mut t = Transcript::default();
        reject(&mut t);
        fill(&mut t, gone);
        t.apply(command("x"));
        t.apply(done);
        fill(&mut t, MAX_ITEMS);
        t.apply(prompt("p"));
        assert!(matches!(t.items()[0], Item::Tool(_)));
        assert_eq!(drawers(&t), [true], "the drawer kept the refusal");
        fill(&mut t, MAX_ITEMS);
        t.apply(prompt("p"));
        assert_eq!(drawers(&t), [false; 0], "the premise: the drawer went");
        assert!(t.refused.is_empty());
    }

    /// Why: a trim drops the choices about groups with their members, and it looks tidy to drop a drawer's with its item
    /// too. A call that is still running can come back, though, and the user already said how they want to see it
    /// (R-W4Y0S, R-9AFFA).
    ///
    /// Spec: the user opens a running call's drawer, and a trim takes it. When the agent reports the same call again, its
    /// new drawer is open, while one that nobody touched starts closed.
    #[test]
    fn a_trim_keeps_the_choice_about_a_call_that_is_reported_again() {
        let mut t = Transcript::default();
        t.apply(command("x"));
        t.apply(command("y"));
        t.toggle(&FoldKey::Tool("x".into()), false);
        assert_eq!(drawers(&t), [true, false], "the premise: only x is open");
        while !drawers(&t).is_empty() {
            t.apply(prompt("p"));
        }
        t.apply(command("x"));
        t.apply(command("y"));
        assert_eq!(drawers(&t), [true, false]);
    }

    /// Why: an older supervisor can use a call's ID again after a Restart (R-5B6V2). The command it then names isn't the
    /// one the user said no to.
    ///
    /// Spec: a refused command stays open after a Restart, while one that completes under its ID in the new run folds.
    /// A refusal in the new run leaves the earlier run's command as it was. A replay agrees.
    #[test]
    fn a_refusal_ends_with_its_run() {
        let run = || vec![command("x"), ended("x", ToolOutcome::Completed)];
        let reject = || vec![ask_about_x(), answer(Some("reject"))];
        for (events, open) in [
            (
                [run(), reject(), vec![restarted()], run()].concat(),
                [true, false],
            ),
            (
                [run(), vec![restarted()], run(), reject()].concat(),
                [false, true],
            ),
        ] {
            let mut live = Transcript::default();
            for event in &events {
                live.apply(event.clone());
            }
            assert_eq!(drawers(&live), open);
            let mut replayed = Transcript::default();
            replayed.apply(snapshot(events));
            assert_eq!(drawers(&replayed), open);
        }
    }

    /// Interrupted work must stay visible, and a hidden notice or an ordinary turn end still breaks adjacency
    /// even if the user sees no row at that boundary.
    #[test]
    fn exploration_stops_at_every_non_member() {
        for middle in [
            vec![prompt("prompt")],
            vec![thought("thinking")],
            vec![DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: "reply".into(),
            }],
            vec![notice(NoticeKind::CheckoutPrep, "hidden")],
            vec![DirectAgentOutput::PermissionResolved {
                resolved_at_ms: None,
                request_id: "request".into(),
                outcome: PermissionOutcome::Cancelled,
            }],
            vec![restarted()],
            vec![DirectAgentOutput::OutputGap { omitted: None }],
            vec![DirectAgentOutput::TurnStarted {
                turn: 2,
                started_at_ms: 1,
            }],
            vec![DirectAgentOutput::TurnFinished {
                turn: 1,
                stop_reason: StopReason::EndTurn,
                finished_at_ms: Some(1),
            }],
            vec![DirectAgentOutput::Exited {
                code: Some(0),
                signal: None,
            }],
            vec![read_call("middle")],
            vec![
                read_call("middle"),
                DirectAgentOutput::ToolCallFinished {
                    exit_code: None,
                    diff_totals: None,
                    omitted_parts: 0,
                    finished_at_ms: None,
                    id: "middle".into(),
                    outcome: ToolOutcome::Failed,
                    body: None,
                },
            ],
            vec![
                read_call("middle"),
                DirectAgentOutput::ToolCallFinished {
                    exit_code: None,
                    diff_totals: None,
                    omitted_parts: 0,
                    finished_at_ms: None,
                    id: "middle".into(),
                    outcome: ToolOutcome::Cancelled,
                    body: None,
                },
            ],
            vec![tool("middle", ToolKind::Think), finished("middle")],
            vec![tool("middle", ToolKind::Fetch), finished("middle")],
        ] {
            let mut events = vec![read_call("a"), finished("a")];
            events.extend(middle.clone());
            events.extend([tool("b", ToolKind::Search), finished("b")]);
            let mut t = Transcript::default();
            t.apply(snapshot(events));
            let labels = texts(&inside(&mut t));
            assert_eq!(labels.first().unwrap(), "read src/main.rs", "{middle:?}");
            assert_eq!(labels.last().unwrap(), "search b", "{middle:?}");
        }
    }

    /// A short tool with a distinct title, so an expanded group can be checked by the order of its members.
    fn tool(id: &str, kind: ToolKind) -> DirectAgentOutput {
        DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: id.into(),
            kind,
            title: id.into(),
            locations: vec![],
            body: vec![],
        }
    }

    /// Old checkpoints can reuse a call ID. A click on the second group must open just that group, and
    /// rebuilding the same suffix must keep the two choices separate.
    #[test]
    fn a_reused_id_does_not_toggle_another_group() {
        let mut t = Transcript::default();
        let events = vec![
            read_call("shared"),
            finished("shared"),
            read_call("b"),
            finished("b"),
            prompt("next"),
            read_call("shared"),
            finished("shared"),
            read_call("d"),
            finished("d"),
        ];
        t.apply(snapshot(events.clone()));
        assert_eq!(texts(&inside(&mut t)), ["2 reads", "next", "2 reads"]);
        let folds = t.fold_rows();
        toggle_row(&mut t, 2);
        let expected = [
            "2 reads",
            "next",
            "2 reads",
            "read src/main.rs",
            "read src/main.rs",
        ];
        assert_eq!(texts(&inside(&mut t)), expected);
        assert_eq!(t.fold_rows(), folds + 2);
        t.apply(snapshot(events));
        assert_eq!(texts(&inside(&mut t)), expected);
    }

    /// The first group can disappear between draw and dispatch. Even with only one remaining match for
    /// the old ID, a click on the removed heading must leave the other group alone.
    #[test]
    fn a_trimmed_group_cannot_redirect_a_stale_click() {
        let mut t = Transcript::default();
        let big = "x".repeat(MAX_ITEM_BYTES / 2 + 1);
        t.apply(snapshot(vec![
            read_call("shared"),
            finished("shared"),
            read_call("a"),
            finished("a"),
            prompt(&big),
            read_call("shared"),
            finished("shared"),
            read_call("b"),
            finished("b"),
        ]));
        let rows = inside(&mut t);
        assert_eq!(rows.len(), 3);
        let first = rows[0].drawer.clone().unwrap();
        let second = rows[2].drawer.clone().unwrap();
        t.apply(prompt(&big));
        let trimmed = inside(&mut t);
        assert_eq!(trimmed.len(), 3);
        assert_eq!(trimmed[1].drawer.as_ref(), Some(&second));
        t.toggle(&first.key, first.open);
        assert_eq!(inside(&mut t), trimmed);
        t.toggle(&second.key, second.open);
        assert_eq!(inside(&mut t).len(), 5);
    }

    /// An unfinished call can separate two groups long enough for the user to make opposite choices. Finishing
    /// it preserves those choices, and opening one drawer keeps it visible even if the neighboring group closes.
    #[test]
    fn a_late_finish_respects_conflicting_group_and_individual_folds() {
        let mut t = Transcript::default();
        for id in ["a", "b", "c", "d", "e"] {
            t.apply(tool(id, ToolKind::Read));
            inside(&mut t);
            if id != "c" {
                t.apply(finished(id));
            }
        }
        assert_eq!(texts(&inside(&mut t)), ["2 reads", "read c", "2 reads"]);
        toggle_row(&mut t, 2);
        toggle_row(&mut t, 2);
        toggle_row(&mut t, 0);
        t.apply(finished("c"));
        assert_eq!(
            texts(&inside(&mut t)),
            ["3 reads", "read a", "read b", "read c", "2 reads"]
        );
        toggle_row(&mut t, 3);
        assert_eq!(
            texts(&inside(&mut t)),
            [
                "2 reads",
                "read a",
                "read b",
                "read c",
                "No details to show",
                "2 reads"
            ]
        );
        toggle_row(&mut t, 0);
        assert_eq!(
            texts(&inside(&mut t)),
            ["2 reads", "read c", "No details to show", "2 reads"]
        );
        assert_eq!(
            t.rows().len().cast_signed() - t.fold_rows(),
            5,
            "the work's heading, and each call that came once it was open"
        );
    }

    /// A snapshot can lose every original member. Members that joined after the click still carry the choice,
    /// independently of the original leading id and the folds on their own drawers.
    #[test]
    fn appended_members_remember_their_group_across_a_snapshot_cut() {
        let mut t = Transcript::default();
        t.apply(snapshot(vec![
            read_call("a"),
            finished("a"),
            tool("b", ToolKind::Search),
            finished("b"),
        ]));
        assert_eq!(texts(&inside(&mut t)), ["1 read, 1 search"]);
        toggle_row(&mut t, 0);
        let suffix = vec![
            tool("c", ToolKind::Search),
            finished("c"),
            tool("d", ToolKind::Read),
            finished("d"),
        ];
        for event in suffix.clone() {
            t.apply(event);
        }
        assert_eq!(inside(&mut t).len(), 5);
        let DirectAgentOutput::Snapshot(mut cut) = snapshot(suffix) else {
            unreachable!()
        };
        cut.earlier_omitted = true;
        t.apply(DirectAgentOutput::Snapshot(cut));
        assert_eq!(
            &texts(&inside(&mut t))[1..],
            ["1 read, 1 search", "search c", "read d"]
        );
    }

    /// A blank first chunk used to hide the preview. Opening the drawer must show the following lines
    /// once, with the same emphasis as the preview, and never hide a Markdown link's destination.
    #[test]
    fn thought_markup_starts_at_the_first_visible_line() {
        let mut t = Transcript::default();
        let line = "**plan** *now* `cmd` [label](/a/long/path)";
        t.apply(thought(&format!("\n \t\n{line}\nnext {line}")));
        let folded = inside(&mut t);
        assert_eq!(folded.len(), 1);
        assert_eq!(folded[0].stat_text().as_deref(), Some("4 lines"));
        toggle_row(&mut t, 0);
        let rows = inside(&mut t);
        assert_eq!(rows[0].text, folded[0].text);
        assert_eq!(
            texts(&rows),
            [
                "thinking: plan now cmd [label](/a/long/path)",
                "next plan now cmd [label](/a/long/path)"
            ]
        );
        for row in &rows {
            let RowText::Markdown(spans) = &row.text else {
                panic!("missing thought formatting")
            };
            assert!(spans.iter().any(|s| s.text == "plan" && s.strong));
            assert!(spans.iter().any(|s| s.text == "now" && s.italic));
            assert!(spans.iter().any(|s| s.text == "cmd" && s.code));
            assert!(spans.iter().any(|s| s.literal_link));
            assert!(!hides_target(spans) && row.line.is_none());
        }
        for (text, preview) in [
            (" \t\n  ", "thinking: "),
            ("\n\u{85}\nnext", "thinking: \u{85}"),
        ] {
            let mut t = Transcript::default();
            t.apply(thought(text));
            assert_eq!(texts(&inside(&mut t)), [preview]);
        }
    }

    /// A fence in the preview still protects code in the body. The code and both fences
    /// keep their spelling, and emphasis starts working again after the closing fence.
    #[test]
    fn thought_fences_keep_code_literal() {
        let mut t = Transcript::default();
        t.apply(thought("\n```python\nf(**a, **b)\n```\n**done**"));
        toggle_row(&mut t, 0);
        let rows = inside(&mut t);
        assert_eq!(
            texts(&rows),
            ["thinking: ```python", "f(**a, **b)", "```", "done"]
        );
        assert!(matches!(&rows[1].text, RowText::Host(text) if text == "f(**a, **b)"));
    }

    /// A tool can finish silently, or its finish can be lost. Only an uninterrupted
    /// running call should suggest that the reader can wait for details (R-F20D9).
    #[test]
    fn empty_tool_drawers_say_whether_details_can_still_arrive() {
        let start = tool("a", ToolKind::Read);
        for (after, note) in [
            (None, "No details to show yet"),
            (Some(finished("a")), "No details to show"),
            (
                Some(DirectAgentOutput::Exited {
                    code: Some(0),
                    signal: None,
                }),
                "No details received",
            ),
            (
                Some(DirectAgentOutput::OutputGap { omitted: None }),
                "No details received",
            ),
            (
                Some(notice(NoticeKind::OutputLost, "lost")),
                "No details received",
            ),
        ] {
            let mut events = vec![start.clone()];
            events.extend(after);
            for mut t in live_and_replayed(&events) {
                toggle_row(&mut t, 0);
                let rows = inside(&mut t);
                assert_eq!(rows[1].text, RowText::App(note.into()));
                assert!(rows[1].indented);
                assert_eq!(rows[1].tone, Tone::Dim);
            }
        }
        for (raw, expected) in [
            ("", RowText::App("No details to show yet".into())),
            ("\t\r\n  \n", RowText::App("No details to show yet".into())),
            ("\u{85}", RowText::Host("\u{85}".into())),
        ] {
            let mut event = start.clone();
            let DirectAgentOutput::ToolCallStarted { body, .. } = &mut event else {
                unreachable!()
            };
            body.push(ToolBody::Text { text: raw.into() });
            let mut t = Transcript::default();
            t.apply(event);
            toggle_row(&mut t, 0);
            let rows = inside(&mut t);
            assert_eq!(rows.len(), 2, "{raw:?}");
            assert_eq!(rows[1].text, expected);
        }
    }

    /// Expanding reasoning should work just like expanding a tool. Additional chunks and replay keep the full body,
    /// and collapsing the preview leaves the drawer itself open.
    #[test]
    fn a_full_thought_stays_full_across_growth_and_replay() {
        let mut t = Transcript::default();

        t.apply(snapshot(Vec::new()));
        let first = thought_chunk("stream", &"line\n".repeat(15));
        t.apply(first.clone());
        toggle_row(&mut t, 0);
        assert_eq!(texts(&inside(&mut t))[13], "… 2 more lines");
        toggle_row(&mut t, 13);
        let tail = thought_chunk("stream", "tail");
        t.apply(tail.clone());
        assert_eq!(texts(&inside(&mut t))[15], "tail");
        t.apply(snapshot(vec![first, tail]));
        assert_eq!(texts(&inside(&mut t))[15], "tail");
        toggle_row(&mut t, 16);
        assert_eq!(texts(&inside(&mut t))[13], "… 3 more lines");
    }

    /// An in-place finish leaves the preceding thought last on screen. The activity line must forget that thought,
    /// even when a snapshot cut away the drawer that would have received the finish. Refreshing the plan or
    /// posting a notice between thought chunks must leave the indication alone.
    #[test]
    fn thinking_tracks_the_newest_activity_even_when_a_finish_edits_an_earlier_row() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 0,
        });
        transcript.apply(thought("first"));
        assert_eq!(transcript.operation(), Operation::Thinking);
        transcript.apply(DirectAgentOutput::PlanUpdated {
            entries: Vec::new(),
        });
        transcript.apply(DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: "notice".into(),
        });
        assert_eq!(transcript.operation(), Operation::Thinking);
        transcript.apply(read_call("a"));
        transcript.apply(thought("later"));
        assert!(matches!(transcript.operation(), Operation::Tool { .. }));
        transcript.apply(finished("a"));
        assert_eq!(transcript.operation(), Operation::Working);
        for event in [
            finished("omitted"),
            DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: "reply".into(),
            },
            DirectAgentOutput::OutputGap { omitted: None },
        ] {
            transcript.apply(thought("again"));
            assert_eq!(transcript.operation(), Operation::Thinking);
            transcript.apply(event);
            assert_eq!(transcript.operation(), Operation::Working);
        }
    }

    /// A gap may have swallowed a finish. Replaying a later update makes just that call known again, and its
    /// activity outranks a call whose drawer is farther down. An earlier copy of the same start never counts twice.
    #[test]
    fn the_latest_unfinished_call_needs_evidence_after_a_gap() {
        // The snapshot's own turn wins over replayed events. Keep it open as the activity line expects.
        let running = |events| {
            let DirectAgentOutput::Snapshot(mut state) = snapshot(events) else {
                unreachable!()
            };
            state.turn = Some(ActiveTurn {
                uncertain: false,
                turn: 1,
                started_at_ms: 0,
            });
            DirectAgentOutput::Snapshot(state)
        };
        let update = || DirectAgentOutput::ToolCallUpdated {
            diff_totals: None,
            omitted_parts: 0,
            id: "a".into(),
            title: Some("new".into()),
            locations: None,
            body: None,
        };
        let mut transcript = Transcript::default();
        let mut events = vec![
            DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 0,
            },
            read_call("a"),
            read_call("a"),
            read_call("b"),
            update(),
        ];
        transcript.apply(running(events.clone()));
        assert!(
            matches!(transcript.operation(), Operation::Tool { call, more: 1 } if call.title == "new")
        );
        events.push(DirectAgentOutput::OutputGap { omitted: None });
        transcript.apply(running(events.clone()));
        assert_eq!(transcript.operation(), Operation::Working);
        events.push(update());
        transcript.apply(running(events));
        assert!(
            matches!(transcript.operation(), Operation::Tool { call, more: 0 } if call.id == "a")
        );
        transcript.apply(finished("a"));
        assert_eq!(transcript.operation(), Operation::Working);
    }

    /// Two recordings in one prompt can move each other's headers. Follow the surviving header
    /// and count the new body lines as folds. After reattaching, only the same file reopens,
    /// even if another attachment has the same name (R-MQKCY, R-W4Y0S).
    #[test]
    fn recordings_keep_their_folds_and_scroll_anchors() {
        let first = "/one/voice.wav";
        let second = "/two/voice.wav";
        let event = DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "é\nFirst\nSecond".into(),
            attachments: vec![first.into(), second.into(), "/notes.txt".into()],
            recordings: vec![
                PromptRecording {
                    attachment: 1,
                    duration_ms: 2_000,
                    instruction: Some(9..15),
                },
                PromptRecording {
                    attachment: 0,
                    duration_ms: 1_000,
                    instruction: Some(3..8),
                },
            ],
            prompt_id: None,
        };
        let mut transcript = Transcript::default();
        transcript.apply(snapshot(vec![event.clone()]));
        let Layout {
            rows: closed,
            positions: before,
            ..
        } = transcript.layout();
        assert_eq!(texts(&closed), ["é", first, second, "attached /notes.txt"]);
        assert!(closed.iter().all(|row| row.block == Block::Prompt));
        transcript.toggle(&FoldKey::Recording(first.into()), false);
        let Layout {
            rows: opened,
            positions: after,
            ..
        } = transcript.layout();
        assert_eq!(
            texts(&opened),
            ["é", first, "First", first, second, "attached /notes.txt"]
        );
        assert_eq!(closed[2], opened[4]);
        assert_eq!(before.survivor(&after, 2), Some(Survivor::kept(2, 4)));
        assert_eq!(after.survivor(&before, 3), Some(Survivor::kept(4, 2)));
        assert_eq!(transcript.fold_rows(), 2);
        transcript.apply(snapshot(vec![event.clone(), event]));
        assert_eq!(
            texts(&transcript.rows()),
            [texts(&opened), texts(&opened)].concat()
        );
        transcript.toggle(&FoldKey::Recording(first.into()), true);
        assert_eq!(
            texts(&transcript.rows()),
            [texts(&closed), texts(&closed)].concat()
        );
    }

    /// File names and matching instructions prove nothing. An edited instruction stays outside
    /// the fold, and an older prompt without origin information has no drawer at all.
    #[test]
    fn a_recording_without_an_intact_instruction_hides_only_the_path() {
        let prompt = |recordings| DirectAgentOutput::UserPrompt {
            synthetic: false,
            text: "Transcribe".into(),
            attachments: vec!["/voice.wav".into()],
            recordings,
            prompt_id: None,
        };
        let mut transcript = Transcript::default();
        transcript.apply(prompt(Vec::new()));
        transcript.apply(prompt(vec![PromptRecording {
            attachment: 0,
            duration_ms: 1,
            instruction: None,
        }]));
        assert_eq!(
            texts(&transcript.rows()),
            [
                "Transcribe",
                "attached /voice.wav",
                "Transcribe",
                "/voice.wav"
            ]
        );
        transcript.toggle(&FoldKey::Recording("/voice.wav".into()), false);
        assert_eq!(
            texts(&transcript.rows()),
            [
                "Transcribe",
                "attached /voice.wav",
                "Transcribe",
                "/voice.wav",
                "/voice.wav"
            ]
        );
    }

    fn texts(rows: &[Row]) -> Vec<String> {
        rows.iter()
            .map(|row| match &row.text {
                RowText::App(text) | RowText::Host(text) | RowText::Path(text) => {
                    format!("{}{text}", row.prefix)
                }
                RowText::Work(summary) => summary.text(),
                RowText::Recording { path, .. } => path.clone(),
                RowText::Markdown(spans) => std::iter::once(row.prefix)
                    .chain(spans.iter().map(|span| span.text.as_str()))
                    .collect(),
                RowText::Cells { cells, .. } => cells
                    .iter()
                    .map(|cell| {
                        cell.iter()
                            .map(|span| span.text.as_str())
                            .collect::<String>()
                    })
                    .collect::<Vec<_>>()
                    .join("\t"),
            })
            .collect()
    }

    /// Why: the escaping shows every control character, so a reply's line breaks and tabs must become layout before a
    /// row holds the text, or every paragraph would read as one line of `<U+000A>` escapes. Only layout is taken out:
    /// a lone carriage return and every other control character must stay for the escaping to show.
    ///
    /// Spec: lines split at `\n` and `\r\n`, a trailing break adds no line, tabs expand to 8-column stops, and `\r`
    /// alone and U+202E stay in the text.
    #[test]
    fn layout_lines_take_out_only_line_breaks_and_tabs() {
        assert_eq!(layout_lines("a\r\nb\n"), ["a", "b"]);
        assert_eq!(layout_lines("x\ty"), ["x       y"]);
        assert_eq!(layout_lines("ab\tc"), ["ab      c"]);
        assert_eq!(layout_lines("a\rb\u{202e}c"), ["a\rb\u{202e}c"]);
        assert_eq!(layout_lines(""), [""]);
    }

    /// Why: a row that drops a character shows one text for two different ones, and a tool's title is the command the
    /// user judges the call by (R-TVR0D). The escaping can only show what the rows still hold.
    ///
    /// Spec: a `\r` that ends a prompt, a reply's heading or a tool's title is in its row exactly once.
    #[test]
    fn a_carriage_return_that_ends_the_text_is_in_its_row() {
        let heading = DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: "# make\r".into(),
            observed_at_ms: None,
        };
        let mut tool = read_call("t1");
        if let DirectAgentOutput::ToolCallStarted { title, .. } = &mut tool {
            *title = "make\r".into();
        }
        for (event, row) in [
            (prompt("make\r"), "make\r"),
            (heading, "make\r"),
            (tool, "read make\r"),
        ] {
            let mut transcript = Transcript::default();
            transcript.apply(event);
            assert_eq!(texts(&inside(&mut transcript))[0], row);
        }
    }

    /// Why: the agent streams its reply in many small pieces, and a transcript row per piece would scatter one answer
    /// over the screen; a thought arriving after a reply is a new drawer, not part of the reply.
    ///
    /// Spec: chunks of one reply or thought join into one item when their IDs agree.
    #[test]
    fn consecutive_deltas_join_into_one_item() {
        let mut transcript = Transcript::default();
        for event in [
            thought_chunk("thought", "hm"),
            thought_chunk("thought", "m"),
            DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: "Hel".into(),
            },
            DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: "lo".into(),
            },
        ] {
            transcript.apply(event);
        }
        assert_eq!(transcript.items().len(), 2);
        assert_eq!(
            transcript.items()[1],
            Item::Reply {
                text: "Hello".into(),
                observed_at_ms: None,
            }
        );
        assert!(matches!(&transcript.items()[0], Item::Thought { text, .. } if text == "hmm"));
    }

    /// Why: every attach starts from the supervisor's snapshot, so a reconnect must replace the transcript rather than
    /// append to it (a doubled transcript), while the user's fold choices are theirs and must survive the rebuild (the
    /// design's "manual fold sticks").
    ///
    /// Spec: a second snapshot replaces the items, and a drawer the user opened stays open after it.
    #[test]
    fn a_snapshot_rebuilds_the_transcript_and_keeps_the_users_folds() {
        let mut transcript = Transcript::default();
        transcript.apply(snapshot(vec![read_call("t1"), finished("t1")]));
        let call = transcript.items()[0].clone();
        assert_eq!(transcript.open(&call), Some(false), "a finished read folds");
        transcript.toggle(&FoldKey::Tool("t1".into()), false);
        assert_eq!(transcript.open(&call), Some(true));

        transcript.apply(snapshot(vec![read_call("t1"), finished("t1")]));
        assert_eq!(transcript.items().len(), 1, "replaced, not appended");
        assert_eq!(
            transcript.open(&transcript.items()[0]),
            Some(true),
            "the fold stuck"
        );
    }

    /// Why: a drawer the user opened or folded while its call ran must stay so when the call finishes, or the defaults
    /// would fight the user.
    ///
    /// Spec: a read starts closed and stays so when it finishes. An edit the user opened while it ran stays open when
    /// it completes, and one they opened and folded again stays folded when it fails, although a failure starts open.
    #[test]
    fn a_manual_fold_outlives_the_calls_finish() {
        let mut transcript = Transcript::default();
        transcript.apply(read_call("t1"));
        assert_eq!(transcript.open(&transcript.items()[0]), Some(false));
        transcript.apply(finished("t1"));
        assert_eq!(transcript.open(&transcript.items()[0]), Some(false));

        transcript.apply(tool("t2", ToolKind::Edit));
        transcript.toggle(&FoldKey::Tool("t2".into()), false);
        transcript.apply(finished("t2"));
        assert_eq!(transcript.open(&transcript.items()[1]), Some(true));

        transcript.apply(tool("t3", ToolKind::Edit));
        transcript.toggle(&FoldKey::Tool("t3".into()), false);
        transcript.toggle(&FoldKey::Tool("t3".into()), true);
        transcript.apply(ended("t3", ToolOutcome::Failed));
        assert_eq!(transcript.open(&transcript.items()[2]), Some(false));
    }

    /// Why: a drawer the user clicks must change, and stay as they left it (R-P2FZ3, R-W4Y0S). Drawers sharing a key
    /// can differ with no choice made yet: under R-5B6V2's exception for calls a supervisor from before checkpoint
    /// format 3 wrote, a finished read can sit folded above a later failed call under the same `id`. Taking the state
    /// to flip from the earliest drawer with the key, a click that folds the failed call opened the read above it
    /// instead and left the clicked drawer open.
    ///
    /// Spec: after a finished read `r1` and a new read `r1` that failed, the earlier drawer is drawn folded and the
    /// later open; a click on the later one, with the state it was drawn in, folds both; a click on the later one again
    /// opens both.
    #[test]
    fn a_click_flips_the_drawer_it_lands_on_under_a_reused_id() {
        let mut transcript = Transcript::default();
        transcript.apply(read_call("r1"));
        transcript.apply(finished("r1"));
        transcript.apply(read_call("r1"));
        transcript.apply(ended("r1", ToolOutcome::Failed));
        let heads = |transcript: &mut Transcript| -> Vec<DrawerHead> {
            inside(transcript)
                .into_iter()
                .filter_map(|row| row.drawer)
                .collect()
        };
        let opens = |transcript: &mut Transcript| -> Vec<bool> {
            heads(transcript).iter().map(|head| head.open).collect()
        };
        assert_eq!(
            opens(&mut transcript),
            [false, true],
            "the premise: the finished read folded, the failed one open"
        );
        let later = heads(&mut transcript)[1].clone();
        transcript.toggle(&later.key, later.open);
        assert_eq!(
            opens(&mut transcript),
            [false, false],
            "the click folded it"
        );
        let later = heads(&mut transcript)[1].clone();
        transcript.toggle(&later.key, later.open);
        assert_eq!(opens(&mut transcript), [true, true], "and opened it again");
    }

    /// Why: the view's new-lines pill counts the rows appended since the reader left the bottom as the model's rows
    /// less the net rows fold changes added (R-Q76YA). A fold change must count exactly the rows it adds or takes away,
    /// or a drawer opened above the reader reads as new output and one that folds hides what arrives next.
    ///
    /// Spec: in open work, a running read the user opened grows from three lines to five, which is two new rows and no
    /// fold change, and to seven as it finishes, two more. Folding it leaves that count alone. A second read with three
    /// lines is one new row while it runs closed, and none more when it fails, which opens it. A rebuild from the same
    /// events changes nothing, and a one-line reply after it is one new row.
    #[test]
    fn fold_changes_are_counted_apart_from_new_rows() {
        let body = |lines: usize| {
            vec![ToolBody::Text {
                text: (1..=lines)
                    .map(|line| line.to_string())
                    .collect::<Vec<_>>()
                    .join("\n"),
            }]
        };
        let start = |id: &str| DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: id.into(),
            kind: ToolKind::Read,
            title: "the plan".into(),
            locations: Vec::new(),
            body: body(3),
        };
        let end = |id: &str, outcome, lines| DirectAgentOutput::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            finished_at_ms: None,
            id: id.into(),
            outcome,
            body: Some(body(lines)),
        };
        let counts = |t: &Transcript| {
            let rows = t.rows().len().cast_signed();
            (rows, rows - t.fold_rows())
        };
        let events = [
            start("r1"),
            DirectAgentOutput::ToolCallUpdated {
                diff_totals: None,
                omitted_parts: 0,
                id: "r1".into(),
                title: None,
                locations: None,
                body: Some(body(5)),
            },
            end("r1", ToolOutcome::Completed, 7),
            start("r2"),
            end("r2", ToolOutcome::Failed, 3),
        ];
        let mut t = Transcript::default();
        t.apply(events[0].clone());
        assert_eq!(counts(&t), (1, 1), "closed, it is one row");
        toggle_row(&mut t, 0);
        assert_eq!(counts(&t), (5, 1), "opening it adds nothing new");
        t.apply(events[1].clone());
        assert_eq!(counts(&t), (7, 3), "a running call's new lines are new");
        t.apply(events[2].clone());
        assert_eq!(counts(&t), (9, 5));
        toggle_row(&mut t, 0);
        assert_eq!(counts(&t), (2, 5), "folding it hides nothing");
        t.apply(events[3].clone());
        assert_eq!(counts(&t), (3, 6));
        t.apply(events[4].clone());
        assert_eq!(counts(&t), (6, 6), "the failure opened its drawer");
        t.apply(snapshot(events.to_vec()));
        assert_eq!(counts(&t), (6, 6), "nor does a rebuild of the same events");
        t.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: "done".into(),
        });
        assert_eq!(counts(&t), (7, 7), "a reply after it is one new row");
    }

    /// Why: the supervisor sends a permission request's diff without the identical lines around its change
    /// (`diff_as_drawn`), so an edit to a large file fits its budget (R-BGGMT). That is safe only while the ask bar draws
    /// exactly the same rows from the reduced diff as from the whole one; this ties the reduction to the ask bar's own
    /// drawing ([`detail_rows`]), not to the protocol crate's copy of the comparison. A change only in layout (a tab
    /// against spaces, a line ending, a final line break) must still reach the request in its bytes, since the ask bar
    /// compares lines as written and shows it as a changed line.
    ///
    /// Spec: for a one-line edit in a long file, an insertion, a deletion at the start, a change spanning a tab against
    /// spaces and a `\r\n` against a `\n`, identical texts, a new file, and in a long file a tab turned into spaces, a
    /// `\r\n` turned into `\n` and a dropped final line break, the ask bar's rows for the request carrying the whole diff
    /// equal those for the request carrying its reduction; the long file's reductions are a few lines, and the
    /// reductions of the layout-only changes still differ in their bytes.
    #[test]
    fn the_ask_bar_draws_a_reduced_diff_as_the_whole_one() {
        let file: String = (0..400).map(|line| format!("line {line}\n")).collect();
        let tabbed = file.replacen("line 300\n", "line\t300\n", 1);
        let crlf = file.replacen("line 300\n", "line 300\r\n", 1);
        let cases: [(Option<String>, String); 9] = [
            (
                Some(file.clone()),
                file.replacen("line 200\n", "line 200, edited\n", 1),
            ),
            (
                Some(file.clone()),
                file.replacen("line 7\n", "line 7\ninserted\n", 1),
            ),
            (
                Some("first\nsecond\nthird\n".into()),
                "second\nthird\n".into(),
            ),
            (Some("a\r\n\tb\nc\nd\n".into()), "a\n        b\nC\nd".into()),
            (Some(file.clone()), file.clone()),
            (None, "fn main() {}\n".into()),
            (
                Some(tabbed),
                file.replacen("line 300\n", "line    300\n", 1),
            ),
            (Some(crlf), file.clone()),
            (Some(file.clone()), file.trim_end_matches('\n').to_owned()),
        ];
        let request = |old_text: Option<String>, new_text: String| PermissionRequest {
            child: false,
            requested_at_ms: None,
            request_id: "r1".into(),
            tool_call: None,
            title: "Edit".into(),
            locations: Vec::new(),
            body: vec![ToolBody::Diff {
                truncated: false,
                path: "/work/a.txt".into(),
                old_text,
                new_text,
            }],
            options: vec![PermissionOption {
                id: "o0".into(),
                label: "Allow".into(),
                kind: PermissionOptionKind::AllowOnce,
            }],
        };
        for (index, (old_text, new_text)) in cases.into_iter().enumerate() {
            let (reduced_old, reduced_new) =
                farhelm_proto::direct_agent::diff_as_drawn(old_text.as_deref(), &new_text);
            if index == 0 || index >= 6 {
                assert!(
                    reduced_new.lines().count() < 3,
                    "premise: reduced to the change: {reduced_new:?}"
                );
            }
            if index >= 6 {
                assert_ne!(
                    reduced_old.as_deref(),
                    Some(reduced_new.as_str()),
                    "case {index}: the changed bytes stay"
                );
            }
            assert_eq!(
                detail_rows(&request(reduced_old, reduced_new)),
                detail_rows(&request(old_text, new_text)),
                "case {index}"
            );
        }
    }

    /// Why: a diff is compared to find its changed lines, and comparing the lines as laid out hid edits that matter: a
    /// Makefile's tab turned into spaces, a script's line endings turned into `\r\n`, or a final line break added or
    /// dropped compared equal, so the drawer said `+0 −0` and the ask bar showed no changed line for an edit the user
    /// was asked to approve (R-N40W8). An empty file read as one empty line, so adding a line to it showed a removed
    /// empty line and counted `+1 −1`. What is drawn is still laid out: tabs expanded and line breaks gone, so the
    /// escaping shows only characters that are not layout (R-67S0N).
    ///
    /// Spec: in an open edit drawer and in the ask bar's details, a tab turned into the spaces it lays out as, a `\n`
    /// turned into `\r\n` and a dropped final line break each count `+1 −1` and draw the old line as removed and the new
    /// one as added, both laid out (the tab expanded, the `\r` and line breaks gone); so does a `\r` added to the end of
    /// the text, which is no line break and stays in the added line; a line added to an empty file counts `+1 −0` and
    /// draws only the added line; emptying a one-line file counts `+0 −1`.
    #[test]
    fn a_diff_shows_changes_only_in_layout_and_counts_an_empty_file_as_no_lines() {
        let cases: [(&str, &str, &str, &[&str]); 6] = [
            (
                "\techo hi\n",
                "        echo hi\n",
                "+1 −1",
                &["-         echo hi", "+         echo hi"],
            ),
            (
                "#!/bin/sh\n",
                "#!/bin/sh\r\n",
                "+1 −1",
                &["- #!/bin/sh", "+ #!/bin/sh"],
            ),
            ("a\nb\n", "a\nb", "+1 −1", &["- b", "+ b"]),
            ("a=b", "a=b\r", "+1 −1", &["- a=b", "+ a=b\r"]),
            ("", "a\n", "+1 −0", &["+ a"]),
            ("a\n", "", "+0 −1", &["- a"]),
        ];
        for (old, new, stat, lines) in cases {
            let body = vec![ToolBody::Diff {
                truncated: false,
                path: "Makefile".into(),
                old_text: Some(old.into()),
                new_text: new.into(),
            }];
            let mut transcript = Transcript::default();
            transcript.apply(DirectAgentOutput::ToolCallStarted {
                diff_totals: None,
                omitted_parts: 0,
                started_at_ms: None,
                id: "e1".into(),
                kind: ToolKind::Edit,
                title: "Makefile".into(),
                locations: Vec::new(),
                body: body.clone(),
            });
            transcript.apply(finished("e1"));
            toggle_row(&mut transcript, 0);
            let rows = inside(&mut transcript);
            assert_eq!(
                rows[0].stat_text().as_deref(),
                Some(stat),
                "{old:?} -> {new:?}"
            );
            // The drawer's body and the ask bar's details alike: the path, then each changed line after its sign.
            let mut expected = vec!["Makefile".to_owned()];
            expected.extend(lines.iter().map(|line| (*line).to_owned()));
            assert_eq!(texts(&rows[1..]), expected, "drawer: {old:?} -> {new:?}");
            let request = PermissionRequest {
                child: false,
                requested_at_ms: None,
                request_id: "r1".into(),
                tool_call: None,
                title: "Edit".into(),
                locations: Vec::new(),
                body,
                options: vec![PermissionOption {
                    id: "o0".into(),
                    label: "Allow".into(),
                    kind: PermissionOptionKind::AllowOnce,
                }],
            };
            assert_eq!(
                texts(&detail_rows(&request)),
                expected,
                "ask bar: {old:?} -> {new:?}"
            );
        }
    }

    /// Why: once answered, the ask bar goes and the history keeps one line naming what was chosen (Concept C), by the
    /// label the user saw rather than the opaque option ID.
    ///
    /// Spec: a requested-then-resolved permission leaves no pending ask and one record naming the chosen option's
    /// label; a withdrawn one says so.
    #[test]
    fn an_answered_ask_leaves_one_record_line() {
        let mut transcript = Transcript::default();
        let request = PermissionRequest {
            child: false,
            requested_at_ms: None,
            request_id: "r1".into(),
            tool_call: None,
            title: "rm -rf build".into(),
            locations: Vec::new(),
            body: Vec::new(),
            options: vec![PermissionOption {
                id: "o1".into(),
                label: "Allow once".into(),
                kind: PermissionOptionKind::AllowOnce,
            }],
        };
        transcript.apply(DirectAgentOutput::PermissionRequested(request));
        assert!(transcript.ask().is_some());
        transcript.apply(DirectAgentOutput::PermissionResolved {
            resolved_at_ms: None,
            request_id: "r1".into(),
            outcome: PermissionOutcome::Selected {
                option_id: "o1".into(),
            },
        });
        assert!(transcript.ask().is_none());
        let rows = transcript.rows();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].suffix, Some((" → ", Some("Allow once".to_owned()))));
    }

    /// A request `request_id` titled `title`, with the one option `o1` labelled `label`.
    fn asked(request_id: &str, title: &str, label: &str) -> PermissionRequest {
        PermissionRequest {
            child: false,
            requested_at_ms: None,
            request_id: request_id.into(),
            tool_call: None,
            title: title.into(),
            locations: Vec::new(),
            body: Vec::new(),
            options: vec![PermissionOption {
                id: "o1".into(),
                label: label.into(),
                kind: PermissionOptionKind::AllowOnce,
            }],
        }
    }

    /// A child can have the oldest request, while a later one holds up the main agent. Prompt admission
    /// follows every outstanding request, even if the same child stays on the bar throughout.
    #[test]
    fn only_a_root_permission_holds_the_main_agents_prompts() {
        let mut transcript = Transcript::default();
        let mut child = asked("child", "Subagent", "Allow");
        child.child = true;
        transcript.apply(DirectAgentOutput::PermissionRequested(child.clone()));
        assert_eq!(transcript.ask(), Some(&child));
        assert!(!transcript.root_permission_waits());
        transcript.apply(DirectAgentOutput::PermissionRequested(asked(
            "root", "Main", "Allow",
        )));
        assert_eq!(transcript.ask(), Some(&child));
        assert!(transcript.root_permission_waits());
        transcript.apply(DirectAgentOutput::PermissionResolved {
            resolved_at_ms: None,
            request_id: "root".into(),
            outcome: PermissionOutcome::Cancelled,
        });
        assert_eq!(transcript.ask(), Some(&child));
        assert!(!transcript.root_permission_waits());
    }

    /// The text of the record line a resolution of `request_id` with `o1` leaves, and the label it names.
    fn record_after_resolving(
        transcript: &mut Transcript,
        request_id: &str,
    ) -> (RowText, Option<String>) {
        transcript.apply(DirectAgentOutput::PermissionResolved {
            resolved_at_ms: None,
            request_id: request_id.into(),
            outcome: PermissionOutcome::Selected {
                option_id: "o1".into(),
            },
        });
        let row = transcript.rows().pop().expect("the resolution left a row");
        (row.text, row.suffix.and_then(|(_, label)| label))
    }

    /// Why: the line a resolution leaves is the history of what the user was asked, and nothing in the stream stops two
    /// waiting requests from sharing an ID. The trailing review found a second waiting request under the shown
    /// one's ID taking over the record, so answering the request on screen recorded one the user never saw (R-N40W8).
    ///
    /// Spec: with `r1` "rm build" waiting, a second waiting `r1` "rm src" makes the shown request ambiguous
    /// (`ask_unique` is false) while the bar still shows "rm build"; resolving `r1` clears both and records "rm build"
    /// with its label.
    #[test]
    fn a_second_request_under_a_waiting_id_never_takes_its_record() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::PermissionRequested(asked(
            "r1", "rm build", "Allow",
        )));
        assert!(transcript.ask_unique());
        transcript.apply(DirectAgentOutput::PermissionRequested(asked(
            "r1", "rm src", "Go",
        )));
        assert_eq!(
            transcript.ask().map(|ask| ask.title.as_str()),
            Some("rm build")
        );
        assert!(
            !transcript.ask_unique(),
            "two waiting requests share the shown ID"
        );
        let (text, label) = record_after_resolving(&mut transcript, "r1");
        assert!(transcript.ask().is_none());
        assert_eq!(text, RowText::Host("rm build".into()));
        assert_eq!(label.as_deref(), Some("Allow"));
    }

    /// Why: a reattach's snapshot replays the history, which can hold an earlier, resolved request under an ID a
    /// waiting request now reuses. Applied after the waiting requests' records, the replay's request took over the ID,
    /// so the waiting request's resolution named the earlier request's action (R-N40W8).
    ///
    /// Spec: a snapshot whose replay holds `r1` "rm build" resolved and whose waiting request is `r1` "rm src" records
    /// the replayed resolution as "rm build", and a resolution of the waiting `r1` as "rm src" with its own label.
    #[test]
    fn a_waiting_requests_record_outlasts_a_replayed_request_under_its_id() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
            pending_permissions: vec![asked("r1", "rm src", "Go")],
            ..match snapshot(vec![
                DirectAgentOutput::PermissionRequested(asked("r1", "rm build", "Allow")),
                DirectAgentOutput::PermissionResolved {
                    resolved_at_ms: None,
                    request_id: "r1".into(),
                    outcome: PermissionOutcome::Selected {
                        option_id: "o1".into(),
                    },
                },
            ]) {
                DirectAgentOutput::Snapshot(snapshot) => *snapshot,
                _ => unreachable!("snapshot() makes a snapshot"),
            }
        })));
        assert_eq!(
            transcript.rows().pop().map(|row| row.text),
            Some(RowText::Host("rm build".into())),
            "the replayed resolution names the replayed request"
        );
        assert_eq!(
            transcript.ask().map(|ask| ask.title.as_str()),
            Some("rm src")
        );
        let (text, label) = record_after_resolving(&mut transcript, "r1");
        assert_eq!(text, RowText::Host("rm src".into()));
        assert_eq!(label.as_deref(), Some("Go"));
    }

    /// Why: a replay may be cut at its front, keeping a resolution whose request it dropped. When a waiting request
    /// reuses that ID (IDs can repeat after a recovery), recording the waiting request's title and label for the old
    /// resolution would make the history say the user answered an action they have not answered yet (R-N40W8).
    ///
    /// Spec: a snapshot whose replay holds only a resolution of `r1` with `o1`, and whose waiting request is `r1` "rm
    /// src" offering `o1` "Go", records that resolution by its bare IDs, `r1` and `o1`, naming neither "rm src" nor
    /// "Go"; the waiting request still records its own title and label once resolved.
    #[test]
    fn a_resolution_cut_from_its_request_never_names_a_waiting_request() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
            pending_permissions: vec![asked("r1", "rm src", "Go")],
            ..match snapshot(vec![DirectAgentOutput::PermissionResolved {
                resolved_at_ms: None,
                request_id: "r1".into(),
                outcome: PermissionOutcome::Selected {
                    option_id: "o1".into(),
                },
            }]) {
                DirectAgentOutput::Snapshot(snapshot) => *snapshot,
                _ => unreachable!("snapshot() makes a snapshot"),
            }
        })));
        let row = transcript
            .rows()
            .pop()
            .expect("the replayed resolution left a row");
        assert_eq!(row.text, RowText::Host("r1".into()));
        assert_eq!(row.suffix, Some((" → ", Some("o1".to_owned()))));
        let (text, label) = record_after_resolving(&mut transcript, "r1");
        assert_eq!(text, RowText::Host("rm src".into()));
        assert_eq!(label.as_deref(), Some("Go"));
    }

    /// Why: a waiting request's copies live outside the items, so the item bounds never release them; only its
    /// resolution does. Kept past it, the records would grow with every request a long attachment sees, and a later
    /// resolution under a reused ID would name a request that is no longer asked (R-N40W8).
    ///
    /// Spec: `r1` "rm build" waits and is resolved with `o1`: no request waits, and the record line names "rm build"
    /// and "Allow". A second resolution of `r1` with no request between names the bare IDs `r1` and `o1`, neither
    /// "rm build" nor "Allow". A new `r1` "rm src" then records its own title and label.
    #[test]
    fn a_resolution_releases_its_requests_record() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::PermissionRequested(asked(
            "r1", "rm build", "Allow",
        )));
        let (text, label) = record_after_resolving(&mut transcript, "r1");
        assert!(transcript.ask().is_none());
        assert_eq!(text, RowText::Host("rm build".into()));
        assert_eq!(label.as_deref(), Some("Allow"));
        let (text, label) = record_after_resolving(&mut transcript, "r1");
        assert_eq!(text, RowText::Host("r1".into()));
        assert_eq!(label.as_deref(), Some("o1"));
        transcript.apply(DirectAgentOutput::PermissionRequested(asked(
            "r1", "rm src", "Go",
        )));
        let (text, label) = record_after_resolving(&mut transcript, "r1");
        assert_eq!(text, RowText::Host("rm src".into()));
        assert_eq!(label.as_deref(), Some("Go"));
    }

    /// Number each line so a preview of the wrong end can't pass on its row count alone.
    fn long_command(lines: usize) -> DirectAgentOutput {
        let mut start = command("x");
        let DirectAgentOutput::ToolCallStarted { body, .. } = &mut start else {
            unreachable!()
        };
        *body = vec![ToolBody::Text {
            text: (1..=lines).map(|n| format!("out {n}\n")).collect(),
        }];
        start
    }

    /// A failure or cancellation usually explains itself at the end. The cut
    /// note takes one of the twelve slots there, and expanding can only reveal
    /// retained lines. A refusal never ran, even if the agent calls it failed.
    #[test]
    fn failed_and_cancelled_commands_preview_the_end_unless_refused() {
        for (outcome, totals, cue) in [
            (ToolOutcome::Failed, None, "partial"),
            (
                ToolOutcome::Cancelled,
                Some(ToolDiffTotals {
                    added: 1,
                    removed: 0,
                }),
                "shortened",
            ),
        ] {
            let mut start = long_command(12);
            let DirectAgentOutput::ToolCallStarted {
                omitted_parts,
                diff_totals,
                ..
            } = &mut start
            else {
                unreachable!()
            };
            *omitted_parts = 1;
            *diff_totals = totals;
            for mut transcript in live_and_replayed(&[start, ended("x", outcome)]) {
                let rows = inside(&mut transcript);
                let preview = texts(&rows);
                assert_eq!(preview.len(), 14);
                assert_eq!(preview[1], format!("… 1 earlier line ({cue})"));
                assert_eq!(preview[2], "out 2");
                assert_eq!(preview[12], "out 12");
                assert_eq!(preview[13], "1 part not shown");
                toggle_row(&mut transcript, 1);
                let full = texts(&inside(&mut transcript));
                assert_eq!(full[1], "Show last 12 lines");
                assert_eq!(full[2], "out 1");
                assert_eq!(&full[3..], &preview[2..]);
                toggle_row(&mut transcript, 1);
                assert_eq!(inside(&mut transcript), rows);
            }
        }
        let mut refused = Transcript::default();
        refused.apply(long_command(13));
        refused.apply(ask_about_x());
        refused.apply(answer(Some("reject")));
        refused.apply(ended("x", ToolOutcome::Failed));
        let shown = texts(&inside(&mut refused));
        assert_eq!(shown[1], "out 1");
        assert_eq!(shown[12], "out 12");
        assert_eq!(shown[13], "… 1 more line");
    }

    /// A late failure moves the toggle above the output. Hold the first shared line or, for
    /// disjoint previews, the same depth. At the old toggle only the following prompt can
    /// hold the reader's place. Treating the toggle as line 13 would pull the view back up.
    #[test]
    fn a_late_failure_keeps_the_reader_in_or_below_the_preview() {
        for (lines, omitted, more, earlier) in [
            (20, 0, "… 8 more lines", "… 8 earlier lines"),
            (
                23,
                1,
                "… 12 more lines (partial)",
                "… 12 earlier lines (partial)",
            ),
        ] {
            let mut start = long_command(lines);
            let DirectAgentOutput::ToolCallStarted { omitted_parts, .. } = &mut start else {
                unreachable!()
            };
            *omitted_parts = omitted;
            let mut t = Transcript::default();
            t.apply(start);
            t.apply(finished("x"));
            t.apply(prompt("after"));
            toggle_row(&mut t, 0);
            let completed = t.layout();
            let head = texts(&completed.rows);
            assert_eq!(head[2], "out 1");
            assert_eq!(head[13], "out 12");
            assert_eq!(head[14], more);
            assert_eq!(head[15], "after");

            t.apply(ended("x", ToolOutcome::Failed));
            let failed = t.layout();
            let tail = texts(&failed.rows);
            assert_eq!(tail[2], earlier);
            assert_eq!(tail[15], head[15]);
            assert_eq!(
                completed.positions.survivor(&failed.positions, 14),
                Some(Survivor::kept(15, 15))
            );
            let anchor = if omitted == 0 {
                assert_eq!(tail[3], "out 9");
                Survivor::kept(10, 3)
            } else {
                // The note takes the 24th slot, so even line 12 is gone.
                assert_eq!(tail[3], "out 13");
                assert_eq!(tail[14], "1 part not shown");
                Survivor::stand_in(2, 3)
            };
            assert_eq!(
                completed.positions.survivor(&failed.positions, 2),
                Some(anchor)
            );
        }
    }

    /// One control can move past hundreds of lines on success. Anchor to
    /// the adjacent body line instead, and keep matching the body itself.
    #[test]
    fn a_command_finishing_keeps_the_body_as_the_toggle_changes_ends() {
        let mut t = Transcript::default();
        t.apply(long_command(20));
        toggle_row(&mut t, 0);
        let preview = t.layout();
        assert_eq!(texts(&preview.rows)[2], "… 8 earlier lines");
        toggle_row(&mut t, 1);
        let full = t.layout();
        assert_eq!(texts(&full.rows)[2], "Show last 12 lines");
        assert_eq!(texts(&full.rows)[11], "out 9");
        assert_eq!(
            preview.positions.survivor(&full.positions, 3),
            Some(Survivor::kept(3, 11))
        );
        let folds = t.fold_rows();
        t.apply(finished("x"));
        let done = t.layout();
        assert_eq!(texts(&done.rows)[22], "Show first 12 lines");
        assert_eq!(texts(&done.rows)[10], "out 9");
        assert_eq!(done.rows.len(), full.rows.len());
        assert_eq!(t.fold_rows(), folds);
        assert_eq!(
            full.positions.survivor(&done.positions, 2),
            Some(Survivor::kept(3, 2))
        );
        assert_eq!(
            full.positions.survivor(&done.positions, 11),
            Some(Survivor::kept(11, 10))
        );
        // An agent can amend a completed call to a failed one. The toggle then moves above the
        // body again. For a reader who had it on top, the next item holds the place.
        let mut amended = Transcript::default();
        amended.apply(long_command(20));
        amended.apply(finished("x"));
        let mut after = long_command(1);
        let DirectAgentOutput::ToolCallStarted { id, title, .. } = &mut after else {
            unreachable!()
        };
        *id = "y".into();
        *title = "after".into();
        amended.apply(after);
        toggle_row(&mut amended, 0);
        toggle_row(&mut amended, 13);
        let completed = amended.layout();
        assert_eq!(texts(&completed.rows)[21], "out 20");
        assert_eq!(texts(&completed.rows)[22], "Show first 12 lines");
        assert!(texts(&completed.rows)[23].contains("after"));
        let mut late = finished("x");
        let DirectAgentOutput::ToolCallFinished { outcome, .. } = &mut late else {
            unreachable!()
        };
        *outcome = ToolOutcome::Failed;
        amended.apply(late);
        let failed = amended.layout();
        assert_eq!(texts(&failed.rows)[2], "Show last 12 lines");
        assert_eq!(texts(&failed.rows)[22], "out 20");
        assert_eq!(
            completed.positions.survivor(&failed.positions, 22),
            Some(Survivor::kept(23, 23))
        );
        // The correction, or any later update, can also bring a shorter output that no longer has
        // the reader's line. The next item holds the place then too, whichever end the toggle was at.
        let mut shorter = finished("x");
        let DirectAgentOutput::ToolCallFinished { outcome, body, .. } = &mut shorter else {
            unreachable!()
        };
        *outcome = ToolOutcome::Failed;
        *body = Some(vec![ToolBody::Text {
            text: (1..=15).map(|n| format!("new {n}\n")).collect(),
        }]);
        amended.apply(shorter);
        let short = amended.layout();
        assert_eq!(texts(&short.rows)[2], "Show last 12 lines");
        assert_eq!(texts(&short.rows)[17], "new 15");
        assert!(texts(&short.rows)[18].contains("after"));
        assert_eq!(
            completed.positions.survivor(&short.positions, 21),
            Some(Survivor::kept(23, 18))
        );
        assert_eq!(
            failed.positions.survivor(&short.positions, 22),
            Some(Survivor::kept(23, 18))
        );
        // With nothing drawn after the command, the output's end holds the place, even if a reply
        // arrives together with the shorter output.
        let mut alone = Transcript::default();
        alone.apply(long_command(20));
        toggle_row(&mut alone, 0);
        toggle_row(&mut alone, 1);
        let drawn = alone.layout();
        assert_eq!(texts(&drawn.rows)[22], "out 20");
        assert_eq!(drawn.rows.len(), 23);
        for lines in [15, 3] {
            let mut finish = finished("x");
            let DirectAgentOutput::ToolCallFinished { body, .. } = &mut finish else {
                unreachable!()
            };
            *body = Some(vec![ToolBody::Text {
                text: (1..=lines).map(|n| format!("new {n}\n")).collect(),
            }]);
            alone.apply(finish);
            let mut after = long_command(1);
            let DirectAgentOutput::ToolCallStarted { id, title, .. } = &mut after else {
                unreachable!()
            };
            *id = format!("after {lines}");
            *title = "after".into();
            alone.apply(after);
            let layout = alone.layout();
            let place = drawn.positions.survivor(&layout.positions, 22).unwrap();
            assert!(place.stands_in);
            assert_eq!(place.old, 22);
            let end = if lines > 12 {
                "Show first 12 lines".to_owned()
            } else {
                format!("new {lines}")
            };
            assert_eq!(texts(&layout.rows)[place.new], end);
            assert!(
                layout.rows.len() > place.new + 1,
                "the premise: the new call follows"
            );
        }
        toggle_row(&mut t, 21);
        let head = t.layout();
        assert_eq!(texts(&head.rows)[14], "… 8 more lines");
        assert_eq!(
            preview.positions.survivor(&head.positions, 3),
            Some(Survivor::kept(3, 10))
        );
        assert_eq!(
            head.positions.survivor(&done.positions, 14),
            Some(Survivor::kept(14, 14))
        );
    }

    /// Why: an open drawer must not let one long edit or command output push the conversation off screen; the design
    /// caps it and says how much is hidden.
    ///
    /// Spec: an edit whose changed region is 20 lines shows its path and 11 changed lines (12 body lines), then
    /// "… 9 more lines". Expanding shows every changed line and collapsing restores the preview. Neither counts
    /// as new output, and the stat counts every added and removed line.
    #[test]
    fn an_open_drawer_is_capped_and_says_what_it_hides() {
        let mut transcript = Transcript::default();
        let new_text: String = (0..20).map(|n| format!("line {n}\n")).collect();
        transcript.apply(DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: "e1".into(),
            kind: ToolKind::Edit,
            title: "src/lib.rs".into(),
            locations: Vec::new(),
            body: vec![ToolBody::Diff {
                truncated: false,
                path: "src/lib.rs".into(),
                old_text: None,
                new_text,
            }],
        });
        transcript.apply(finished("e1"));
        toggle_row(&mut transcript, 0);
        let folds = transcript.fold_rows();
        let rows = inside(&mut transcript);
        assert_eq!(rows[0].stat_text().as_deref(), Some("+20 −0"));
        assert_eq!(rows.len(), 1 + DRAWER_LINES + 1);
        assert_eq!(
            texts(&rows).last().map(String::as_str),
            Some("… 9 more lines")
        );
        toggle_row(&mut transcript, 13);
        assert_eq!(texts(&inside(&mut transcript))[21], "+ line 19");
        assert_eq!(transcript.fold_rows(), folds + 9);
        toggle_row(&mut transcript, 22);
        assert_eq!(inside(&mut transcript), rows);
        assert_eq!(transcript.fold_rows(), folds);
    }

    /// Why: the activity line shows the plan's progress (`plan n/m`), and the composer queues prompts only while a turn
    /// runs, so the model must know exactly when one is running.
    ///
    /// Spec: a plan with one of three steps completed reads (1, 3); a turn is running between its start and finish and
    /// after a snapshot that reports it.
    #[test]
    fn the_plan_and_the_running_turn_follow_their_events() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::PlanUpdated {
            entries: vec![
                PlanEntry {
                    content: "a".into(),
                    status: PlanStatus::Completed,
                },
                PlanEntry {
                    content: "b".into(),
                    status: PlanStatus::InProgress,
                },
                PlanEntry {
                    content: "c".into(),
                    status: PlanStatus::Pending,
                },
            ],
        });
        assert_eq!(transcript.plan_progress(), Some((1, 3)));
        transcript.apply(DirectAgentOutput::TurnStarted {
            turn: 4,
            started_at_ms: 1_000,
        });
        assert_eq!(transcript.turn().map(|t| t.turn), Some(4));
        transcript.apply(DirectAgentOutput::TurnFinished {
            turn: 4,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: Some(2_000),
        });
        assert_eq!(transcript.turn(), None);
    }

    /// Why: R-W4Y0S. A Restart's new run numbers its turns from 1 again, so keyed by turn number alone, the new run's
    /// turn 1 thoughts took ordinals after the earlier run's turn 1 thought; once the earlier run aged out of the
    /// snapshot, a reattach's rebuild numbered them from 0, and the fold the user made on the new run's first thought
    /// moved to its second (triage `trailing-thought-after-restart.md`).
    ///
    /// Spec: with the earlier run's turn 1 thought, the separator, and the new run's turn 1 (another start time) with
    /// two thoughts, opening the new run's first thought keeps it open and the second folded after a rebuild from a
    /// snapshot that holds only the new run's turn; the earlier run's thought stays folded in the first model.
    #[test]
    fn a_thought_fold_survives_a_rebuild_after_a_restart_reuses_its_turn_number() {
        let started = |turn: u64, started_at_ms: u64| DirectAgentOutput::TurnStarted {
            turn,
            started_at_ms,
        };
        let new_run = vec![
            started(1, 5_000),
            thought("new first"),
            DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: "between".into(),
            },
            thought("new second"),
        ];
        let mut whole = vec![started(1, 1_000), thought("earlier"), restarted()];
        whole.extend(new_run.clone());
        let thought_at = |transcript: &Transcript, text: &str| -> Item {
            transcript
                .items()
                .iter()
                .find(|item| matches!(item, Item::Thought { text: t, .. } if t == text))
                .cloned()
                .expect("the thought is there")
        };
        let mut transcript = Transcript::default();
        transcript.apply(snapshot(whole));
        let Item::Thought { key: first, .. } = thought_at(&transcript, "new first") else {
            unreachable!("thought_at returns a thought")
        };
        transcript.toggle(&first, false);
        let opened = |transcript: &Transcript, text: &str| {
            transcript.open(&thought_at(transcript, text)) == Some(true)
        };
        assert!(opened(&transcript, "new first"), "the premise: opened");
        assert!(!opened(&transcript, "new second"));
        assert!(!opened(&transcript, "earlier"));

        transcript.apply(DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
            earlier_omitted: true,
            ..match snapshot(new_run) {
                DirectAgentOutput::Snapshot(snapshot) => *snapshot,
                _ => unreachable!("snapshot() makes a snapshot"),
            }
        })));
        assert!(
            opened(&transcript, "new first"),
            "the user's fold outlives the earlier run's ageing out"
        );
        assert!(!opened(&transcript, "new second"), "and stays its own");
    }

    /// A snapshot of `transcript` as `change` makes it.
    fn snapshot_with(
        transcript: Vec<DirectAgentOutput>,
        change: impl FnOnce(&mut DirectAgentSnapshot),
    ) -> DirectAgentOutput {
        let DirectAgentOutput::Snapshot(mut state) = snapshot(transcript) else {
            unreachable!("snapshot() makes a snapshot")
        };
        change(&mut state);
        DirectAgentOutput::Snapshot(state)
    }

    /// A reply, which ends the thought before it, so that the next one is another thought.
    fn between() -> DirectAgentOutput {
        DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: "between".into(),
        }
    }

    /// Open the thought that reads `text`, and ask for its full body too.
    fn open_thought(transcript: &mut Transcript, text: &str) {
        let key = transcript
            .items()
            .iter()
            .find_map(|item| match item {
                Item::Thought { text: t, key, .. } if t == text => Some(key.clone()),
                _ => None,
            })
            .expect("the thought is there");
        transcript.toggle(&key, false);
        transcript.toggle(&FoldKey::Full(Box::new(key)), false);
        assert_eq!(open_thoughts(transcript), [text], "the premise: opened");
    }

    /// Return choices on retained thoughts, including those inside closed work.
    fn open_thoughts(transcript: &Transcript) -> Vec<&str> {
        let open: Vec<_> = transcript
            .items()
            .iter()
            .filter(|item| transcript.open(item) == Some(true))
            .filter_map(|item| match item {
                Item::Thought { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(transcript.folds.len(), open.len() * 2, "drawer and body");
        open
    }

    /// A refusal is local to this viewer. It must leave other thoughts' identities alone (R-W4Y0S).
    ///
    /// Spec: with a refusal in the middle of a turn's first thought, of a prompt or of an input without an ID, the second
    /// thought the user opened is the one that is open after a reattach, and the only one.
    #[test]
    fn a_refusal_inside_a_thought_moves_no_later_choice() {
        for refusal in [
            DirectAgentOutput::PromptRefused {
                prompt_id: "p".into(),
                text: "no".into(),
            },
            DirectAgentOutput::Notice {
                kind: NoticeKind::InputRefused,
                text: "no".into(),
            },
        ] {
            let started = DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 1_000,
            };
            let kept = [
                started,
                thought_chunk("stream", "fir"),
                thought_chunk("stream", "st"),
                read_call("a"),
                thought("second"),
                read_call("b"),
                thought("third"),
            ];
            let mut transcript = Transcript::default();
            for (at, event) in kept.iter().enumerate() {
                if at == 2 {
                    transcript.apply(refusal.clone());
                }
                transcript.apply(event.clone());
            }
            open_thought(&mut transcript, "second");
            transcript.apply(snapshot(kept.to_vec()));
            assert_eq!(open_thoughts(&transcript), ["second"], "{refusal:?}");
        }
    }

    /// A cut can lose the start of a turn and the preceding thought. Neither losing nor
    /// restoring that prefix may move the reader's choice, even after the thought changes.
    #[test]
    fn a_thought_keeps_its_choice_by_id_across_cuts() {
        let mut t = Transcript::default();
        let first = thought_chunk("first", "early");
        let second = thought_chunk("second", "later");
        t.apply(snapshot(vec![first.clone(), between(), second.clone()]));
        open_thought(&mut t, "later");
        t.apply(snapshot_with(vec![second], |state| {
            state.earlier_omitted = true
        }));
        assert_eq!(open_thoughts(&t), ["later"]);
        let edit = DirectAgentOutput::ThoughtDelta {
            item_id: "second".into(),
            revision: u64::MAX,
            replace: true,
            text: "corrected".into(),
        };
        t.apply(edit.clone());
        assert_eq!(open_thoughts(&t), ["corrected"]);
        t.apply(snapshot(vec![first, between(), edit]));
        assert_eq!(open_thoughts(&t), ["corrected"]);
        t.apply(snapshot(vec![thought("corrected")]));
        assert!(
            open_thoughts(&t).is_empty(),
            "a different thought with the same text"
        );
    }

    /// The viewer can trim the start of a turn that the supervisor still retains (R-W4Y0S, R-9AFFA).
    ///
    /// Spec: with a turn's start and its first thought trimmed away here, but not by the supervisor, the turn's second
    /// thought, which the user opened, is still open after a reattach.
    #[test]
    fn a_start_only_the_trim_dropped_keeps_the_choices() {
        let turn = ActiveTurn {
            turn: 7,
            started_at_ms: 1_000,
            uncertain: false,
        };
        let events = [
            DirectAgentOutput::TurnStarted {
                turn: 7,
                started_at_ms: 1_000,
            },
            thought("first"),
            prompt(&"x".repeat(MAX_ITEM_BYTES - 1_000)),
            thought("second"),
            prompt(&"x".repeat(2_000)),
        ];
        let again = || snapshot_with(events.to_vec(), |state| state.turn = Some(turn));
        let mut transcript = Transcript::default();
        transcript.apply(snapshot(Vec::new()));
        for event in &events {
            transcript.apply(event.clone());
        }
        assert!(
            transcript.earlier_omitted()
                && matches!(&transcript.items()[0], Item::Thought { text, .. } if text == "second"),
            "the premise: the trim took the turn's start"
        );
        open_thought(&mut transcript, "second");
        transcript.apply(again());
        assert_eq!(open_thoughts(&transcript), ["second"]);
        transcript.apply(again());
        assert_eq!(open_thoughts(&transcript), ["second"], "and again");
    }

    /// Why: a run that failed or lost its session takes no more prompts, and what the supervisor held is dropped
    /// (R-D4659) while the agent process lives on, so the held list must empty then as it does on an exit, or the
    /// pane draws dropped prompts as still waiting at the agent.
    ///
    /// Spec: a snapshot holding `a`, then a live `Failed`, leaves none held; the same for a live `SessionLost`; a live
    /// `Ready` leaves `a` held.
    #[test]
    fn held_prompts_leave_when_the_run_fails_or_loses_its_session() {
        for (phase, kept) in [
            (DirectAgentPhase::Failed, 0),
            (DirectAgentPhase::SessionLost, 0),
            (DirectAgentPhase::Ready, 1),
        ] {
            let mut transcript = Transcript::default();
            transcript.apply(DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
                unread_prompts: Vec::new(),
                queued_prompts: queue(&["a"], 1),
                ..match snapshot(Vec::new()) {
                    DirectAgentOutput::Snapshot(snapshot) => *snapshot,
                    _ => unreachable!("snapshot() makes a snapshot"),
                }
            })));
            transcript.apply(DirectAgentOutput::PhaseChanged { phase });
            assert_eq!(transcript.held().len(), kept, "{phase:?}");
        }
    }

    /// Snapshot fields with `queued` as the supervisor's queue, ids from 1 in order, and `phase` as its phase.
    fn holding(phase: DirectAgentPhase, queued: &[&str]) -> DirectAgentOutput {
        DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
            phase,
            unread_prompts: Vec::new(),
            queued_prompts: queue(queued, 1),
            ..match snapshot(Vec::new()) {
                DirectAgentOutput::Snapshot(snapshot) => *snapshot,
                _ => unreachable!("snapshot() makes a snapshot"),
            }
        }))
    }

    /// The prompts `texts` as the supervisor lists them, with ids counting up from `first`.
    fn queue(texts: &[&str], first: u64) -> Vec<QueuedPrompt> {
        texts
            .iter()
            .zip(first..)
            .map(|(text, id)| QueuedPrompt {
                wait: None,
                synthetic: false,
                checkpoint_bytes: farhelm_proto::direct_agent::queued_prompt_bytes(
                    text,
                    &[],
                    &[],
                    Some(&id.to_string()),
                ),
                text: (*text).into(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: id.to_string(),
            })
            .collect()
    }

    /// The held prompts' texts, oldest first.
    fn held_texts(transcript: &Transcript) -> Vec<String> {
        transcript
            .held()
            .iter()
            .map(|held| held.text.clone())
            .collect()
    }

    /// Why: R-6A50T. The supervisor tells every change to its queue with a queue update, a prompt it sends included,
    /// so the held list must never be settled by matching a prompt's text: while the agent starts, a `UserPrompt` may be
    /// a `session/load` replaying history, and a launch prompt is sent apart from the queue, either of which can share a
    /// held prompt's text. A replay and then a turn with the same words both leave the queue alone until
    /// a queue update says otherwise.
    #[test]
    fn a_prompt_with_a_held_prompts_text_leaves_the_held_list_alone() {
        let mut transcript = Transcript::default();
        transcript.apply(holding(DirectAgentPhase::Starting, &["a", "b"]));
        transcript.apply(prompt("b"));
        transcript.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: "earlier".into(),
        });
        assert_eq!(held_texts(&transcript), ["a", "b"]);
        transcript.apply(prompt("b"));
        transcript.apply(prompt("a"));
        transcript.apply(DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 1,
        });
        assert_eq!(held_texts(&transcript), ["a", "b"]);
        transcript.apply(DirectAgentOutput::QueueUpdated {
            prompts: queue(&["b"], 2),
            retracted: None,
        });
        assert_eq!(held_texts(&transcript), ["b"]);
    }

    /// Why: the held list is what the view draws as waiting at the agent, and what it settles a prompt cut off by a
    /// reattach against (R-A70GF). It must follow the supervisor's queue exactly: each live queue update replaces it
    /// whole, in the order the supervisor sends them (a dispatch's update comes before the prompt's echo), and nothing
    /// held survives the agent ending.
    ///
    /// Spec: a ready snapshot holding `a` and `b` lists both with their ids; an update adding `c` lists all three; an
    /// update dropping `a` followed by `a`'s `UserPrompt` and `TurnStarted` leaves `b` and `c` with their ids, and `a`
    /// as the last prompt; a `UserPrompt` with `c`'s text leaves `c` held; an update naming `b` as retracted leaves `c`;
    /// an empty update leaves none; an update adding `d` and then `Exited` leaves none.
    #[test]
    fn held_prompts_follow_the_supervisors_queue_updates() {
        let mut transcript = Transcript::default();
        transcript.apply(holding(DirectAgentPhase::Ready, &["a", "b"]));
        assert_eq!(transcript.held(), queue(&["a", "b"], 1));
        transcript.apply(DirectAgentOutput::QueueUpdated {
            prompts: queue(&["a", "b", "c"], 1),
            retracted: None,
        });
        assert_eq!(held_texts(&transcript), ["a", "b", "c"]);
        transcript.apply(DirectAgentOutput::QueueUpdated {
            prompts: queue(&["b", "c"], 2),
            retracted: None,
        });
        transcript.apply(prompt("a"));
        transcript.apply(DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 1,
        });
        assert_eq!(transcript.held(), queue(&["b", "c"], 2));
        assert_eq!(transcript.prompts().last(), Some("a"));
        transcript.apply(prompt("c"));
        assert_eq!(held_texts(&transcript), ["b", "c"]);
        transcript.apply(DirectAgentOutput::QueueUpdated {
            prompts: queue(&["c"], 3),
            retracted: Some("2".into()),
        });
        assert_eq!(held_texts(&transcript), ["c"]);
        transcript.apply(DirectAgentOutput::QueueUpdated {
            prompts: Vec::new(),
            retracted: None,
        });
        assert!(transcript.held().is_empty());
        transcript.apply(DirectAgentOutput::QueueUpdated {
            prompts: queue(&["d"], 4),
            retracted: None,
        });
        transcript.apply(DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        });
        assert!(transcript.held().is_empty());
    }

    /// The index must shrink with the model. In particular, a later edit must still find
    /// the survivor at its new slot, even after a trim and a withdrawal in the same frame.
    #[test]
    fn text_slots_follow_trims_and_withdrawals() {
        let mut t = Transcript::default();
        for _ in 0..=MAX_ITEMS {
            t.apply(thought("short"));
        }
        assert!(t.earlier_omitted());
        assert_eq!(t.text_slots.len(), TRIM_ITEMS);
        let id = |i: usize| match &t.items[i] {
            Item::Thought {
                key: FoldKey::Thought(id),
                ..
            } => id.clone(),
            _ => unreachable!(),
        };
        let first = id(0);
        let last = id(TRIM_ITEMS - 1);
        let replace = |item_id, text: &str| DirectAgentOutput::ThoughtDelta {
            item_id,
            revision: u64::MAX,
            replace: true,
            text: text.into(),
        };
        t.apply(replace(first, ""));
        t.apply(replace(last, "changed"));
        assert_eq!(t.text_slots.len(), TRIM_ITEMS - 1);
        assert!(matches!(t.items.last(), Some(Item::Thought { text, .. }) if text == "changed"));
        assert_eq!(t.bytes, (TRIM_ITEMS - 2) * 5 + 7);
    }

    /// Why: a long live attachment only ever adds to the model, and the supervisor's transcript bound limits only what
    /// a snapshot carries; without a bound of its own the view's memory, and every rebuild of its rows, would grow for
    /// as long as the session stays open. Dropping the oldest items must say so, as a cut snapshot does. A trim leaves
    /// slack, or every later delta would trim again, moving a scrolled-up reader's rows and every row's index; and it
    /// counts the rows it dropped, which the view's pill and scroll position need.
    ///
    /// Spec: past [`MAX_ITEMS`] items the oldest go until [`TRIM_ITEMS`] remain, the newest is the last one added, the
    /// rows start with the reason for the trim, and the dropped items' rows are counted. The next item added
    /// drops nothing. Past [`MAX_ITEM_BYTES`] of text the oldest go too, but the newest stays whatever its size.
    #[test]
    fn the_model_drops_its_oldest_items_past_its_bounds_and_says_so() {
        let mut one = Transcript::default();
        one.apply(prompt("p"));
        let rows_per_prompt = one.rows().len();

        let mut transcript = Transcript::default();
        for n in 0..=MAX_ITEMS {
            transcript.apply(prompt(&format!("p{n}")));
        }
        assert_eq!(transcript.items().len(), TRIM_ITEMS);
        assert_eq!(
            transcript.trimmed_rows(),
            (MAX_ITEMS + 1 - TRIM_ITEMS) * rows_per_prompt
        );
        assert_eq!(
            transcript.prompts().last(),
            Some(format!("p{MAX_ITEMS}").as_str())
        );
        assert_eq!(
            texts(&transcript.rows()).first().map(String::as_str),
            Some("Earlier messages were omitted to stay within the transcript size limit")
        );
        transcript.apply(prompt("one more"));
        assert_eq!(
            transcript.items().len(),
            TRIM_ITEMS + 1,
            "a trim leaves slack: the next item drops nothing"
        );

        let mut transcript = Transcript::default();
        let big = "x".repeat(MAX_ITEM_BYTES / 2 + 1);
        transcript.apply(prompt(&big));
        transcript.apply(prompt("small"));
        assert_eq!(transcript.items().len(), 2, "within the byte bound");
        transcript.apply(prompt(&big));
        assert_eq!(
            transcript.prompts().last(),
            Some(big.as_str()),
            "the newest stays"
        );
        assert!(
            transcript.items().len() < 3,
            "the oldest went past the byte bound"
        );
        let huge = "y".repeat(MAX_ITEM_BYTES + 1);
        transcript.apply(prompt(&huge));
        assert_eq!(
            transcript.items().len(),
            1,
            "only the newest, oversized, item stays"
        );
    }

    /// Why: R-67S0N lays agent text out at its line breaks before it becomes a row, and a tool call's title is agent
    /// text (an execute call's title is its command, often several lines); drawn whole in one header row, every line
    /// break would show as an escape. The header holds the first line alone, so the rest must be in the open drawer:
    /// the trailing review found it dropped there, leaving a command's later lines (`rm -rf build` after `make`)
    /// nowhere on screen. They are body lines under R-F20D9's cap, so a long command cannot push the conversation away
    /// and the count still says what is hidden.
    ///
    /// A short command shows the title's remaining lines immediately. During a long one they
    /// can fall outside the tail preview. Expansion must still show them ahead of the output,
    /// and the stat must still count only the output. A finished read folds the rest of its title.
    #[test]
    fn a_multi_line_title_heads_its_drawer_and_leads_its_body() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: "x1".into(),
            kind: ToolKind::Execute,
            title: "make\nrm -rf build".into(),
            locations: Vec::new(),
            body: Vec::new(),
        });
        assert_eq!(texts(&inside(&mut transcript)), ["run make"]);
        toggle_row(&mut transcript, 0);
        assert_eq!(
            texts(&inside(&mut transcript)),
            ["run make", "rm -rf build"]
        );

        let mut transcript = Transcript::default();
        let output: String = (0..12).map(|n| format!("out {n}\n")).collect();
        transcript.apply(DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: "x2".into(),
            kind: ToolKind::Execute,
            title: "printf 'first line'\nprintf 'second line'\nprintf 'third line'".into(),
            locations: Vec::new(),
            body: vec![ToolBody::Text { text: output }],
        });
        toggle_row(&mut transcript, 0);
        let rows = inside(&mut transcript);
        let shown = texts(&rows);
        assert_eq!(rows.len(), 1 + DRAWER_LINES + 1, "{shown:?}");
        assert_eq!(shown[0], "run printf 'first line'");
        assert_eq!(shown[1], "… 2 earlier lines");
        assert_eq!(shown[2], "out 0");
        assert_eq!(shown[DRAWER_LINES + 1], "out 11");
        assert_eq!(rows[0].stat_text().as_deref(), Some("12 lines · running"));
        toggle_row(&mut transcript, 1);
        let expanded = texts(&inside(&mut transcript));
        assert_eq!(expanded[1], "Show last 12 lines");
        assert_eq!(expanded[2], "printf 'second line'");
        assert_eq!(expanded[3], "printf 'third line'");
        assert_eq!(&expanded[4..], &shown[2..]);

        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: "r1".into(),
            kind: ToolKind::Read,
            title: "cat a.txt\ncat b.txt".into(),
            locations: Vec::new(),
            body: Vec::new(),
        });
        transcript.apply(finished("r1"));
        assert_eq!(texts(&inside(&mut transcript)), ["read cat a.txt"]);
    }

    /// Why: R-Z6HX9 draws a reply's markdown, and the copy holds what was drawn, so the model must drop exactly the
    /// markup: a heading's `#`s, a code fence's lines, and the markers of `**strong**` and `` `code` `` spans, while
    /// every character of text stays (it is drawn escaped later). Markup that does not close is text, and a prompt is
    /// never read as markdown, since a `#` the user typed means itself.
    ///
    /// Spec: a reply of a heading, a line with a strong and a code span, an unclosed `**`, and a fenced block makes a
    /// heading row, a markdown row of its spans, a plain row keeping the `**`, and the fenced line as a code-block
    /// row, with the fence lines gone; the reply's mark is on its first row. A prompt `# not a heading` stays one
    /// plain prompt row.
    #[test]
    fn a_replys_markdown_loses_its_markers_and_keeps_its_text() {
        let mut transcript = Transcript::default();
        transcript.apply(snapshot(vec![
            DirectAgentOutput::UserPrompt {
                synthetic: false,
                text: "# not a heading".into(),
                attachments: Vec::new(),
                recordings: Vec::new(),
                prompt_id: None,
            },
            DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: "## Plan\n**do** it with `make`\n2 ** 3\n```sh\nmake all\n```\n".into(),
            },
        ]));
        let rows = transcript.rows();
        assert_eq!(rows[0].text, RowText::Host("# not a heading".into()));
        let reply = &rows[1..];
        assert_eq!(
            reply
                .iter()
                .map(|row| (row.text.clone(), row.block, row.mark))
                .collect::<Vec<_>>(),
            [
                (
                    RowText::Markdown(vec![Span {
                        text: "Plan".into(),
                        ..Default::default()
                    }]),
                    Block::Heading(2),
                    Mark::Reply
                ),
                (
                    RowText::Markdown(vec![
                        Span {
                            text: "do".into(),
                            strong: true,
                            ..Default::default()
                        },
                        Span {
                            text: " it with ".into(),
                            ..Default::default()
                        },
                        Span {
                            text: "make".into(),
                            code: true,
                            ..Default::default()
                        },
                    ]),
                    Block::Text,
                    Mark::None
                ),
                (RowText::Host("2 ** 3".into()), Block::Text, Mark::None),
                (RowText::Host("make all".into()), Block::Code, Mark::None),
            ]
        );
    }

    /// A voice reply often quotes an interpretation before explaining it. Strip the quote
    /// markers and emphasis, but preserve literal arithmetic, identifiers, unfinished syntax,
    /// unsupported links and the contents of code blocks.
    #[test]
    fn reply_quotes_emphasis_and_unfinished_links_keep_literal_text() {
        let mut rows = Vec::new();
        reply_into(
            &mut rows,
            "> > *one* and _two_ **[link](notes/a.md)**\nsnake_case and 2 * 3 * 4\n[title](a \"b\") ![image](a) [a [b](c)](d)\n[open](https://one.example/*x*\n```\n> *quoted* [label](dest)\n```",
            &HashMap::new(),
            ReplyEnd::Over,
            0,
            &mut Tables::default(),
        );
        assert_eq!(
            texts(&rows),
            [
                "one and two link",
                "snake_case and 2 * 3 * 4",
                "[title](a \"b\") ![image](a) [a [b](c)](d)",
                "[open](https://one.example/*x*",
                "> *quoted* [label](dest)"
            ]
        );
        assert!(rows[0].indented && !rows[4].indented);
        assert_eq!(rows[4].block, Block::Code);
        let RowText::Markdown(runs) = &rows[0].text else {
            panic!("expected formatted quote")
        };
        assert!(runs[0].italic && runs[2].italic && runs[4].strong);
        assert_eq!(runs[4].target.as_deref(), Some("notes/a.md"));
        // The unfinished URL has a slash, so it can be a path candidate, but
        // the parser must not treat it as a completed label.
        assert!(
            rows[1..]
                .iter()
                .all(|row| !matches!(&row.text, RowText::Markdown(runs)
            if runs.iter().any(|span| span.target.is_some())))
        );
        assert!(rows[4].line.is_none());
    }

    /// Link detection uses the drawn text. Losing a marker inside an address or a glob
    /// would send a click to a different destination.
    #[test]
    fn italics_leave_printed_addresses_and_paths_intact() {
        for text in [
            "https://example.org/_next_/a.js",
            "https://x.org/?_a=1&b_=2",
            "/srv/_build_/out.txt",
            "src/*/foo/*.rs",
            "_generated_.rs",
            "https://x.org/?a[_]=1&b[_]=2",
            "?sort[_id]=1&x[b_]=2",
            "matrix[*][*]",
        ] {
            assert_eq!(
                spans(text),
                [Span {
                    text: text.into(),
                    ..Default::default()
                }]
            );
        }
    }

    /// A stray `*` or `_` must not take a later word's closing marker. That would drop a
    /// character from a glob or a path and leave the emphasized word with a bare marker.
    #[test]
    fn a_stray_marker_leaves_later_italics_alone() {
        for (text, before, word) in [
            ("Run *.rs files *only* here", "Run *.rs files ", "only"),
            (
                "f(*args), which is *important*",
                "f(*args), which is ",
                "important",
            ),
            (
                "see _build/out.txt and _then_ go",
                "see _build/out.txt and ",
                "then",
            ),
            ("*a *b *c*", "*a *b ", "c"),
        ] {
            let runs = spans(text);
            let shown: String = runs
                .iter()
                .take_while(|s| !s.italic)
                .map(|s| &*s.text)
                .collect();
            assert_eq!(shown, before, "{text}");
            let italic: Vec<_> = runs.iter().filter(|s| s.italic).map(|s| &*s.text).collect();
            assert_eq!(italic, [word], "{text}");
        }
    }

    /// A code label naming its own file must still take an ordinary file click.
    /// Only labels with a different displayed spelling need a disclosure.
    #[test]
    fn styled_labels_compare_their_drawn_text_with_the_target() {
        let runs =
            spans("[`src/main.rs`](src/main.rs) [`main`](src/main.rs) [**bold**](x) [_note_](y)");
        assert!(runs[0].code && runs[0].target.is_none());
        assert_eq!(runs[0].text, "src/main.rs");
        assert!(runs[2].code);
        assert_eq!(runs[2].text, "main");
        assert_eq!(runs[2].target.as_deref(), Some("src/main.rs"));
        assert!(runs[4].strong && runs[4].text == "bold");
        assert!(runs[6].italic && runs[6].text == "note");
    }

    /// Punctuation in a nested span must survive outer emphasis, even when it spells
    /// the closing marker. In particular, never split the link's destination.
    #[test]
    fn emphasis_skips_markers_inside_bold_code_and_links() {
        let runs = spans("*Note: this is **important** stuff.*");
        assert!(runs[1].strong && runs[1].italic && runs[1].text == "important");
        assert!(runs[2].italic && runs[2].text == " stuff.");
        let runs = spans("*the `*` operator*");
        assert!(runs[1].code && runs[1].text == "*");
        assert!(runs[2].italic && runs[2].text == " operator");
        let runs = spans("_see [notes](docs/_index_.md) first_");
        assert_eq!(runs[1].target.as_deref(), Some("docs/_index_.md"));
        assert!(runs[1].italic && runs[2].italic && runs[2].text == " first");
    }

    /// A command with a backtick in it is written between longer runs, and losing the inner ones would show a different
    /// command than the agent wrote. Specified: a run closes only at the next one of its length, one padding space goes
    /// from each end unless the code is all spaces, and a run without a partner is text that hides no later code. Bold
    /// and italics skip such code as they skip any other.
    #[test]
    fn longer_backtick_runs_quote_code_with_backticks() {
        for (text, before, code, after) in [
            ("Run ``echo `date` `` now", "Run ", "echo `date` ", " now"),
            ("Run `` `date` `` now", "Run ", "`date`", " now"),
            ("a ``b`c`` d", "a ", "b`c", " d"),
            ("a `  ` b", "a ", "  ", " b"),
            ("a ` b` c", "a ", " b", " c"),
            ("a `` b `c` d", "a `` b ", "c", " d"),
            ("a ``` b `` c `d` e", "a ``` b `` c ", "d", " e"),
        ] {
            let runs = spans(text);
            let shown: Vec<_> = runs.iter().map(|span| (&*span.text, span.code)).collect();
            assert_eq!(
                shown,
                [(before, false), (code, true), (after, false)],
                "{text}"
            );
        }
        for (text, strong) in [("**a ``b`**`c`` d**", true), ("*a ``b`* `c`` d*", false)] {
            let runs = spans(text);
            let shown: Vec<_> = runs.iter().map(|span| (&*span.text, span.code)).collect();
            assert_eq!(shown[0], ("a ", false), "{text}");
            assert!(shown[1].1, "{text}");
            assert_eq!(shown[2], (" d", false), "{text}");
            assert!(
                runs.iter()
                    .all(|span| span.strong == strong && span.italic != strong),
                "{text}"
            );
        }
    }

    /// One missing parenthesis must not cost the rest of the line its formatting, nor let a later unfinished link's
    /// path be shortened (R-Z6HX9). Specified: an unclosed link keeps its spelling up to the next whitespace, and the
    /// line reads as usual from there, also inside bold and italics, whose markers inside that spelling don't count.
    #[test]
    fn an_unclosed_link_leaves_the_rest_of_the_line_alone() {
        let runs = spans("[a](b *c* `d` [e](f) [g](/h/i");
        let shown: Vec<_> = runs.iter().map(|span| &*span.text).collect();
        assert_eq!(
            shown,
            ["[a](b", " ", "c", " ", "d", " ", "e", " ", "[g](/h/i"]
        );
        assert!(runs[0].literal_link && runs[8].literal_link);
        assert!(runs[2].italic && runs[4].code);
        assert_eq!(runs[6].target.as_deref(), Some("f"));
        for (text, strong) in [("**[a](b** c** d", true), ("*[a](b* c* d", false)] {
            let runs = spans(text);
            let shown: Vec<_> = runs.iter().map(|span| &*span.text).collect();
            let marker = if strong { "**" } else { "*" };
            assert_eq!(shown, [&*format!("[a](b{marker}"), " c", " d"], "{text}");
            assert!(runs[0].literal_link, "{text}");
            assert!(
                runs[..2]
                    .iter()
                    .all(|span| span.strong == strong && span.italic != strong),
                "{text}"
            );
            assert!(!runs[2].strong && !runs[2].italic, "{text}");
        }
    }

    /// Agents often bracket a severity or a list of code. Brackets that start no link must
    /// leave the bold and code inside them alone, also when emphasis surrounds the brackets.
    #[test]
    fn brackets_without_a_destination_keep_their_formatting() {
        let runs = spans("[**High**] use [`Foo`]");
        assert!(runs[1].strong && runs[1].text == "High");
        assert!(runs[3].code && runs[3].text == "Foo");
        assert!(runs.iter().all(|span| span.target.is_none()));
        let runs = spans("*see [the `*` rule] first*");
        assert!(runs[1].code && runs[1].italic && runs[1].text == "*");
        assert!(runs[2].italic && runs[2].text == " rule] first");
    }

    /// Neither a quoted example missing its closing fence nor the opening bracket of
    /// a half-open range should suppress formatting in the explanation that follows.
    #[test]
    fn leaving_a_quote_ends_its_code_block() {
        let mut rows = Vec::new();
        reply_into(
            &mut rows,
            "> ```\n> **code**\nThe range [0, 10) is **half-open**, see `len`",
            &HashMap::new(),
            ReplyEnd::Over,
            0,
            &mut Tables::default(),
        );
        assert_eq!(
            texts(&rows),
            ["**code**", "The range [0, 10) is half-open, see len"]
        );
        assert!(rows[0].indented && rows[0].block == Block::Code);
        assert!(!rows[1].indented && rows[1].block == Block::Text);
        let RowText::Markdown(runs) = &rows[1].text else {
            panic!("expected formatted explanation")
        };
        assert!(runs[1].strong && runs[3].code);
        let runs = spans("*range [0, 10) see [notes](a*) here*");
        assert_eq!(runs[0].text, "range [0, 10) see ");
        assert!(runs[1].italic && runs[1].text == "notes");
        assert_eq!(runs[1].target.as_deref(), Some("a*"));
        assert!(runs[2].italic && runs[2].text == " here");
    }

    /// A fence line isn't drawn, so taking a line with a command on it for one would hide the command and turn the
    /// prose after it into code. Three or more backticks or tildes open a block only without another of the same
    /// character later on the line. Only a bare run of that character at least as long closes it.
    #[test]
    fn only_fence_lines_are_left_out_of_a_reply() {
        let read = |text: &str| {
            let mut rows = Vec::new();
            reply_into(
                &mut rows,
                text,
                &HashMap::new(),
                ReplyEnd::Over,
                0,
                &mut Tables::default(),
            );
            let blocks: Vec<_> = rows.iter().map(|row| row.block).collect();
            texts(&rows).into_iter().zip(blocks).collect::<Vec<_>>()
        };
        let expected = |rows: &[(&str, Block)]| {
            rows.iter()
                .map(|(text, block)| (text.to_string(), *block))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            read("Run this:\n```cargo test```\n# Then **read**"),
            expected(&[
                ("Run this:", Block::Text),
                ("cargo test", Block::Text),
                ("Then read", Block::Heading(1)),
            ])
        );
        assert_eq!(
            read("~~~cargo test~~~\n~~`\n# Next"),
            expected(&[
                ("~~~cargo test~~~", Block::Text),
                ("~~`", Block::Text),
                ("Next", Block::Heading(1)),
            ])
        );
        assert_eq!(
            read("~~~~md\n~~~\n````\n~~~~ text\n~~~~~  \n# Next"),
            expected(&[
                ("~~~", Block::Code),
                ("````", Block::Code),
                ("~~~~ text", Block::Code),
                ("Next", Block::Heading(1)),
            ])
        );
        assert_eq!(
            read("```md\n~~~\n# x\n~~~\n```"),
            expected(&[
                ("~~~", Block::Code),
                ("# x", Block::Code),
                ("~~~", Block::Code),
            ])
        );
        assert_eq!(
            read("````md\n```sh\n# x\n```\n`````  \n**after**"),
            expected(&[
                ("```sh", Block::Code),
                ("# x", Block::Code),
                ("```", Block::Code),
                ("after", Block::Text),
            ])
        );
        assert_eq!(
            read("```\n```text\n``` `x`\n```\nafter"),
            expected(&[
                ("```text", Block::Code),
                ("``` `x`", Block::Code),
                ("after", Block::Text),
            ])
        );
    }

    /// A Markdown example must keep its first blank line and its table delimiter, both as it arrives and on
    /// replay. If the table scan misses the tilde fence it can take the delimiter away even when the rows
    /// themselves know they're code.
    #[test]
    fn a_tilde_fence_keeps_blank_lines_and_pipe_tables_literal() {
        let check = |transcript: &Transcript| {
            let layout = transcript.layout();
            assert!(layout.tables.is_empty());
            assert_eq!(texts(&layout.rows), ["", "A|B", "-|-", "1|2"]);
            assert_eq!(layout.rows[0].mark, Mark::Reply);
            assert!(layout.rows.iter().all(|row| row.block == Block::Code));
        };
        let example = "~~~md\n\nA|B\n-|-\n1|2\n";
        let mut transcript = Transcript::default();
        transcript.apply(said(example));
        check(&transcript);
        transcript.apply(said("~~~"));
        check(&transcript);
        transcript.apply(snapshot(vec![said(&format!("{example}~~~"))]));
        check(&transcript);
    }

    /// An indented table is drawn that far in, so its rows must not hold the indentation as well, and a copy would show
    /// it if they did. Specified: the table says how many columns it is indented by, with a tab reaching the stop it
    /// reaches in prose, and neither its cells nor a row with too many of them start with it. Up to three spaces are no
    /// indentation.
    #[test]
    fn a_tables_indentation_is_in_none_of_its_rows() {
        for (lead, indent) in [("   ", 0), ("     ", 5), ("\t", 8), ("> \t", 6)] {
            let mut tables = Tables::default();
            let mut rows = Vec::new();
            reply_into(
                &mut rows,
                &format!("{lead}a|b\n{lead}-|-\n{lead}1|2\n{lead}3|4|5"),
                &HashMap::new(),
                ReplyEnd::Over,
                0,
                &mut tables,
            );
            assert_eq!(tables.found.len(), 1, "{lead:?}");
            assert_eq!(tables.found[0].indent, indent, "{lead:?}");
            assert_eq!(texts(&rows)[..2], ["a\tb", "1\t2"], "{lead:?}");
            let literal = if indent == 0 { "   3|4|5" } else { "3|4|5" };
            assert_eq!(rows[2].text, RowText::Host(literal.into()), "{lead:?}");
        }
    }

    /// Identical lines disclose together through replay. Appending text must collapse just
    /// the new spelling and must never count disclosure as output.
    #[test]
    fn a_link_line_stays_open_across_replay_until_it_grows() {
        let mut transcript = Transcript::default();
        let reply = |text: &str| DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: text.into(),
        };
        let initial = || snapshot(vec![reply("[a](b)\n[a](b)")]);
        transcript.apply(initial());
        let (key, open) = transcript.rows()[0].line.clone().unwrap();
        assert!(!open);
        let before = transcript.fold_rows;
        transcript.toggle(&key, open);
        assert_eq!(transcript.fold_rows, before);
        transcript.apply(initial());
        assert!(
            transcript
                .rows()
                .iter()
                .all(|row| row.line == Some((key.clone(), true)))
        );
        transcript.apply(reply(" more"));
        let rows = transcript.rows();
        assert_eq!(rows[0].line, Some((key, true)));
        assert_eq!(
            rows[1].line,
            Some((FoldKey::Line("[a](b) more".into()), false))
        );
    }

    /// A reply's table forms when its delimiter arrives, by which time the user may have opened the line above to read
    /// a link in full. Reading that line as a header must not close it under them (R-W4Y0S).
    ///
    /// Specified: an opened line stays open when it becomes a table's header, whichever line ending the agent uses.
    #[test]
    fn a_link_line_stays_open_when_it_becomes_a_table_header() {
        for end in ["\n", "\r\n"] {
            let reply = |text: String| DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text,
            };
            let mut transcript = Transcript::default();
            transcript.apply(snapshot(vec![reply(format!("[a](b)|c{end}"))]));
            let (key, open) = transcript.rows()[0].line.clone().unwrap();
            transcript.toggle(&key, open);
            transcript.apply(reply(format!("-|-{end}")));
            let layout = transcript.layout();
            assert_eq!(layout.tables.len(), 1, "{end:?}");
            assert_eq!(layout.rows[0].line, Some((key, true)), "{end:?}");
        }
    }

    // ---- The phase, runs and startup output ----------------------------------------------------------------------

    /// A notice of `kind` saying `text`.
    fn notice(kind: NoticeKind, text: &str) -> DirectAgentOutput {
        DirectAgentOutput::Notice {
            kind,
            text: text.into(),
        }
    }

    /// The separator a Restart puts between the carried run and the new one.
    fn restarted() -> DirectAgentOutput {
        notice(NoticeKind::Info, RESTART_SEPARATOR)
    }

    /// A snapshot in `phase` holding `transcript`.
    fn in_phase(phase: DirectAgentPhase, transcript: Vec<DirectAgentOutput>) -> DirectAgentOutput {
        match snapshot(transcript) {
            DirectAgentOutput::Snapshot(snapshot) => {
                DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot { phase, ..*snapshot }))
            }
            _ => unreachable!("snapshot() makes a snapshot"),
        }
    }

    /// A live phase change.
    fn phase(phase: DirectAgentPhase) -> DirectAgentOutput {
        DirectAgentOutput::PhaseChanged { phase }
    }

    /// Why: output from preparing a session (a clone's progress, shell startup messages) is what tells a user how a
    /// start is going and why it failed, and only noise once the agent is ready (R-20EX4, R-P0G71). A Restart carries
    /// the earlier run's transcript, startup notices included, and starting or failing again must never bring those
    /// back: they describe a start that is over. The phase decides only for the current run.
    ///
    /// Spec: in a snapshot whose transcript holds run 1's checkout notice (two lines), a prompt, the Restart separator
    /// and run 2's checkout notice, the rows hold run 2's notice but not run 1's while `Starting` and while `Failed`,
    /// and neither once `Ready` or `SessionLost`; an `Info` notice is never hidden, and the separator stays drawn.
    #[test]
    fn startup_notices_hide_per_run_and_once_the_agent_is_ready() {
        let carried = || {
            vec![
                notice(NoticeKind::CheckoutPrep, "run 1 cloning\nrun 1 done"),
                prompt("hello"),
                restarted(),
                notice(NoticeKind::CheckoutPrep, "run 2 cloning"),
                notice(NoticeKind::Info, "an agent update"),
            ]
        };
        let shown = |phase_now: DirectAgentPhase| {
            let mut transcript = Transcript::default();
            transcript.apply(in_phase(phase_now, carried()));
            texts(&transcript.rows())
        };
        let restarted_text = RESTART_SEPARATOR.to_owned();
        for starting_or_failed in [DirectAgentPhase::Starting, DirectAgentPhase::Failed] {
            assert_eq!(
                shown(starting_or_failed),
                [
                    "hello",
                    restarted_text.as_str(),
                    "run 2 cloning",
                    "an agent update"
                ],
                "{starting_or_failed:?}"
            );
        }
        for ready_or_lost in [DirectAgentPhase::Ready, DirectAgentPhase::SessionLost] {
            assert_eq!(
                shown(ready_or_lost),
                ["hello", restarted_text.as_str(), "an agent update"],
                "{ready_or_lost:?}"
            );
        }
    }

    /// Why: R-20EX4, R-PS4ZX. A viewer attached when a `session/load` replay begins gets a snapshot holding only the
    /// run's startup notices, and the replay then arrives live; it can be far longer than the model's own bound, and a
    /// start that then fails arrives as a live phase change with no new snapshot. So the model's trim, not only the
    /// supervisor's, must keep what says why the start failed, while dropping it as usual once the agent is ready.
    ///
    /// Spec: while starting, a notice ahead of about 2.4 MiB of live replies and prompts, and one arriving among them,
    /// stay the first two items through the trims, which drop the oldest replies instead, say earlier events are gone
    /// and count the dropped rows as they stood; once the agent is ready, the next trim drops the notices first.
    #[test]
    fn a_trim_keeps_the_current_runs_startup_notices_while_they_show() {
        let reply = |n: usize| DirectAgentOutput::AssistantTextDelta {
            item_id: format!("answer-{n}"),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: format!("{n:04}{}", "x".repeat(100_000)),
        };
        let mut transcript = Transcript::default();
        transcript.apply(in_phase(
            DirectAgentPhase::Starting,
            vec![notice(NoticeKind::CheckoutPrep, "preparing")],
        ));
        for n in 0..24 {
            transcript.apply(reply(n));
            transcript.apply(prompt("go on"));
            if n == 1 {
                transcript.apply(notice(NoticeKind::CheckoutPrep, "mid-replay"));
            }
        }
        let notice_text = |item: Option<&Item>| match item {
            Some(Item::Notice { text, .. }) => Some(text.clone()),
            _ => None,
        };
        assert!(
            transcript.earlier_omitted(),
            "the premise: the bound trimmed"
        );
        let items = transcript.items();
        assert_eq!(notice_text(items.first()).as_deref(), Some("preparing"));
        assert_eq!(notice_text(items.get(1)).as_deref(), Some("mid-replay"));
        assert!(
            !matches!(items.get(2), Some(Item::Reply {text, ..}) if text.starts_with("0000")),
            "the oldest reply went instead"
        );
        let rows = transcript.rows();
        let appended = 2 + 24 * 2;
        assert_eq!(
            transcript.trimmed_rows() + rows.len() - 1,
            appended,
            "every dropped row is counted"
        );

        transcript.apply(DirectAgentOutput::PhaseChanged {
            phase: DirectAgentPhase::Ready,
        });
        for n in 24..40 {
            transcript.apply(reply(n));
            transcript.apply(prompt("go on"));
        }
        assert_ne!(
            notice_text(transcript.items().first()).as_deref(),
            Some("preparing"),
            "once ready, the notices go first"
        );
    }

    /// Why: a Restart ends the process that ran the earlier run's tool calls, so a call it never finished cannot still
    /// be running; drawn open, it would show as running above the separator for as long as the transcript keeps it. A
    /// current supervisor closes such calls in the transcript it carries, but a checkpoint from an earlier build still
    /// holds them open (R-AE47K), so the view must close them itself (R-TK73X).
    ///
    /// Spec: replaying a carried transcript whose earlier run left a read and an edit open, finished another read, and
    /// reported a read started twice whose finish closed only the later drawer, then the separator and a new run's open
    /// read, leaves the earlier run's open calls (the first drawer of the twice-started read included) cancelled, its
    /// finished reads completed and the new run's read still running. The byte count still matches the items, and
    /// no read shows its body, not even in open work.
    #[test]
    fn a_restart_closes_the_earlier_runs_open_tool_calls() {
        let edit = |id: &str| DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: id.into(),
            kind: ToolKind::Edit,
            title: "src/lib.rs".into(),
            locations: Vec::new(),
            body: Vec::new(),
        };
        let mut transcript = Transcript::default();
        transcript.apply(snapshot(vec![
            read_call("open-read"),
            edit("open-edit"),
            read_call("done-read"),
            finished("done-read"),
            read_call("twice"),
            read_call("twice"),
            finished("twice"),
            restarted(),
            read_call("new-read"),
        ]));
        let outcomes: Vec<_> = transcript
            .items()
            .iter()
            .filter_map(|item| match item {
                Item::Tool(call) => Some((call.id.as_str(), call.outcome)),
                _ => None,
            })
            .collect();
        assert_eq!(
            outcomes,
            [
                ("open-read", Some(ToolOutcome::Cancelled)),
                ("open-edit", Some(ToolOutcome::Cancelled)),
                ("done-read", Some(ToolOutcome::Completed)),
                ("twice", Some(ToolOutcome::Cancelled)),
                ("twice", Some(ToolOutcome::Completed)),
                ("new-read", None),
            ]
        );
        assert_eq!(
            transcript.bytes,
            transcript.items().iter().map(item_bytes).sum::<usize>(),
            "the byte count follows the closed calls"
        );
        let rows = texts(&inside(&mut transcript));
        assert_eq!(
            rows.iter().filter(|row| row.contains("fn main")).count(),
            0,
            "{rows:?}"
        );
    }

    /// Why: the view counts as new output the rows appended since the reader left the bottom, from the row total less
    /// the net rows changes other than output added (R-Q76YA). Startup notices hiding as the agent becomes ready, or
    /// coming back as a run fails, change the total with nothing arriving; uncounted, they would hide that many new
    /// rows from the count, or pass for new ones.
    ///
    /// Spec: with a three-line startup notice while `Starting`, a live `Ready` takes three rows away and counts minus
    /// three as a fold change, a live `Failed` brings them back and counts them, a repeated phase counts nothing, and
    /// the rows less the fold count (what the view counts as appended) never moves; a rebuild from a `Ready` snapshot
    /// keeps the count it had.
    #[test]
    fn a_phase_change_that_hides_startup_notices_is_no_new_output() {
        let mut transcript = Transcript::default();
        transcript.apply(in_phase(
            DirectAgentPhase::Starting,
            vec![notice(NoticeKind::CheckoutPrep, "one\ntwo\nthree")],
        ));
        let appended = |t: &Transcript| t.rows().len().cast_signed() - t.fold_rows();
        assert_eq!(
            transcript.rows().len(),
            3,
            "the premise: the notice is drawn"
        );
        let base = appended(&transcript);
        transcript.apply(phase(DirectAgentPhase::Ready));
        assert_eq!((transcript.rows().len(), transcript.fold_rows()), (0, -3));
        assert_eq!(appended(&transcript), base);
        transcript.apply(phase(DirectAgentPhase::Ready));
        assert_eq!(transcript.fold_rows(), -3, "no change, nothing counted");
        transcript.apply(phase(DirectAgentPhase::Failed));
        assert_eq!((transcript.rows().len(), transcript.fold_rows()), (3, 0));
        assert_eq!(appended(&transcript), base);
        transcript.apply(in_phase(
            DirectAgentPhase::Ready,
            vec![notice(NoticeKind::CheckoutPrep, "one\ntwo\nthree")],
        ));
        assert_eq!(transcript.fold_rows(), 0, "a rebuild changes no fold count");
    }

    /// Why: a Restart carries the earlier run's transcript, its exit included. Carried over as the new run's own, the
    /// exit closed the new run's editor for good. A snapshot rebuild must also take its phase, plan and metadata from
    /// the snapshot: a live change it missed while away reached only the viewers attached then, and a Restart carried
    /// by an earlier supervisor holds the earlier run's plan and metadata updates.
    ///
    /// Spec: before any snapshot the phase is unknown; a snapshot's phase is the model's, and a live change replaces
    /// it; a snapshot holding an exit and then a Restart separator leaves no exit, and its empty plan and metadata
    /// stand over the earlier run's replayed updates.
    #[test]
    fn the_phase_follows_the_stream_and_a_restart_starts_over() {
        let mut transcript = Transcript::default();
        assert_eq!(transcript.phase(), None);
        transcript.apply(in_phase(DirectAgentPhase::Starting, Vec::new()));
        assert_eq!(transcript.phase(), Some(DirectAgentPhase::Starting));
        transcript.apply(phase(DirectAgentPhase::Ready));
        assert_eq!(transcript.phase(), Some(DirectAgentPhase::Ready));
        transcript.apply(in_phase(
            DirectAgentPhase::Starting,
            vec![
                prompt("first"),
                DirectAgentOutput::TurnStarted {
                    turn: 7,
                    started_at_ms: 0,
                },
                DirectAgentOutput::PlanUpdated {
                    entries: vec![PlanEntry {
                        content: "the earlier run's plan".into(),
                        status: PlanStatus::Pending,
                    }],
                },
                DirectAgentOutput::SessionMetaUpdated(SessionMeta {
                    current_mode: Some("earlier".into()),
                    ..SessionMeta::default()
                }),
                DirectAgentOutput::Exited {
                    code: Some(0),
                    signal: None,
                },
                restarted(),
            ],
        ));
        assert_eq!(
            transcript.phase(),
            Some(DirectAgentPhase::Starting),
            "the snapshot's phase wins"
        );
        assert!(!transcript.exited(), "the earlier run's exit is its own");
        assert_eq!(
            transcript.plan_progress(),
            None,
            "the snapshot's plan stands"
        );
        assert_eq!(transcript.meta().current_mode, None, "and its metadata");
    }

    /// Why: R-F20D9, R-TK73X. A Restart's new agent process numbers its permission requests from the start again, so
    /// it reuses the earlier run's request IDs, which a carried transcript keeps. A request the earlier run left waiting
    /// kept its record past the separator, so the line the new run's answer to its own request under that ID left named
    /// the earlier request's title and option (triage `trailing-approval-replay-caption.md`). Nor may a waiting
    /// request's record name a replayed resolution whose own request the snapshot's cut dropped.
    ///
    /// Spec: replaying the earlier run's unanswered `p0` ("Old"), the separator, then the new run's `p0` ("New") and
    /// its resolution records "New" and its option; a snapshot whose cut kept only the earlier run's resolution of `p0`,
    /// followed by the separator, with the new run's `p0` waiting, records that resolution under the bare IDs, and the
    /// waiting request, resolved live, records its own title and option.
    #[test]
    fn a_new_runs_answer_never_names_an_earlier_runs_request_under_its_id() {
        let records = |transcript: &Transcript| -> Vec<(String, Answer)> {
            transcript
                .items()
                .iter()
                .filter_map(|item| match item {
                    Item::Permission { title, answer, .. } => Some((title.clone(), answer.clone())),
                    _ => None,
                })
                .collect()
        };
        let resolved = DirectAgentOutput::PermissionResolved {
            resolved_at_ms: None,
            request_id: "p0".into(),
            outcome: PermissionOutcome::Selected {
                option_id: "o1".into(),
            },
        };

        let mut replayed = Transcript::default();
        replayed.apply(snapshot(vec![
            DirectAgentOutput::PermissionRequested(asked("p0", "Old", "Old option")),
            restarted(),
            DirectAgentOutput::PermissionRequested(asked("p0", "New", "New option")),
            resolved.clone(),
        ]));
        assert_eq!(
            records(&replayed),
            [("New".to_owned(), Answer::Chose("New option".to_owned()))]
        );

        let mut clipped = Transcript::default();
        clipped.apply(DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
            pending_permissions: vec![asked("p0", "New", "New option")],
            earlier_omitted: true,
            ..match snapshot(vec![resolved.clone(), restarted()]) {
                DirectAgentOutput::Snapshot(snapshot) => *snapshot,
                _ => unreachable!("snapshot() makes a snapshot"),
            }
        })));
        assert_eq!(
            records(&clipped),
            [("p0".to_owned(), Answer::Chose("o1".to_owned()))]
        );
        assert_eq!(clipped.ask().map(|ask| ask.title.as_str()), Some("New"));
        clipped.apply(resolved);
        assert_eq!(
            records(&clipped).last(),
            Some(&("New".to_owned(), Answer::Chose("New option".to_owned())))
        );
    }

    /// Why: a Restart carries the earlier run's rows above its separator (R-TK73X), and the ask bar once took a
    /// request's paths and body from the newest drawer under the request's tool ID, searching both runs. A request in
    /// the new run under an ID the earlier run used, before any drawer of the new run had it, then showed the earlier
    /// run's command or diff over buttons that approve the new request, and a request giving paths alone showed the
    /// earlier run's paths in place of its own (R-N40W8, the trailing review's previous-run case). The supervisor now
    /// mints IDs no other run shares, but the ask bar must not depend on that: it shows the request's own action alone.
    ///
    /// Spec: after a transcript holding the earlier run's edit `t1` (`a.rs`, with its diff) and the Restart separator,
    /// a request about `t1` that gives a title and the path `b.rs` alone shows `b.rs` and nothing else, whether it is
    /// waiting in the snapshot or arrives live; the earlier run's drawer still shows `a.rs` and its diff.
    #[test]
    fn a_new_runs_request_shows_none_of_an_earlier_runs_call_under_its_id() {
        let earlier = DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            started_at_ms: None,
            id: "t1".into(),
            kind: ToolKind::Edit,
            title: "Edit a.rs".into(),
            locations: vec![ToolLocation {
                path: "/work/a.rs".into(),
                line: None,
            }],
            body: vec![ToolBody::Diff {
                truncated: false,
                path: "/work/a.rs".into(),
                old_text: Some("old\n".into()),
                new_text: "earlier run\n".into(),
            }],
        };
        let request = PermissionRequest {
            child: false,
            requested_at_ms: None,
            request_id: "p0".into(),
            tool_call: Some("t1".into()),
            title: "Edit b.rs".into(),
            locations: vec![ToolLocation {
                path: "/work/b.rs".into(),
                line: None,
            }],
            body: Vec::new(),
            options: vec![PermissionOption {
                id: "o0".into(),
                label: "Allow".into(),
                kind: PermissionOptionKind::AllowOnce,
            }],
        };
        let waiting = {
            let mut transcript = Transcript::default();
            transcript.apply(DirectAgentOutput::Snapshot(Box::new(DirectAgentSnapshot {
                pending_permissions: vec![request.clone()],
                ..match snapshot(vec![earlier.clone(), restarted()]) {
                    DirectAgentOutput::Snapshot(snapshot) => *snapshot,
                    _ => unreachable!("snapshot() makes a snapshot"),
                }
            })));
            transcript
        };
        let live = {
            let mut transcript = Transcript::default();
            transcript.apply(snapshot(vec![earlier.clone(), restarted()]));
            transcript.apply(DirectAgentOutput::PermissionRequested(request.clone()));
            transcript
        };
        for mut transcript in [waiting, live] {
            let ask = transcript.ask().expect("the request waits");
            assert_eq!(ask, &request);
            assert_eq!(texts(&detail_rows(ask)), ["/work/b.rs"]);
            toggle_row(&mut transcript, 0);
            let rows = texts(&inside(&mut transcript));
            for earlier_row in ["/work/a.rs", "- old", "+ earlier run"] {
                assert!(
                    rows.iter().any(|row| row == earlier_row),
                    "the earlier run's drawer still shows {earlier_row:?}: {rows:?}"
                );
            }
        }
    }

    /// A progress reply may start with a few deltas of line breaks. They must neither claim the bullet
    /// nor leave a gap above the words. Each stretch between calls gets its own mark and last-chunk age,
    /// whether it arrived live or in a snapshot.
    #[test]
    fn reply_padding_never_takes_the_mark_or_age() {
        let delta = |text: &str, time| DirectAgentOutput::AssistantTextDelta {
            item_id: format!("reply-{}", time < 7),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: text.into(),
            observed_at_ms: Some(time),
        };
        let mut history = Vec::new();
        let mut send = |t: &mut Transcript, event: DirectAgentOutput| {
            history.push(event.clone());
            t.apply(event);
        };
        let mut live = Transcript::default();
        send(
            &mut live,
            DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 1,
            },
        );
        for time in [2, 3] {
            send(&mut live, delta("\n", time));
            assert!(live.rows().is_empty());
        }
        send(&mut live, delta("Static checks ", 4));
        let first = live.rows();
        assert_eq!(texts(&first), ["Static checks "]);
        assert_eq!(first[0].mark, Mark::Reply);
        assert_eq!(first[0].timing, Some(Timing::Reply(4)));
        send(&mut live, delta("passed.", 5));
        send(&mut live, delta("  ", 6));
        send(&mut live, read_call("a"));
        send(&mut live, finished("a"));
        send(&mut live, delta("\r\n\t\n", 7));
        let rows = live.rows();
        assert_eq!(rows.len(), 2, "reply and folded work only");
        assert_eq!(texts(&rows)[0], "Static checks passed.  ");
        assert_eq!(rows[0].timing, Some(Timing::Reply(6)));
        send(&mut live, delta("| A | B |\n|---|---|\n| 1 | 2 |", 8));
        assert_eq!(live.rows()[2].timing, Some(Timing::Reply(8)));
        send(
            &mut live,
            DirectAgentOutput::TurnFinished {
                turn: 1,
                stop_reason: StopReason::EndTurn,
                finished_at_ms: Some(9),
            },
        );
        let layout = live.layout();
        assert_eq!(layout.tables.len(), 1);
        assert_eq!(layout.tables[0].rows, 2..4);
        assert_eq!(texts(&layout.rows[2..]), ["A\tB", "1\t2"]);
        assert_eq!(layout.rows[2].mark, Mark::Reply);
        assert_eq!(layout.rows[2].timing, Some(Timing::Reply(8)));
        assert_eq!(layout.rows[3].mark, Mark::None);
        assert_eq!(layout.rows[3].timing, None);
        // Reattachment assigns new occurrence IDs. Compare what the reader sees.
        live.apply(snapshot(history));
        let replay = live.layout();
        assert_eq!(texts(&replay.rows), texts(&layout.rows));
        assert_eq!(replay.tables[0].rows, layout.tables[0].rows);
        for (a, b) in replay.rows.iter().zip(&layout.rows) {
            assert_eq!((a.mark, a.timing, a.block), (b.mark, b.timing, b.block));
        }
    }

    /// The grid keeps a single font size. Carry the level separately so the view can
    /// distinguish headings without putting the hashes back in text or clipboard copies.
    #[test]
    fn heading_levels_survive_without_the_markers() {
        for level in 1..=6 {
            let mut t = Transcript::default();
            let marks = "#".repeat(usize::from(level));
            t.apply(said(&format!("{marks} **Title**")));
            let rows = t.rows();
            assert_eq!(texts(&rows), ["Title"]);
            assert_eq!(rows[0].block, Block::Heading(level));
            assert_eq!(
                rows[0].tone,
                if level == 3 {
                    Tone::Plain
                } else {
                    Tone::Heading
                }
            );
            assert!(matches!(&rows[0].text, RowText::Markdown(spans) if spans[0].strong));
        }
    }

    /// Treating all whitespace alike would hide controls, quote rules and intentional blank code lines.
    /// Skip only leading prose padding and keep the indentation and paragraph breaks after it.
    #[test]
    fn reply_padding_stops_at_the_first_retained_line() {
        for (source, first, block, quoted) in [
            ("    indented", "    indented", Block::Text, false),
            ("# Title", "Title", Block::Heading(1), false),
            (">", "", Block::Text, true),
            ("```\n\n```", "", Block::Code, false),
            ("\u{85}", "\u{85}", Block::Text, false),
            ("\r", "\r", Block::Text, false),
        ] {
            let mut t = Transcript::default();
            t.apply(said(&format!(" \t\r\n\n{source}")));
            let rows = t.rows();
            assert_eq!(texts(&rows), [first], "{source:?}");
            assert_eq!(rows[0].mark, Mark::Reply);
            assert_eq!(rows[0].block, block);
            assert_eq!(rows[0].indented, quoted);
        }
        let mut t = Transcript::default();
        t.apply(said("\nfirst\n\nsecond\n\n  "));
        assert_eq!(texts(&t.rows()), ["first", "", "second", "", "  "]);
    }

    /// A reply with nothing to draw still answers the turn. A synthetic completion row would
    /// suggest the agent sent no reply and could carry a time of its own.
    #[test]
    fn padding_alone_finishes_without_a_row() {
        let mut t = Transcript::default();
        t.apply(DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 1,
        });
        t.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: "\n \t\r\n ".into(),
            observed_at_ms: Some(2),
        });
        assert_eq!(t.counted_rows(), 0);
        t.apply(DirectAgentOutput::TurnFinished {
            turn: 1,
            stop_reason: StopReason::EndTurn,
            finished_at_ms: Some(3),
        });
        assert!(t.turn().is_none());
        assert!(t.rows().is_empty());
    }

    /// Folding across an invisible reply would make two stretches of work look like one.
    /// The reply still separates the calls even when it contributes no rows of its own.
    #[test]
    fn padding_alone_separates_work_groups() {
        let mut t = Transcript::default();
        t.apply(DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 1,
        });
        t.apply(read_call("a"));
        t.apply(finished("a"));
        t.apply(said("\n  "));
        t.apply(read_call("b"));
        t.apply(finished("b"));
        let rows = t.rows();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| matches!(row.text, RowText::Work(_))));
    }

    fn said(text: &str) -> DirectAgentOutput {
        DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: text.into(),
        }
    }

    /// Everything the view draws as a grid comes from here, while scrolling, selecting and counting go by rows. The two
    /// have to agree about which rows a table is.
    ///
    /// Specified: a table is one row per line without its delimiter, and `rows` covers just those. A short row keeps
    /// only the cells it has, a line with too many cells stays one literal text, a tab in a table isn't expanded as in
    /// prose, and equal tables in one reply have different IDs.
    #[test]
    fn a_table_is_a_run_of_rows() {
        let table = "| A | B |\n|---|:-:|\n| 1\t| 2 |\n| 3 |\n| 4 | 5 | 6\t|";
        let mut transcript = Transcript::default();
        transcript.apply(snapshot(vec![
            said(&format!("a\tb\n{table}\n\n{table}\n\nend")),
            said("."),
        ]));
        let layout = transcript.layout();
        let cells = |row: &Row| match &row.text {
            RowText::Cells { cells, .. } => cells
                .iter()
                .map(|cell| {
                    cell.iter()
                        .map(|span| span.text.as_str())
                        .collect::<String>()
                })
                .collect::<Vec<_>>(),
            RowText::Host(text) => vec![format!("literal {text}")],
            _ => panic!("{row:?}"),
        };
        let [first, second] = layout.tables.as_slice() else {
            panic!("{:?}", layout.tables);
        };
        assert_eq!((first.rows.clone(), second.rows.clone()), (1..5, 6..10));
        assert_ne!(first.id, second.id);
        for table in [first, second] {
            assert_eq!(table.columns, [Align::Left, Align::Center]);
            assert!(table.complete && !table.growing && !table.arriving);
            let rows = &layout.rows[table.rows.clone()];
            assert_eq!(
                rows.iter().map(cells).collect::<Vec<_>>(),
                [
                    vec!["A", "B"],
                    vec!["1\t", "2"],
                    vec!["3"],
                    vec!["literal | 4 | 5 | 6\t|"],
                ]
            );
            let blocks: Vec<Block> = rows.iter().map(|row| row.block).collect();
            assert_eq!(
                blocks,
                [Block::TableHead, Block::Table, Block::Table, Block::Table]
            );
        }
        assert!(!texts(&layout.rows)[0].contains('\t'));
    }

    /// A table's rows are read from the reply as written rather than through [`layout_lines`], so they have to keep a
    /// final `\r` on their own, or the one character the user can't see is left out here (R-67S0N).
    ///
    /// Specified: a `\r` that ends the reply is in the table's last row, whether the reply is over or not, and one that
    /// belongs to a line break is in no row. A last line that is a delimiter but for its `\r` makes no table, since a
    /// delimiter isn't drawn.
    #[test]
    fn a_table_keeps_a_carriage_return_that_ends_the_reply() {
        for (text, tables, last) in [
            ("a|b\r\n-|-\r\n1|2\r\n", 1, "1\t2"),
            ("a|b\r\n-|-\r\n1|2\r", 1, "1\t2\r"),
            ("a|b\n-|-\n|1|2|\r", 1, "|1|2|\r"),
            ("a|b\n-|-\r", 0, "-|-\r"),
        ] {
            for over in [false, true] {
                let mut transcript = Transcript::default();
                transcript.apply(snapshot(vec![said(text)]));
                if over {
                    transcript.apply(DirectAgentOutput::Notice {
                        kind: NoticeKind::Info,
                        text: "later".into(),
                    });
                }
                let layout = transcript.layout();
                assert_eq!(layout.tables.len(), tables, "{text:?}, over: {over}");
                let rows = texts(&layout.rows);
                assert_eq!(rows[rows.len() - 1 - usize::from(over)], last, "{text:?}");
            }
        }
    }

    /// Every row counts toward the columns' widths once it can't change any more, their final choice waits until the
    /// table can't, and Copy table until it is all there. So all three depend on knowing what can still come.
    ///
    /// Specified: a table at the end of a reply is growing, and its last line arriving, until something comes after the
    /// reply. A later item shows that the table is complete too. A gap in the output doesn't, nor a notice that output
    /// was lost, because the rest of the table can have been in it. An unfinished delimiter is pending only until then.
    #[test]
    fn a_table_is_open_until_its_reply_is_over() {
        let state = |transcript: &Transcript| {
            let layout = transcript.layout();
            let table = layout.tables.first();
            (
                table.map(|table| (table.complete, table.growing, table.arriving)),
                layout.pending,
            )
        };
        let later = DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: "later".into(),
        };
        let gap = DirectAgentOutput::OutputGap { omitted: None };
        let lost = DirectAgentOutput::Notice {
            kind: NoticeKind::OutputLost,
            text: "lost".into(),
        };
        let cut = (false, false, false);
        for (next, after) in [(later, (true, false, false)), (gap, cut), (lost, cut)] {
            let mut transcript = Transcript::default();
            transcript.apply(snapshot(vec![said("| A |\n|--")]));
            assert_eq!(state(&transcript), (None, true));
            for more in ["-|\n| 1", " |"] {
                transcript.apply(said(more));
                assert_eq!(state(&transcript), (Some((false, true, true)), false));
            }
            transcript.apply(next);
            assert_eq!(state(&transcript), (Some(after), false));
        }
    }

    /// The same reply must look the same however it got here: in one piece from a snapshot or a few characters at a
    /// time.
    ///
    /// Specified: whatever two pieces a reply with quotes, code, links and tables is cut into, its rows and tables come
    /// out as from the whole.
    #[test]
    fn a_reply_lays_out_the_same_however_it_was_cut() {
        let text = "é\n> | *A* | B |\n> |--|:-:|\n> | [x](/y \\| z) | `p \\| q` |\n> |\n\n```\n| a |\n|--|\n```\n\
                    | 1 |\n|--|\n| 2\n| 3 | 4 |\nend";
        let laid_out = |pieces: &[&str]| {
            let mut transcript = Transcript::default();
            transcript.apply(snapshot(Vec::new()));
            for piece in pieces {
                transcript.apply(said(piece));
            }
            let layout = transcript.layout();
            (layout.rows, layout.tables, layout.pending)
        };
        let whole = laid_out(&[text]);
        assert_eq!(whole.1.len(), 2, "the premise");
        for (cut, _) in text.char_indices().skip(1) {
            let (before, after) = text.split_at(cut);
            assert_eq!(laid_out(&[before, after]), whole, "cut at {cut}");
        }
    }

    // ---- A refusal while the agent writes ---------------------------------------------------------------------------

    /// The two events that tell this viewer its input was refused. Both say `no` and make the same row.
    fn refusals() -> [DirectAgentOutput; 2] {
        [
            DirectAgentOutput::PromptRefused {
                prompt_id: "p".into(),
                text: "no".into(),
            },
            notice(NoticeKind::InputRefused, "no"),
        ]
    }

    /// Why: a refusal can arrive in the middle of a word. A reply that ended there would be read as two, so the rest of
    /// a code block turned into prose and the prose after it into code, until a reattach put them together again.
    ///
    /// Specified: wherever a refusal cuts a reply with prose, a code block and a table, the reply is laid out as if it
    /// weren't there, before the rest comes and after, and the refusal is one row below. That goes for the tables and
    /// for whether a delimiter is still arriving too.
    #[test]
    fn a_refusal_leaves_an_arriving_reply_whole() {
        let text =
            "Run `ls -l`\n```\n**not** bold\n```\n**bold**\n| A | B |\n|--|--|\n| 1 | 2 |\nend";
        let whole = |text: &str| {
            let mut transcript = Transcript::default();
            transcript.apply(snapshot(vec![said(text)]));
            let layout = transcript.layout();
            (layout.rows, layout.tables, layout.pending)
        };
        for refusal in refusals() {
            for (cut, _) in text.char_indices().skip(1) {
                let (before, after) = text.split_at(cut);
                let mut live = Transcript::default();
                live.apply(snapshot(vec![said(before)]));
                live.apply(refusal.clone());
                for (piece, so_far) in [("", before), (after, text)] {
                    live.apply(said(piece));
                    let mut layout = live.layout();
                    let last = layout.rows.pop().map(|row| texts(&[row]));
                    assert_eq!(last, Some(vec!["no".to_owned()]), "cut at {cut}");
                    assert_eq!(
                        (layout.rows, layout.tables, layout.pending),
                        whole(so_far),
                        "cut at {cut}"
                    );
                }
            }
        }
    }

    /// A refusal belongs to this viewer alone. It must neither reset the reply's age nor split
    /// the block, so later text updates the same timestamp as it would after reattachment.
    #[test]
    fn a_refusal_leaves_the_reply_age_alone() {
        let delta = |ms| DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: "word ".into(),
            observed_at_ms: Some(ms),
        };
        for refusal in refusals() {
            let mut t = Transcript::default();
            t.apply(DirectAgentOutput::TurnStarted {
                turn: 1,
                started_at_ms: 1,
            });
            for (event, latest) in [(delta(5), 5), (refusal, 5), (delta(9), 9)] {
                t.apply(event);
                assert_eq!(timings(&mut t), [Timing::Reply(latest)]);
            }
            t.apply(read_call("a"));
            assert_eq!(timings(&mut t), [Timing::Reply(9)]);
        }
    }

    /// A refusal in the middle of a thought leaves that thought and the one after it
    /// with the same text and identity as the snapshot without the refusal (R-W4Y0S).
    #[test]
    fn a_refusal_leaves_an_arriving_thought_whole() {
        let thoughts = |t: &Transcript| {
            t.items()
                .iter()
                .filter_map(|item| match item {
                    Item::Thought { key, text } => Some((key.clone(), text.clone())),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        for refusal in refusals() {
            let mut events = vec![
                DirectAgentOutput::TurnStarted {
                    turn: 1,
                    started_at_ms: 1,
                },
                thought_chunk("stream", "one "),
                refusal,
                thought_chunk("stream", "piece"),
                read_call("a"),
                thought("next"),
            ];
            let mut live = Transcript::default();
            for event in events.clone() {
                live.apply(event);
            }
            events.remove(2);
            let mut replayed = Transcript::default();
            replayed.apply(snapshot(events));
            assert_eq!(thoughts(&live), thoughts(&replayed));
            let said: Vec<String> = thoughts(&live).into_iter().map(|(_, text)| text).collect();
            assert_eq!(said, ["one piece", "next"]);
        }
    }

    /// Why: a trim keeps the newest item because it may still grow. With a refusal at the end that is the item above
    /// it, and without that one the rest of a long reply would start a reply of its own.
    ///
    /// Specified: once a long reply with a refusal below it passes the bound, the older items go, and both of these
    /// stay. The reply's next text still joins it.
    #[test]
    fn a_trim_keeps_the_reply_above_a_refusal() {
        for refusal in refusals() {
            let mut t = Transcript::default();
            t.apply(prompt("old"));
            t.apply(said(&"x".repeat(MAX_ITEM_BYTES - 100)));
            t.apply(refusal);
            assert_eq!(t.items().len(), 3, "within the bound");
            for more in ["y".repeat(200), "end".to_owned()] {
                t.apply(said(&more));
                assert!(t.earlier_omitted());
                assert!(matches!(t.items(), [Item::Reply { text, .. }, last]
                        if text.starts_with('x') && text.ends_with(&more) && is_refusal(last)));
            }
        }
    }

    /// Adjacent answers stay distinct. Neither a late append nor an authoritative edit may
    /// move the first answer below the second, and an older revision cannot undo the edit.
    #[test]
    fn a_revision_changes_only_the_named_item() {
        let delta =
            |id: &str, revision, replace, text: &str| DirectAgentOutput::AssistantTextDelta {
                item_id: id.into(),
                revision,
                replace,
                text: text.into(),
                observed_at_ms: Some(revision),
            };
        let events = [
            delta("a", 1, false, "one"),
            delta("b", 1, false, "two"),
            delta("a", 2, false, " more"),
            delta("a", 4, true, "# changed"),
            delta("a", 3, true, "stale"),
        ];
        for mut t in live_and_replayed(&events) {
            assert_eq!(texts(&t.rows()), ["changed", "two"]);
            assert_eq!(timings(&mut t), [Timing::Reply(4), Timing::Reply(1)]);
            t.apply(delta("a", 5, true, ""));
            t.apply(delta("a", 4, false, "stale"));
            assert_eq!(texts(&t.rows()), ["two"]);
            assert_eq!(t.bytes, 3);
        }
    }

    /// Removing the reply between calls joins their work without counting the new layout as
    /// output. An explicit choice about that work goes with the calls that are left.
    #[test]
    fn a_withdrawal_rejoins_work() {
        let mut t = Transcript::default();
        t.apply(read_call("a"));
        t.apply(said("interlude"));
        t.apply(read_call("b"));
        assert_eq!(t.rows().len(), 3);
        let head = t.rows()[0].drawer.clone().unwrap();
        t.toggle(&head.key, head.open);
        let before = (t.counted_rows(), t.fold_rows);
        t.apply(DirectAgentOutput::AssistantTextDelta {
            item_id: "reply".into(),
            revision: u64::MAX,
            replace: true,
            text: String::new(),
            observed_at_ms: None,
        });
        assert_eq!(
            row_delta(before.0, t.counted_rows()),
            t.fold_rows - before.1
        );
        let rows = t.rows();
        assert_eq!(rows.len(), 3);
        assert!(rows[0].drawer.as_ref().unwrap().open);
        assert_eq!(texts(&rows)[0], "2 reads");
    }

    /// Interleaved summaries can resume a thought above a reply. Only the group that
    /// received the new text can claim the agent is thinking.
    #[test]
    fn a_resumed_thought_names_its_own_group() {
        let mut t = Transcript::default();
        t.apply(DirectAgentOutput::TurnStarted {
            turn: 1,
            started_at_ms: 1,
        });
        t.apply(thought_chunk("a", "first"));
        t.apply(said("between"));
        t.apply(thought_chunk("b", "second"));
        assert_eq!(
            texts(&t.rows()),
            ["Thinking details", "between", "Thinking"]
        );
        // The drawer must keep its control ID while a press is in flight.
        let original = t.occurrences.clone();
        t.apply(thought_chunk("a", " again"));
        assert_eq!(t.occurrences, original);
        assert_eq!(
            texts(&t.rows()),
            ["Thinking", "between", "Thinking details"]
        );
    }

    /// The fixture's title and output both claim success. Only a structured exit code
    /// can establish it or make a completed command count as a failure.
    #[test]
    fn a_command_exposes_its_observed_exit_code() {
        for (code, open, status) in [
            (0, false, "1 line · exit 0"),
            (7, true, "1 line · failed · exit 7"),
        ] {
            let mut end = ended("cmd", ToolOutcome::Completed);
            if let DirectAgentOutput::ToolCallFinished { exit_code, .. } = &mut end {
                *exit_code = Some(code);
            }
            for mut t in live_and_replayed(&[command("cmd"), end]) {
                assert_eq!(drawers(&t), [open]);
                assert_eq!(texts(&t.rows())[0].contains("failed"), open);
                assert_eq!(inside(&mut t)[0].stat_text().as_deref(), Some(status));
            }
        }
    }

    /// A hunk gives only part of the file. Keep its context and both
    /// paths literal, and distinguish a proposed edit from the result of applying it.
    #[test]
    fn a_patch_retains_its_paths_hunks_and_status() {
        for (status, state) in [
            (PatchStatus::Proposed, "Proposed"),
            (PatchStatus::Applied, "Applied"),
            (PatchStatus::Failed, "Failed"),
        ] {
            let mut start = tool("edit", ToolKind::Edit);
            if let DirectAgentOutput::ToolCallStarted { body, .. } = &mut start {
                body.push(ToolBody::Patch {
                    path: "a.rs".into(),
                    kind: PatchKind::Update {
                        move_path: Some("b.rs".into()),
                    },
                    patch: "@@ -1,2 +1,2 @@\n context\n-old\n+new\n".into(),
                    status,
                    truncated: false,
                });
            }
            for mut t in live_and_replayed(&[start]) {
                assert_eq!(
                    inside(&mut t)[0].stat_text().as_deref(),
                    Some("+1 −1 · running")
                );
                toggle_row(&mut t, 0);
                let rows = inside(&mut t);
                assert_eq!(texts(&rows)[1], format!("{state} · move and update file"));
                assert_eq!(
                    texts(&rows)[2..],
                    [
                        "a.rs",
                        "Destination",
                        "b.rs",
                        "@@ -1,2 +1,2 @@",
                        " context",
                        "-old",
                        "+new"
                    ]
                );
                assert!(matches!(&rows[2].text, RowText::Host(path) if path == "a.rs"));
            }
        }
    }
}
