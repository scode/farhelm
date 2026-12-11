//! The transcript a direct-agent view draws, as a pure model: what the stream's events add up to, and which rows they
//! make, with no GPUI in it.
//!
//! The stream's catch-up is a snapshot followed by events, and its live events are the same kinds
//! (`farhelm_proto::direct_agent`), so one [`Transcript::apply`] takes both: a snapshot rebuilds the model from nothing
//! (every attach, a reconnect's too, starts over from the supervisor's own record), and every other event adds to it.
//! The view keeps the model across reattaches only for what is the user's rather than the session's: the manual fold
//! state ([`Transcript::toggle`]), keyed so that it survives the rebuild.
//!
//! ## Rows
//!
//! [`Transcript::rows`] lays the model out as the flat, zero-padding rows the Hybrid design draws: each row is one line
//! of monospace text with a 2-cell gutter mark, an optional right-aligned dim stat, and a [`Tone`] the view colors
//! from the terminal's ANSI slots. Prose is split at its line breaks and its tabs are expanded to spaces before a row
//! holds it, because the host-text escaping (R-07RYQ) shows every control character, the line feed and the tab among
//! them, as a visible `<U+…>` escape: a reply's paragraphs must stay paragraphs, and only the characters that are not
//! layout are escaped. Every row's text is still host text and is drawn only through the host-text element; this
//! module never escapes anything itself.
//!
//! ## Markdown
//!
//! A reply is the agent's markdown, and its rows carry the little of it the design draws ([`Block`], [`Span`]): a
//! heading's line without its `#` markers, a fenced code block's lines without their fence lines, and `**strong**` and
//! `` `code` `` spans without their markers. Everything else (lists, links, emphasis with one star) stays as the agent
//! wrote it. What a row drops is markup only: the text that remains is host text as before, so the view still draws
//! every span escaped. Prompts, thoughts and tool output are never read as markdown; they are the user's or a tool's
//! text, where a `#` or a backtick means itself.
//!
//! ## Folding
//!
//! Tool calls and thoughts are drawers. A drawer's default follows the settled design: a running tool, an edit and a
//! failure are open; a finished read, search, fetch or think is folded to its header with its stats; a thought is
//! folded to a dim one-line preview. An open drawer shows at most [`DRAWER_LINES`] lines of its body, then a dim count
//! of the rest. A drawer the user folded or opened keeps that state ([`Transcript::toggle`]) even as its call finishes
//! and through a reattach's rebuild, so the defaults never fight the user.
//!
//! ## Bounds and the view's cache
//!
//! A live attachment only ever adds to the model, and the supervisor's own transcript bound (`TRANSCRIPT_EVENTS` and
//! `TRANSCRIPT_BYTES` in the supervisor's `direct_agent::transcript`) limits only what a snapshot carries. So the model
//! holds itself to the same two budgets ([`MAX_ITEMS`], [`MAX_ITEM_BYTES`]): past either, it drops its oldest items
//! until it is back under three quarters of both ([`TRIM_ITEMS`], [`TRIM_BYTES`]), saying so above the first row as a
//! cut snapshot does (`earlier_omitted`). The slack is what keeps a trim rare: dropping only down to the budget would
//! cut again on every later delta once a long session reached it, sliding the rows under a reader who scrolled up and
//! shifting every row's index, which the view's per-row cache keys on. The model counts the rows it dropped
//! ([`Transcript::trimmed_rows`]) so the view can tell new rows from a trim's shrinking.
//!
//! A fold changes the row count too, without anything arriving: a drawer the user opens adds its body's rows, and a
//! running read whose call finishes folds away its body by default. The model keeps the net rows such fold changes
//! added ([`Transcript::fold_rows`]), so the view can take them out of its count of new rows as it takes a trim's.
//!
//! Every change that can change the rows (an event, a fold) bumps [`Transcript::generation`], which is what the view
//! keys its cache of laid-out rows by, so a frame that changed nothing here (a clock tick, a hover, a scroll) lays out
//! nothing again.

use std::collections::HashMap;

use farhelm_proto::direct_agent::{
    ActiveTurn, DirectAgentOutput, DirectAgentSnapshot, NoticeKind, PermissionOutcome,
    PermissionRequest, PlanEntry, PlanStatus, QueuedPrompt, SessionMeta, StopReason, ToolBody,
    ToolKind, ToolLocation, ToolOutcome,
};

/// How many body lines an open drawer shows before it says how many more there are: the design's "edits capped at ~12
/// lines".
pub(crate) const DRAWER_LINES: usize = 12;

/// How many spaces a tab in agent text stands for: the terminal's tab stop.
const TAB_WIDTH: usize = 8;

/// The most items the model keeps: the supervisor's transcript event budget (`TRANSCRIPT_EVENTS`), so a long live
/// attachment holds no more than a snapshot could have (see "Bounds and the view's cache" in the module docs).
pub(crate) const MAX_ITEMS: usize = 8192;

/// The most text the model's items hold, in bytes: the supervisor's transcript byte budget (`TRANSCRIPT_BYTES`). The
/// newest item is kept whatever its size, so a reply being streamed is never dropped from under the reader.
pub(crate) const MAX_ITEM_BYTES: usize = 2 * 1024 * 1024;

/// How many items a trim leaves at most: three quarters of [`MAX_ITEMS`], so the next trim is a quarter of the budget
/// away (see "Bounds and the view's cache" in the module docs).
pub(crate) const TRIM_ITEMS: usize = MAX_ITEMS / 4 * 3;

/// How much item text a trim leaves at most, in bytes: three quarters of [`MAX_ITEM_BYTES`], for the same reason as
/// [`TRIM_ITEMS`]. The newest item stays even past it.
pub(crate) const TRIM_BYTES: usize = MAX_ITEM_BYTES / 4 * 3;

/// What a drawer is, across rebuilds: a tool call by the ID its agent gave it, a thought by its turn and its place
/// among that turn's thoughts (thoughts have no ID of their own).
///
/// A thought whose turn the model never saw start (a snapshot cut before its `TurnStarted`) has no turn (`None`), so
/// its ordinal can never take the place of a real turn's thought and move a fold the user made there (R-W4Y0S).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FoldKey {
    Tool(String),
    Thought { turn: Option<u64>, ordinal: usize },
}

/// One tool call as the transcript holds it: the latest title, locations and body, and how it ended once it has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ToolCall {
    pub(crate) id: String,
    pub(crate) kind: ToolKind,
    pub(crate) title: String,
    pub(crate) locations: Vec<ToolLocation>,
    pub(crate) body: Vec<ToolBody>,
    pub(crate) outcome: Option<ToolOutcome>,
}

/// How a permission request ended, for its one-line record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    /// Someone chose this option; its label as the request offered it, or the bare ID when the label is unknown.
    Chose(String),
    /// Withdrawn without an answer.
    Withdrawn,
}

