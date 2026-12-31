//! The example conversations of the compact work group design, and what the model keeps of them.
//!
//! The approved interactive reference plays one 48-second turn: fifteen reads in bursts, thoughts between them, four
//! commands of which one fails and is retried, and two subagent calls. [`Trace`] is that turn in the events the
//! Farhelm interface really gets from Antigravity, with the reference's own clock. The screenshot scenes, the tests
//! below and those of the work groups read it from here, so a picture and the counts beside it can't drift apart.
//!
//! Some things differ from the reference on purpose:
//!
//! - Antigravity doesn't mark a message as progress, so the single answer leaves the reference's mid-turn message out,
//!   and [`Trace::split`], which the reference doesn't have, shows what one does to a turn.
//! - Its subagent calls are ordinary calls of the `Other` kind with no children to list.
//! - The failed command here has its output but no reported exit code.
//! - Two more thoughts, before the retry and between the subagent calls, check that a thought never divides the work.
//!   What the reads return is made up.
//!
//! The first tests below pin what a snapshot, a live stream and a trim leave to work from, and which drawers start
//! open. They read items and folds, never rows, so they hold however the rows are drawn. The ones after them are about
//! the folded work as the user meets it in the real view: read, clicked, scrolled, copied and squeezed into a narrow
//! pane. What a heading says and which rows an open group has are tested where they are worked out
//! ([`crate::direct_agent::transcript`]).

use farhelm_proto::direct_agent::{
    ActiveTurn, DirectAgentOutput as Event, NoticeKind, PermissionOutcome, PermissionRequest,
    StopReason, ToolBody, ToolKind, ToolOutcome,
};

use super::super::transcript::{Answer, Item, MAX_ITEM_BYTES, RowText, ToolCall, Transcript};
use super::super::view::{
    DRAWER_ID, NEW_LINES_ID, SELECTION_ID, TRANSCRIPT_ID, WORK_HELP, control_id,
};
use super::*;

/// The question both answers belong to.
const QUESTION: &str = "Check the queue again. Is anything still blocked?";

/// The command that fails, and is tried again another way.
const FAILED_COMMAND: &str = "cat latest.log";

/// The turn's start and end on the example's clock, in milliseconds.
const START: u64 = 3_000;
pub(crate) const END: u64 = 51_000;

/// What happens in one example turn, each event with when it happens.
pub(crate) struct Trace {
    /// The wall clock time of the example's zero, in Unix milliseconds.
    origin: u64,
    /// In the order they arrive, by milliseconds on the example's clock.
    events: Vec<(u64, Event)>,
}

impl Trace {
    /// An exchange from earlier the same day, and the prompt this turn answers.
    fn asked(origin: u64, question: &str) -> Self {
        // Far enough back that the reply has an age of its own.
        let earlier = origin.saturating_sub(7 * 60_000);
        let events = vec![
            (0, prompt("Which release checks are still open?")),
            (
                0,
                Event::AssistantTextDelta {
                    item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
                    revision: crate::direct_agent::tests::next_revision(),
                    replace: false,
                    text: "Only the export check. The last build was waiting for a test fixture."
                        .into(),
                    observed_at_ms: Some(earlier),
                },
            ),
            (2_000, prompt(question)),
            (
                START,
                Event::TurnStarted {
                    turn: 1,
                    started_at_ms: origin + START,
                },
            ),
        ];
        Self { origin, events }
    }

    /// The single answer: everything the agent does goes into one uninterrupted stretch, then it replies.
    ///
    /// `clean` leaves the failed command out, as the reference's clean run does. Its retry then is just a command.
    pub(crate) fn answer(origin: u64, clean: bool) -> Self {
        let mut t = Self::asked(origin, QUESTION);
        t.think(4_000, "Checking the queue against the latest build record.");
        t.reads(5_000..8_000, &["queue.md", "checks.md", "owners.md"]);
        t.think(8_000, "The queue may be older than the build.");
        t.reads(
            9_000..15_000,
            &[
                "build.md",
                "release.md",
                "exports.md",
                "fixtures.md",
                "status.md",
                "changes.md",
                "review.md",
                "notes.md",
                "run.md",
            ],
        );
        t.reads(15_000..16_000, &["history.md"]);
        if !clean {
            t.failing_command(16_000..20_000);
            t.think(20_500, "Trying the event log instead.");
        }
        t.call(
            21_000..25_000,
            "tail",
            ToolKind::Execute,
            "tail -n 2 events.log",
            ToolOutcome::Completed,
            "Fixture uploaded.\nExport check passed.",
        );
        t.reads(25_000..27_000, &["results.md"]);
        t.call(
            27_000..32_000,
            "commit",
            ToolKind::Execute,
            "git log -1 --oneline",
            ToolOutcome::Completed,
            "e17ca2a Add the missing fixture",
        );
        // Two reviewers start while the command runs. The agent thinks between the two calls.
        t.call(
            28_000..28_400,
            "review-queue",
            ToolKind::Other,
            "Run invoke_subagent",
            ToolOutcome::Completed,
            "",
        );
        t.think(28_500, "The build deserves its own review.");
        t.call(
            28_600..29_000,
            "review-build",
            ToolKind::Other,
            "Run invoke_subagent",
            ToolOutcome::Completed,
            "",
        );
        t.reads(33_000..36_000, &["queue-history.md"]);
        t.call(
            36_000..39_000,
            "status",
            ToolKind::Execute,
            "git status --short",
            ToolOutcome::Completed,
            "",
        );
        t.think(
            39_000,
            "Comparing the last queue update with the passing build.",
        );
        t.reply(
            45_000,
            "**Nothing is blocked.** The `export check` passed after the missing fixture was added.\n\n",
        );
        t.reply(
            50_000,
            "The queue entry is out of date. The latest build has all checks passing.",
        );
        t.finish(END, StopReason::EndTurn)
    }

    /// The same turn split by a message the agent didn't mark as progress and by a permission decision. The command
    /// that was asked about starts only once the request is answered, so while it waits the work after the message
    /// hasn't begun.
    pub(crate) fn split(origin: u64) -> Self {
        let mut t = Self::asked(origin, QUESTION);
        t.think(4_000, "Checking the queue against the latest build record.");
        t.reads(5_000..8_000, &["queue.md", "checks.md", "owners.md"]);
        t.failing_command(9_000..12_000);
        t.reply(14_000, "The build record is newer than the queue.");
        let request = permission(origin + 16_000);
        t.push(16_000, Event::PermissionRequested(request.clone()));
        t.push(
            24_000,
            Event::PermissionResolved {
                request_id: request.request_id,
                outcome: PermissionOutcome::Selected {
                    option_id: "o-once".into(),
                },
                resolved_at_ms: Some(origin + 24_000),
            },
        );
        t.call(
            25_000..40_000,
            "tail",
            ToolKind::Execute,
            &request.title,
            ToolOutcome::Completed,
            "Fixture uploaded.\nExport check passed.",
        );
        t.reply(45_000, "**Nothing is blocked.** The `export check` passed.");
        t.finish(END, StopReason::EndTurn)
    }

    /// A turn that fails while the retry runs. The supervisor says why, retires the running call without a time and
    /// then ends the turn.
    pub(crate) fn failure(origin: u64) -> Self {
        let mut t = Self::answer(origin, false);
        t.events.retain(|(at, _)| *at < 24_000);
        t.push(
            24_000,
            Event::Notice {
                kind: NoticeKind::Error,
                text: "the turn failed: the agent stopped responding".into(),
            },
        );
        t.push(
            24_000,
            Event::ToolCallFinished {
                exit_code: None,
                diff_totals: None,
                omitted_parts: 0,
                id: "tail".into(),
                outcome: ToolOutcome::Cancelled,
                finished_at_ms: None,
                body: None,
            },
        );
        t.finish(24_000, StopReason::Error)
    }

    /// A question answered from what the agent already knows, without any work to show.
    pub(crate) fn chat(origin: u64) -> Self {
        let mut t = Self::asked(origin, "What does “blocked” mean here?");
        t.reply(
            45_000,
            "It means the check needs something before it can continue.",
        );
        t.finish(END, StopReason::EndTurn)
    }

    /// Every event so far at `at` on the example's clock, as a viewer connected all along got them.
    fn until(&self, at: u64) -> Vec<Event> {
        self.events
            .iter()
            .filter(|(when, _)| *when <= at)
            .map(|(_, event)| event.clone())
            .collect()
    }

    /// The same moment as a viewer that attaches just then gets it.
    pub(crate) fn snapshot(&self, at: u64) -> Event {
        as_snapshot(self.until(at))
    }

    fn push(&mut self, at: u64, event: Event) {
        self.events.push((at, event));
    }

    fn think(&mut self, at: u64, text: &str) {
        self.push(
            at,
            Event::ThoughtDelta {
                item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                text: text.into(),
            },
        );
    }

    fn reply(&mut self, at: u64, text: &str) {
        self.push(
            at,
            Event::AssistantTextDelta {
                item_id: match self.events.last() {
                    Some((_, Event::AssistantTextDelta { item_id, .. })) => item_id.clone(),
                    _ => format!("answer-{at}"),
                },
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                text: text.into(),
                observed_at_ms: Some(self.origin + at),
            },
        );
    }

