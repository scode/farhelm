//! Which thoughts and tool calls belong together as one piece of work, and what its heading may say.
//!
//! A work group is an uninterrupted stretch of thoughts and tool calls. Everything else in the conversation ends one: a
//! prompt, a reply, a permission's record, a notice (a hidden one too), lost output, a Restart, a turn's start or end
//! and the agent's exit. Groups are a reading of the flat items, never a change to them, and are worked out afresh from
//! the items at every layout. That keeps a live view, a reattached one and one whose oldest history was cut in
//! agreement whenever they hold the same items, with no second record to keep in step.
//!
//! A heading only says what the retained items prove. A turn's time needs the start and the end of the same turn with
//! nothing lost between them, and goes to one group. A call counts once however often its start was reported, in the
//! group where it first shows. A failure stays counted when a later call succeeds, since nothing in the stream says
//! that the one is a retry of the other. Counts cover the calls in that group alone.
//!
//! None of it asks which harness the agent is. A delegated task is an ordinary tool call here until a stream says more.

use std::collections::HashMap;
use std::ops::Range;
use std::time::Duration;

use farhelm_proto::direct_agent::{
    NoticeKind, RESTART_SEPARATOR, StopReason, ToolKind, ToolOutcome,
};

use super::{Item, ToolCall, Transcript, is_checkout_prep, is_work_at};

/// The conversation's work, oldest first.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Work {
    pub(super) groups: Vec<WorkGroup>,
    /// The normal turn ends with nothing to show ([`Transcript::ends_empty`]), by item. Only these need a row of their
    /// own: any other normal end shows in a group's heading or goes without saying.
    pub(super) empty_ends: Vec<usize>,
}

/// One stretch of work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct WorkGroup {
    pub(super) items: Range<usize>,
    /// What the user chose, or `None` while it is folded by default.
    pub(super) open: Option<bool>,
    pub(super) summary: Summary,
}

/// All a group's heading says. Two equal summaries read the same, so comparing them finds every change to a heading,
/// including one a later item causes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Summary {
    reads: usize,
    searches: usize,
    commands: usize,
    /// Calls of every other kind.
    others: usize,
    /// How many of the calls above failed. A call the user rejected isn't one of them.
    failed: usize,
    failed_commands: usize,
    /// The calls still without an outcome although their turn ended normally.
    unfinished: usize,
    /// The start of the stretch may be missing.
    partial: bool,
    /// There is a drawer to look into even if no call counts here, because it repeats one from an earlier group.
    tools: bool,
    /// The agent is thinking right now, and the group has nothing but thoughts. Beside a call the heading says nothing
    /// of it, so it isn't set then.
    thinking: bool,
    span: Option<Span>,
}

/// The one time a heading can carry: how long the whole turn took, never the sum of its tools' times.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Span {
    /// The group is all the work its turn did.
    Worked(Duration),
    /// The turn has other groups or lost its start, so the time needs saying whose it is.
    Turn(Duration),
}

impl Summary {
    /// Everything the heading says, on one line, whatever the pane has room for.
    pub(in crate::direct_agent) fn text(&self) -> String {
        std::iter::once(self.label())
            .chain(self.failure())
            .chain(self.trail())
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// What the group is: its turn's time once that is known to be all there is to say, otherwise its counts.
    pub(in crate::direct_agent) fn label(&self) -> String {
        if let Some(Span::Worked(span)) = self.span {
            return format!("Worked for {}", compact(span));
        }
        let counts = [
            (self.reads, "read", "reads"),
            (self.searches, "search", "searches"),
            (self.commands, "command", "commands"),
            (self.others, "tool call", "tool calls"),
        ];
        self.labelled(
            counts
                .into_iter()
                .filter(|(count, ..)| *count > 0)
                .map(|(count, one, many)| counted(count, one, many))
                .collect(),
        )
    }

    /// [`Summary::label`] with one count in place of several, for a pane too narrow for them. It is the same label
    /// where there is nothing to add up.
    pub(in crate::direct_agent) fn short_label(&self) -> String {
        let counts = [self.reads, self.searches, self.commands, self.others];
        if matches!(self.span, Some(Span::Worked(_)))
            || counts.iter().filter(|&&count| count > 0).count() < 2
        {
            return self.label();
        }
        self.labelled(vec![counted(counts.iter().sum(), "call", "calls")])
    }

    /// `parts`, or words for a group that counts nothing, and whether the start is missing.
    fn labelled(&self, mut parts: Vec<String>) -> String {
        if parts.is_empty() {
            parts.push(
                match (self.tools, self.thinking) {
                    (true, _) => "Tool details",
                    (false, true) => "Thinking",
                    (false, false) => "Thinking details",
                }
                .to_owned(),
            );
        }
        if self.partial {
            parts.push("partial".to_owned());
        }
        parts.join(" · ")
    }

    /// The failures, which the heading sets apart in color. Beside a turn's time the counts are gone, so it says what
    /// failed. Beside the counts the number is enough.
    pub(in crate::direct_agent) fn failure(&self) -> Option<String> {
        let short = self.short_failure()?;
        Some(match self.span {
            Some(Span::Worked(_)) if self.failed == self.failed_commands => {
                counted(self.failed, "failed command", "failed commands")
            }
            Some(Span::Worked(_)) => counted(self.failed, "failed call", "failed calls"),
            Some(Span::Turn(_)) | None => short,
        })
    }

    /// The least that still says something failed, in words and not just in color.
    pub(in crate::direct_agent) fn short_failure(&self) -> Option<String> {
        (self.failed > 0).then(|| format!("{} failed", self.failed))
    }

    /// What follows the failures. The turn's time comes last, so that a failure in this group alone doesn't read as
    /// the whole turn's count.
    pub(in crate::direct_agent) fn trail(&self) -> Option<String> {
        let unfinished = (self.unfinished > 0).then(|| format!("{} unfinished", self.unfinished));
        let turn = match self.span {
            Some(Span::Turn(span)) => Some(format!("Turn {}", compact(span))),
            Some(Span::Worked(_)) | None => None,
        };
        let parts: Vec<String> = unfinished.into_iter().chain(turn).collect();
        (!parts.is_empty()).then(|| parts.join(" · "))
    }

    fn count(&mut self, call: &ToolCall, unfinished: bool) {
        *match call.kind {
            ToolKind::Read => &mut self.reads,
            ToolKind::Search => &mut self.searches,
            ToolKind::Execute => &mut self.commands,
            ToolKind::Edit
            | ToolKind::Delete
            | ToolKind::Move
            | ToolKind::Think
            | ToolKind::Fetch
            | ToolKind::Other => &mut self.others,
        } += 1;
        match call.outcome {
            // The user said no, whatever the agent then reports for it.
            Some(ToolOutcome::Failed) if !call.refused => {
                self.failed += 1;
                self.failed_commands += usize::from(call.kind == ToolKind::Execute);
            }
            None if unfinished => self.unfinished += 1,
            _ => {}
        }
    }
}

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// A finished turn's time for a line of prose (R-3WY57): `48s`, `1m 03s`, and without seconds from an hour up.
pub(super) fn compact(span: Duration) -> String {
    let seconds = span.as_secs();
    match (seconds / 3600, seconds / 60 % 60, seconds % 60) {
        (0, 0, seconds) => format!("{seconds}s"),
        (0, minutes, seconds) => format!("{minutes}m {seconds:02}s"),
        (hours, minutes, _) => format!("{hours}h {minutes:02}m"),
    }
}

/// Whether `item` is work, which only thoughts and tool calls are. A call left out because its form says it all
/// ([`ToolCall::absorbed`]) is none: counted, it would leave a heading with nothing under it.
pub(super) fn is_work(item: &Item) -> bool {
    match item {
        Item::Thought { .. } => true,
        Item::Tool(call) => !call.absorbed(),
        _ => false,
    }
}

/// The turn the scan is inside.
struct OpenTurn {
    /// Its number, or `None` for what the oldest retained items belong to if their turn's start was cut.
    turn: Option<u64>,
    /// Its first group, once it has one.
    first: usize,
}

/// A call that counts, with the group it counts in and its latest report.
struct Counted<'a> {
    group: usize,
    latest: &'a ToolCall,
}

impl Transcript {
    /// Read the work groups off the items, with the user's choices for them. One pass over the items and one over the
    /// calls, so the cost of a layout stays in proportion to what is retained.
    pub(super) fn work(&self) -> Work {
        let items = &self.items;
        let mut work = Work::default();
        let mut calls: Vec<Counted> = Vec::new();
        // The newest counted call under each ID of the run at hand. A Restart's new run can use the IDs again.
        let mut by_id = HashMap::<&str, usize>::new();
        // The groups up to here belong to turns that ended normally.
        let mut ended = Vec::<Range<usize>>::new();
        let mut last_loss = None;
        let mut turn = self.earlier_omitted.then_some(OpenTurn {
            turn: None,
            first: 0,
        });
        // Startup notices are kept ahead of a cut, so the work right after them can have lost its start as well.
        let mut leading = self.earlier_omitted;
        let mut at = 0;
        while at < items.len() {
            if is_work(&items[at]) {
                let (run, open) = self
                    .work_folds
                    .stretch(at, items.len(), |index| is_work_at(items, index));
                at = run.end;
                let mut summary = Summary {
                    partial: std::mem::take(&mut leading),
                    ..Summary::default()
                };
                for item in &items[run.clone()] {
                    let Item::Tool(call) = item else { continue };
                    summary.tools = true;
                    match by_id.get(call.id.as_str()) {
                        Some(&first) if call.repeated => calls[first].latest = call,
                        _ => {
                            by_id.insert(&call.id, calls.len());
                            calls.push(Counted {
                                group: work.groups.len(),
                                latest: call,
                            });
                        }
                    }
                }
                work.groups.push(WorkGroup {
                    items: run,
                    open,
                    summary,
                });
                continue;
            }
            leading &= is_checkout_prep(&items[at]);
            match &items[at] {
                Item::TurnStarted { turn: number } => {
                    turn = Some(OpenTurn {
                        turn: Some(*number),
                        first: work.groups.len(),
                    });
                }
                Item::TurnFinished {
                    turn: number,
                    stop_reason,
                    elapsed,
                    uncertain,
                } => {
                    if *uncertain {
                        last_loss = Some(at);
                    }
                    // Another turn's end says nothing about this one, which may still be running.
                    if let Some(open) =
                        turn.take_if(|open| open.turn.is_none_or(|open| open == *number))
                        && *stop_reason == StopReason::EndTurn
                    {
                        // The cut that took the start can have taken word of lost output with it. Only a time measured
                        // over the whole turn then proves that nothing was lost.
                        if open.turn.is_none() && elapsed.is_none() {
                            last_loss = Some(at);
                        }
                        let segments = open.first..work.groups.len();
                        let whole = segments.len() == 1 && open.turn.is_some();
                        if segments.is_empty() {
                            if self.ends_empty(at) {
                                work.empty_ends.push(at);
                            }
                        } else {
                            work.groups[segments.end - 1].summary.span =
                                elapsed.map(if whole { Span::Worked } else { Span::Turn });
                        }
                        ended.push(segments);
                    }
                }
                Item::Gap { .. }
                | Item::Notice {
                    kind: NoticeKind::OutputLost,
                    ..
                } => last_loss = Some(at),
                Item::Notice {
                    kind: NoticeKind::Info,
                    text,
                } if text == RESTART_SEPARATOR => {
                    by_id.clear();
                    turn = None;
                }
                Item::Prompt { .. }
                | Item::Reply { .. }
                | Item::Permission { .. }
                | Item::Question { .. }
                | Item::Notice { .. }
                | Item::Exited { .. }
                | Item::Thought { .. }
                | Item::Tool(_) => {}
            }
            at += 1;
        }
        // A call without an outcome is only known to be unfinished while nothing that came later could have hidden its
        // end: lost output, a running turn whose continuity is gone, or an agent that is.
        let lost = self.closed() || self.turn.is_some_and(|turn| turn.uncertain);
        let mut missing = vec![false; work.groups.len()];
        for group in ended.into_iter().flatten() {
            missing[group] =
                !lost && last_loss.is_none_or(|loss| loss < work.groups[group].items.start);
        }
        for call in calls {
            work.groups[call.group]
                .summary
                .count(call.latest, missing[call.group]);
        }
        // Reasoning can resume in an earlier group. A thought at the end of loaded
        // history, with no turn running, is never evidence of current work.
        if let Some(slot) = self.thinking
            && self.turn.is_some()
            && !self.closed()
            && let Some(group) = work
                .groups
                .iter_mut()
                .rev()
                .find(|group| group.items.contains(&slot))
        {
            group.summary.thinking = !group.summary.tools;
        }
        work
    }