/// One thing the transcript shows, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    /// A prompt the supervisor sent the agent.
    Prompt {
        text: String,
        attachments: Vec<String>,
    },
    /// The agent's visible reply, consecutive deltas joined.
    Reply(String),
    /// The agent's reasoning, consecutive deltas joined; `key` keeps its fold state.
    Thought { key: FoldKey, text: String },
    /// A tool call.
    Tool(ToolCall),
    /// A permission request's one-line record, left once it was answered or withdrawn.
    Permission { title: String, answer: Answer },
    /// A line from Farhelm or the agent outside the conversation.
    Notice { kind: NoticeKind, text: String },
    /// Events lost to the supervisor's bound.
    Gap { omitted: Option<u64> },
    /// The start of a turn, drawn as a dim divider.
    TurnStarted { turn: u64 },
    /// The end of a turn, with why it ended.
    TurnFinished { turn: u64, stop_reason: StopReason },
    /// The agent process ended.
    Exited {
        code: Option<i32>,
        signal: Option<i32>,
    },
}

/// The direct-agent session as its events describe it.
#[derive(Debug, Default)]
pub(crate) struct Transcript {
    items: Vec<Item>,
    /// What `items` hold, in bytes of text ([`item_bytes`]), against [`MAX_ITEM_BYTES`].
    bytes: usize,
    /// Earlier events exist that the model does not hold: the snapshot said so, or the model dropped its own oldest
    /// items past its bounds.
    earlier_omitted: bool,
    plan: Vec<PlanEntry>,
    /// The turn in progress.
    turn: Option<ActiveTurn>,
    /// The highest turn number seen, by a `TurnStarted` or the snapshot's running turn; `None` before any.
    last_turn: Option<u64>,
    /// How many thoughts each turn has had, for their fold keys (`None`: thoughts outside any turn seen).
    thoughts: HashMap<Option<u64>, usize>,
    /// Permission requests still waiting, oldest first.
    asks: Vec<PermissionRequest>,
    /// Every request seen in this attachment, by ID, so a resolution can name the option label it chose.
    seen_asks: HashMap<String, PermissionRequest>,
    /// Prompts the supervisor accepted and holds until the agent can take them, oldest first: the snapshot's
    /// `queued_prompts`, each gone when its `UserPrompt` comes (or the agent ends). Live, nothing adds to them: a
    /// prompt the supervisor holds has no event of its own until it is sent.
    held: Vec<QueuedPrompt>,
    meta: SessionMeta,
    /// The agent process ended.
    exited: bool,
    /// The user's own fold choices, which beat the defaults. Kept across [`Transcript::apply`]'s snapshot rebuilds.
    folds: HashMap<FoldKey, bool>,
    /// Bumped by every change that can change the rows: see [`Transcript::generation`].
    generation: u64,
    /// The rows the model's own trims have dropped, in all: see [`Transcript::trimmed_rows`]. Kept across rebuilds.
    trimmed_rows: usize,
    /// The net rows fold changes have added, in all: see [`Transcript::fold_rows`]. Kept across rebuilds, like
    /// `trimmed_rows`.
    fold_rows: isize,
}

impl Transcript {
    /// Apply one event: a snapshot rebuilds everything but the fold choices; anything else adds to what is there.
    pub(crate) fn apply(&mut self, event: DirectAgentOutput) {
        self.generation += 1;
        match event {
            DirectAgentOutput::Snapshot(snapshot) => self.rebuild(snapshot),
            other => self.add(other),
        }
        self.trim();
    }

    /// Start over from `snapshot`, keeping only the user's fold choices.
    fn rebuild(&mut self, snapshot: DirectAgentSnapshot) {
        let folds = std::mem::take(&mut self.folds);
        *self = Transcript {
            folds,
            generation: self.generation,
            trimmed_rows: self.trimmed_rows,
            fold_rows: self.fold_rows,
            earlier_omitted: snapshot.earlier_omitted,
            plan: snapshot.plan,
            meta: snapshot.meta,
            ..Transcript::default()
        };
        for request in &snapshot.pending_permissions {
            self.seen_asks
                .insert(request.request_id.clone(), request.clone());
        }
        // Replayed in order; the snapshot's own state (the turn, the plan, the pending asks, the held prompts) wins
        // over whatever the replay left, since the replay may be cut at its front. The running turn is not seeded
        // before the replay: a thought the cut parted from its `TurnStarted` belongs to no turn seen (FoldKey).
        //
        // The replay's finishes fold their reads again, and those folds are no change the reader saw: counted, every
        // rebuild would take a folded read's body out of the fold count once more. So the count is what it was.
        let fold_rows = self.fold_rows;
        for event in snapshot.transcript {
            self.add(event);
        }
        self.fold_rows = fold_rows;
        self.held = snapshot.queued_prompts;
        self.turn = snapshot.turn;
        if let Some(turn) = snapshot.turn {
            self.last_turn = self.last_turn.max(Some(turn.turn));
        }
        self.asks = snapshot.pending_permissions;
    }

    /// Once the model is past either bound, drop the oldest items until it is under three quarters of both, keeping the
    /// newest whatever its size; count the rows they made and say that earlier events are gone (see "Bounds and the
    /// view's cache" in the module docs).
    fn trim(&mut self) {
        if self.items.len() <= 1 || (self.items.len() <= MAX_ITEMS && self.bytes <= MAX_ITEM_BYTES)
        {
            return;
        }
        let mut drop = 0;
        let mut bytes = self.bytes;
        while drop + 1 < self.items.len()
            && (self.items.len() - drop > TRIM_ITEMS || bytes > TRIM_BYTES)
        {
            bytes -= item_bytes(&self.items[drop]);
            drop += 1;
        }
        // The rows the dropped items made as last drawn (their folds as they stand), for the view's pill and scroll
        // position. Laid out here only on a trim, which the slack above keeps rare.
        let mut dropped = Vec::new();
        for item in &self.items[..drop] {
            self.item_rows(item, &mut dropped);
        }
        self.trimmed_rows += dropped.len();
        self.items.drain(..drop);
        self.bytes = bytes;
        self.earlier_omitted = true;
    }

    /// Push a new item, counting its text.
    fn push(&mut self, item: Item) {
        self.bytes += item_bytes(&item);
        self.items.push(item);
    }