    /// Read `paths` one after another, each for an equal share of `span`, under the path as the call's ID.
    fn reads(&mut self, span: std::ops::Range<u64>, paths: &[&str]) {
        let each = (span.end - span.start) / paths.len() as u64;
        for (n, path) in paths.iter().enumerate() {
            let from = span.start + n as u64 * each;
            self.call(
                from..from + each,
                path,
                ToolKind::Read,
                path,
                ToolOutcome::Completed,
                "Up to date.",
            );
        }
    }

    fn failing_command(&mut self, span: std::ops::Range<u64>) {
        self.call(
            span,
            "cat",
            ToolKind::Execute,
            FAILED_COMMAND,
            ToolOutcome::Failed,
            "cat: latest.log: No such file or directory",
        );
    }

    /// One call from start to finish. Its output comes with the finish, and is absent when `output` is empty.
    fn call(
        &mut self,
        span: std::ops::Range<u64>,
        id: &str,
        kind: ToolKind,
        title: &str,
        outcome: ToolOutcome,
        output: &str,
    ) {
        self.push(
            span.start,
            Event::ToolCallStarted {
                diff_totals: None,
                omitted_parts: 0,
                id: id.into(),
                kind,
                title: title.into(),
                locations: vec![],
                body: vec![],
                started_at_ms: Some(self.origin + span.start),
            },
        );
        self.push(
            span.end,
            Event::ToolCallFinished {
                exit_code: None,
                diff_totals: None,
                omitted_parts: 0,
                id: id.into(),
                outcome,
                body: (!output.is_empty()).then(|| {
                    vec![ToolBody::Text {
                        text: output.into(),
                    }]
                }),
                finished_at_ms: Some(self.origin + span.end),
            },
        );
    }

    /// End the turn, and put overlapping calls' events in the order they happened.
    fn finish(mut self, at: u64, stop_reason: StopReason) -> Self {
        self.push(
            at,
            Event::TurnFinished {
                turn: 1,
                stop_reason,
                finished_at_ms: Some(self.origin + at),
            },
        );
        self.events.sort_by_key(|(at, _)| *at);
        self
    }
}