    /// Whether the item at `index` ends a turn normally that has neither work nor a reply to show, so that a row of its
    /// own has to say that the turn is over.
    ///
    /// A turn that may have done something before a cut or in lost output isn't one. The line about what is missing
    /// speaks for it. Nor is one that a prompt comes right after. In a conversation saved before overtaken turns
    /// had an ending of their own, such a turn may be one the prompt overtook (R-P2FZ3).
    ///
    /// The new-lines count asks this for every end and prompt that arrives, so it reads only back to the turn's start or
    /// to the first thing the turn has to show, and not the whole conversation.
    pub(super) fn ends_empty(&self, index: usize) -> bool {
        let Item::TurnFinished {
            turn,
            stop_reason: StopReason::EndTurn,
            uncertain: false,
            ..
        } = &self.items[index]
        else {
            return false;
        };
        if matches!(self.after(index), Some(Item::Prompt { .. })) {
            return false;
        }
        for item in self.items[..index].iter().rev() {
            match item {
                Item::TurnStarted { turn: started } => return started == turn,
                Item::Reply { .. } => return false,
                // The turn is over already, and this is a second end for it.
                Item::TurnFinished { turn: finished, .. } if finished == turn => return false,
                Item::Notice {
                    kind: NoticeKind::Info,
                    text,
                } if text == RESTART_SEPARATOR => return false,
                item if is_work(item) => return false,
                _ => {}
            }
        }
        // The start was cut.
        false
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use farhelm_proto::direct_agent::{
        ActiveTurn, DirectAgentOutput as Event, DirectAgentPhase, PermissionOutcome, ToolBody,
    };

    use super::super::DrawerHead;
    use super::super::{FoldKey, MAX_ITEM_BYTES, Row, RowText, SinceDraw, SlotFolds};
    use super::*;
    use crate::direct_agent::tests::work::{END, Trace};
    use crate::direct_agent::tests::{snapshot, three_way_ask};

    // ---- A conversation in few words --------------------------------------------------------------------------------

    fn think(text: &str) -> Event {
        Event::ThoughtDelta {
            item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: text.into(),
        }
    }

    fn start(id: &str, kind: ToolKind) -> Event {
        Event::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            id: id.into(),
            kind,
            title: id.into(),
            locations: vec![],
            body: vec![],
            started_at_ms: None,
        }
    }

    fn finish(id: &str, outcome: ToolOutcome) -> Event {
        Event::ToolCallFinished {
            exit_code: None,
            diff_totals: None,
            omitted_parts: 0,
            id: id.into(),
            outcome,
            body: None,
            finished_at_ms: None,
        }
    }

    /// A call that starts and completes with nothing in between.
    fn done(id: &str, kind: ToolKind) -> [Event; 2] {
        [start(id, kind), finish(id, ToolOutcome::Completed)]
    }

    fn failed(id: &str, kind: ToolKind) -> [Event; 2] {
        [start(id, kind), finish(id, ToolOutcome::Failed)]
    }

    fn reply() -> Event {
        Event::AssistantTextDelta {
            item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text: "Done.".into(),
            observed_at_ms: None,
        }
    }

    fn prompt(text: &str) -> Event {
        Event::UserPrompt {
            synthetic: false,
            text: text.into(),
            attachments: vec![],
            recordings: vec![],
            prompt_id: None,
        }
    }

    fn notice(kind: NoticeKind, text: &str) -> Event {
        Event::Notice {
            kind,
            text: text.into(),
        }
    }

    fn restart() -> Event {
        notice(NoticeKind::Info, RESTART_SEPARATOR)
    }

    /// Turn `turn` starts at second `turn * 100`, so two turns never share a time.
    fn begin(turn: u64) -> Event {
        Event::TurnStarted {
            turn,
            started_at_ms: turn * 100_000,
        }
    }

    /// Turn `turn` ends normally 48 seconds after its start.
    fn end(turn: u64) -> Event {
        stopped(turn, StopReason::EndTurn, Some(turn * 100_000 + 48_000))
    }

    fn stopped(turn: u64, stop_reason: StopReason, finished_at_ms: Option<u64>) -> Event {
        Event::TurnFinished {
            turn,
            stop_reason,
            finished_at_ms,
        }
    }

    /// The user's rejection of the call `id`, asked for and answered in one go.
    fn reject(id: &str) -> [Event; 2] {
        [
            Event::PermissionRequested(three_way_ask("ask", Some(id))),
            Event::PermissionResolved {
                request_id: "ask".into(),
                outcome: PermissionOutcome::Selected {
                    option_id: "o-no".into(),
                },
                resolved_at_ms: None,
            },
        ]
    }

    /// What the supervisor sends when it loses output without leaving a gap: a word to the viewers attached now, and a
    /// notice for the history.
    fn lose(turn: u64) -> [Event; 2] {
        [
            Event::TurnUncertain { turn },
            notice(NoticeKind::OutputLost, "lost"),
        ]
    }

    /// The events so far as a snapshot that kept them from `from` on, less what only the viewers attached at the time
    /// get. `turn` is the running turn it names.
    fn replay(events: &[Event], from: usize, turn: Option<ActiveTurn>) -> Event {
        let kept = events[from..]
            .iter()
            .filter(|event| !matches!(event, Event::TurnUncertain { .. }))
            .cloned()
            .collect();
        let Event::Snapshot(mut state) = snapshot(kept, turn, vec![]) else {
            unreachable!()
        };
        state.earlier_omitted = from > 0;
        Event::Snapshot(state)
    }

    // ---- A viewer ---------------------------------------------------------------------------------------------------

    #[derive(Default)]
    struct Viewer {
        t: Transcript,
    }

    impl Viewer {
        fn live(events: impl IntoIterator<Item = Event>) -> Self {
            let mut viewer = Self::default();
            for event in events {
                viewer.apply(event);
            }
            viewer
        }

        /// What another viewer attached to the same stream would show with the same choices.
        fn reattached(&self, snapshot: Event) -> Self {
            let mut viewer = Self::default();
            viewer.t.items = self.t.items.clone();
            viewer.t.occurrences = self.t.occurrences.clone();
            viewer.t.next_occurrence = self.t.next_occurrence;
            viewer.t.earlier_omitted = self.t.earlier_omitted;
            viewer.t.phase = self.t.phase;

            viewer.t.groups = SlotFolds(self.t.groups.0.clone());
            viewer.t.work_folds = SlotFolds(self.t.work_folds.0.clone());
            viewer.t.inspected = SlotFolds(self.t.inspected.0.clone());
            viewer.t.folds = self.t.folds.clone();
            viewer.t.tool_folds = self.t.tool_folds.clone();
            viewer.apply(snapshot);
            viewer
        }

        fn apply(&mut self, event: Event) {
            self.t.apply(event);
        }

        /// The open group the user is reading. All of it is marked, and nothing outside it. A mark on only some of its
        /// members would go with them while the group is still there.
        fn being_read(&self) -> Option<Range<usize>> {
            let pieces = self.t.pieces(0..self.t.items.len());
            let mut read = pieces.filter(|(piece, _)| self.t.inspected.touches(piece));
            let (group, open) = read.next()?;
            assert_eq!(open, Some(true), "only open work is read");
            assert!(group.clone().all(|at| self.t.inspected.0.contains_key(&at)));
            assert!(read.next().is_none(), "one group at a time");
            Some(group)
        }

        fn work(&self) -> Work {
            self.t.work()
        }

        /// Open or close the group holding item `at` with a click on its heading.
        fn choose(&mut self, at: usize, open: bool) {
            let group = self
                .work()
                .groups
                .into_iter()
                .find(|group| group.items.contains(&at));
            let first = self.t.occurrences[group.expect("a work item").items.start];
            self.t.toggle(&FoldKey::WorkGroup(first), !open);
        }

        /// The rows as the user reads them, details indented under what they belong to.
        fn rows(&self) -> Vec<String> {
            self.t.rows().iter().map(read_row).collect()
        }

        /// The new-lines count's idea of how many rows have arrived so far.
        fn appended(&self) -> isize {
            (self.t.rows().len() + self.t.trimmed_rows()).cast_signed()
                - isize::from(self.t.earlier_omitted())
                - self.t.fold_rows()
        }

        /// Every heading in full, each open group's behind a `+`.
        fn headings(&self) -> Vec<String> {
            self.work()
                .groups
                .iter()
                .map(|group| {
                    let open = if group.open == Some(true) { "+" } else { "" };
                    format!("{open}{}", group.summary.text())
                })
                .collect()
        }
    }

    fn headings(events: impl IntoIterator<Item = Event>) -> Vec<String> {
        Viewer::live(events).headings()
    }

