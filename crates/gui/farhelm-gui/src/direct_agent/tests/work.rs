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
//! - A failed command has its output but no exit code, because the stream has no field for one.
//! - Two more thoughts, before the retry and between the subagent calls, check that a thought never divides the work.
//!   What the reads return is made up.
//!
//! The tests below pin what a snapshot, a live stream and a trim leave to work from, and which drawers start open.
//! They read items and folds, never rows, so they hold however the rows are drawn.

use farhelm_proto::direct_agent::{
    ActiveTurn, DirectAgentOutput as Event, NoticeKind, PermissionOutcome, PermissionRequest,
    StopReason, ToolBody, ToolKind, ToolOutcome,
};

use super::super::transcript::{Answer, FoldKey, Item, MAX_ITEM_BYTES, ToolCall, Transcript};
use super::{snapshot, three_way_ask};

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
        self.push(at, Event::ThoughtDelta { text: text.into() });
    }

    fn reply(&mut self, at: u64, text: &str) {
        self.push(
            at,
            Event::AssistantTextDelta {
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
const ORIGIN: u64 = 1_000_000;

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
/// `A`nswered request, `N`otice, `E`nd, and `r`ead, `x` for a command or `o`ther call.
fn shape(t: &Transcript) -> String {
    t.items()
        .iter()
        .map(|item| match item {
            Item::Prompt { .. } => 'P',
            Item::TurnStarted { .. } => 'S',
            Item::Thought { .. } => 'T',
            Item::Reply { .. } => 'R',
            Item::Permission { .. } => 'A',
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

/// Why: folding the work must not lose a choice the user made about one call in it.
///
/// Spec: with no choice made, the failure and the two calls of no known kind are open once the turn is over. Closing
/// the failed command and opening a read during the retry outlasts the turn's end and a reattach.
#[test]
fn a_choice_made_during_the_retry_outlasts_the_turn_and_a_reattach() {
    let trace = Trace::answer(ORIGIN, false);
    let events = trace.until(END);
    let untouched = replayed(events.clone());
    assert_eq!(
        open_calls(&untouched),
        ["cat", "review-queue", "review-build"]
    );
    let during = trace.until(23_000).len();
    let mut t = replayed(events[..during].to_vec());
    assert_eq!(open_calls(&t), ["cat", "tail"], "the failure and its retry");
    toggle(&mut t, "cat");
    toggle(&mut t, "history.md");
    for event in &events[during..] {
        t.apply(event.clone());
    }
    let chosen = ["history.md", "review-queue", "review-build"];
    assert_eq!(open_calls(&t), chosen);
    t.apply(trace.snapshot(END));
    assert_eq!(open_calls(&t), chosen);
}

/// Why: a heading may only claim a time or a turn it can still prove. The two ways to lose the oldest history don't
/// leave the same evidence behind.
///
/// Spec: once the turn's start is gone, a local trim and a snapshot cut during the turn both still measure its end,
/// from the running turn they name apart from the history. A snapshot cut after the end can't. The trim keeps naming
/// an earlier thought's turn, whereas a thought cut from its start belongs to no turn. Either way the calls that are
/// left keep their outcomes and the choices the user made about them.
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
    let turns = |t: &Transcript| -> Vec<Option<u64>> {
        t.items()
            .iter()
            .filter_map(|item| match item {
                Item::Thought {
                    key: FoldKey::Thought { turn, .. },
                    ..
                } => Some(turn.map(|turn| turn.turn)),
                _ => None,
            })
            .collect()
    };

    let mut trimmed = Transcript::default();
    for event in &events[..=start] {
        trimmed.apply(event.clone());
    }
    trimmed.apply(Event::ThoughtDelta {
        text: "x".repeat(MAX_ITEM_BYTES + 1),
    });
    assert!(trimmed.earlier_omitted());
    assert_eq!(shape(&trimmed), "T", "the premise: the start is gone");
    assert_eq!(turns(&trimmed), [Some(1)]);
    trimmed.apply(end.clone());
    assert_eq!(measured(&trimmed), Some(48));

    // One long output just short of the bound goes, and the smaller calls after it stay.
    let failed = |t: &Transcript| {
        calls(t)
            .find(|call| call.id == "cat")
            .and_then(|call| call.outcome)
    };
    let mut kept = replayed(events[..=start].to_vec());
    kept.apply(Event::ThoughtDelta {
        text: "x".repeat(MAX_ITEM_BYTES - 4_000),
    });
    for event in &events[start + 1..] {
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
    let chosen = ["history.md", "review-queue", "review-build"];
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
    assert_eq!(open_calls(&during), ["cat", "tail"]);
    during.apply(end);
    assert_eq!(measured(&during), Some(48));
    assert_eq!(turns(&during), [None, None, None]);
    let after = cut(events[start + 1..].to_vec(), None);
    assert_eq!(measured(&after), None);
    cut_into(&mut kept, events[start + 1..].to_vec(), None);
    assert_eq!(failed(&kept), Some(ToolOutcome::Failed));
    assert_eq!(open_calls(&kept), chosen);
}