/// `events` as the supervisor's snapshot of them, which names a running turn and the requests still waiting apart from
/// the transcript.
fn as_snapshot(events: Vec<Event>) -> Event {
    let mut turn = None;
    let mut waiting: Vec<PermissionRequest> = Vec::new();
    for event in &events {
        match event {
            Event::TurnStarted {
                turn: number,
                started_at_ms,
            } => {
                turn = Some(ActiveTurn {
                    turn: *number,
                    started_at_ms: *started_at_ms,
                    uncertain: false,
                })
            }
            Event::TurnFinished { .. } => turn = None,
            Event::PermissionRequested(request) => waiting.push(request.clone()),
            Event::PermissionResolved { request_id, .. } => {
                waiting.retain(|request| request.request_id != *request_id)
            }
            _ => {}
        }
    }
    snapshot(events, turn, waiting)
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

/// The request [`Trace::split`] waits on.
fn permission(requested_at_ms: u64) -> PermissionRequest {
    PermissionRequest {
        requested_at_ms: Some(requested_at_ms),
        title: "tail -n 2 events.log".into(),
        ..three_way_ask("events", Some("tail"))
    }
}

/// Every example, for what has to hold in all of them.
fn traces() -> [(&'static str, Trace); 5] {
    [
        ("answer", Trace::answer(ORIGIN, false)),
        ("clean", Trace::answer(ORIGIN, true)),
        ("split", Trace::split(ORIGIN)),
        ("failure", Trace::failure(ORIGIN)),
        ("chat", Trace::chat(ORIGIN)),
    ]
}

/// A wall clock time for the tests' examples. A zero start would count as unknown.
pub(super) const ORIGIN: u64 = 1_000_000;

fn replayed(events: Vec<Event>) -> Transcript {
    let mut t = Transcript::default();
    t.apply(as_snapshot(events));
    t
}

fn calls(t: &Transcript) -> impl Iterator<Item = &ToolCall> {
    t.items().iter().filter_map(|item| match item {
        Item::Tool(call) => Some(call),
        _ => None,
    })
}

/// The IDs of the calls whose drawers are open, in order.
fn open_calls(t: &Transcript) -> Vec<&str> {
    t.items()
        .iter()
        .filter_map(|item| match item {
            Item::Tool(call) if t.open(item) == Some(true) => Some(call.id.as_str()),
            _ => None,
        })
        .collect()
}

/// Whichever way the user got there, they click the drawer as it is drawn now.
fn toggle(t: &mut Transcript, id: &str) {
    let open = open_calls(t).contains(&id);
    t.toggle(&FoldKey::Tool(id.into()), open);
}

/// One letter for each item, so a whole conversation's order reads in one line: `P`rompt, `S`tart, `T`hought, `R`eply,
/// `A`nswered request, `Q`uestion settled, `N`otice, `E`nd, and `r`ead, `x` for a command or `o`ther call.
fn shape(t: &Transcript) -> String {
    t.items()
        .iter()
        .map(|item| match item {
            Item::Prompt { .. } => 'P',
            Item::TurnStarted { .. } => 'S',
            Item::Thought { .. } => 'T',
            Item::Reply { .. } => 'R',
            Item::Permission { .. } => 'A',
            Item::Question { .. } => 'Q',
            Item::Notice { .. } => 'N',
            Item::TurnFinished { .. } => 'E',
            Item::Gap { .. } => 'G',
            Item::Exited { .. } => 'X',
            Item::Tool(call) => match call.kind {
                ToolKind::Read => 'r',
                ToolKind::Execute => 'x',
                _ => 'o',
            },
        })
        .collect()
}

/// Why: a user who reattaches must find the conversation they left, so whatever folds the work can only use what a
/// replay gives back.
///
/// Spec: after every event of every example, a live viewer, one that attached just then and one that attached halfway
/// hold the same items, in the same order, with the same drawers open.
#[test]
fn every_way_to_get_there_keeps_the_same_items_and_folds() {
    for (name, trace) in traces() {
        let events = trace.until(END);
        let half = events.len() / 2;
        let mut live = Transcript::default();
        let mut joined = replayed(events[..half].to_vec());
        for (n, event) in events.iter().enumerate() {
            live.apply(event.clone());
            let fresh = replayed(events[..=n].to_vec());
            assert_eq!(live.items(), fresh.items(), "{name} after event {n}");
            assert_eq!(open_calls(&live), open_calls(&fresh), "{name} after {n}");
            if n >= half {
                joined.apply(event.clone());
                assert_eq!(live.items(), joined.items(), "{name} joined halfway");
                assert_eq!(open_calls(&live), open_calls(&joined), "{name} halfway");
            }
        }
    }
}

/// Why: the counts and the failure on a fold's heading must come from calls the model still holds, and one 48-second
/// turn is what the finished heading stands for.
///
/// Spec: the finished example holds fifteen reads, four commands and two other calls. Exactly one command failed, and
/// its retry is a call of its own. The turn measured 48 seconds. Clean, it has three commands and no failure. A turn
/// that fails keeps its own span and the failure from before it.
#[test]
fn a_finished_turn_keeps_every_call_its_outcome_and_the_turns_time() {
    for (trace, reads, commands, others, failed, seconds) in [
        (Trace::answer(ORIGIN, false), 15, 4, 2, vec!["cat"], 48),
        (Trace::answer(ORIGIN, true), 15, 3, 2, vec![], 48),
        (Trace::split(ORIGIN), 3, 2, 0, vec!["cat"], 48),
        (Trace::failure(ORIGIN), 13, 2, 0, vec!["cat"], 21),
        (Trace::chat(ORIGIN), 0, 0, 0, vec![], 48),
    ] {
        let t = replayed(trace.until(END));
        let count = |kind| calls(&t).filter(|call| call.kind == kind).count();
        assert_eq!(
            (
                count(ToolKind::Read),
                count(ToolKind::Execute),
                count(ToolKind::Other)
            ),
            (reads, commands, others)
        );
        let failures: Vec<&str> = calls(&t)
            .filter(|call| call.outcome == Some(ToolOutcome::Failed))
            .map(|call| call.id.as_str())
            .collect();
        assert_eq!(failures, failed);
        assert!(calls(&t).all(|call| call.outcome.is_some()));
        assert!(matches!(
            t.items().last(),
            Some(Item::TurnFinished { turn: 1, elapsed: Some(span), .. }) if span.as_secs() == seconds
        ));
    }
}

/// Why: only what the agent does without a break belongs together. A message, a request's answer and an error each
/// have to keep their place in the conversation.
///
/// Spec: the single answer's thoughts and calls are one stretch between the turn's start and the reply. In the split
/// turn the message and the answered request stand between the two stretches, and while the request waits it is no item
/// at all. An error notice comes before the turn's end, after the work.
#[test]
fn work_keeps_its_place_between_messages_requests_and_errors() {
    let answer = replayed(Trace::answer(ORIGIN, false).until(END));
    assert_eq!(shape(&answer), "PRPSTrrrTrrrrrrrrrrxTxrxoTorxTRE");
    let split = Trace::split(ORIGIN);
    let mut waiting = Transcript::default();
    waiting.apply(split.snapshot(16_000));
    assert_eq!(shape(&waiting), "PRPSTrrrxR");
    assert_eq!(
        waiting.ask().map(|ask| ask.title.as_str()),
        Some("tail -n 2 events.log")
    );
    let split = replayed(split.until(END));
    assert_eq!(shape(&split), "PRPSTrrrxRAxRE");
    assert!(split.items().iter().any(
        |item| matches!(item, Item::Permission { answer: Answer::Chose(label), .. } if label == "Allow once")
    ));
    let failure = replayed(Trace::failure(ORIGIN).until(END));
    assert_eq!(shape(&failure), "PRPSTrrrTrrrrrrrrrrxTxNE");
    let chat = replayed(Trace::chat(ORIGIN).until(END));
    assert_eq!(shape(&chat), "PRPSRE");
}

/// The rows as they read, with a mark for a closed or an open disclosure.
pub(super) fn drawn(t: &Transcript) -> Vec<String> {
    let rows = t.rows();
    let read = rows.iter().map(|row| {
        let mark = match &row.drawer {
            Some(head) if head.open => "▾ ",
            Some(_) => "▸ ",
            None => "",
        };
        let words = match &row.text {
            RowText::App(text) | RowText::Host(text) => format!("{}{text}", row.prefix),
            RowText::Work(summary) => summary.text(),
            other => format!("{other:?}"),
        };
        let after = match &row.suffix {
            Some((words, host)) => format!("{words}{}", host.as_deref().unwrap_or_default()),
            None => String::new(),
        };
        format!("{mark}{words}{after}")
    });
    read.collect()
}

/// The work headings, in order.
fn headings(t: &Transcript) -> Vec<String> {
    let rows = t.rows();
    let work = rows
        .iter()
        .filter(|row| matches!(row.text, RowText::Work(_)));
    let read = work.map(|row| {
        let RowText::Work(summary) = &row.text else {
            unreachable!()
        };
        let open = row.drawer.as_ref().is_some_and(|head| head.open);
        format!("{} {}", if open { "▾" } else { "▸" }, summary.text())
    });
    read.collect()
}

/// Click the heading of the work that call `id` is part of, which is drawn `open`.
fn toggle_work(t: &mut Transcript, id: &str, open: bool) {
    let work = t.work_of(id).expect("a call by that ID");
    t.toggle(&work, open);
}

/// Why: folding the work must not lose a choice the user made in it, whatever happens to the turn, the connection or
/// the row around it.
///
/// Spec: with no choice made, the failure alone is open. The user opens the work during the retry, closes the failed
/// command, and opens a read to its last line. All of it reads the same after the turn's end and a reattach. Closing
/// the work leaves its heading, and opening it again brings back the same rows. In a turn with two groups, opening the
/// first leaves the second closed, also after a reattach.
#[test]
fn choices_made_during_the_retry_outlast_the_turn_a_reattach_and_the_outer_row() {
    let trace = Trace::answer(ORIGIN, false);
    let mut events = trace.until(END);
    assert_eq!(open_calls(&replayed(events.clone())), ["cat"]);
    for event in &mut events {
        if let Event::ToolCallFinished { id, body, .. } = event
            && id == "history.md"
        {
            let text = (1..=20).map(|line| format!("entry {line}\n")).collect();
            *body = Some(vec![ToolBody::Text { text }]);
        }
    }
    let during = trace.until(23_000).len();
    let mut t = replayed(events[..during].to_vec());
    assert_eq!(open_calls(&t), ["cat"], "the failure and not its retry");
    toggle_work(&mut t, "cat", false);
    toggle(&mut t, "cat");
    toggle(&mut t, "history.md");
    let read = FoldKey::Tool("history.md".into());
    t.toggle(&FoldKey::Full(Box::new(read)), false);
    for event in &events[during..] {
        t.apply(event.clone());
    }
    assert_eq!(open_calls(&t), ["history.md"]);
    assert_eq!(headings(&t), [format!("▾ {DONE}")]);
    let inside = drawn(&t);
    assert!(inside.contains(&"entry 20".to_owned()), "{inside:?}");
    t.apply(as_snapshot(events));
    assert_eq!(drawn(&t), inside);

    toggle_work(&mut t, "cat", true);
    let closed = drawn(&t);
    assert_eq!(
        closed[2..5],
        [
            QUESTION,
            &format!("▸ {DONE}"),
            &inside[inside.len() - (closed.len() - 4)],
        ]
    );
    toggle_work(&mut t, "cat", false);
    assert_eq!(drawn(&t), inside);

    let trace = Trace::split(ORIGIN);
    let mut t = Transcript::default();
    t.apply(trace.snapshot(16_000));
    toggle_work(&mut t, "cat", false);
    for event in &trace.until(END)[trace.until(16_000).len()..] {
        t.apply(event.clone());
    }
    let expected = ["▾ 3 reads · 1 command · 1 failed", "▸ 1 command · Turn 48s"];
    assert_eq!(headings(&t), expected);
    t.apply(trace.snapshot(END));
    assert_eq!(headings(&t), expected);
}

/// Why: a heading may only claim a time or a turn it can still prove. The two ways to lose the oldest history don't
/// leave the same evidence behind.
///
/// Spec: once the turn's start is gone, a local trim and a snapshot cut during the turn both still measure its end,
/// from the running turn they name apart from the history. A snapshot cut after the end can't.
/// Either way the surviving calls and thoughts keep their identities.
#[test]
fn a_trim_and_a_snapshot_cut_leave_different_evidence() {
    let trace = Trace::answer(ORIGIN, false);
    let events = trace.until(END);
    let end = events.last().unwrap().clone();
    let start = events
        .iter()
        .position(|event| matches!(event, Event::TurnStarted { .. }))
        .unwrap();
    let measured = |t: &Transcript| {
        let Some(Item::TurnFinished { elapsed, .. }) = t.items().last() else {
            panic!("the turn ended last")
        };
        elapsed.map(|span| span.as_secs())
    };
    let thought_ids = |t: &Transcript| -> Vec<String> {
        t.items()
            .iter()
            .filter_map(|item| match item {
                Item::Thought {
                    key: FoldKey::Thought(id),
                    ..
                } => Some(id.clone()),
                _ => None,
            })
            .collect()
    };

    let mut trimmed = Transcript::default();
    for event in &events[..=start] {
        trimmed.apply(event.clone());
    }
    trimmed.apply(Event::ThoughtDelta {
        item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
        revision: crate::direct_agent::tests::next_revision(),
        replace: false,
        text: "x".repeat(MAX_ITEM_BYTES + 1),
    });
    assert!(trimmed.earlier_omitted());
    assert_eq!(shape(&trimmed), "T", "the premise: the start is gone");
    assert_eq!(thought_ids(&trimmed).len(), 1);
    trimmed.apply(end.clone());
    assert_eq!(measured(&trimmed), Some(48));

    // One long output just short of the bound goes, and the smaller calls after it stay.
    let failed = |t: &Transcript| {
        calls(t)
            .find(|call| call.id == "cat")
            .and_then(|call| call.outcome)
    };
    let mut kept = replayed(events[..=start].to_vec());
    // Pad the trace's first thought. An extra thought with a fresh
    // key would trim independently and leave the first thought behind.
    let mut first = events[start + 1].clone();
    let Event::ThoughtDelta { text, .. } = &mut first else {
        panic!("the turn begins with a thought")
    };
    text.push_str(&"x".repeat(MAX_ITEM_BYTES - 4_000));
    kept.apply(first);
    for event in &events[start + 2..] {
        kept.apply(event.clone());
        if matches!(event, Event::ToolCallFinished { id, .. } if id == "cat") {
            toggle(&mut kept, "cat");
            toggle(&mut kept, "history.md");
        }
    }
    assert!(!kept.earlier_omitted(), "the premise: nothing trimmed yet");
    kept.apply(prompt(&"x".repeat(4_000)));
    assert_eq!(shape(&kept), "rrrTrrrrrrrrrrxTxrxoTorxTREP");
    assert_eq!(failed(&kept), Some(ToolOutcome::Failed));
    let chosen = ["history.md"];
    assert_eq!(open_calls(&kept), chosen);

    let cut_into = |t: &mut Transcript, events: Vec<Event>, turn| {
        let Event::Snapshot(mut snapshot) = snapshot(events, turn, vec![]) else {
            unreachable!()
        };
        snapshot.earlier_omitted = true;
        t.apply(Event::Snapshot(snapshot));
    };
    let cut = |events, turn| {
        let mut t = Transcript::default();
        cut_into(&mut t, events, turn);
        t
    };
    let Event::Snapshot(running) = trace.snapshot(23_000) else {
        unreachable!()
    };
    let mut during = cut(running.transcript[start + 1..].to_vec(), running.turn);
    assert_eq!(failed(&during), Some(ToolOutcome::Failed));
    assert_eq!(open_calls(&during), ["cat"]);
    during.apply(end);
    assert_eq!(measured(&during), Some(48));
    let ids = thought_ids(&during);
    assert_eq!(ids.len(), 3);
    assert_eq!(ids, thought_ids(&replayed(running.transcript)));
    let after = cut(events[start + 1..].to_vec(), None);
    assert_eq!(measured(&after), None);
    cut_into(&mut kept, events[start + 1..].to_vec(), None);
    assert_eq!(failed(&kept), Some(ToolOutcome::Failed));
    assert_eq!(open_calls(&kept), chosen);
}

// ---- In the view ----------------------------------------------------------------------------------------------------

/// The heading while the failed command is tried again, and once the turn is over.
pub(super) const RETRY: &str = "13 reads · 2 commands · 1 failed";
const DONE: &str = "Worked for 48s · 1 failed command";

/// The example during the retry, below a reply that is taller than the pane.
fn retry_below_a_long_reply() -> Event {
    // Leave long_reply's usual key for the new answer after the retry.
    // Reusing it here would append that answer to the old one above the work.
    let mut earlier = long_reply(100);
    let Event::AssistantTextDelta { item_id, .. } = &mut earlier else {
        unreachable!()
    };
    *item_id = "earlier-reply".into();
    let mut events = vec![earlier];
    events.extend(Trace::answer(ORIGIN, false).until(23_000));
    as_snapshot(events)
}

impl Harness<'_> {
    /// Click the one heading that reads `words`, and check that it stays where it is as far as the transcript's
    /// bounds allow. A transcript that doesn't fill the pane stands at its bottom, so what opens there takes the spare
    /// space above and lifts the heading, and what closes gives it back (R-Q76YA).
    pub(super) fn click_work(&mut self, words: &str) {
        let (row, open) = self.work_row(words);
        let states = ["collapsed", "expanded"].map(|state| format!("{words}, {state}"));
        let (_, scrolled) = self.scroll();
        let before = self.row_bounds(&states[usize::from(open)]).top();
        self.click_drawer(row);
        assert_eq!(self.work_row(words), (row, !open));
        let after = self.row_bounds(&states[usize::from(!open)]).top();
        let (offset, scrolls) = self.scroll();
        if scrolled > px(0.) && scrolls > px(0.) {
            assert_eq!(after, before, "{words} stayed under the pointer");
        } else {
            assert_eq!(offset, px(0.), "nothing is scrolled out of sight for it");
            let astray = if open { before - after } else { after - before };
            assert!(astray <= px(0.), "{words} moved the wrong way: {astray:?}");
        }
    }

    /// The row of the heading that reads `words`, and whether its work is open.
    pub(super) fn work_row(&mut self, words: &str) -> (usize, bool) {
        let rows = self.rows();
        let at = rows
            .iter()
            .position(|row| matches!(&row.text, RowText::Work(summary) if summary.text() == words));
        let at = at.unwrap_or_else(|| panic!("no heading reads {words}: {rows:?}"));
        (at, rows[at].drawer.as_ref().unwrap().open)
    }

    fn at_bottom(&mut self) -> bool {
        let (offset, max) = self.scroll();
        offset == -max
    }
}

/// Why: the heading is all that a closed group leaves, so somebody who can't see it needs all of it too: what it
/// counts, that something failed, and that there is more to open (R-4J7VJ, R-R6TZG).
///
/// Spec: the heading is one label that reads its counts and failures and whether the work is open. It says what a
/// click does. A click opens the work and leaves the focus in the editor. Once the turn is over the same row reads the
/// turn's time, and it is still open.
#[gpui::test]
fn a_heading_names_its_state_counts_and_failures(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let trace = Trace::answer(ORIGIN, false);
    h.attach(trace.snapshot(23_000));
    h.choose();
    let named = |h: &mut Harness<'_>| {
        let rows = h.rows();
        let work = rows
            .iter()
            .find(|row| matches!(row.text, RowText::Work(_)))
            .unwrap();
        h.exposed(&control_id(DRAWER_ID, work.drawer.as_ref().unwrap()))
            .unwrap()
    };
    let label = |words: &str, state| (Some(gpui::Role::Label), Some(format!("{words}, {state}")));
    assert_eq!(named(&mut h), label(RETRY, "collapsed"));
    let at = h.row_bounds(&format!("{RETRY}, collapsed")).center();
    h.rest_on(at);
    advance(h.cx, crate::layers::HOVER_DELAY);
    let help =
        h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx));
    assert_eq!(help.unwrap().text.as_ref(), WORK_HELP);
    h.click_work(RETRY);
    assert!(h.editor_focused());
    assert_eq!(named(&mut h), label(RETRY, "expanded"));
    for event in &trace.until(END)[trace.until(23_000).len()..] {
        h.send(event.clone());
    }
    assert_eq!(named(&mut h), label(DONE, "expanded"));
}