    /// One row as it reads: its mark, the app's words and the text, a drawer's body set in as it is drawn.
    fn read_row(row: &Row) -> String {
        let text = match &row.text {
            RowText::App(text) | RowText::Host(text) | RowText::Path(text) => text.clone(),
            RowText::Work(summary) => summary.text(),
            RowText::Recording { path, .. } => path.clone(),
            RowText::Markdown(spans) => spans.iter().map(|span| span.text.as_str()).collect(),
            RowText::Cells { .. } => unreachable!("no tables here"),
        };
        let indent = if row.indented { "| " } else { "" };
        format!("{} {indent}{}{text}", row.mark.glyph(), row.prefix)
    }

    // ---- Headings ---------------------------------------------------------------------------------------------------

    /// Why: the design's own example is what the user approved, so its headings are the ones to get right.
    ///
    /// Spec: the example's one group counts its calls while the agent works, adds the failure once it happens and
    /// keeps it when the retry succeeds, and settles on the turn's time at the turn's end and not at the answer.
    /// Divided by a message and a decision, the two groups keep their own counts and the last one names the turn's
    /// time. A turn that failed keeps its counts, and an answer without work has no heading at all.
    #[test]
    fn the_approved_examples_get_the_headings_they_were_approved_with() {
        let at = |trace: Trace, seconds: u64| {
            let mut viewer = Viewer::default();
            viewer.apply(trace.snapshot(seconds * 1000));
            viewer.headings()
        };
        let answer = || Trace::answer(1_000_000, false);
        for (seconds, heading) in [
            (4, "Thinking"),
            (5, "1 read"),
            (11, "7 reads"),
            (16, "13 reads · 1 command"),
            (23, "13 reads · 2 commands · 1 failed"),
            (50, "15 reads · 4 commands · 2 tool calls · 1 failed"),
            (51, "Worked for 48s · 1 failed command"),
        ] {
            assert_eq!(at(answer(), seconds), [heading], "at {seconds} s");
        }
        assert_eq!(at(answer(), 3), [""; 0], "a turn alone is no work");
        assert_eq!(at(Trace::answer(1_000_000, true), 51), ["Worked for 48s"]);
        let first = "3 reads · 1 command · 1 failed";
        let split = || Trace::split(1_000_000);
        assert_eq!(at(split(), 16), [first], "the request waits outside");
        assert_eq!(at(split(), 30), [first, "1 command"]);
        assert_eq!(at(split(), 51), [first, "1 command · Turn 48s"]);
        assert_eq!(
            at(Trace::failure(1_000_000), 24),
            ["13 reads · 2 commands · 1 failed"]
        );
        let mut chat = Viewer::default();
        chat.apply(Trace::chat(1_000_000).snapshot(END));
        assert_eq!(chat.work(), Work::default());
    }

    /// Why: the heading is the only line a folded group leaves, so each part has to be right in number and wording.
    ///
    /// Spec: calls count by their kind in a fixed order, with everything that isn't a read, a search or a command in
    /// the last count. Thoughts alone never carry a count or a time of their own. The settled heading names commands
    /// only when nothing else failed.
    #[test]
    fn a_heading_counts_by_kind_and_names_what_failed() {
        use ToolKind::*;
        let kinds = [
            Other, Execute, Search, Read, Edit, Delete, Move, Think, Fetch,
        ];
        let every: Vec<Event> = kinds
            .iter()
            .enumerate()
            .flat_map(|(n, &kind)| done(&n.to_string(), kind))
            .collect();
        assert_eq!(
            headings(every),
            ["1 read · 1 search · 1 command · 6 tool calls"]
        );
        for (events, heading) in [
            (
                failed("a", Execute).to_vec(),
                "Worked for 48s · 1 failed command",
            ),
            (failed("a", Edit).to_vec(), "Worked for 48s · 1 failed call"),
            (
                [failed("a", Execute), failed("b", Execute)].concat(),
                "Worked for 48s · 2 failed commands",
            ),
            (
                [failed("a", Execute), failed("b", Read)].concat(),
                "Worked for 48s · 2 failed calls",
            ),
            (vec![think("a")], "Worked for 48s"),
        ] {
            let turn = [vec![begin(1)], events, vec![reply(), end(1)]].concat();
            assert_eq!(headings(turn), [heading]);
        }
        assert_eq!(headings([think("a"), reply()]), ["Thinking details"]);
        let cancelled = [start("a", Execute), finish("a", ToolOutcome::Cancelled)];
        assert_eq!(headings(cancelled), ["1 command"]);
    }

    /// Why: `1m 3s` beside `1m 13s` reads as a slip, and nobody needs the seconds of an hour (R-3WY57).
    ///
    /// Spec: seconds alone below a minute, padded beside minutes, and left out from an hour up.
    #[test]
    fn a_settled_time_is_short_and_padded() {
        for (seconds, words) in [
            (0, "0s"),
            (48, "48s"),
            (59, "59s"),
            (60, "1m 00s"),
            (63, "1m 03s"),
            (3_599, "59m 59s"),
            (3_600, "1h 00m"),
            (3_779, "1h 02m"),
            (90_000, "25h 00m"),
        ] {
            assert_eq!(compact(Duration::from_secs(seconds)), words);
        }
        assert_eq!(compact(Duration::from_millis(999)), "0s");
    }

    /// Why: two groups on either side of something the user should see must never close up over it.
    ///
    /// Spec: every kind of item that isn't work divides the work around it, a notice that isn't drawn included.
    #[test]
    fn everything_but_work_divides_it() {
        let read = |id| done(id, ToolKind::Read).to_vec();
        for middle in [
            vec![prompt("steer")],
            vec![reply()],
            reject("other").to_vec(),
            vec![notice(NoticeKind::CheckoutPrep, "hidden once ready")],
            vec![notice(NoticeKind::Warning, "careful")],
            vec![notice(NoticeKind::InputRefused, "no")],
            vec![notice(NoticeKind::OutputLost, "lost")],
            vec![Event::OutputGap { omitted: None }],
            vec![restart()],
            vec![begin(1)],
            vec![stopped(1, StopReason::EndTurn, None)],
            vec![Event::Exited {
                code: Some(0),
                signal: None,
            }],
        ] {
            let events = [read("a"), middle.clone(), read("b")].concat();
            assert_eq!(headings(events), ["1 read", "1 read"], "{middle:?}");
        }
        let joined = [read("a"), vec![think("t")], read("b")].concat();
        assert_eq!(headings(joined), ["2 reads"]);
    }

    // ---- Turns ------------------------------------------------------------------------------------------------------

    /// Why: a time next to the wrong work is worse than none.
    ///
    /// Spec: only the end of the turn that was started settles its groups, only a normal one, and only with a time that
    /// was measured. Work outside any turn gets none. Another turn's end leaves the running turn alone.
    #[test]
    fn a_turns_time_goes_to_its_own_work_or_nowhere() {
        let work = || done("a", ToolKind::Read).to_vec();
        let turn = |last: Event| [vec![begin(1)], work(), vec![last]].concat();
        assert_eq!(headings(turn(end(1))), ["Worked for 48s"]);
        assert_eq!(
            headings(turn(stopped(1, StopReason::EndTurn, None))),
            ["1 read"],
            "no end time"
        );
        use StopReason::*;
        for reason in [
            MaxTokens,
            MaxTurnRequests,
            Refusal,
            Cancelled,
            Blocked,
            Error,
        ] {
            let stop = stopped(1, reason, Some(148_000));
            assert_eq!(headings(turn(stop)), ["1 read"], "{reason:?}");
        }
        assert_eq!(headings(turn(end(2))), ["1 read"], "another turn's end");
        let late = [turn(end(1)), done("b", ToolKind::Read).to_vec()].concat();
        assert_eq!(headings(late.clone()), ["Worked for 48s", "1 read"]);
        let next = [late, vec![end(2)]].concat();
        assert_eq!(headings(next), ["Worked for 48s", "1 read"]);
        let another = [turn(end(2)), vec![end(1)]].concat();
        assert_eq!(headings(another), ["Worked for 48s"], "still its own turn");
        let interrupted = [
            turn(begin(2)),
            done("b", ToolKind::Search).to_vec(),
            vec![end(2)],
        ]
        .concat();
        assert_eq!(headings(interrupted), ["1 read", "Worked for 48s"]);
    }

    /// Why: a turn that ends with nothing to show for it must still say that it ended (R-P2FZ3).
    ///
    /// Spec: a normal end is empty with neither work nor a reply in its turn. A prompt, a notice or an answered request
    /// doesn't count as either. An end whose start was cut or whose turn lost output is never called empty, since
    /// what is missing may be what the turn did.
    #[test]
    fn only_a_turn_with_neither_work_nor_reply_ends_empty() {
        let empty = |events: Vec<Event>| Viewer::live(events).work().empty_ends;
        assert_eq!(empty(vec![begin(1), end(1)]), [1]);
        assert_eq!(empty(vec![begin(1), prompt("more"), end(1)]), [2]);
        let unmeasured = stopped(1, StopReason::EndTurn, None);
        assert_eq!(empty(vec![begin(1), unmeasured]), [1]);
        assert_eq!(empty(vec![begin(1), reply(), end(1)]), [0; 0]);
        assert_eq!(empty(vec![begin(1), think("t"), end(1)]), [0; 0]);
        let cancelled = stopped(1, StopReason::Cancelled, None);
        assert_eq!(empty(vec![begin(1), cancelled]), [0; 0]);
        let undated = || stopped(1, StopReason::EndTurn, None);
        let gap = vec![begin(1), Event::OutputGap { omitted: None }, undated()];
        assert_eq!(empty(gap), [0; 0]);
        assert_eq!(
            empty([vec![begin(1)], lose(1).to_vec(), vec![undated()]].concat()),
            [0; 0]
        );
        let events = [begin(1), reply(), end(1)];
        let mut cut = Viewer::default();
        cut.apply(replay(&events, 2, None));
        assert_eq!(cut.work().empty_ends, [0; 0]);
    }