    /// Add one non-snapshot event. A snapshot inside a snapshot's transcript is refused by the codec, and is ignored
    /// here, as is a phase change, which is no transcript row.
    fn add(&mut self, event: DirectAgentOutput) {
        match event {
            DirectAgentOutput::Snapshot(_) => {}
            // The session's phase (protocol 99) is carried on the wire before the view shows it; until it does, a
            // change of it adds nothing.
            DirectAgentOutput::PhaseChanged { .. } => {}
            DirectAgentOutput::UserPrompt { text, attachments } => {
                // The supervisor sends what it holds in order, so this prompt is the first held one with its text.
                if let Some(held) = self.held.iter().position(|held| held.text == text) {
                    self.held.remove(held);
                }
                self.push(Item::Prompt { text, attachments });
            }
            DirectAgentOutput::AssistantTextDelta { text } => match self.items.last_mut() {
                Some(Item::Reply(reply)) => {
                    reply.push_str(&text);
                    self.bytes += text.len();
                }
                _ => self.push(Item::Reply(text)),
            },
            DirectAgentOutput::ThoughtDelta { text } => match self.items.last_mut() {
                Some(Item::Thought { text: thought, .. }) => {
                    thought.push_str(&text);
                    self.bytes += text.len();
                }
                _ => {
                    let turn = self.current_turn();
                    let ordinal = self.thoughts.entry(turn).or_default();
                    let key = FoldKey::Thought {
                        turn,
                        ordinal: *ordinal,
                    };
                    *ordinal += 1;
                    self.push(Item::Thought { key, text });
                }
            },
            DirectAgentOutput::ToolCallStarted {
                id,
                kind,
                title,
                locations,
                body,
            } => self.push(Item::Tool(ToolCall {
                id,
                kind,
                title,
                locations,
                body,
                outcome: None,
            })),
            DirectAgentOutput::ToolCallUpdated {
                id,
                title,
                locations,
                body,
            } => self.update_tool(&id, false, |call| {
                if let Some(title) = title {
                    call.title = title;
                }
                if let Some(locations) = locations {
                    call.locations = locations;
                }
                if let Some(body) = body {
                    call.body = body;
                }
            }),
            DirectAgentOutput::ToolCallFinished { id, outcome, body } => {
                self.update_tool(&id, true, |call| {
                    call.outcome = Some(outcome);
                    if let Some(body) = body {
                        call.body = body;
                    }
                })
            }
            DirectAgentOutput::PlanUpdated { entries } => self.plan = entries,
            DirectAgentOutput::PermissionRequested(request) => {
                self.seen_asks
                    .insert(request.request_id.clone(), request.clone());
                self.asks.push(request);
            }
            DirectAgentOutput::PermissionResolved {
                request_id,
                outcome,
            } => {
                self.asks.retain(|ask| ask.request_id != request_id);
                let request = self.seen_asks.get(&request_id);
                let title = request.map_or_else(|| request_id.clone(), |r| r.title.clone());
                let answer = match outcome {
                    PermissionOutcome::Selected { option_id } => Answer::Chose(
                        request
                            .and_then(|r| r.options.iter().find(|o| o.id == option_id))
                            .map_or(option_id.clone(), |option| option.label.clone()),
                    ),
                    PermissionOutcome::Cancelled => Answer::Withdrawn,
                };
                self.push(Item::Permission { title, answer });
            }
            DirectAgentOutput::TurnStarted {
                turn,
                started_at_ms,
            } => {
                self.last_turn = self.last_turn.max(Some(turn));
                self.turn = Some(ActiveTurn {
                    turn,
                    started_at_ms,
                });
                self.push(Item::TurnStarted { turn });
            }
            DirectAgentOutput::TurnFinished {
                turn, stop_reason, ..
            } => {
                if self.turn.is_some_and(|active| active.turn == turn) {
                    self.turn = None;
                }
                self.push(Item::TurnFinished { turn, stop_reason });
            }
            DirectAgentOutput::SessionMetaUpdated(meta) => self.meta = meta,
            DirectAgentOutput::Notice { kind, text } => self.push(Item::Notice { kind, text }),
            DirectAgentOutput::OutputGap { omitted } => self.push(Item::Gap { omitted }),
            DirectAgentOutput::Exited { code, signal } => {
                self.exited = true;
                self.turn = None;
                // Nothing the supervisor still held can reach the agent now.
                self.held.clear();
                self.push(Item::Exited { code, signal });
            }
        }
    }

    /// The turn a thought belongs to: the running one, else the last one seen, else none (see [`FoldKey`]).
    fn current_turn(&self) -> Option<u64> {
        self.turn.map(|turn| turn.turn).or(self.last_turn)
    }

    /// Change the tool call with `id` (the latest one if the agent reused an ID) through `change`, keeping the model's
    /// byte count in step with what the call now holds.
    ///
    /// A finish (`finishes`) can flip the drawer's default: a finished read, search, fetch or think folds. When it
    /// does, every row the drawer gains or loses with it counts as a fold change ([`Transcript::fold_rows`]), the body
    /// the finish brought included, since a body folded away as it arrives is nothing new to the reader. Nothing else
    /// changes a call's default (it follows only the outcome), so only a finish is measured, which keeps a streaming
    /// call's every update from laying its drawer out twice.
    fn update_tool(&mut self, id: &str, finishes: bool, change: impl FnOnce(&mut ToolCall)) {
        let Some(index) = self
            .items
            .iter()
            .rposition(|item| matches!(item, Item::Tool(call) if call.id == id))
        else {
            return;
        };
        let item = &self.items[index];
        let was_open = self.open(item).unwrap_or(false);
        let rows_before = finishes.then(|| self.row_count(item, was_open));
        let before = item_bytes(item);
        if let Item::Tool(call) = &mut self.items[index] {
            change(call);
        }
        let item = &self.items[index];
        let after = item_bytes(item);
        let open = self.open(item).unwrap_or(false);
        let folded = match rows_before {
            Some(rows_before) if open != was_open => {
                row_delta(rows_before, self.row_count(item, open))
            }
            _ => 0,
        };
        self.bytes = self.bytes + after - before;
        self.fold_rows += folded;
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

    /// The highest turn number seen, for the turn header between turns; `None` before any turn.
    pub(crate) fn last_turn(&self) -> Option<u64> {
        self.last_turn
    }

    /// Counts the changes that can change [`Transcript::rows`]: every applied event and every fold. Equal numbers mean
    /// equal rows, which is what lets the view keep its laid-out rows between frames.
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// How many rows the model's own trims have dropped from its front since it was made, rebuilds included. The rows
    /// a view has seen appended are its rows plus this count, less the "Earlier transcript not shown" marker, which a
    /// trim can add but never drops; a snapshot's own cut is not counted.
    pub(crate) fn trimmed_rows(&self) -> usize {
        self.trimmed_rows
    }

    /// The net rows that fold changes have added to [`Transcript::rows`] since the model was made, rebuilds included: a
    /// drawer the user opened or folded ([`Transcript::toggle`]), and a call whose finish flipped its drawer's default.
    /// Negative when more rows were folded away than opened. The view takes it out of the rows it counts as appended,
    /// so opening a drawer reads as nothing new and a read folding as it finishes hides nothing that arrives after.
    pub(crate) fn fold_rows(&self) -> isize {
        self.fold_rows
    }

    /// Whether [`Transcript::rows`] starts with the "Earlier transcript not shown" marker: the snapshot was cut or the
    /// model trimmed itself.
    pub(crate) fn earlier_omitted(&self) -> bool {
        self.earlier_omitted
    }

    /// The prompts the supervisor holds for the agent, oldest first (the snapshot's `queued_prompts`, less those sent
    /// since).
    pub(crate) fn held(&self) -> &[QueuedPrompt] {
        &self.held
    }

    /// The newest prompt the transcript holds: what a prompt cut off by a reattach is settled against.
    pub(crate) fn last_prompt(&self) -> Option<&str> {
        self.items.iter().rev().find_map(|item| match item {
            Item::Prompt { text, .. } => Some(text.as_str()),
            _ => None,
        })
    }

    /// The plan's progress as `(completed, total)`, or `None` without a plan: the turn header's `plan n/m`.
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

    /// The oldest permission request still waiting: the one the ask bar shows.
    pub(crate) fn ask(&self) -> Option<&PermissionRequest> {
        self.asks.first()
    }

    /// The tool call with the agent's ID `id`, for the ask bar's details of the call a request is about.
    pub(crate) fn tool_call(&self, id: &str) -> Option<&ToolCall> {
        self.items.iter().rev().find_map(|item| match item {
            Item::Tool(call) if call.id == id => Some(call),
            _ => None,
        })
    }

    /// Every prompt the transcript holds, oldest first: the start of the composer's prompt history.
    pub(crate) fn prompts(&self) -> impl Iterator<Item = &str> {
        self.items.iter().filter_map(|item| match item {
            Item::Prompt { text, .. } => Some(text.as_str()),
            _ => None,
        })
    }

    /// The session's advertised modes, configuration options and commands: the status line's mode.
    pub(crate) fn meta(&self) -> &SessionMeta {
        &self.meta
    }

    /// Whether the agent process ended.
    pub(crate) fn exited(&self) -> bool {
        self.exited
    }

    // ---- Folding ----------------------------------------------------------------------------------------------------

    /// Whether the drawer for `item` is open now: the user's choice if they made one, otherwise the design's default.
    /// `None` for an item that is not a drawer.
    pub(crate) fn open(&self, item: &Item) -> Option<bool> {
        let (key, default) = match item {
            Item::Tool(call) => (FoldKey::Tool(call.id.clone()), default_open(call)),
            Item::Thought { key, .. } => (key.clone(), false),
            _ => return None,
        };
        Some(self.folds.get(&key).copied().unwrap_or(default))
    }

    /// The user folded or opened the drawer `key`, which then keeps that state: the first drawer with that key is
    /// flipped, and every other drawer sharing the key (an agent can reuse a tool call's ID) takes the same state. The
    /// rows that adds or takes away, over all of them, count as a fold change ([`Transcript::fold_rows`]).
    pub(crate) fn toggle(&mut self, key: &FoldKey) {
        let Some(item) = self
            .items
            .iter()
            .find(|item| fold_key(item).as_ref() == Some(key))
        else {
            return;
        };
        let open = !self.open(item).unwrap_or(false);
        // Each drawer goes from its own state now, which for a reused ID with no choice made yet can differ from the
        // first one's (a running call is open while a finished read with the same ID is folded).
        let folded = self
            .items
            .iter()
            .filter(|item| fold_key(item).as_ref() == Some(key))
            .map(|item| {
                let was = self.open(item).unwrap_or(false);
                row_delta(self.row_count(item, was), self.row_count(item, open))
            })
            .sum::<isize>();
        self.folds.insert(key.clone(), open);
        self.fold_rows += folded;
        self.generation += 1;
    }

    // ---- Rows -------------------------------------------------------------------------------------------------------

    /// The transcript laid out as rows (see "Rows" in the module docs), oldest first.
    pub(crate) fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        if self.earlier_omitted {
            rows.push(Row::app(
                Mark::None,
                Tone::Dim,
                "Earlier transcript not shown",
            ));
        }
        for item in &self.items {
            self.item_rows(item, &mut rows);
        }
        rows
    }