/// GPUI snaps each edge to the display grid. Keep the advance fractional until the comparison.
fn check_column(actual: gpui::Pixels, expected: gpui::Pixels, what: &str) {
    assert!(
        (actual - expected).abs() <= px(1.),
        "{what} at {actual:?}, expected {expected:?}"
    );
}

/// A group can be the first thing in a turn, or interrupt two updates the user wants to scan together.
/// Every closed disclosure belongs at cell four and its label at six, even when the group changes what it says.
/// Reply bullets stay at zero and each line of prose starts at two, even after a reattach loses the turn start.
#[test]
fn work_leaves_the_reply_bullets_in_one_column() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let cell = h.read(|view, cx| {
            CellMetrics::measure(view.text_size(), cx)
                .unwrap()
                .char_width()
        });
        let check = |h: &mut Harness<'_>, labels: &[&str], replies: usize| {
            let frame = test_support::frame(h.cx);
            let left = node_bounds(&frame, TRANSCRIPT_ID).left() + px(8.);
            let texts = crate::session_list::tests::texts_within(&frame, TRANSCRIPT_ID);
            for (glyph, count, column) in [("●", replies, 0.), ("▸", labels.len(), 4.)] {
                let marks: Vec<_> = texts.iter().filter(|line| line.text == glyph).collect();
                assert_eq!(marks.len(), count, "{glyph}: {texts:?}");
                for mark in marks {
                    check_column(mark.bounds.left(), left + cell * column, glyph);
                }
            }
            for label in labels {
                let title = texts
                    .iter()
                    .find(|line| line.text == *label)
                    .unwrap_or_else(|| panic!("missing {label} in {texts:?}"));
                check_column(title.bounds.left(), left + cell * 6., label);
            }
            if replies == 2 {
                for line in ["First update", "Still looking", "Second update"] {
                    check_column(h.row_bounds(line).left(), left + cell * 2., line);
                }
            }
        };
        // Start with just the turn boundary, so there is no earlier prompt or reply to indent relative to.
        let mut trace = Trace::asked(ORIGIN, QUESTION);
        trace.events.retain(|(at, _)| *at >= START);
        trace.think(4_000, "Looking.");
        trace.reads(5_000..6_000, &["queue.md"]);
        trace.reply(7_000, "First update\nStill looking");
        trace.think(8_000, "Comparing.");
        trace.reply(9_000, "Second update");
        let trace = trace.finish(END, StopReason::EndTurn);
        h.attach(trace.snapshot(4_000));
        check(&mut h, &["Thinking"], 0);
        for event in &trace.until(6_000)[trace.until(4_000).len()..] {
            h.send(event.clone());
        }
        check(&mut h, &["1 read"], 0);
        for event in &trace.until(END)[trace.until(6_000).len()..] {
            h.send(event.clone());
        }
        check(&mut h, &["1 read", "Thinking details"], 2);
        assert!(!h.work_row("Thinking details · Turn 48s").1);
        let Event::Snapshot(mut cut) = trace.snapshot(END) else {
            unreachable!()
        };
        assert!(matches!(
            cut.transcript.remove(0),
            Event::TurnStarted { .. }
        ));
        cut.earlier_omitted = true;
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(Event::Snapshot(cut));
        check(&mut h, &["1 read · partial", "Thinking details"], 2);
    });
}