    /// Only the prompt adds a line when it overtakes a turn. Even before the prompt arrives, an empty
    /// turn has no footer and a thought has stopped being current, without claiming a completion time.
    #[test]
    fn supersession_adds_no_row_or_duration() {
        for thinking in [false, true] {
            let mut viewer = Viewer::live([begin(1)]);
            if thinking {
                viewer.apply(think("plan"));
                assert_eq!(viewer.headings(), ["Thinking"]);
            }
            let before = viewer.appended();
            // If a peer supplies a plausible finish time anyway, never keep it for a later layout.
            viewer.apply(stopped(1, StopReason::Superseded, Some(148_000)));
            assert!(matches!(
                viewer.t.items.last(),
                Some(Item::TurnFinished { elapsed: None, .. })
            ));
            assert_eq!(viewer.appended(), before);
            assert_eq!(viewer.rows().len(), usize::from(thinking));
            viewer.apply(prompt("second"));
            viewer.apply(begin(2));
            assert_eq!(viewer.appended(), before + 1);
            if thinking {
                assert_eq!(viewer.rows(), ["▸ Thinking details", "› second"]);
            } else {
                assert_eq!(viewer.rows(), ["› second"]);
            }
        }

        // Older checkpoints cannot distinguish this from an ordinary finish followed by a prompt.
        let saved = [begin(1), think("plan"), end(1), prompt("second")];
        let old = Viewer::live([replay(&saved, 0, None)]);
        assert_eq!(old.headings(), ["Worked for 48s"]);
    }

    /// Why: a hook that blocks a prompt leaves a turn with nothing in it. `Turn complete` under it would read as if the
    /// agent had dealt with the prompt.
    ///
    /// Spec: the warning right under the prompt is the only row, live and after a reattach. A blocked prompt after it
    /// keeps its own.
    #[test]
    fn a_blocked_prompt_leaves_only_its_warning() {
        let turn = |turn: u64, text: &str, why: &str| {
            vec![
                prompt(text),
                begin(turn),
                notice(
                    NoticeKind::Warning,
                    &format!("Blocked by a Claude hook: {why}"),
                ),
                stopped(turn, StopReason::Blocked, Some(turn * 100_000 + 1000)),
            ]
        };
        let events = [turn(1, "first", "one."), turn(2, "second", "two.")].concat();
        let rows = [
            "› first",
            "· Blocked by a Claude hook: one.",
            "› second",
            "· Blocked by a Claude hook: two.",
        ];
        let live = Viewer::live(events.clone());
        assert_eq!(live.rows(), rows);
        assert_eq!(live.work().empty_ends, [0; 0]);
        let mut attached = Viewer::default();
        attached.apply(replay(&events, 0, None));
        assert_eq!(attached.rows(), rows);
    }

    /// A prompt can overtake work without stopping its commands. Only the calls' own outcomes settle
    /// their drawers. Replay must preserve their places and clocks. The ACP driver normally accounts
    /// for every remaining call before the new turn ends. A viewer must also handle a stream where
    /// that end arrives first, without inferring a tool outcome from it.
    #[test]
    fn superseded_work_keeps_its_live_tools_across_reattach() {
        use super::super::{Mark, Operation, Timing};
        let mut command = start("server", ToolKind::Execute);
        if let Event::ToolCallStarted { started_at_ms, .. } = &mut command {
            *started_at_ms = Some(102_000);
        }
        let events = [
            begin(1),
            command,
            start("check", ToolKind::Read),
            stopped(1, StopReason::Superseded, None),
            prompt("second"),
            begin(2),
            reply(),
            end(2),
        ];
        let mut live = Viewer::live(events[..6].iter().cloned());
        assert_eq!(live.rows(), ["▸ 1 read · 1 command", "› second"]);
        assert!(
            matches!(live.t.operation(), Operation::Tool { call, more: 1 } if call.id == "check")
        );
        live.choose(1, true);
        live.apply(reply());
        let running = ActiveTurn {
            turn: 2,
            started_at_ms: 200_000,
            uncertain: false,
        };
        let during = live.reattached(replay(&events[..7], 0, Some(running)));
        live.apply(end(2));
        let replayed = live.reattached(replay(&events, 0, None));
        for mut viewer in [during, live, replayed] {
            assert_eq!(viewer.headings(), ["+1 read · 1 command"]);
            let rows = viewer.t.rows();
            assert_eq!(rows.len(), 5);
            assert_eq!(rows[1].timing, Some(Timing::ToolStarted(102_000)));
            assert!(matches!(rows[1].mark, Mark::Running { .. }));
            assert!(matches!(rows[2].mark, Mark::Running { .. }));
            assert!(rows[1].source.is_some() && rows[2].source.is_some());
            viewer.apply(Event::ToolCallFinished {
                exit_code: None,
                id: "server".into(),
                outcome: ToolOutcome::Completed,
                body: None,
                diff_totals: None,
                omitted_parts: 0,
                finished_at_ms: Some(252_000),
            });
            viewer.apply(finish("check", ToolOutcome::Failed));
            let after = viewer.t.rows();
            assert_eq!(after[1].source, rows[1].source);
            assert_eq!(after[2].source, rows[2].source);
            assert_eq!(
                after[1].timing,
                Some(Timing::Tool(Duration::from_secs(150)))
            );
            assert_eq!(
                viewer.rows(),
                [
                    "▾ 1 read · 1 command · 1 failed",
                    "▸ run server",
                    "▾× read check",
                    "  | No details to show",
                    "› second",
                    "● Done."
                ]
            );
        }
    }

    /// Why: an agent that takes prompts during a turn gets the second one while it works on the first. Older hosts ended
    /// the first turn as finished, and a `Turn complete` there said that nothing had come of a prompt the agent was still
    /// working on (R-P2FZ3).
    ///
    /// Spec: an empty turn's end has no row once a prompt comes right after it, live and replayed, however long the row
    /// was there. A refusal of this viewer's input between the two makes no difference. Anything else does, and an empty
    /// turn that nothing follows keeps its row. In the reader's count of new lines the row neither comes nor goes: only
    /// the prompt and the refusal are new, also for a viewer that got the end with a snapshot.
    #[test]
    fn a_prompt_takes_the_row_of_an_empty_turn_right_before_it() {
        let refusal = || notice(NoticeKind::InputRefused, "no");
        let opening = [prompt("first"), begin(1), end(1)];
        for (between, stays) in [
            (vec![], false),
            (vec![refusal()], false),
            (vec![refusal(), refusal()], false),
            (vec![notice(NoticeKind::Info, "n")], true),
        ] {
            let mut viewer = Viewer::live(opening[..2].to_vec());
            assert_eq!(viewer.appended(), 1, "the prompt");
            viewer.apply(end(1));
            assert_eq!(viewer.work().empty_ends, [2]);
            assert_eq!(viewer.appended(), 1, "an end isn't new output");
            for (rows, event) in between.iter().enumerate() {
                viewer.apply(event.clone());
                assert_eq!(viewer.work().empty_ends, [2], "{between:?}");
                assert_eq!(viewer.appended(), 2 + rows.cast_signed(), "{between:?}");
            }
            viewer.apply(prompt("second"));
            let ends: &[usize] = if stays { &[2] } else { &[] };
            assert_eq!(viewer.work().empty_ends, ends, "{between:?}");
            assert_eq!(viewer.appended(), 2 + between.len().cast_signed());
            viewer.apply(begin(2));
            assert_eq!(viewer.work().empty_ends, ends, "{between:?}");

            // A snapshot holds no refusals.
            let mut kept = [opening.to_vec(), between, vec![prompt("second"), begin(2)]].concat();
            kept.retain(|event| *event != refusal());
            let replayed = viewer.reattached(replay(&kept, 0, None));
            assert_eq!(replayed.work().empty_ends, ends);
        }

        let mut attached = Viewer::live([replay(&opening, 0, None)]);
        assert_eq!(attached.work().empty_ends, [2], "the premise");
        let before = attached.appended();
        attached.apply(prompt("second"));
        assert_eq!(attached.work().empty_ends, [0; 0]);
        assert_eq!(attached.appended(), before + 1);
    }

    /// Why: the oldest history goes first, so a long turn loses its start while its end is still to come.
    ///
    /// Spec: work at the cut is marked partial and never claims to be all its turn did. A snapshot that names the
    /// running turn still lets its end be measured, so the turn's last group carries the time. One cut after the turn
    /// ended has no time to give. The cut work is never taken for the next turn's.
    #[test]
    fn a_cut_turn_keeps_its_counts_and_only_a_time_it_can_prove() {
        let events = [
            vec![begin(1)],
            done("a", ToolKind::Read).to_vec(),
            done("b", ToolKind::Read).to_vec(),
            vec![reply()],
            done("c", ToolKind::Execute).to_vec(),
            vec![end(1)],
        ]
        .concat();
        let running = ActiveTurn {
            turn: 1,
            started_at_ms: 100_000,
            uncertain: false,
        };
        let last = events.len() - 1;
        let mut during = Viewer::default();
        during.apply(replay(&events[..last], 3, Some(running)));
        assert_eq!(during.headings(), ["1 read · partial", "1 command"]);
        during.apply(events[last].clone());
        assert_eq!(
            during.headings(),
            ["1 read · partial", "1 command · Turn 48s"]
        );
        let mut one = Viewer::default();
        one.apply(replay(&events[..last], 6, Some(running)));
        one.apply(events[last].clone());
        assert_eq!(one.headings(), ["1 command · partial · Turn 48s"]);
        let mut after = Viewer::default();
        after.apply(replay(&events, 3, None));
        assert_eq!(after.headings(), ["1 read · partial", "1 command"]);
        let next = [events, vec![prompt("next"), begin(2)]].concat();
        let running = ActiveTurn {
            turn: 2,
            started_at_ms: 200_000,
            uncertain: false,
        };
        let mut next_turn = Viewer::default();
        next_turn.apply(replay(&next, 3, Some(running)));
        next_turn.apply(end(2));
        assert_eq!(next_turn.headings(), ["1 read · partial", "1 command"]);
    }

    /// Why: a local trim drops the oldest items too, but keeps the turn itself, so a long turn's time survives it.
    ///
    /// Spec: after a trim takes the turn's start and the first of its work, the group left counts what is left, is
    /// partial, keeps the user's choice and carries the turn's time as the turn's.
    #[test]
    fn a_trim_leaves_a_partial_group_with_its_turns_time() {
        let mut viewer = Viewer::live(
            [
                vec![begin(1), think(&"x".repeat(MAX_ITEM_BYTES))],
                done("a", ToolKind::Read).to_vec(),
            ]
            .concat(),
        );
        viewer.choose(viewer.t.items.len() - 1, true);
        assert_eq!(viewer.headings(), ["+1 read · partial"], "the thought went");
        for event in done("b", ToolKind::Read) {
            viewer.apply(event);
        }
        assert_eq!(viewer.headings(), ["+2 reads · partial"]);
        viewer.apply(end(1));
        assert_eq!(viewer.headings(), ["+2 reads · partial · Turn 48s"]);
        // Notices kept ahead of the cut don't make the work after them whole.
        let mut starting = Viewer::default();
        let Event::Snapshot(mut state) = snapshot(vec![], None, vec![]) else {
            unreachable!()
        };
        state.phase = DirectAgentPhase::Starting;
        starting.apply(Event::Snapshot(state));
        starting.apply(notice(NoticeKind::CheckoutPrep, "cloning"));
        starting.apply(prompt(&"x".repeat(MAX_ITEM_BYTES)));
        starting.apply(start("a", ToolKind::Read));
        assert_eq!(
            starting.t.items.len(),
            2,
            "the premise: only the prompt went"
        );
        assert_eq!(starting.headings(), ["1 read · partial"]);
    }