    /// The rows one item makes, appended to `rows`.
    fn item_rows(&self, item: &Item, rows: &mut Vec<Row>) {
        self.laid_out(item, self.open(item).unwrap_or(false), rows);
    }

    /// How many rows `item` makes with its drawer open or folded as `open` says (ignored for an item that is no
    /// drawer): the two sides of a fold change.
    fn row_count(&self, item: &Item, open: bool) -> usize {
        let mut rows = Vec::new();
        self.laid_out(item, open, &mut rows);
        rows.len()
    }

    /// The rows one item makes, appended to `rows`, with a drawer open or folded as `open` says.
    fn laid_out(&self, item: &Item, open: bool, rows: &mut Vec<Row>) {
        match item {
            Item::Prompt { text, attachments } => {
                lines_into(rows, text, Mark::Prompt, Tone::Prompt);
                for path in attachments {
                    rows.push(Row::host(Mark::None, Tone::Dim, path).prefixed("attached "));
                }
            }
            Item::Reply(text) => reply_into(rows, text),
            Item::Thought { key, text } => {
                let lines = layout_lines(text);
                let stat = count_lines(lines.len());
                let first = lines.first().cloned().unwrap_or_default();
                rows.push(
                    Row::host(Mark::Fold { open }, Tone::Dim, &first)
                        .prefixed("thinking: ")
                        .stat(stat)
                        .drawer(key.clone()),
                );
                if open {
                    drawer_into(
                        rows,
                        lines.into_iter().skip(1).map(BodyLine::Plain).collect(),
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
                    None => Mark::Running,
                    Some(_) => Mark::Fold { open },
                };
                // A title can run over lines (an execute call's command, say). The header is one row, so it shows the
                // title's first line laid out like any agent text (R-67S0N); the drawer and the ask bar show the rest.
                let title = layout_lines(&call.title)
                    .into_iter()
                    .next()
                    .unwrap_or_default();
                rows.push(
                    Row::host(mark, tone, &title)
                        .prefixed(tool_word(call.kind))
                        .stat(tool_stat(call))
                        .drawer(FoldKey::Tool(call.id.clone())),
                );
                if open {
                    let mut body = Vec::new();
                    for location in &call.locations {
                        body.push(BodyLine::Plain(match location.line {
                            Some(line) => format!("{}:{line}", location.path),
                            None => location.path.clone(),
                        }));
                    }
                    for part in &call.body {
                        body_lines(part, &mut body);
                    }
                    drawer_into(rows, body);
                }
            }
            Item::Permission { title, answer } => {
                let first = layout_lines(title).into_iter().next().unwrap_or_default();
                let row = Row::host(Mark::Answered, Tone::Dim, &first).prefixed("asked: ");
                rows.push(match answer {
                    Answer::Chose(label) => row.suffixed_host(" → ", label),
                    Answer::Withdrawn => row.suffixed_app(" → withdrawn"),
                });
            }
            Item::Notice { kind, text } => {
                let tone = match kind {
                    NoticeKind::Info | NoticeKind::CheckoutPrep => Tone::Dim,
                    NoticeKind::Warning => Tone::Warning,
                    NoticeKind::Error => Tone::Error,
                };
                lines_into(rows, text, Mark::Notice, tone);
            }
            Item::Gap { omitted } => rows.push(Row::app(
                Mark::None,
                Tone::Dim,
                match omitted {
                    Some(n) => format!("{n} events lost here; the transcript above is incomplete"),
                    None => "Events lost here; the transcript above is incomplete".to_owned(),
                },
            )),
            Item::TurnStarted { turn } => rows.push(Row::app(
                Mark::None,
                Tone::Dim,
                format!("── turn {turn} ──"),
            )),
            Item::TurnFinished { stop_reason, .. } => match stop_reason {
                // An ordinary end says nothing: the reply above is the answer.
                StopReason::EndTurn => {}
                other => rows.push(Row::app(Mark::None, stop_tone(*other), stop_words(*other))),
            },
            Item::Exited { code, signal } => rows.push(Row::app(
                Mark::None,
                Tone::Dim,
                match (code, signal) {
                    (Some(code), _) => format!("The agent ended (exit code {code})"),
                    (None, Some(signal)) => format!("The agent ended (signal {signal})"),
                    (None, None) => "The agent ended".to_owned(),
                },
            )),
        }
    }
}

/// The rows a fold change added, from the row counts before and after it: negative when it folded rows away.
fn row_delta(before: usize, after: usize) -> isize {
    after.cast_signed() - before.cast_signed()
}

/// The fold key of a drawer item, `None` for any other item.
fn fold_key(item: &Item) -> Option<FoldKey> {
    match item {
        Item::Tool(call) => Some(FoldKey::Tool(call.id.clone())),
        Item::Thought { key, .. } => Some(key.clone()),
        _ => None,
    }
}

/// The design's default for a tool drawer: running tools, edits and failures open; finished information-gathering
/// calls (reads, searches, fetches, thinking) folded to their header and stats; any other finished call open.
fn default_open(call: &ToolCall) -> bool {
    match call.outcome {
        None | Some(ToolOutcome::Failed) => true,
        Some(ToolOutcome::Completed | ToolOutcome::Cancelled) => match call.kind {
            ToolKind::Read | ToolKind::Search | ToolKind::Fetch | ToolKind::Think => false,
            ToolKind::Edit
            | ToolKind::Delete
            | ToolKind::Move
            | ToolKind::Execute
            | ToolKind::Other => true,
        },
    }
}

/// The app's word before a tool call's title.
fn tool_word(kind: ToolKind) -> &'static str {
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

/// A tool call's right-aligned stat: a diff's added and removed lines, otherwise its text output's line count, or
/// how it ended when it has nothing to count.
fn tool_stat(call: &ToolCall) -> String {
    let (mut added, mut removed, mut text) = (0, 0, 0);
    let mut diffs = false;
    for part in &call.body {
        match part {
            ToolBody::Diff {
                old_text, new_text, ..
            } => {
                diffs = true;
                let (a, r) = diff_counts(old_text.as_deref(), new_text);
                added += a;
                removed += r;
            }
            ToolBody::Text { text: body } => text += layout_lines(body).len(),
        }
    }
    let status = match call.outcome {
        None => "running",
        Some(ToolOutcome::Completed) => "",
        Some(ToolOutcome::Failed) => "failed",
        Some(ToolOutcome::Cancelled) => "cancelled",
    };
    let counted = if diffs {
        format!("+{added} −{removed}")
    } else if text > 0 {
        count_lines(text)
    } else {
        String::new()
    };
    match (counted.is_empty(), status.is_empty()) {
        (true, _) => status.to_owned(),
        (false, true) => counted,
        (false, false) => format!("{counted} · {status}"),
    }
}

/// The changed region of a diff: the lines between the longest common prefix and suffix of the old and new text. A
/// cheap stand-in for a real diff, which is enough for a stat and a capped drawer.
fn changed_region<'a>(old: &'a [String], new: &'a [String]) -> (&'a [String], &'a [String]) {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let old_rest = &old[prefix..];
    let new_rest = &new[prefix..];
    let suffix = old_rest
        .iter()
        .rev()
        .zip(new_rest.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (
        &old_rest[..old_rest.len() - suffix],
        &new_rest[..new_rest.len() - suffix],
    )
}

/// A diff's added and removed line counts.
fn diff_counts(old: Option<&str>, new: &str) -> (usize, usize) {
    let old = old.map(layout_lines).unwrap_or_default();
    let new = layout_lines(new);
    let (removed, added) = changed_region(&old, &new);
    (added.len(), removed.len())
}

/// One line of a drawer's body, before it becomes a row.
enum BodyLine {
    Plain(String),
    Removed(String),
    Added(String),
}

/// The body lines of one tool body part: a diff's path and changed lines, or text output's lines.
fn body_lines(part: &ToolBody, out: &mut Vec<BodyLine>) {
    match part {
        ToolBody::Diff {
            path,
            old_text,
            new_text,
        } => {
            out.push(BodyLine::Plain(path.clone()));
            let old = old_text.as_deref().map(layout_lines).unwrap_or_default();
            let new = layout_lines(new_text);
            let (removed, added) = changed_region(&old, &new);
            out.extend(removed.iter().cloned().map(BodyLine::Removed));
            out.extend(added.iter().cloned().map(BodyLine::Added));
        }
        ToolBody::Text { text } => out.extend(layout_lines(text).into_iter().map(BodyLine::Plain)),
    }
}

/// The whole of a tool call's locations and body as rows, uncapped, for the ask bar: a permission request about a call
/// shows exactly what would run or change (the plan's "untruncated command/path/diff"), never the drawer's first
/// [`DRAWER_LINES`].
pub(crate) fn detail_rows(call: &ToolCall) -> Vec<Row> {
    let mut body = Vec::new();
    for location in &call.locations {
        body.push(BodyLine::Plain(match location.line {
            Some(line) => format!("{}:{line}", location.path),
            None => location.path.clone(),
        }));
    }
    for part in &call.body {
        body_lines(part, &mut body);
    }
    body.into_iter().map(body_row).collect()
}

/// One body line as an indented row: plain lines dim, a diff's lines with their `-` or `+` and its color.
fn body_row(line: BodyLine) -> Row {
    match line {
        BodyLine::Plain(text) => Row::host(Mark::None, Tone::Dim, &text).indented(),
        BodyLine::Removed(text) => Row::host(Mark::None, Tone::Removed, &text)
            .prefixed("- ")
            .indented(),
        BodyLine::Added(text) => Row::host(Mark::None, Tone::Added, &text)
            .prefixed("+ ")
            .indented(),
    }
}

/// An open drawer's body: at most [`DRAWER_LINES`] lines, then a dim count of the rest.
fn drawer_into(rows: &mut Vec<Row>, body: Vec<BodyLine>) {
    let total = body.len();
    rows.extend(body.into_iter().take(DRAWER_LINES).map(body_row));
    if total > DRAWER_LINES {
        rows.push(
            Row::app(
                Mark::None,
                Tone::Dim,
                match total - DRAWER_LINES {
                    1 => "… 1 more line".to_owned(),
                    more => format!("… {more} more lines"),
                },
            )
            .indented(),
        );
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
        Item::Prompt { text, attachments } => {
            text.len() + attachments.iter().map(String::len).sum::<usize>()
        }
        Item::Reply(text) | Item::Thought { text, .. } | Item::Notice { text, .. } => text.len(),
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
                        } => path.len() + old_text.as_ref().map_or(0, String::len) + new_text.len(),
                        ToolBody::Text { text } => text.len(),
                    })
                    .sum::<usize>()
        }
        Item::Permission { title, answer } => {
            title.len()
                + match answer {
                    Answer::Chose(label) => label.len(),
                    Answer::Withdrawn => 0,
                }
        }
        Item::Gap { .. }
        | Item::TurnStarted { .. }
        | Item::TurnFinished { .. }
        | Item::Exited { .. } => 0,
    }
}