/// A width change can go unnoticed for a frame if the view uses the last measured table width. Look at the
/// first layout itself. Both drawers keep their local gutters, the guide crosses even the gap above the second
/// drawer, and a wrapped body uses all the remaining space without running past the right padding.
#[test]
fn an_open_group_reflows_as_one_on_resize_and_zoom() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let output = "The report contains a warning about the previous run and its results.";
        let mut failed = call_failed("check");
        let Event::ToolCallFinished {
            exit_code, body, ..
        } = &mut failed
        else {
            unreachable!()
        };
        *exit_code = Some(7);
        *body = Some(vec![ToolBody::Text {
            text: output.into(),
        }]);
        h.attach(as_snapshot(vec![
            running_command("check", "check", 1),
            failed,
            running_command("retry", "retry", 1),
        ]));
        h.choose();
        let summary = "2 commands · 1 failed";
        h.click_work(summary);
        assert!(h.rows()[1].drawer.as_ref().unwrap().open);
        h.click_drawer(1);
        assert!(!h.rows()[1].drawer.as_ref().unwrap().open);
        h.click_drawer(1);
        assert!(h.rows()[1].drawer.as_ref().unwrap().open);
        h.cx.simulate_resize(gpui::size(px(1000.), px(1100.)));
        h.resize(1000.);
        for (step, points) in [(0, 14), (14, crate::terminal::TextSize::MAX)] {
            h.cx.update(|_, cx| text_size::step(step, cx));
            settle(h.cx);
            assert_eq!(h.read(|view, _| view.text_size()).points(), points);
            let metrics = h.read(|view, cx| CellMetrics::measure(view.text_size(), cx).unwrap());
            let cell = metrics.char_width();
            for width in [900., 333., 320., 900.] {
                // A second draw could hide stale geometry. Enable recording before changing the width.
                let (frame, boxes, scale) = h.cx.update(|window, cx| {
                    window.set_driver_enabled(true);
                    h.pane.update(cx, |pane, cx| {
                        pane.width = px(width);
                        cx.notify();
                    });
                    window.refresh();
                    window.draw(cx).clear(cx);
                    (
                        window.driver_nodes().to_vec(),
                        test_support::painted_boxes(window),
                        window.scale_factor(),
                    )
                });
                settle(h.cx);
                let pane = node_bounds(&frame, VIEW_ID);
                assert_eq!(pane.size.width, px(width));
                let transcript = node_bounds(&frame, TRANSCRIPT_ID);
                let inset = px(width - 320.).min(cell * 4.);
                let origin = transcript.left() + px(8.) + inset;
                let rows: Vec<_> = frame
                    .iter()
                    .filter(|node| {
                        node.element_id
                            .as_ref()
                            .is_some_and(|id| id.starts_with(SELECTION_ID))
                    })
                    .map(|node| node.bounds)
                    .collect();
                let [heading, command, result, retry] = rows[..] else {
                    panic!("{rows:?}")
                };
                assert_eq!(heading.size.width, transcript.size.width);
                assert!(heading.size.height < metrics.line_height() * 2.);
                let label = |name: &str| {
                    frame
                        .iter()
                        .find(|node| node.label.as_deref() == Some(name))
                        .unwrap_or_else(|| panic!("missing {name} at {width}"))
                        .bounds
                };
                assert_eq!(label(&format!("{summary}, expanded")), heading);
                let body = label(output);
                check_column(body.left(), origin + cell * 5., output);
                check_column(body.right(), transcript.right() - px(8.), "output edge");
                if width == 320. {
                    assert!(
                        body.size.height > metrics.line_height() * 1.5,
                        "expected wrapped output"
                    );
                }
                let texts = crate::session_list::tests::texts_within(&frame, TRANSCRIPT_ID);
                for (glyph, x) in [("▾", origin), ("▾×", origin + cell), ("▸◔", origin + cell)]
                {
                    let mark = texts
                        .iter()
                        .find(|line| line.text == glyph)
                        .unwrap_or_else(|| panic!("missing {glyph}: {texts:?}"));
                    check_column(mark.bounds.left(), x, glyph);
                }
                assert!(
                    texts.iter().any(|line| line.text.contains("failed")
                        && heading.contains(&line.bounds.center()))
                );
                let stat = label("1 line · failed · exit 7");
                assert!(command.contains(&stat.center()));
                assert!(stat.right() <= transcript.right());
                let mut top = heading.bottom();
                for row in [command, result, retry] {
                    assert_eq!(row.top(), top);
                    let at = origin + (cell / 2.).floor();
                    assert!(
                        boxes.iter().any(|b| {
                            b.fill.is_some()
                                && b.bounds.size.width == px(1.).scale(scale)
                                && b.bounds.top() == row.top().scale(scale)
                                && b.bounds.bottom() == row.bottom().scale(scale)
                                && (b.bounds.left().as_f32() - at.scale(scale).as_f32()).abs()
                                    <= scale
                        }),
                        "no guide at {at:?} through {row:?}"
                    );
                    top = row.bottom();
                }
            }
        }
    });
}

/// Why: the failures are what a user must not miss, and a narrow pane at the largest text has room for little else
/// (R-F20D9). The real text system measures them (R-VE9DD).
///
/// Spec: as the pane gets narrower at the largest text, the heading first says one count for several, then cuts what
/// the work is, and only then says no more of the failures than how many. Those are in view in full at every width,
/// down to the pane's 320 px, on one line. What follows them, here a call that never finished, is whole through all of
/// that. Only then is it cut, and at last gone. A copy has the whole heading there, and not a line of what it holds.
#[test]
fn a_narrow_heading_keeps_its_failures_and_copies_everything() {
    let trace = Trace::answer(ORIGIN, false);
    let mut unfinished = trace.until(44_000);
    unfinished.push(running_command("late", "make", 1));
    unfinished.extend(trace.until(END).pop());
    for (event, words, states) in [
        (
            trace.snapshot(23_000),
            RETRY,
            &[
                ("13 reads · 2 commands", "1 failed", ""),
                ("15 calls", "1 failed", ""),
                ("…", "1 failed", ""),
            ][..],
        ),
        (
            trace.snapshot(END),
            DONE,
            &[
                ("Worked for 48s", "1 failed command", ""),
                ("…", "1 failed command", ""),
                ("Worked for 48s", "1 failed", ""),
                ("…", "1 failed", ""),
            ],
        ),
        (
            as_snapshot(unfinished),
            "Worked for 48s · 1 failed command · 1 unfinished",
            &[
                ("Worked for 48s", "1 failed command", "1 unfinished"),
                ("…", "1 failed command", "1 unfinished"),
                ("Worked for 48s", "1 failed", "1 unfinished"),
                ("…", "1 failed", "1 unfinished"),
                ("…", "1 failed", "…"),
                ("…", "1 failed", ""),
            ],
        ),
    ] {
        // new_app() would replace the real text system with GPUI's fixed advances.
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.attach(event);
            h.minimum_pane();
            h.cx.simulate_resize(gpui::size(px(1600.), px(560.)));
            h.cx.update(|_, cx| text_size::step(14, cx));
            settle(h.cx);
            let size = h.read(|view, _| view.text_size());
            assert_eq!(size.points(), crate::terminal::TextSize::MAX);
            let metrics = h.read(|_, cx| CellMetrics::measure(size, cx).unwrap());
            let height = metrics.line_height();
            let mut seen = Vec::new();
            for width in (32..=140).rev() {
                h.pane.update(h.cx, |pane, cx| {
                    pane.width = px(width as f32 * 10.);
                    cx.notify();
                });
                settle(h.cx);
                let frame = test_support::frame(h.cx);
                let bounds = frame
                    .iter()
                    .find(|node| node.label.as_deref() == Some(&format!("{words}, collapsed")))
                    .expect("the whole heading is named")
                    .bounds;
                assert!(bounds.size.height < height * 2., "{width}: {bounds:?}");
                let texts: Vec<_> = frame
                    .iter()
                    .flat_map(|node| &node.texts)
                    .filter(|text| bounds.contains(&text.bounds.center()))
                    .collect();
                let failed = texts
                    .iter()
                    .find(|text| text.text.contains("failed"))
                    .unwrap_or_else(|| panic!("{width}: {texts:?}"));
                assert!(
                    failed.visible_bounds.size.width + px(0.5) >= failed.bounds.size.width,
                    "{width}: {failed:?}"
                );
                // What is left beside the disclosure mark, the dots and the failures.
                let name = texts
                    .iter()
                    .find(|text| {
                        let text = text.text.trim();
                        text != "▸" && !text.starts_with('·') && !text.contains("failed")
                    })
                    .unwrap_or_else(|| panic!("{width}: {texts:?}"));
                let mark = texts.iter().find(|text| text.text == "▸").unwrap();
                let cell = metrics.char_width();
                let inset = px(width as f32 * 10. - 320.).min(cell * 4.);
                let start = bounds.left() + px(8.) + inset;
                check_column(mark.bounds.left(), start, words);
                check_column(name.bounds.left(), start + cell * 2., words);
                let or_cut = |text: &str| {
                    let text = if text.ends_with('…') { "…" } else { text };
                    text.to_owned()
                };
                // A short remainder can be the ellipsis alone, so it is known by its place and not by its dot.
                let trail: Vec<_> = texts
                    .iter()
                    .filter(|text| text.bounds.left() >= failed.bounds.right() - px(0.5))
                    .collect();
                for text in &trail {
                    assert!(
                        text.visible_bounds.size.width + px(0.5) >= text.bounds.size.width,
                        "{width}: {text:?}"
                    );
                }
                let trail: String = trail.iter().map(|text| text.text.as_ref()).collect();
                let state = (
                    or_cut(&name.text),
                    failed.text.to_string(),
                    or_cut(trail.trim_start_matches([' ', '·'])),
                );
                if seen.last() != Some(&state) {
                    seen.push(state);
                }
            }
            let expected: Vec<_> = states
                .iter()
                .map(|(name, failed, trail)| {
                    (
                        (*name).to_owned(),
                        (*failed).to_owned(),
                        (*trail).to_owned(),
                    )
                })
                .collect();
            assert_eq!(seen, expected);
            let heading = format!("{words}, collapsed");
            let view = test_support::bounds(h.cx, super::super::view::TRANSCRIPT_ID);
            let above = view.top() - h.row_bounds(&heading).top();
            h.wheel(f32::from(above));
            settle(h.cx);
            let from = h.row_bounds(&heading).center();
            super::drag_rows(&mut h, from, from + gpui::point(px(40.), px(0.)));
            assert_eq!(h.clipboard_text().as_deref(), Some(words));
        });
    }
}