    /// Why: an older host could record a normal end with a call still running when a new prompt took over.
    /// The settled heading would hide that the call never reported back.
    ///
    /// Spec: a call without an outcome adds to the unfinished count once its turn ended normally, until it finishes. It
    /// adds nothing while its turn runs, after an abnormal end, when output was lost since, when a running turn's
    /// continuity is lost, live or as a snapshot tells it, or once the agent is gone. A turn that lost output before
    /// the call started says nothing of it either, also to a viewer that attaches after the end. If a cut took the
    /// turn's start, only the turn's measured time shows that nothing was lost.
    #[test]
    fn a_call_is_unfinished_only_while_nothing_can_have_hidden_its_end() {
        let running = vec![begin(1), start("a", ToolKind::Execute)];
        assert_eq!(headings(running.clone()), ["1 command"]);
        let over = [running.clone(), vec![end(1)]].concat();
        let shown = ["Worked for 48s · 1 unfinished"];
        assert_eq!(headings(over.clone()), shown);
        let after = |more: Vec<Event>| headings([over.clone(), more].concat());
        assert_eq!(after(vec![prompt("next"), begin(2)]), shown);
        assert_eq!(
            after(vec![begin(2), finish("a", ToolOutcome::Failed)]),
            ["Worked for 48s · 1 failed command"]
        );
        let settled = ["Worked for 48s"];
        assert_eq!(
            after(vec![begin(2), Event::TurnUncertain { turn: 2 }]),
            settled
        );
        assert_eq!(
            after(vec![
                begin(2),
                Event::TurnUncertain { turn: 2 },
                stopped(2, StopReason::Cancelled, None)
            ]),
            settled
        );
        assert_eq!(after(vec![notice(NoticeKind::OutputLost, "lost")]), settled);
        assert_eq!(after(vec![Event::OutputGap { omitted: None }]), settled);
        assert_eq!(after(vec![restart()]), settled);
        let gone = Event::Exited {
            code: None,
            signal: None,
        };
        assert_eq!(after(vec![gone]), settled);
        let failed = Event::PhaseChanged {
            phase: DirectAgentPhase::SessionLost,
        };
        assert_eq!(after(vec![failed]), settled);
        let stop = stopped(1, StopReason::Cancelled, Some(148_000));
        assert_eq!(headings([running, vec![stop]].concat()), ["1 command"]);
        // An older checkpoint can show a normal end for a turn overtaken after the loss.
        let lossy = [
            vec![begin(1)],
            lose(1).to_vec(),
            vec![start("a", ToolKind::Execute)],
            vec![stopped(1, StopReason::EndTurn, None), prompt("steer")],
        ]
        .concat();
        assert_eq!(headings(lossy.clone()), ["1 command"]);
        for (from, heading) in [(0, "1 command"), (3, "1 command · partial")] {
            let mut late = Viewer::default();
            late.apply(replay(&lossy, from, None));
            assert_eq!(late.headings(), [heading], "cut at {from}");
        }
        let mut cut = Viewer::default();
        let named = ActiveTurn {
            turn: 1,
            started_at_ms: 100_000,
            uncertain: false,
        };
        cut.apply(replay(&over[..2], 1, Some(named)));
        cut.apply(end(1));
        assert_eq!(
            cut.headings(),
            ["1 command · partial · 1 unfinished · Turn 48s"]
        );
        // The snapshot's word for the running turn is all that is left of a loss whose notice was cut.
        let next = [over, vec![begin(2)]].concat();
        for (uncertain, heading) in [(false, shown), (true, settled)] {
            let turn = ActiveTurn {
                turn: 2,
                started_at_ms: 200_000,
                uncertain,
            };
            let mut viewer = Viewer::default();
            viewer.apply(replay(&next, 0, Some(turn)));
            assert_eq!(viewer.headings(), heading);
            viewer.apply(end(2));
            assert_eq!(viewer.headings(), heading, "and once that turn is over");
        }
    }

    /// Why: after lost output nobody can say how long the turn took, or that the agent still thinks.
    ///
    /// Spec: a loss in the turn, with or without a notice, leaves its counts and no time, live and for a viewer that
    /// attaches before the turn's end. `Thinking` is only ever said of the newest group, and only while a turn runs:
    /// a thought that comes after the end, or ends a loaded history, is no sign that the agent is still at it.
    ///
    /// An ordinary notice below the thought, or a refusal of this viewer's input, says nothing about the agent and
    /// leaves `Thinking`. A notice that output was lost and a Restart end it.
    #[test]
    fn lost_output_takes_the_turns_time_and_the_thinking_with_it() {
        let begun = vec![begin(1), think("hm")];
        assert_eq!(headings(begun.clone()), ["Thinking"]);
        let lost = [begun.clone(), vec![Event::TurnUncertain { turn: 1 }]].concat();
        assert_eq!(headings(lost.clone()), ["Thinking details"]);
        assert_eq!(
            headings([lost, vec![end(1)]].concat()),
            ["Thinking details"]
        );
        let turn = ActiveTurn {
            turn: 1,
            started_at_ms: 100_000,
            uncertain: true,
        };
        let mut viewer = Viewer::default();
        viewer.apply(replay(&begun, 0, Some(turn)));
        viewer.apply(end(1));
        assert_eq!(viewer.headings(), ["Thinking details"]);
        let later = [begun, vec![reply(), think("again")]].concat();
        assert_eq!(headings(later), ["Thinking details", "Thinking"]);
        let after = [begin(1), reply(), end(1), think("late")];
        assert_eq!(headings(after), ["Thinking details"]);
        for (below, heading) in [
            (notice(NoticeKind::Info, "n"), "Thinking"),
            (notice(NoticeKind::Warning, "careful"), "Thinking"),
            (notice(NoticeKind::InputRefused, "no"), "Thinking"),
            (notice(NoticeKind::OutputLost, "lost"), "Thinking details"),
            (restart(), "Thinking details"),
        ] {
            let events = [begin(1), think("hm"), below.clone()];
            assert_eq!(headings(events), [heading], "{below:?}");
        }
        let mut loaded = Viewer::default();
        loaded.apply(replay(&[prompt("before"), think("hm")], 0, None));
        assert_eq!(loaded.headings(), ["Thinking details"]);
        // A heading with counts says nothing of thinking, so it must not change with it.
        let call = [vec![begin(1)], done("a", ToolKind::Read).to_vec()].concat();
        let thinking = [call.clone(), vec![think("t")]].concat();
        assert_eq!(
            Viewer::live(call).work().groups[0].summary,
            Viewer::live(thinking).work().groups[0].summary
        );
    }

    // ---- Calls ------------------------------------------------------------------------------------------------------

    /// Why: Antigravity's calls may be announced again while they run, and a heading that grew each time would
    /// overstate the work.
    ///
    /// Spec: a running call counts once, where it first shows, with the outcome of its newest report. A group with
    /// nothing but repeats says there are details. A start under the ID of a finished call is a new call, and so is one
    /// after a Restart. A finish for a call that isn't there adds nothing.
    #[test]
    fn a_call_counts_once_where_it_first_shows() {
        let run = || start("a", ToolKind::Execute);
        let fails = || finish("a", ToolOutcome::Failed);
        assert_eq!(
            headings([run(), run(), fails(), fails()]),
            ["1 command · 1 failed"]
        );
        assert_eq!(
            headings([run(), prompt("steer"), run(), fails()]),
            ["1 command · 1 failed", "Tool details"]
        );
        assert_eq!(
            headings([run(), fails(), run()]),
            ["2 commands · 1 failed"],
            "an ID an older supervisor used twice"
        );
        assert_eq!(
            headings([run(), restart(), run()]),
            ["1 command", "1 command"]
        );
        assert_eq!(headings([begin(1), fails()]), [""; 0]);
        // The first report was cut, so the call counts where it shows now.
        let events = [run(), prompt("steer"), run(), fails()];
        let mut cut = Viewer::default();
        cut.apply(replay(&events, 2, None));
        assert_eq!(cut.headings(), ["1 command · partial · 1 failed"]);
    }

    /// Why: a user who said no doesn't need an alarm about the call that then didn't run.
    ///
    /// Spec: a rejected call that is reported as failed isn't a failure, whether the user rejected it before its start,
    /// while it ran or after it failed. The rejection holds within its own run. Once a cut took the user's answer, the
    /// reported outcome counts.
    #[test]
    fn a_rejected_call_is_no_failure() {
        let fails = || failed("a", ToolKind::Edit).to_vec();
        let no = || reject("a").to_vec();
        assert_eq!(headings([no(), fails()].concat()), ["1 tool call"]);
        assert_eq!(headings([fails(), no()].concat()), ["1 tool call"]);
        let during = [
            vec![start("a", ToolKind::Edit)],
            no(),
            vec![finish("a", ToolOutcome::Failed)],
        ];
        assert_eq!(headings(during.concat()), ["1 tool call"]);
        let again = [no(), fails(), vec![restart()], fails()].concat();
        let shown = ["1 tool call", "1 tool call · 1 failed"];
        assert_eq!(headings(again.clone()), shown);
        let mut cut = Viewer::default();
        cut.apply(replay(&again, 2, None));
        assert_eq!(
            cut.headings(),
            ["1 tool call · partial · 1 failed", shown[1]]
        );
    }

    /// Why: a call can fail after the next prompt went out, when its group is far up and nothing else in it changes.
    ///
    /// Spec: the late outcome changes the heading of the group the call is in, and only that one. The turn it belongs
    /// to stays over.
    #[test]
    fn a_late_outcome_amends_the_group_the_call_is_in() {
        let mut viewer = Viewer::live(
            [
                vec![begin(1), think("t"), start("a", ToolKind::Execute), end(1)],
                vec![prompt("next"), begin(2), start("b", ToolKind::Read)],
            ]
            .concat(),
        );
        let before = viewer.work();
        viewer.apply(finish("a", ToolOutcome::Failed));
        let after = viewer.work();
        assert_eq!(
            viewer.headings(),
            ["Worked for 48s · 1 failed command", "1 read"]
        );
        assert_ne!(before.groups[0].summary, after.groups[0].summary);
        assert_eq!(before.groups[1], after.groups[1]);
        viewer.apply(Event::ToolCallUpdated {
            diff_totals: None,
            omitted_parts: 0,
            id: "a".into(),
            title: None,
            locations: None,
            body: Some(vec![ToolBody::Text {
                text: "more".into(),
            }]),
        });
        assert_eq!(viewer.work(), after, "output alone changes no heading");
    }