/// `text`'s lines as rows, the first with `mark` and the rest continuing it.
fn lines_into(rows: &mut Vec<Row>, text: &str, mark: Mark, tone: Tone) {
    for (index, line) in layout_lines(text).iter().enumerate() {
        let mark = if index == 0 { mark } else { Mark::None };
        rows.push(Row::host(mark, tone, line));
    }
}

/// A reply's rows, the first with the reply's mark: its markdown read as the module docs' "Markdown" says. A fence line
/// (three backticks, after any indent) opens or closes a code block and is not drawn; an unclosed block runs to the end
/// of the reply, as a renderer would draw it.
fn reply_into(rows: &mut Vec<Row>, text: &str) {
    let mut code = false;
    let mut first = true;
    for line in layout_lines(text) {
        if line.trim_start().starts_with("```") {
            code = !code;
            continue;
        }
        let mark = if std::mem::take(&mut first) {
            Mark::Reply
        } else {
            Mark::None
        };
        let row = if code {
            Row::host(mark, Tone::Plain, &line)
        } else if let Some(heading) = heading(&line) {
            Row::with(mark, Tone::Heading, RowText::Markdown(spans(heading)))
        } else {
            let spans = spans(&line);
            match spans.as_slice() {
                [] | [Span::Plain(_)] => Row::host(mark, Tone::Plain, &line),
                _ => Row::with(mark, Tone::Plain, RowText::Markdown(spans)),
            }
        };
        rows.push(Row {
            block: if code {
                Block::Code
            } else if row.tone == Tone::Heading {
                Block::Heading
            } else {
                Block::Text
            },
            ..row
        });
    }
}