/// The whole URL fits, but the line count beside it doesn't. A click on the URL must open the drawer
/// so the reader can see the rest of the row before following the link. The same cut must leave
/// the count out of a drag from the heading's blank margin to the end of the URL (R-Z6HX9).
#[test]
fn a_click_on_a_visible_url_beside_a_cut_stat_opens_the_drawer() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let url = "https://x.io";
        h.attach(snapshot(
            vec![running_command("cmd", url, 1000)],
            None,
            vec![],
        ));
        h.minimum_pane();
        // Give the work part of its inset while leaving the drawer as little room as at the floor.
        h.pane.update(h.cx, |pane, cx| {
            pane.width = px(340.);
            cx.notify();
        });
        h.present();
        h.click_work("1 command");
        let frame = test_support::frame(h.cx);
        let texts: Vec<_> = frame.iter().flat_map(|node| &node.texts).collect();
        let title = texts.iter().find(|text| text.text.contains(url)).unwrap();
        assert!(!title.text.contains('…'));
        assert!(title.visible_bounds.size.width + px(0.5) >= title.bounds.size.width);
        assert!(
            texts
                .iter()
                .any(|text| text.text.starts_with('…') && text.text.ends_with("running")),
            "{texts:?}"
        );
        // Even with the short "run " prefix the middle of the painted title is inside the URL.
        let at = title.bounds.center();
        let heading = h.row_bounds("1 command, expanded");
        let view = test_support::bounds(h.cx, super::super::view::TRANSCRIPT_ID);
        let from = gpui::point(view.left() + px(2.), heading.center().y);
        h.rest_on(from);
        let end = h
            .read(|view, _| view.selection_point(1, 0, "run https://x.io".len()))
            .unwrap();
        super::drag_rows(&mut h, from, end);
        assert_eq!(
            h.clipboard_text().as_deref(),
            Some("1 command\nrun https://x.io")
        );
        assert!(!h.rows()[1].drawer.as_ref().unwrap().open);
        h.rest_on(at);
        assert!(!h.points_at(1));
        h.click_at(at);
        assert_eq!(h.cx.opened_url(), None);
        assert!(h.rows()[1].drawer.as_ref().unwrap().open);
        let on = h.link_point(1, 0);
        h.rest_on(on);
        assert!(h.points_at(1));
        h.click_at(on);
        assert_eq!(h.cx.opened_url().as_deref(), Some("https://x.io/"));
    });
}

/// The blank margin beside the work still belongs to its row. A reader can open both levels
/// there, keep reading the same output as a reply arrives and the stream reconnects, then
/// close the work from the far side of the row (R-W4Y0S, R-Q76YA).
#[gpui::test]
fn the_whole_row_opens_work_and_reattach_keeps_the_reader_in_it(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let command = running_command("cmd", "make", 5);
    h.attach(snapshot(vec![command.clone()], None, vec![]));
    h.choose();
    let view = test_support::bounds(h.cx, super::super::view::TRANSCRIPT_ID);
    let left = view.left() + px(2.);
    let heading = h.row_bounds("1 command, collapsed");
    h.click_at(gpui::point(left, heading.center().y));
    assert_eq!(h.work_row("1 command"), (0, true));
    let title = h.row_bounds("run make");
    h.click_at(gpui::point(left, title.center().y));
    assert!(h.rows()[1].drawer.as_ref().unwrap().open);
    let reply = long_reply(100);
    h.send(reply.clone());
    assert!(!h.at_bottom());
    let output = h.row_bounds("out 1");
    assert!(view.contains(&output.center()));
    h.fake().drop_proven_link();
    settle(h.cx);
    assert!(
        !h.read(|view, _| view.is_live()),
        "the first stream must have ended"
    );
    h.attach(snapshot(vec![command, reply], None, vec![]));
    assert!(
        h.read(|view, _| view.is_live()),
        "the snapshot must have arrived"
    );
    assert_eq!(h.row_bounds("out 1"), output);
    assert!(!h.read(|view, _| view.following()));
    let heading = h.row_bounds("1 command, expanded");
    // The outer eight pixels now belong to the transcript scrollbar.
    h.click_at(gpui::point(view.right() - px(10.), heading.center().y));
    assert_eq!(h.work_row("1 command"), (0, false));
}

/// Why: closing a group takes rows away, so what was above can move under a pointer that never did, and the second
/// click of a double-click would then open a link nobody aimed at (R-NFHM0, R-Z6HX9).
///
/// Spec: with open work of 40 reads at the end of a transcript of links, closing the work, or the group of reads in
/// it, puts a link under the pointer. It isn't hovered, and a click there opens nothing. Once the pointer moves it is a
/// link like any other.
#[gpui::test]
fn toggling_a_group_holds_back_the_link_it_moves(cx: &mut TestAppContext) {
    for inner in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let links = (1..=100).map(|n| format!("https://example.com/{n}\n"));
        let mut events = vec![Event::AssistantTextDelta {
            item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: links.collect(),
        }];
        for n in 0..40 {
            let id = format!("r{n}");
            events.extend([running_read(&id), read_finished(&id)]);
        }
        h.attach(snapshot(events, None, vec![]));
        h.open_work();
        let (work, _) = h.work_row("40 reads");
        h.click_drawer(work + 1);
        let name = ["40 reads, expanded", "40 reads"][usize::from(inner)];
        let view = test_support::bounds(h.cx, super::super::view::TRANSCRIPT_ID);
        let up = view.top() - h.row_bounds(name).top();
        h.wheel(f32::from(up));
        settle(h.cx);
        let head = h.row_bounds(name);
        let at = gpui::point(view.left() + px(80.), head.center().y);
        h.rest_on(at);
        h.click_at(at);
        assert!(
            !h.rows()[work + usize::from(inner)]
                .drawer
                .as_ref()
                .unwrap()
                .open
        );
        let under = h.read(|view, _| (0..100).find(|&row| view.links.on_link(row, at)));
        let under = under.expect("the premise: a link moved under the pointer");
        assert!(!h.points_at(under));
        h.click_at(at);
        assert_eq!(h.cx.opened_url(), None, "inner: {inner}");
        let moved = at + gpui::point(px(2.), px(0.));
        h.rest_on(moved);
        assert!(h.points_at(under));
        h.click_at(moved);
        assert!(h.cx.opened_url().is_some());
        app.quit();
    }
}

/// A running command can grow without adding any rows to its preview. The drawer
/// must still show the new output. After success, even a drawer expanded before
/// the finish must tell the reader that collapsing it will show the start.
#[gpui::test]
fn a_running_command_previews_the_latest_output_until_it_succeeds(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.resize(700.);
    h.attach(snapshot(
        vec![running_command("x", "make", 13)],
        None,
        vec![],
    ));
    h.open_work();
    assert!(!h.rows()[1].drawer.as_ref().unwrap().open);
    h.click_drawer(1);
    let rows = h.rows();
    assert_eq!(rows.len(), 15);
    assert_eq!(rows[2].text, RowText::App("… 1 earlier line".into()));
    assert_eq!(rows[3].text, RowText::Host("out 2".into()));
    assert_eq!(rows[14].text, RowText::Host("out 13".into()));

    let Event::ToolCallStarted { body, .. } = running_command("x", "make", 15) else {
        unreachable!()
    };
    h.send(Event::ToolCallUpdated {
        id: "x".into(),
        title: None,
        locations: None,
        body: Some(body),
        diff_totals: None,
        omitted_parts: 0,
    });
    let rows = h.rows();
    assert_eq!(rows.len(), 15);
    assert_eq!(rows[2].text, RowText::App("… 3 earlier lines".into()));
    assert_eq!(rows[3].text, RowText::Host("out 4".into()));
    assert_eq!(rows[14].text, RowText::Host("out 15".into()));
    h.click_drawer(2);
    let check_help = |h: &mut Harness<'_>, index: usize, label: &str, help: &str| {
        // Leave the clicked row first. A stationary pointer can otherwise
        // keep help dismissed even after the label changes under it.
        let output = h.row_bounds("out 8").center();
        h.rest_on(output);
        let rows = h.rows();
        assert_eq!(rows.len(), 18);
        assert_eq!(rows[index].text, RowText::App(label.into()));
        let at = h.row_bounds(label).center();
        assert!(test_support::bounds(h.cx, TRANSCRIPT_ID).contains(&at));
        h.rest_on(at);
        advance(h.cx, crate::layers::HOVER_DELAY);
        let tip =
            h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx));
        assert_eq!(tip.unwrap().text.as_ref(), help);
    };
    check_help(
        &mut h,
        2,
        "Show last 12 lines",
        "Show only the last 12 lines",
    );
    h.send(read_finished("x"));
    check_help(
        &mut h,
        17,
        "Show first 12 lines",
        "Show only the first 12 lines",
    );
    h.click_drawer(17);
    let rows = h.rows();
    assert_eq!(rows.len(), 15);
    assert_eq!(rows[2].text, RowText::Host("out 1".into()));
    assert_eq!(rows[13].text, RowText::Host("out 12".into()));
    assert_eq!(rows[14].text, RowText::App("… 3 more lines".into()));
}