    // ---- Choices ----------------------------------------------------------------------------------------------------

    /// Why: a group the user opened must stay open while it grows, and through whatever takes part of it away
    /// (R-W4Y0S). A choice about one piece of work must not open another.
    ///
    /// Spec: work added to an open group joins it, and work after a boundary doesn't. Any call or thought left after a
    /// cut brings the choice back, even when the cut removes the start of a turn.
    #[test]
    fn a_choice_follows_the_work_that_is_left() {
        let mut events = vec![begin(1), think("t"), start("a", ToolKind::Read)];
        let mut viewer = Viewer::live(events.clone());
        viewer.choose(1, true);
        let more = [
            start("b", ToolKind::Read),
            reply(),
            start("c", ToolKind::Read),
        ];
        for event in more {
            viewer.apply(event.clone());
            events.push(event);
        }
        assert_eq!(viewer.headings(), ["+2 reads", "1 read"]);
        for (from, headings) in [
            (0, ["+2 reads", "1 read"]),
            (2, ["+2 reads · partial", "1 read"]),
            (3, ["+1 read · partial", "1 read"]),
        ] {
            let cut = viewer.reattached(replay(&events, from, None));
            assert_eq!(cut.headings(), headings, "cut at {from}");
        }

        let mut thoughts = vec![begin(1), think("t"), reply()];
        let mut viewer = Viewer::live(thoughts.clone());
        viewer.choose(1, true);
        // The new run numbers its turns from one again.
        let again = Event::TurnStarted {
            turn: 1,
            started_at_ms: 900_000,
        };
        for event in [restart(), again, think("t")] {
            viewer.apply(event.clone());
            thoughts.push(event);
        }
        assert_eq!(viewer.headings(), ["+Thinking details", "Thinking"]);
        let running = ActiveTurn {
            turn: 1,
            started_at_ms: 900_000,
            uncertain: false,
        };
        let whole = viewer.reattached(replay(&thoughts, 0, Some(running)));
        assert_eq!(whole.headings(), viewer.headings());
        let orphan = viewer.reattached(replay(&thoughts, 1, Some(running)));
        assert_eq!(
            orphan.headings(),
            ["+Thinking details · partial", "Thinking"]
        );
    }

    /// A snapshot can restore the start of a turn. A thought keeps its work open through
    /// that change even when there is no call to identify the group (R-W4Y0S).
    #[test]
    fn a_choice_follows_a_thought_after_a_cut() {
        let running = ActiveTurn {
            turn: 1,
            started_at_ms: 100_000,
            uncertain: false,
        };
        let events = [
            begin(1),
            think("before the cut"),
            prompt("p"),
            think("a"),
            reply(),
            think("b"),
            start("c", ToolKind::Read),
        ];
        let mut viewer = Viewer::default();
        viewer.apply(replay(&events[..3], 2, Some(running)));
        for event in &events[3..] {
            viewer.apply(event.clone());
        }
        viewer.choose(1, true);
        viewer.choose(3, true);
        assert_eq!(viewer.headings().len(), 2);
        assert!(
            viewer.headings().iter().all(|head| head.starts_with('+')),
            "the premise: both are open"
        );
        let whole = viewer.reattached(replay(&events, 0, Some(running)));
        assert_eq!(
            whole.headings(),
            ["Thinking details", "+Thinking details", "+1 read"]
        );
    }

    /// Why: calls saved by an older supervisor can share an ID, and a cut takes the oldest of them.
    ///
    /// Spec: matched from the newest end, each group keeps its own choice after the cut.
    #[test]
    fn a_reused_id_keeps_each_groups_own_choice_across_a_cut() {
        let read = || done("a", ToolKind::Read).to_vec();
        let events = [read(), vec![reply()], read(), vec![reply()], read()].concat();
        let mut viewer = Viewer::live(events.clone());
        viewer.choose(0, false);
        viewer.choose(2, true);
        assert_eq!(viewer.headings(), ["1 read", "+1 read", "1 read"]);
        let cut = viewer.reattached(replay(&events, 3, None));
        assert_eq!(cut.headings(), ["+1 read · partial", "1 read"]);
    }

    /// Why: a snapshot leaves out what was only said to viewers at the time, so two groups can come back side by side.
    /// Joining an open one and one the user closed would undo one of the choices.
    ///
    /// Spec: neighbours with opposite choices stay two groups, each with its own heading. An undecided neighbour joins
    /// the one it touches.
    #[test]
    fn opposite_choices_keep_neighbours_apart() {
        let work = |id| done(id, ToolKind::Read).to_vec();
        let refused = || Event::PromptRefused {
            prompt_id: "p".into(),
            text: "no".into(),
        };
        let apart = [vec![begin(1)], work("a"), vec![refused()], work("b")];
        let mut viewer = Viewer::live(apart.concat());
        viewer.choose(1, true);
        let joined = [vec![begin(1)], work("a"), work("b"), vec![end(1)]].concat();
        let rejoined = || replay(&joined, 0, None);
        assert_eq!(
            viewer.reattached(rejoined()).headings(),
            ["+Worked for 48s"]
        );
        viewer.choose(3, false);
        assert_eq!(
            viewer.reattached(rejoined()).headings(),
            ["+1 read", "1 read · Turn 48s"]
        );
    }

    // ---- Any order of events ----------------------------------------------------------------------------------------

    /// A small fixed generator, so a failure's seed is enough to repeat it.
    struct Dice(u64);

    impl Dice {
        fn new(seed: u64) -> Self {
            Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        }

        fn roll(&mut self, sides: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            usize::try_from(self.0 % sides as u64).unwrap()
        }
    }

    /// What the generator knows about one call, kept apart from the model.
    struct Known {
        id: String,
        run: usize,
        failed: bool,
        running: bool,
    }

    /// Why: the examples above can't cover every order events arrive in, and a heading that depended on the way there
    /// would change when the user reattaches.
    ///
    /// Spec: over several hundred short conversations with a fixed seed, after every event, a live viewer, one that
    /// attached some time ago and one that attaches just then show the same groups with the same choices. Together the
    /// headings count every call and every failure once, as told by a separate tally. No turn's time shows twice, and no
    /// two neighbouring groups could have been one. Two viewers that both start from the same cut agree on everything
    /// but what only the one that saw the turn end can know: its time and what it left unfinished.
    #[test]
    fn any_order_of_events_reads_the_same_live_and_replayed() {
        for seed in 1..=300u64 {
            let mut dice = Dice::new(seed);
            let mut events = Vec::new();
            // Begin with a snapshot, as every real attachment does.
            let mut viewer = Viewer::live([replay(&[], 0, None)]);
            let mut known: Vec<Known> = Vec::new();
            let mut rejected = HashSet::<(usize, String)>::new();
            let (mut run, mut turns, mut ends) = (0, 0, 0);
            let mut active: Option<ActiveTurn> = None;
            let mut earlier: Option<Viewer> = None;
            let mut cut: Option<(usize, Viewer)> = None;
            for step in 0..40 {
                let id = ["a", "b", "c", "d"][dice.roll(4)].to_owned();
                let next = match dice.roll(17) {
                    0..=3 => {
                        let kinds = [ToolKind::Read, ToolKind::Execute, ToolKind::Edit];
                        let running = known
                            .iter()
                            .any(|call| call.run == run && call.id == id && call.running);
                        if !running {
                            known.push(Known {
                                id: id.clone(),
                                run,
                                failed: false,
                                running: true,
                            });
                        }
                        vec![start(&id, kinds[dice.roll(3)])]
                    }
                    4..=6 => {
                        let failed = dice.roll(2) == 0;
                        // Updates go to the newest call with the ID, an earlier run's too when there is no other.
                        if let Some(call) = known.iter_mut().rfind(|call| call.id == id) {
                            call.failed = failed;
                            call.running = false;
                        }
                        vec![finish(
                            &id,
                            if failed {
                                ToolOutcome::Failed
                            } else {
                                ToolOutcome::Completed
                            },
                        )]
                    }
                    7 | 8 => vec![think("t")],
                    9 => vec![reply()],
                    10 => vec![prompt("p")],
                    11 => {
                        rejected.insert((run, id.clone()));
                        reject(&id).to_vec()
                    }
                    12 | 13 => {
                        if let Some(turn) = active.take() {
                            let at = (!turn.uncertain).then_some(turn.started_at_ms + 48_000);
                            ends += usize::from(at.is_some());
                            vec![stopped(turn.turn, StopReason::EndTurn, at)]
                        } else {
                            turns += 1;
                            active = Some(ActiveTurn {
                                turn: turns,
                                started_at_ms: turns * 100_000,
                                uncertain: false,
                            });
                            vec![begin(turns)]
                        }
                    }
                    14 => {
                        if let Some(turn) = &mut active {
                            turn.uncertain = true;
                        }
                        vec![Event::OutputGap { omitted: Some(1) }]
                    }
                    15 => match &mut active {
                        Some(turn) => {
                            turn.uncertain = true;
                            lose(turn.turn).to_vec()
                        }
                        None => vec![],
                    },
                    _ if dice.roll(3) == 0 => {
                        run += 1;
                        active = None;
                        for call in &mut known {
                            call.running = false;
                        }
                        vec![restart()]
                    }
                    _ => vec![notice(NoticeKind::Info, "n")],
                };
                for event in next {
                    for viewer in [Some(&mut viewer), earlier.as_mut()].into_iter().flatten() {
                        viewer.apply(event.clone());
                    }
                    if let Some((_, viewer)) = &mut cut {
                        viewer.apply(event.clone());
                    }
                    events.push(event);
                }
                let groups = viewer.work().groups;
                if !groups.is_empty() && dice.roll(4) == 0 {
                    let group = &groups[dice.roll(groups.len())];
                    let (item, open) = (group.items.start, dice.roll(2) == 0);
                    viewer.choose(item, open);
                    if let Some(earlier) = &mut earlier {
                        earlier.choose(item, open);
                    }
                }
                let at = format!("seed {seed}, step {step}: {events:?}");
                let work = viewer.work();
                let fresh = viewer.reattached(replay(&events, 0, active));
                assert_eq!(work, fresh.work(), "{at}");
                if let Some(earlier) = &earlier {
                    assert_eq!(work, earlier.work(), "attached earlier, {at}");
                }
                if let Some((from, cut)) = &cut {
                    let known = |mut work: Work| {
                        for group in &mut work.groups {
                            group.summary.span = None;
                            group.summary.unfinished = 0;
                        }
                        work
                    };
                    let mut fresh = Viewer::default();
                    fresh.apply(replay(&events, *from, active));
                    assert_eq!(
                        known(cut.work()),
                        known(fresh.work()),
                        "cut at {from}, {at}"
                    );
                }
                if dice.roll(12) == 0 {
                    earlier = Some(fresh);
                    let from = 1 + dice.roll(events.len().max(1));
                    let mut viewer = Viewer::default();
                    if from <= events.len() {
                        viewer.apply(replay(&events, from, active));
                        cut = Some((from, viewer));
                    }
                }

                let sum = |of: fn(&Summary) -> usize| -> usize {
                    work.groups.iter().map(|group| of(&group.summary)).sum()
                };
                let calls = sum(|s| s.reads + s.searches + s.commands + s.others);
                assert_eq!(calls, known.len(), "{at}");
                let failures = known
                    .iter()
                    .filter(|call| call.failed && !rejected.contains(&(call.run, call.id.clone())));
                assert_eq!(sum(|s| s.failed), failures.count(), "{at}");
                assert!(sum(|s| usize::from(s.span.is_some())) <= ends, "{at}");
                for pair in work.groups.windows(2) {
                    let apart = pair[0].items.end < pair[1].items.start;
                    let opposite = pair[0].open.zip(pair[1].open).is_some_and(|(a, b)| a != b);
                    assert!(apart || opposite, "{at}");
                }
            }
        }
    }