/// A markdown heading's text without its markers: one to six `#`, a space, then the text. `None` for any other line,
/// `#hashtag` and a seven-`#` line included, as markdown reads them.
fn heading(line: &str) -> Option<&str> {
    let level = line.bytes().take_while(|&byte| byte == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    line[level..].strip_prefix(' ').map(str::trim)
}

/// `line` cut into its `**strong**` and `` `code` `` spans and the plain text between them, markers removed. A marker
/// with no closing partner on the line is plain text, and inside a code span nothing is markup.
pub(crate) fn spans(line: &str) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut rest = line;
    while !rest.is_empty() {
        let found = if let Some(after) = rest.strip_prefix('`') {
            after
                .find('`')
                .filter(|&end| end > 0)
                .map(|end| (Span::Code(after[..end].to_owned()), &after[end + 1..]))
        } else if let Some(after) = rest.strip_prefix("**") {
            after
                .find("**")
                .filter(|&end| end > 0)
                .map(|end| (Span::Strong(after[..end].to_owned()), &after[end + 2..]))
        } else {
            None
        };
        match found {
            Some((span, after)) => {
                if !plain.is_empty() {
                    spans.push(Span::Plain(std::mem::take(&mut plain)));
                }
                spans.push(span);
                rest = after;
            }
            None => {
                let next = rest.chars().next().map_or(1, char::len_utf8);
                plain.push_str(&rest[..next]);
                rest = &rest[next..];
            }
        }
    }
    if !plain.is_empty() {
        spans.push(Span::Plain(plain));
    }
    spans
}

/// The lines of agent text as a row shows them: split at line breaks (a `\r\n` counts as one), with tabs expanded to
/// [`TAB_WIDTH`] stops, so the host-text escaping only ever meets characters that are not layout (see "Rows" in the
/// module docs). A lone `\r` and every other control character stay, to be escaped. An empty text is one empty line;
/// a trailing line break adds no empty line, as a terminal would not.
pub(crate) fn layout_lines(text: &str) -> Vec<String> {
    let text = text.strip_suffix('\n').unwrap_or(text);
    text.split('\n')
        .map(|line| expand_tabs(line.strip_suffix('\r').unwrap_or(line)))
        .collect()
}

/// `line` with each tab replaced by the spaces to the next [`TAB_WIDTH`] stop, counted in characters.
fn expand_tabs(line: &str) -> String {
    if !line.contains('\t') {
        return line.to_owned();
    }
    let mut out = String::with_capacity(line.len() + TAB_WIDTH);
    let mut column = 0;
    for ch in line.chars() {
        if ch == '\t' {
            let to = TAB_WIDTH - column % TAB_WIDTH;
            out.extend(std::iter::repeat_n(' ', to));
            column += to;
        } else {
            out.push(ch);
            column += 1;
        }
    }
    out
}

/// What a turn that ended for any reason but its reply finishing says.
fn stop_words(reason: StopReason) -> &'static str {
    match reason {
        StopReason::EndTurn => "",
        StopReason::MaxTokens => "The turn ended at the model's output limit",
        StopReason::MaxTurnRequests => "The turn ended at the agent's request limit",
        StopReason::Refusal => "The model refused to go on",
        StopReason::Cancelled => "Turn cancelled",
        StopReason::Error => "The turn failed",
    }
}

/// How a turn's end line is colored.
fn stop_tone(reason: StopReason) -> Tone {
    match reason {
        StopReason::EndTurn | StopReason::Cancelled => Tone::Dim,
        StopReason::MaxTokens | StopReason::MaxTurnRequests => Tone::Warning,
        StopReason::Refusal | StopReason::Error => Tone::Error,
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
    /// A running tool call (`◐`).
    Running,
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
    /// The gutter's glyph for this mark, one cell wide.
    pub(crate) fn glyph(self) -> &'static str {
        match self {
            Mark::None => " ",
            Mark::Prompt => "›",
            Mark::Reply => "●",
            Mark::Running => "◐",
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

/// What kind of markdown block a row belongs to, for how the view sets it off: a heading is bold, a fenced code
/// block's lines sit in a faint well. Every row outside a reply is [`Block::Text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Block {
    Text,
    Heading,
    Code,
}

/// A run of a markdown row's text, its markers removed: host text all, drawn escaped with the span's emphasis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Span {
    Plain(String),
    Strong(String),
    Code(String),
}

/// One drawn row. Its text is host text (`host`) unless the app wrote it (`app`); `prefix` and `suffix` are the app's
/// own words around it, and `suffix_host` a host value after the suffix (an answer's option label).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) mark: Mark,
    pub(crate) tone: Tone,
    pub(crate) prefix: &'static str,
    pub(crate) text: RowText,
    pub(crate) suffix: Option<(&'static str, Option<String>)>,
    /// A dim stat drawn right-aligned.
    pub(crate) stat: Option<String>,
    /// The drawer this row heads, which a press on it folds or opens.
    pub(crate) drawer: Option<FoldKey>,
    /// Drawn one gutter further in, as a drawer's body.
    pub(crate) indented: bool,
    /// The markdown block the row is part of.
    pub(crate) block: Block,
}

/// A row's main text and who wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowText {
    /// The app's own words.
    App(String),
    /// Host or agent text, drawn escaped.
    Host(String),
    /// A reply's line with markdown spans: host text, drawn escaped span by span.
    Markdown(Vec<Span>),
}

impl Row {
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
            mark,
            tone,
            prefix: "",
            text,
            suffix: None,
            stat: None,
            drawer: None,
            indented: false,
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

    fn stat(mut self, stat: String) -> Row {
        self.stat = (!stat.is_empty()).then_some(stat);
        self
    }