/// The last lines stay at the bottom in a short transcript, so opening an
/// earlier line can put its link directly under the pointer. A double-click
/// must leave it alone until the pointer moves (R-NFHM0).
#[gpui::test]
fn opening_earlier_lines_holds_back_the_link_under_the_pointer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.resize(700.);
    let command = Event::ToolCallStarted {
        diff_totals: None,
        omitted_parts: 0,
        started_at_ms: None,
        id: "x".into(),
        kind: ToolKind::Execute,
        title: "command".into(),
        locations: vec![],
        body: vec![ToolBody::Text {
            text: (1..=13)
                .map(|n| format!("https://example.com/{n}"))
                .collect::<Vec<_>>()
                .join("\n"),
        }],
    };
    h.attach(snapshot(vec![command, call_failed("x")], None, vec![]));
    h.open_work();
    let control = h.row_bounds("… 1 earlier line");
    let at = gpui::point(h.link_point(3, 0).x, control.center().y);
    h.rest_on(at);
    h.click_at(at);
    assert_eq!(h.rows()[2].text, RowText::App("Show last 12 lines".into()));
    assert!(
        h.read(|view, _| view.links.on_link(3, at)),
        "the first address took the control's place"
    );
    assert!(!h.points_at(3));
    h.click_at(at);
    assert_eq!(h.cx.opened_url(), None);
    let moved = at + gpui::point(px(2.), px(0.));
    h.rest_on(moved);
    assert!(h.points_at(3));
    h.click_at(moved);
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://example.com/1"));
}

/// Why: the first line that `… N more lines` was hiding is drawn exactly where the control was. If that line is an
/// address, the second click of a double-click on the control would open it (R-NFHM0, R-Z6HX9).
///
/// Spec: in an open call that prints 20 addresses, read from the top of a long transcript, a click on `… 8 more lines`
/// puts the 13th address under the pointer. It isn't hovered, and a second click there opens nothing. Once the pointer
/// moves it is a link like any other.
#[gpui::test]
fn showing_every_line_holds_back_the_link_that_takes_its_place(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let address = |n: u32| format!("https://example.com/{n}");
    let command = Event::ToolCallStarted {
        diff_totals: None,
        omitted_parts: 0,
        started_at_ms: None,
        id: "x".into(),
        kind: ToolKind::Execute,
        title: "command".into(),
        locations: vec![],
        body: vec![ToolBody::Text {
            text: (1..=20).map(address).collect::<Vec<_>>().join("\n"),
        }],
    };
    h.attach(snapshot(
        vec![command, read_finished("x"), long_reply(100)],
        None,
        vec![],
    ));
    h.open_work();
    h.wheel(100_000.);
    settle(h.cx);
    h.click_drawer(1);
    // The work's heading, the call's, and twelve lines come before the control.
    let control = 14;
    let row = h.row_bounds("… 8 more lines");
    // The twelfth address starts in the same column as the thirteenth at any work inset.
    let at = gpui::point(h.link_point(control - 1, 0).x, row.center().y);
    h.rest_on(at);
    h.click_at(at);
    assert!(
        h.read(|view, _| view.links.on_link(control, at)),
        "the premise: a line took the control's place"
    );
    assert!(!h.points_at(control));
    h.click_at(at);
    assert_eq!(h.cx.opened_url(), None);
    let moved = at + gpui::point(px(2.), px(0.));
    h.rest_on(moved);
    assert!(h.points_at(control));
    h.click_at(moved);
    assert_eq!(h.cx.opened_url(), Some(address(13)));
}

/// Why: a user opens the work to read it, and the next output would scroll it out of sight while they do. It has to
/// stay until they say that they want to see the newest rows, and saying so must not close it (R-Q76YA).
///
/// Spec: at the bottom of a long transcript, opening the work leaves its heading where it is. Output that arrives then
/// moves nothing and is counted. End in the transcript, the pill, a prompt, `/clear` and a scroll down to the bottom
/// each bring back the newest rows and keep them in view from then on, with the work still open. The pill covers part
/// of the open heading here, so a click on it must not reach the heading too.
#[gpui::test]
fn opening_work_stops_following_until_the_user_goes_to_the_newest_rows(cx: &mut TestAppContext) {
    type Act = fn(&mut Harness<'_>);
    let acts: [(&str, Act); 5] = [
        // The pill is a stop of its own between the editor and the transcript.
        ("End", |h| keys(h.cx, "shift-tab shift-tab end")),
        ("the pill", |h| click(h.cx, NEW_LINES_ID)),
        ("a prompt", |h| h.submit("next")),
        ("/clear", |h| {
            h.send(turn_one_done());
            h.submit("/clear");
        }),
        ("a scroll", |h| h.wheel(-100_000.)),
    ];
    for (name, act) in acts {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(retry_below_a_long_reply());
        h.choose();
        assert!(h.at_bottom(), "the premise: it follows");
        h.click_work(RETRY);
        let (offset, _) = h.scroll();
        h.send(long_reply(60));
        assert_eq!(h.scroll().0, offset, "{name}");
        assert_eq!(h.pill().as_deref(), Some("↓ 60 new lines"), "{name}");
        act(&mut h);
        settle(h.cx);
        assert!(h.at_bottom(), "{name}");
        assert_eq!(h.pill(), None, "{name}");
        h.send(three_line_notice());
        assert!(h.at_bottom(), "{name} follows again");
        assert_eq!(h.pill(), None, "{name}");
        // The heading reads differently once the turn is over, which it has to be for `/clear`.
        let open: Vec<_> = h
            .rows()
            .iter()
            .filter(|row| matches!(row.text, RowText::Work(_)))
            .map(|row| row.drawer.as_ref().unwrap().open)
            .collect();
        assert_eq!(open, [true], "{name} leaves the work open");
        app.quit();
    }
}

/// Why: End in the prompt goes to the end of its line. Someone who writes while they read the work must not lose their
/// place for it. In the transcript it asks for the newest rows, also when they are all in view already and nothing
/// moves (R-Q76YA).
///
/// Spec: with open work in a transcript that fits the pane, End in the editor changes nothing: a long reply after it
/// stays below and is counted. End on the transcript's stop makes the view follow such a reply.
#[gpui::test]
fn end_in_the_editor_leaves_the_reader_in_the_work(cx: &mut TestAppContext) {
    for (press, follows) in [("end", false), ("shift-tab end", true)] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(Trace::answer(ORIGIN, false).snapshot(23_000));
        h.choose();
        h.click_work(RETRY);
        assert_eq!(h.scroll().1, px(0.), "the premise: all of it fits");
        assert!(h.editor_focused());
        keys(h.cx, press);
        h.send(long_reply(100));
        assert!(h.scroll().1 > px(0.), "the premise: it no longer fits");
        assert_eq!(h.at_bottom(), follows, "{press}");
        let pill = (!follows).then_some("↓ 100 new lines");
        assert_eq!(h.pill().as_deref(), pill, "{press}");
        app.quit();
    }
}

/// Why: following stops for the work the user reads. Once they close it, or it is gone, a view that shows the newest
/// row has to keep showing it as it always did (R-Q76YA).
///
/// Spec: in a transcript that fits the pane, a long reply is followed after the user closes the work they opened, and
/// after a reattach whose snapshot no longer has any of it.
#[gpui::test]
fn closing_or_losing_the_work_brings_back_the_bottom_rule(cx: &mut TestAppContext) {
    for closed in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(Trace::answer(ORIGIN, false).snapshot(23_000));
        h.click_work(RETRY);
        assert!(h.read(|view, _| view.transcript().inspecting()));
        if closed {
            h.click_work(RETRY);
        } else {
            h.fake().drop_proven_link();
            settle(h.cx);
            h.attach(snapshot(vec![prompt("Something else")], None, vec![]));
        }
        assert!(!h.read(|view, _| view.transcript().inspecting()));
        h.send(long_reply(100));
        assert!(h.scroll().1 > px(0.), "the premise: it no longer fits");
        assert!(h.at_bottom(), "closed: {closed}");
        assert_eq!(h.pill(), None);
        app.quit();
    }
}

/// Why: a pill over rows the user can see is noise, and one that then keeps counting them is wrong (R-Q76YA). The view
/// asks for a second frame when the rows turn out not to be in sight. If it ever asks when they are, it redraws
/// forever, and this test hangs instead of failing.
///
/// Spec: with open work in a transcript that fits the pane, three lines that arrive below it and fit too draw no pill.
/// A long reply after them does, and counts its own rows alone.
#[gpui::test]
fn output_in_sight_below_open_work_is_not_new(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(Trace::answer(ORIGIN, false).snapshot(23_000));
    h.click_work(RETRY);
    h.send(three_line_notice());
    assert_eq!(h.scroll().1, px(0.), "the premise: all of it fits");
    assert_eq!(h.pill(), None);
    h.send(long_reply(100));
    assert_eq!(h.scroll().0, px(0.));
    assert_eq!(h.pill().as_deref(), Some("↓ 100 new lines"));
}