    /// Why: how one item reads must not depend on which key its choice is kept under.
    ///
    /// Spec: only calls and thoughts have an identity that can outlive a replay, a thought outside any turn included.
    #[test]
    fn only_calls_and_thoughts_can_be_matched_again() {
        let viewer = Viewer::live([
            think("no turn"),
            begin(1),
            think("t"),
            start("a", ToolKind::Read),
            reply(),
        ]);
        let named: Vec<_> = viewer
            .t
            .items
            .iter()
            .filter_map(super::super::identity)
            .collect();
        assert_eq!(named.len(), 3);
        assert!(matches!(named[0], FoldKey::Thought(_)));
        assert!(matches!(named[1], FoldKey::Thought(_)));
        assert_ne!(named[0], named[1]);

        assert_eq!(named[2], FoldKey::Tool("a".into()));
    }

    // ---- Rows -------------------------------------------------------------------------------------------------------

    /// A turn with some of everything a group can hold: a thought, an exploration and a command that failed.
    fn mixed() -> Vec<Event> {
        let mut command = failed("make", ToolKind::Execute);
        if let Event::ToolCallFinished { body, .. } = &mut command[1] {
            *body = Some(vec![ToolBody::Text {
                text: "no rule".into(),
            }]);
        }
        [
            vec![prompt("go"), begin(1), think("plan")],
            done("a", ToolKind::Read).to_vec(),
            done("b", ToolKind::Search).to_vec(),
            command.to_vec(),
            vec![reply()],
        ]
        .concat()
    }

    /// Click the row that reads `words`, as it is drawn.
    fn click(viewer: &mut Viewer, words: &str) {
        let rows = viewer.t.rows();
        let row = rows.iter().find(|row| read_row(row).contains(words));
        let head = row.and_then(|row| row.drawer.clone());
        let head = head.unwrap_or_else(|| panic!("no drawer reads {words}: {:?}", viewer.rows()));
        viewer.t.toggle(&head.key, head.open);
    }

    /// Why: the closed row is what the user sees of the work, and opening it must bring back all of it, laid out as if
    /// it had never been folded (R-P2FZ3).
    ///
    /// Spec: closed, a group is one row between its neighbors. Open, its details follow the heading in order, with
    /// explorations and drawers folding inside it as they do outside. What the user chose inside is still there after
    /// closing and opening the group.
    #[test]
    fn a_group_folds_to_one_row_and_opens_to_its_drawers() {
        let mut viewer = Viewer::live(mixed());
        let heading = "1 read · 1 search · 1 command · 1 failed";
        let closed = ["› go", &format!("▸ {heading}"), "● Done."];
        assert_eq!(viewer.rows(), closed);
        click(&mut viewer, heading);
        assert_eq!(
            viewer.rows(),
            [
                "› go",
                &format!("▾ {heading}"),
                "▸ thinking: plan",
                "▸ 1 read, 1 search",
                "▾× run make",
                "  | no rule",
                "● Done.",
            ]
        );
        click(&mut viewer, "1 read, 1 search");
        click(&mut viewer, "run make");
        let inside = [
            "▸ thinking: plan",
            "▾ 1 read, 1 search",
            "▸ read a",
            "▸ search b",
            "▸× run make",
        ];
        assert_eq!(viewer.rows()[2..7], inside);
        click(&mut viewer, heading);
        assert_eq!(viewer.rows(), closed);
        click(&mut viewer, heading);
        assert_eq!(viewer.rows()[2..7], inside);
    }

    /// Why: someone who opens the work wants its outline, and next to that only what went wrong. Anything else that
    /// starts open buries both again (R-F20D9).
    ///
    /// Spec: in work the user opened, a call that runs or completed starts closed, and one that failed or that they
    /// refused starts open, whatever its kind and whatever the agent reports for the refused one. A cancelled command
    /// starts open and any other cancelled call closed. A thought starts closed. The heading stays closed for all of
    /// them until it is clicked.
    #[test]
    fn only_what_went_wrong_starts_open_inside_open_work() {
        use ToolKind::*;
        let every = [
            Read, Search, Execute, Edit, Delete, Move, Think, Fetch, Other,
        ];
        for kind in every {
            for (outcome, refused, open) in [
                (None, false, false),
                (Some(ToolOutcome::Completed), false, false),
                (Some(ToolOutcome::Failed), false, true),
                (Some(ToolOutcome::Cancelled), false, kind == Execute),
                (None, true, true),
                (Some(ToolOutcome::Completed), true, true),
                (Some(ToolOutcome::Failed), true, true),
                (Some(ToolOutcome::Cancelled), true, true),
            ] {
                let mut events = vec![think("plan"), start("x", kind)];
                events.extend(outcome.map(|outcome| finish("x", outcome)));
                if refused {
                    events.extend(reject("x"));
                }
                let mut viewer = Viewer::live(events);
                let heads = |viewer: &Viewer| -> Vec<bool> {
                    let rows = viewer.t.rows().into_iter();
                    rows.filter_map(|row| row.drawer)
                        .map(|head| head.open)
                        .collect()
                };
                assert_eq!(heads(&viewer), [false], "{kind:?} {outcome:?}");
                let work = viewer.t.rows()[0].drawer.clone().unwrap();
                viewer.t.toggle(&work.key, work.open);
                assert_eq!(
                    heads(&viewer),
                    [true, false, open],
                    "{kind:?} {outcome:?}, refused: {refused}"
                );
            }
        }
    }

    /// Where the row at `top` went, and whether another one stands in for it.
    fn place(from: &SinceDraw, to: &SinceDraw, top: usize) -> Option<(usize, usize, bool)> {
        let place = from.survivor(to, top)?;
        Some((place.old, place.new, place.stands_in))
    }

    /// Why: the reader's place is kept by a row that is still there (R-Q76YA). Closing the work they are in takes every
    /// row around them, and the next one left can be far below.
    ///
    /// Spec: from anywhere inside a group that closes, the group's heading takes the place of the row at the top. A row
    /// outside it holds its own place, and so does the heading. Closing an exploration inside an open group leaves the
    /// place to the next row, which is right there.
    #[test]
    fn a_closing_group_leaves_its_heading_in_the_readers_place() {
        let mut viewer = Viewer::live(mixed());
        viewer.choose(2, true);
        click(&mut viewer, "1 read, 1 search");
        let open = viewer.t.layout();
        assert_eq!(open.rows.len(), 9);
        click(&mut viewer, "1 read, 1 search");
        let folded = viewer.t.layout().positions;
        assert_eq!(place(&open.positions, &folded, 4), Some((6, 4, false)));
        viewer.choose(2, false);
        let closed = viewer.t.layout().positions;
        for (top, now) in [(0, 0), (1, 1), (8, 2)] {
            assert_eq!(
                place(&open.positions, &closed, top),
                Some((top, now, false))
            );
        }
        for top in 2..8 {
            assert_eq!(place(&open.positions, &closed, top), Some((top, 1, true)));
        }
        viewer.choose(2, true);
        let again = viewer.t.layout().positions;
        let below = place(&closed, &again, 2);
        assert_eq!(below, Some((2, 6, false)), "the reply moved");

        // The control under a long body is a row of the drawer too.
        let long = "line\n".repeat(40);
        let mut viewer = Viewer::live([begin(1), think(&long), reply()]);
        viewer.choose(1, true);
        click(&mut viewer, "thinking");
        let open = viewer.t.layout();
        let last = open.rows.len() - 2;
        assert!(read_row(&open.rows[last]).contains("more lines"));
        viewer.choose(1, false);
        let closed = viewer.t.layout().positions;
        let control = place(&open.positions, &closed, last);
        assert_eq!(control, Some((last, 0, true)));
    }