    fn drawer(mut self, key: FoldKey) -> Row {
        self.drawer = Some(key);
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

    fn snapshot(transcript: Vec<DirectAgentOutput>) -> DirectAgentOutput {
        DirectAgentOutput::Snapshot(DirectAgentSnapshot {
            phase: farhelm_proto::direct_agent::DirectAgentPhase::Ready,
            meta: SessionMeta::default(),
            plan: Vec::new(),
            turn: None,
            pending_permissions: Vec::new(),
            queued_prompts: Vec::new(),
            transcript,
            earlier_omitted: false,
        })
    }

    /// The supervisor's relay of a prompt `text` with no attachments, as it sends the prompt to the agent.
    fn prompt(text: &str) -> DirectAgentOutput {
        DirectAgentOutput::UserPrompt {
            text: text.into(),
            attachments: Vec::new(),
        }
    }

    /// A piece of the agent's thinking, which starts a thought drawer or grows the open one.
    fn thought(text: &str) -> DirectAgentOutput {
        DirectAgentOutput::ThoughtDelta { text: text.into() }
    }

    fn read_call(id: &str) -> DirectAgentOutput {
        DirectAgentOutput::ToolCallStarted {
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
            id: id.into(),
            outcome: ToolOutcome::Completed,
            body: None,
        }
    }

    fn texts(rows: &[Row]) -> Vec<String> {
        rows.iter()
            .map(|row| match &row.text {
                RowText::App(text) | RowText::Host(text) => format!("{}{text}", row.prefix),
                RowText::Markdown(spans) => spans
                    .iter()
                    .map(|span| match span {
                        Span::Plain(text) | Span::Strong(text) | Span::Code(text) => text.as_str(),
                    })
                    .collect(),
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

    /// Why: the agent streams its reply in many small pieces, and a transcript row per piece would scatter one answer
    /// over the screen; a thought arriving after a reply is a new drawer, not part of the reply.
    ///
    /// Spec: consecutive reply deltas join into one item, consecutive thought deltas into one thought, and a reply
    /// after a thought starts a new reply.
    #[test]
    fn consecutive_deltas_join_into_one_item() {
        let mut transcript = Transcript::default();
        for event in [
            DirectAgentOutput::ThoughtDelta { text: "hm".into() },
            DirectAgentOutput::ThoughtDelta { text: "m".into() },
            DirectAgentOutput::AssistantTextDelta { text: "Hel".into() },
            DirectAgentOutput::AssistantTextDelta { text: "lo".into() },
        ] {
            transcript.apply(event);
        }
        assert_eq!(transcript.items().len(), 2);
        assert_eq!(transcript.items()[1], Item::Reply("Hello".into()));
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
        transcript.toggle(&FoldKey::Tool("t1".into()));
        assert_eq!(transcript.open(&call), Some(true));

        transcript.apply(snapshot(vec![read_call("t1"), finished("t1")]));
        assert_eq!(transcript.items().len(), 1, "replaced, not appended");
        assert_eq!(
            transcript.open(&transcript.items()[0]),
            Some(true),
            "the fold stuck"
        );
    }

    /// Why: the design opens running tools and folds finished reads; a drawer the user folded while its call ran must
    /// not reopen when the call finishes, or the defaults would fight the user.
    ///
    /// Spec: a running read is open by default and folds when it finishes; a running edit the user folded stays folded
    /// when it finishes, although a finished edit is open by default.
    #[test]
    fn a_manual_fold_outlives_the_calls_finish() {
        let mut transcript = Transcript::default();
        transcript.apply(read_call("t1"));
        assert_eq!(transcript.open(&transcript.items()[0]), Some(true));
        transcript.apply(finished("t1"));
        assert_eq!(transcript.open(&transcript.items()[0]), Some(false));

        transcript.apply(DirectAgentOutput::ToolCallStarted {
            id: "t2".into(),
            kind: ToolKind::Edit,
            title: "src/lib.rs".into(),
            locations: Vec::new(),
            body: Vec::new(),
        });
        transcript.toggle(&FoldKey::Tool("t2".into()));
        transcript.apply(finished("t2"));
        let t2 = transcript.items()[1].clone();
        assert_eq!(
            transcript.open(&t2),
            Some(false),
            "folded while running, still folded"
        );
    }

    /// Why: the view's new-lines pill counts the rows appended since the reader left the bottom as the model's rows
    /// less the net rows fold changes added (R-Q76YA). A fold change must count exactly the rows it adds or takes away,
    /// or a drawer opened above the reader reads as new output and a read folding as it finishes hides what arrives
    /// next; and a body folded away as it arrives is nothing the reader can see, so it is not new either.
    ///
    /// Spec: a running read's body growing from three lines to five is two new rows and no fold change; its finish with
    /// a seven-line body folds it to its head and leaves the appended count (rows less fold rows) at six; opening it
    /// shows eight rows and leaves the count at six. A second read of three lines, running and then finished with no
    /// fold choice, folds as it finishes and makes the count ten; a rebuild from the same events leaves it at ten, the
    /// second read's replayed finish folding nothing that was not already counted; a one-line reply after it makes the
    /// count eleven.
    #[test]
    fn fold_changes_are_counted_apart_from_new_rows() {
        let body = |lines: usize| {
            Some(vec![ToolBody::Text {
                text: (1..=lines)
                    .map(|line| line.to_string())
                    .collect::<Vec<_>>()
                    .join("\n"),
            }])
        };
        let appended = |t: &Transcript| t.rows().len().cast_signed() - t.fold_rows();
        let events = vec![
            DirectAgentOutput::ToolCallStarted {
                id: "r1".into(),
                kind: ToolKind::Read,
                title: "the plan".into(),
                locations: Vec::new(),
                body: body(3).unwrap(),
            },
            DirectAgentOutput::ToolCallUpdated {
                id: "r1".into(),
                title: None,
                locations: None,
                body: body(5),
            },
            DirectAgentOutput::ToolCallFinished {
                id: "r1".into(),
                outcome: ToolOutcome::Completed,
                body: body(7),
            },
        ];
        let mut transcript = Transcript::default();
        transcript.apply(events[0].clone());
        assert_eq!(
            transcript.rows().len(),
            4,
            "the premise: the running read is open"
        );
        transcript.apply(events[1].clone());
        assert_eq!(
            (transcript.rows().len(), transcript.fold_rows()),
            (6, 0),
            "a running call's new lines are new rows"
        );
        transcript.apply(events[2].clone());
        assert_eq!(
            transcript.rows().len(),
            1,
            "the premise: the finished read folded"
        );
        assert_eq!(appended(&transcript), 6);
        transcript.toggle(&FoldKey::Tool("r1".into()));
        assert_eq!(
            transcript.rows().len(),
            8,
            "the premise: opened, with its whole body"
        );
        assert_eq!(appended(&transcript), 6, "opening it adds nothing new");
        let untoggled = [
            DirectAgentOutput::ToolCallStarted {
                id: "r2".into(),
                kind: ToolKind::Read,
                title: "the notes".into(),
                locations: Vec::new(),
                body: body(3).unwrap(),
            },
            DirectAgentOutput::ToolCallFinished {
                id: "r2".into(),
                outcome: ToolOutcome::Completed,
                body: None,
            },
        ];
        for event in untoggled.clone() {
            transcript.apply(event);
        }
        assert_eq!(
            transcript.rows().len(),
            9,
            "the premise: the second read folded as it finished"
        );
        assert_eq!(appended(&transcript), 10);
        transcript.apply(snapshot(events.into_iter().chain(untoggled).collect()));
        assert_eq!(
            transcript.rows().len(),
            9,
            "the premise: the rebuild lays out the same rows"
        );
        assert_eq!(
            appended(&transcript),
            10,
            "nor does a rebuild of the same events"
        );
        transcript.apply(DirectAgentOutput::AssistantTextDelta {
            text: "done".into(),
        });
        assert_eq!(appended(&transcript), 11, "a reply after it is one new row");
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
            request_id: "r1".into(),
            tool_call: None,
            title: "rm -rf build".into(),
            options: vec![PermissionOption {
                id: "o1".into(),
                label: "Allow once".into(),
                kind: PermissionOptionKind::AllowOnce,
            }],
        };
        transcript.apply(DirectAgentOutput::PermissionRequested(request));
        assert!(transcript.ask().is_some());
        transcript.apply(DirectAgentOutput::PermissionResolved {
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

    /// Why: an open drawer must not let one long edit or command output push the conversation off screen; the design
    /// caps it and says how much is hidden.
    ///
    /// Spec: an edit whose changed region is 20 lines shows its path and 11 changed lines (12 body lines), then
    /// "… 9 more lines"; its stat counts every added and removed line.
    #[test]
    fn an_open_drawer_is_capped_and_says_what_it_hides() {
        let mut transcript = Transcript::default();
        let new_text: String = (0..20).map(|n| format!("line {n}\n")).collect();
        transcript.apply(DirectAgentOutput::ToolCallStarted {
            id: "e1".into(),
            kind: ToolKind::Edit,
            title: "src/lib.rs".into(),
            locations: Vec::new(),
            body: vec![ToolBody::Diff {
                path: "src/lib.rs".into(),
                old_text: None,
                new_text,
            }],
        });
        transcript.apply(finished("e1"));
        let rows = transcript.rows();
        assert_eq!(rows[0].stat.as_deref(), Some("+20 −0"));
        assert_eq!(rows.len(), 1 + DRAWER_LINES + 1);
        assert_eq!(
            texts(&rows).last().map(String::as_str),
            Some("… 9 more lines")
        );
    }

    /// Why: the turn header shows the plan's progress (`plan n/m`), and the composer queues prompts only while a turn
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
            finished_at_ms: 2_000,
        });
        assert_eq!(transcript.turn(), None);
        assert_eq!(transcript.last_turn(), Some(4));
    }

    /// Why: R-W4Y0S keys a thought's fold by its turn and its place in that turn. A snapshot cut before a turn's
    /// `TurnStarted` holds that turn's first thoughts with no turn to name; keyed under the snapshot's running turn,
    /// they would take the ordinals of that turn's real thoughts, and a fold the user made on one drawer would move to
    /// another after the next rebuild.
    ///
    /// Spec: a snapshot whose running turn is 7 and whose transcript starts with a thought (its `TurnStarted` cut) keys
    /// that thought with no turn; a thought after `TurnStarted { turn: 8 }` is keyed under turn 8, ordinal 0.
    #[test]
    fn a_thought_cut_from_its_turn_never_takes_a_real_turns_key() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::Snapshot(DirectAgentSnapshot {
            turn: Some(ActiveTurn {
                turn: 7,
                started_at_ms: 0,
            }),
            ..match snapshot(vec![thought("cut")]) {
                DirectAgentOutput::Snapshot(snapshot) => snapshot,
                _ => unreachable!("snapshot() makes a snapshot"),
            }
        }));
        transcript.apply(DirectAgentOutput::TurnStarted {
            turn: 8,
            started_at_ms: 0,
        });
        transcript.apply(thought("live"));
        let keys: Vec<_> = transcript.items().iter().filter_map(fold_key).collect();
        assert_eq!(
            keys,
            [
                FoldKey::Thought {
                    turn: None,
                    ordinal: 0
                },
                FoldKey::Thought {
                    turn: Some(8),
                    ordinal: 0
                },
            ]
        );
    }

    /// Why: a prompt the supervisor holds until the agent is free has no event of its own, so the snapshot's
    /// `queued_prompts` is the only record of it; the view shows it as waiting at the agent, and settles a prompt a
    /// reattach cut off against it. It must leave that list exactly when its `UserPrompt` says the supervisor sent it,
    /// and when the agent ends, since nothing held can reach it then.
    ///
    /// Spec: a snapshot holding `a` and `b` lists both as held; a live `UserPrompt` for `a` leaves `b`; `Exited` leaves
    /// none.
    #[test]
    fn held_prompts_leave_when_they_are_sent_or_the_agent_ends() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::Snapshot(DirectAgentSnapshot {
            queued_prompts: ["a", "b"]
                .map(|text| QueuedPrompt {
                    text: text.into(),
                    attachments: Vec::new(),
                })
                .into(),
            ..match snapshot(Vec::new()) {
                DirectAgentOutput::Snapshot(snapshot) => snapshot,
                _ => unreachable!("snapshot() makes a snapshot"),
            }
        }));
        let held = |transcript: &Transcript| -> Vec<String> {
            transcript
                .held()
                .iter()
                .map(|held| held.text.clone())
                .collect()
        };
        assert_eq!(held(&transcript), ["a", "b"]);
        transcript.apply(prompt("a"));
        assert_eq!(held(&transcript), ["b"]);
        assert_eq!(transcript.last_prompt(), Some("a"));
        transcript.apply(DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        });
        assert!(held(&transcript).is_empty());
    }

    /// Why: a long live attachment only ever adds to the model, and the supervisor's transcript bound limits only what
    /// a snapshot carries; without a bound of its own the view's memory, and every rebuild of its rows, would grow for
    /// as long as the session stays open. Dropping the oldest items must say so, as a cut snapshot does. A trim leaves
    /// slack, or every later delta would trim again, moving a scrolled-up reader's rows and every row's index; and it
    /// counts the rows it dropped, which the view's pill and scroll position need.
    ///
    /// Spec: past [`MAX_ITEMS`] items the oldest go until [`TRIM_ITEMS`] remain, the newest is the last one added, the
    /// rows start with "Earlier transcript not shown", and the dropped items' rows are counted; the next item added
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
            transcript.last_prompt(),
            Some(format!("p{MAX_ITEMS}").as_str())
        );
        assert_eq!(
            texts(&transcript.rows()).first().map(String::as_str),
            Some("Earlier transcript not shown")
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
            transcript.last_prompt(),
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
    /// break would show as an escape.
    ///
    /// Spec: an execute call titled `make\nmake install` heads its drawer with `run make` alone.
    #[test]
    fn a_tool_headers_title_is_its_first_line() {
        let mut transcript = Transcript::default();
        transcript.apply(DirectAgentOutput::ToolCallStarted {
            id: "x1".into(),
            kind: ToolKind::Execute,
            title: "make\nmake install".into(),
            locations: Vec::new(),
            body: Vec::new(),
        });
        assert_eq!(
            texts(&transcript.rows()).first().map(String::as_str),
            Some("run make")
        );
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
                text: "# not a heading".into(),
                attachments: Vec::new(),
            },
            DirectAgentOutput::AssistantTextDelta {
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
                    RowText::Markdown(vec![Span::Plain("Plan".into())]),
                    Block::Heading,
                    Mark::Reply
                ),
                (
                    RowText::Markdown(vec![
                        Span::Strong("do".into()),
                        Span::Plain(" it with ".into()),
                        Span::Code("make".into()),
                    ]),
                    Block::Text,
                    Mark::None
                ),
                (RowText::Host("2 ** 3".into()), Block::Text, Mark::None),
                (RowText::Host("make all".into()), Block::Code, Mark::None),
            ]
        );
    }
}