/// Why: a user opens running work to copy an error out of it, and the agent doesn't wait for them. Each call it starts
/// rewords the heading above the rows they are selecting, which moves none of them (R-NZ6AQ).
///
/// Spec: in open work, a drag over the failed command's output copies it although a call starts before the button is
/// released. More calls leave it selected. Closing the work doesn't.
#[gpui::test]
fn a_selection_in_open_work_outlasts_the_calls_that_reword_its_heading(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(Trace::answer(ORIGIN, false).snapshot(23_000));
    h.choose();
    h.click_work(RETRY);
    let count = |h: &mut Harness<'_>| h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
    let from = h.row_bounds("cat: latest.log: No such file or directory");
    let to = gpui::point(from.right() - px(1.), from.bottom() - px(1.));
    let from = from.origin + gpui::point(px(1.), px(1.));
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    h.send(running_read("another"));
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    let copied = h.clipboard_text().unwrap();
    assert!(copied.contains("No such file or directory"), "{copied:?}");
    h.send(running_command("make", "make", 1));
    let (heading, _) = h.work_row("14 reads · 3 commands · 1 failed");
    let writes = count(&mut h);
    h.copy_key();
    assert_eq!(count(&mut h), writes + 1);
    assert_eq!(h.clipboard_text().as_ref(), Some(&copied));
    h.click_drawer(heading);
    let writes = count(&mut h);
    h.copy_key();
    assert_eq!(count(&mut h), writes);
}

/// A live heading keeps its control identity when a late failure changes its
/// words. Retiring the drag's text must not turn release into an expansion.
#[gpui::test]
fn losing_the_dragged_summary_does_not_open_the_group(cx: &mut TestAppContext) {
    for move_first in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(snapshot(
            vec![
                running_command("c1", "make", 2),
                prompt("Go on"),
                long_reply(1),
            ],
            None,
            vec![],
        ));
        h.choose();
        let heading = h.row_bounds("1 command, collapsed");
        let from = heading.center();
        let to = from + gpui::point(px(12.), px(0.));
        let writes = h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
        h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        if move_first {
            h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
            assert!(h.read(|view, _| view.selected_rows().is_some()));
        }
        h.send(call_failed("c1"));
        if !move_first {
            h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        }
        assert!(
            h.row_bounds("1 command · 1 failed, collapsed")
                .contains(&to)
        );
        assert!(h.read(|view, _| view.selected_rows().is_none()));
        h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert!(!h.work_row("1 command · 1 failed").1);
        assert_eq!(
            h.cx.update(|_, cx| crate::components::clipboard_writes(cx)),
            writes
        );
    }
}

/// Why: what a heading says can change long after its first call, and then it is no longer the text the user selected
/// (R-9AFFA, R-NZ6AQ). It also isn't new output.
///
/// Spec: a selection from a closed heading to a later row goes when a call in the work fails after the next prompt, and
/// when the turn ends. The heading then says so. No row is added and no pill shows.
#[gpui::test]
fn a_late_failure_changes_the_heading_and_drops_its_selection(cx: &mut TestAppContext) {
    let late = vec![
        running_command("c1", "make", 2),
        prompt("Go on"),
        long_reply(1),
    ];
    let trace = Trace::answer(ORIGIN, false);
    let ends = trace.until(END).pop().unwrap();
    for (before, words, last, event, after) in [
        (
            snapshot(late, None, vec![]),
            "1 command",
            "line 1",
            call_failed("c1"),
            "1 command · 1 failed",
        ),
        (
            trace.snapshot(END - 1),
            "15 reads · 4 commands · 2 tool calls · 1 failed",
            "The queue entry is out of date. The latest build has all checks passing.",
            ends,
            DONE,
        ),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(before);
        h.choose();
        let rows = h.rows().len();
        h.drag_rows(&format!("{words}, collapsed"), last);
        let copied = h.clipboard_text().unwrap();
        assert!(copied.starts_with(&format!("{words}\n")), "{copied:?}");
        let count =
            |h: &mut Harness<'_>| h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
        let writes = count(&mut h);
        h.copy_key();
        assert_ne!(count(&mut h), writes, "the premise: it is still selected");
        let writes = count(&mut h);
        h.send(event);
        assert!(!h.work_row(after).1);
        assert_eq!(h.rows().len(), rows);
        assert_eq!(h.pill(), None);
        h.copy_key();
        assert_eq!(count(&mut h), writes);
        app.quit();
    }
}

/// Why: a user who scrolled up during a long turn must neither be moved nor be told of new lines each time the heading
/// far below them counts another call (R-Q76YA). The heading is one row however much is in it.
///
/// Spec: scrolled up above the closed work of a running turn, the rest of that turn's work, 31 calls and thoughts in
/// all, moves nothing and leaves the pill at Latest. The answer's two rows are the first new lines, and the turn's end
/// adds none.
#[gpui::test]
fn live_work_below_a_scrolled_up_reader_is_never_new_output(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(retry_below_a_long_reply());
    h.choose();
    keys(h.cx, "shift-pageup");
    let (offset, _) = h.scroll();
    let seen = h.first_line_seen();
    let trace = Trace::answer(ORIGIN, false);
    let rest = &trace.until(END)[trace.until(23_000).len()..];
    let answer = rest
        .iter()
        .position(|event| matches!(event, Event::AssistantTextDelta { .. }))
        .unwrap();
    let (work, answer) = rest.split_at(answer);
    for event in work {
        h.send(event.clone());
        assert_eq!(h.scroll().0, offset);
        assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
    }
    for event in answer {
        h.send(event.clone());
    }
    assert_eq!(h.first_line_seen(), seen);
    let rows = h.rows();
    let (heading, _) = h.work_row(DONE);
    let new = rows.len() - heading - 1;
    assert_eq!(h.pill(), Some(format!("↓ {new} new lines")));
}

/// Why: a long turn trims its oldest items while the user reads its work, has half a sentence in the editor and is
/// asked for permission. Losing the work they read must not touch any of the rest (R-N40W8, R-9AFFA).
///
/// Spec: with the work open, a draft and a dictation in progress, a trim that takes all of the work keeps the draft,
/// the dictation and the request with its details, and an answer still goes to that request. The heading that is left
/// is a closed one for what came after.
#[gpui::test]
fn a_trim_of_open_work_leaves_the_draft_and_the_request_alone(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(Trace::answer(ORIGIN, false).snapshot(23_000));
    h.choose();
    h.type_in("then also");
    h.click_work(RETRY);
    h.send(Event::PermissionRequested(permission(ORIGIN + 23_000)));
    h.present();
    h.show_recording(Recording::HandsFree);
    let asked = h.painted().1;
    let asked = asked.iter().filter(|name| name.contains("events.log"));
    let asked = asked.count();
    // The first thought still joins the open work, so it takes enough of them to push that one out as well.
    for n in 0..12 {
        h.send(heavy_thought(n));
        h.send(tagged_reply(n));
    }
    assert!(h.read(|view, _| view.transcript().work_of("cat").is_none()));
    assert!(!h.read(|view, _| view.transcript().inspecting()));
    let details = h.painted().1;
    let details = details.iter().filter(|name| name.contains("events.log"));
    // The open work named the command once itself, as the call it is about.
    assert_eq!(details.count(), asked - 1);
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("then also")
    );
    assert!(h.has_element("voice-elapsed"));
    advance(h.cx, ASK_GUARD);
    h.click_option(0);
    assert_eq!(h.sent(), [answered("events", "o-once")]);
}

/// Why: a table keeps its own place sideways and its heading in view, by row (R-PW8TS). Rows that appear below it when
/// the user opens the work must not reset either.
///
/// Spec: with a wide table panned and scrolled until its heading is pinned, opening the work below it leaves the
/// heading pinned at the same place and the cells where they were.
#[gpui::test]
fn opening_work_leaves_a_panned_table_and_its_pinned_heading_alone(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let columns = |cell: &dyn Fn(usize) -> String| {
        let cells: Vec<String> = (0..14).map(cell).collect();
        format!("| {} |\n", cells.join(" | "))
    };
    let mut table = columns(&|n| format!("Title {n}")) + &columns(&|_| "---".into());
    for row in 0..30 {
        table += &columns(&|n| format!("cell{row}x{n}"));
    }
    let mut events = vec![Event::AssistantTextDelta {
        item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
        revision: crate::direct_agent::tests::next_revision(),
        replace: false,
        observed_at_ms: None,
        text: table,
    }];
    events.extend(Trace::answer(ORIGIN, false).until(23_000));
    h.attach(as_snapshot(events));
    let place = |h: &mut Harness<'_>, name: &str| {
        let nodes = test_support::frame(h.cx);
        let node = nodes
            .iter()
            .find(|node| node.label.as_deref() == Some(name));
        node.unwrap_or_else(|| panic!("nothing is named {name:?}"))
            .bounds
    };
    let cell = "Title 5: cell25x5";
    let before = place(&mut h, cell).left();
    let over = place(&mut h, cell).center();
    h.cx.simulate_event(gpui::ScrollEvent {
        position: over,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(-60.), px(0.))),
        ..Default::default()
    });
    settle(h.cx);
    let view = test_support::bounds(h.cx, super::super::view::TRANSCRIPT_ID);
    let (cells, heading) = (place(&mut h, cell), place(&mut h, "Title 5"));
    assert!(cells.left() < before, "the premise: it is panned");
    assert_eq!(heading.top(), view.top(), "the premise: it is pinned");
    h.click_work(RETRY);
    assert_eq!(place(&mut h, cell), cells);
    assert_eq!(place(&mut h, "Title 5"), heading);
}