    /// Why: a long turn loses its oldest work while it runs, and rows that leave must not hide rows that arrive
    /// (R-Q76YA, R-9AFFA).
    ///
    /// Spec: a prompt that pushes out the first half of a group adds one row to the count whatever is open, and leaves
    /// the rest of the group where it was, its heading included. One that pushes out a whole group does the same, and
    /// so does either while the user has made no choice at all. A click aimed at a heading whose first member just left does nothing.
    #[test]
    fn a_cut_through_a_group_counts_only_what_left() {
        let reads = |a, b| [done(a, ToolKind::Read), done(b, ToolKind::Read)].concat();
        let big = "x".repeat(MAX_ITEM_BYTES / 5 * 3);
        for middle in [
            think(&big),
            Event::AssistantTextDelta {
                item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                text: big.clone(),
                observed_at_ms: None,
            },
        ] {
            for (choice, inner) in [
                (None, false),
                (Some(false), false),
                (Some(true), false),
                (Some(true), true),
            ] {
                let outer = choice == Some(true);
                let mut viewer = Viewer::live(
                    [
                        vec![begin(1)],
                        reads("a", "b"),
                        vec![middle.clone()],
                        reads("c", "d"),
                    ]
                    .concat(),
                );
                let first = FoldKey::WorkGroup(viewer.t.occurrences[1]);
                if let Some(open) = choice {
                    for at in [1, 5] {
                        viewer.choose(at, open);
                    }
                }
                if inner {
                    for at in [1, 4] {
                        let group = FoldKey::Group(viewer.t.occurrences[at]);
                        viewer.t.toggle(&group, false);
                    }
                }
                let whole = !matches!(middle, Event::ThoughtDelta { .. });
                let at = format!("outer {choice:?}, inner {inner}, whole group {whole}");
                let before = viewer.t.layout();
                let appended = viewer.appended();
                viewer.t.mark_drawn(before.positions);
                viewer.apply(prompt(&"x".repeat(MAX_ITEM_BYTES / 2)));
                assert_eq!(
                    viewer.t.items.len(),
                    3,
                    "the premise: c and d are left, {at}"
                );
                assert_eq!(viewer.appended(), appended + 1, "{at}");
                let after = viewer.t.layout();
                let details: &[&str] = match (outer, inner) {
                    (false, _) => &[],
                    (true, false) => &["▸ 2 reads"],
                    (true, true) => &["▾ 2 reads", "▸ read c", "▸ read d"],
                };
                let rows = viewer.rows();
                assert!(rows[1].contains("2 reads · partial"), "{at}");
                assert_eq!(&rows[2..rows.len() - 1], details, "{at}");
                let drawn = viewer.t.mark_drawn(after.positions.clone());
                let heading = drawn.0[0].outer_heading.expect("c is in a group");
                assert_eq!(
                    place(&drawn, &after.positions, heading),
                    Some((heading, 1, false)),
                    "{at}"
                );
                viewer.t.toggle(&first, outer);
                assert_eq!(viewer.rows(), rows, "a stale click, {at}");
            }
        }
    }

    /// Why: choices keep two stretches apart that have nothing between them, and agreeing brings them together. Their
    /// explorations then become one as well, under whatever choice either had.
    ///
    /// Spec: with opposite choices each side has a heading of its own and an exploration never reaches across. Once
    /// the second is opened too, there is one heading and one exploration, opened as the first side's was. No row of
    /// it counts as new. The heading that was clicked is gone, and the first row of what it stood for takes its place,
    /// never the heading of the other side, which can be screens above.
    #[test]
    fn neighbours_that_agree_become_one_group_with_one_exploration() {
        let reads = |a, b| [done(a, ToolKind::Read), done(b, ToolKind::Read)].concat();
        let refused = Event::PromptRefused {
            prompt_id: "p".into(),
            text: "no".into(),
        };
        let mut viewer = Viewer::live([reads("a", "b"), vec![refused], reads("c", "d")].concat());
        viewer.choose(0, true);
        click(&mut viewer, "▸ 2 reads");
        viewer.choose(3, false);
        // A snapshot leaves out a refusal, which was only said to the viewer it concerned.
        viewer.apply(replay(
            &[reads("a", "b"), reads("c", "d")].concat(),
            0,
            None,
        ));
        assert_eq!(
            viewer.rows(),
            [
                "▾ 2 reads",
                "▾ 2 reads",
                "▸ read a",
                "▸ read b",
                "▸ 2 reads"
            ]
        );
        let appended = viewer.appended();
        let apart = viewer.t.layout().positions;
        viewer.choose(3, true);
        let joined = viewer.t.layout().positions;
        assert_eq!(place(&apart, &joined, 4), Some((4, 4, true)));
        assert_eq!(place(&apart, &joined, 3), Some((3, 3, false)), "read b");
        assert_eq!(
            viewer.rows(),
            [
                "▾ 4 reads",
                "▾ 4 reads",
                "▸ read a",
                "▸ read b",
                "▸ read c",
                "▸ read d"
            ]
        );
        assert_eq!(viewer.appended(), appended);
        assert_eq!(viewer.being_read(), Some(0..4), "the click made it one");
    }

    /// Why: a snapshot cut can take the only work that was there when the user opened it. If that ended the reading,
    /// the next output would scroll away work that is still open (R-Q76YA).
    ///
    /// Spec: opened at its first thought, the group is being read with every call that joins it. It still is after a
    /// trim or a snapshot cut takes that thought, and no longer once a cut takes the last call. A neighbor the user
    /// closed isn't read.
    #[test]
    fn work_is_read_for_as_long_as_any_of_it_is_left() {
        let read = |id| done(id, ToolKind::Read).to_vec();
        let opening = [begin(1), think("first")];
        let calls = [read("a"), read("b")].concat();
        let events = [opening.to_vec(), calls.clone()].concat();
        let opened = |first: Event| {
            let mut viewer = Viewer::live(vec![begin(1), first]);
            viewer.choose(1, true);
            for event in &calls {
                viewer.apply(event.clone());
            }
            assert_eq!(viewer.being_read(), Some(1..4));
            viewer
        };
        let viewer = opened(opening[1].clone());
        for (cut, left) in [(0, Some(1..4)), (2, Some(0..2)), (4, Some(0..1)), (6, None)] {
            let cut = viewer.reattached(replay(&events, cut, None));
            assert_eq!(cut.being_read(), left);
        }

        let mut trimmed = opened(think(&"x".repeat(MAX_ITEM_BYTES - 1_000)));
        trimmed.apply(prompt(&"x".repeat(2_000)));
        assert!(trimmed.t.earlier_omitted());
        assert_eq!(trimmed.being_read(), Some(0..2));

        let refused = Event::PromptRefused {
            prompt_id: "p".into(),
            text: "no".into(),
        };
        let mut viewer = Viewer::live([read("a"), vec![refused], read("b")].concat());
        viewer.choose(2, false);
        viewer.choose(0, true);
        viewer.apply(replay(&calls, 0, None));
        assert_eq!(viewer.headings(), ["+1 read", "1 read"]);
        assert_eq!(viewer.being_read(), Some(0..1));
    }

    /// Why: the new-lines pill is rows less folds less cuts (R-Q76YA). With two levels, a mistake in any one path
    /// shows up only in some order of clicks and events, and then stays in the count.
    ///
    /// Spec: over a hundred short conversations with a fixed seed and a click on a random disclosure after most
    /// events, with calls reported again elsewhere, IDs used twice and calls the user refused among them, the counted
    /// rows are the rows drawn, a click adds none and turns the drawer it hit, and an event never takes any away. The one
    /// row an event does take away, an empty turn's end when a prompt follows it, was never counted. Each item's
    /// recorded rows are its own. A viewer that attaches with the same choices draws the same rows and reads the same
    /// work, all of it.
    #[test]
    fn clicks_at_both_levels_never_count_as_output() {
        for seed in 1..=100u64 {
            let mut dice = Dice::new(seed);
            // Begin with a snapshot, as every real attachment does.
            let mut viewer = Viewer::live([replay(&[], 0, None)]);
            let turn = |turn| ActiveTurn {
                turn,
                started_at_ms: turn * 100_000,
                uncertain: false,
            };
            let mut events = Vec::new();
            let mut turns = 0;
            let mut active: Option<ActiveTurn> = None;
            // Few enough to come back, so that one key has drawers in several groups.
            let mut ids = Dice::new(seed + 1_000);
            let mut id = || ["a", "b", "c", "d", "e", "f"][ids.roll(6)];
            for step in 0..40 {
                let next = match dice.roll(13) {
                    0..=4 => {
                        let kinds = [
                            ToolKind::Read,
                            ToolKind::Search,
                            ToolKind::Execute,
                            ToolKind::Edit,
                        ];
                        vec![start(id(), kinds[dice.roll(4)])]
                    }
                    5..=7 => {
                        let outcomes = [
                            ToolOutcome::Completed,
                            ToolOutcome::Completed,
                            ToolOutcome::Failed,
                        ];
                        let id = id();
                        let mut event = finish(id, outcomes[dice.roll(3)]);
                        if let Event::ToolCallFinished { body, .. } = &mut event {
                            // The same output each time, since a call reported again with less really does lose rows.
                            *body = Some(vec![ToolBody::Text {
                                text: "line\n".repeat(usize::from(id.as_bytes()[0] - b'a') * 3),
                            }]);
                        }
                        vec![event]
                    }
                    8 => vec![think("a thought\nand more")],
                    9 => vec![reply()],
                    10 => match active.take() {
                        Some(turn) => vec![end(turn.turn)],
                        None => {
                            turns += 1;
                            active = Some(turn(turns));
                            vec![begin(turns)]
                        }
                    },
                    11 => reject(id()).to_vec(),
                    _ => vec![prompt("p")],
                };
                let before = viewer.appended();
                for event in &next {
                    viewer.apply(event.clone());
                }
                events.extend(next);
                // Only a failure pays for writing the conversation out.
                let at = || format!("seed {seed}, step {step}: {events:?}");
                assert!(viewer.appended() >= before, "{}", at());
                let heads: Vec<_> = viewer
                    .t
                    .rows()
                    .into_iter()
                    .filter_map(|row| row.drawer)
                    .collect();
                if !heads.is_empty() && dice.roll(3) > 0 {
                    let head = &heads[dice.roll(heads.len())];
                    let before = viewer.appended();
                    viewer.t.toggle(&head.key, head.open);
                    assert_eq!(viewer.appended(), before, "{head:?}, {}", at());
                    let now = viewer.t.rows().into_iter().filter_map(|row| row.drawer);
                    // Another drawer can share the key.
                    let hit =
                        |now: &DrawerHead| now.key == head.key && now.occurrence == head.occurrence;
                    if let Some(now) = now.into_iter().find(hit) {
                        assert_ne!(now.open, head.open, "{head:?}, {}", at());
                    }
                }
                let layout = viewer.t.layout();
                let items = viewer.t.items.len();
                assert_eq!(viewer.t.output_len(), layout.rows.len(), "{}", at());
                assert_eq!(layout.positions.0.len(), items, "{}", at());
                for (index, drawn) in layout.positions.0.iter().enumerate() {
                    let item = viewer.t.occurrences[index];
                    for row in &layout.rows[drawn.rows.clone()] {
                        assert_eq!(row.source.map(|(item, _)| item), Some(item), "{}", at());
                    }
                    let outer = drawn.outer_heading.map(|row| &layout.rows[row].drawer);
                    assert_eq!(outer.is_some(), is_work(&viewer.t.items[index]), "{}", at());
                    if let Some(head) = outer {
                        let head = head.as_ref().expect("a heading is a disclosure");
                        assert!(matches!(head.key, FoldKey::WorkGroup(_)), "{}", at());
                        assert!(head.open || drawn.rows.is_empty(), "{}", at());
                    }
                }
                let fresh = viewer.reattached(replay(&events, 0, active));
                assert_eq!(viewer.rows(), fresh.rows(), "{}", at());
                assert_eq!(viewer.being_read(), fresh.being_read(), "{}", at());
            }
        }
    }
}
