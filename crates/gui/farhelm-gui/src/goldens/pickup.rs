//! What the real view shows at each moment of the approved mock for messages an agent hasn't taken yet (R-P2FZ3).
//!
//! The mock, linked in `efforts/direct-agent-experience.md` under "Has the agent picked up my message", plays five
//! scenes on a clock. Its links open one paused moment, like `codex@24`. A [`Moment`] is the same scene at the same
//! time, built from the events a host would have sent by then, so a capture can be held beside the mock's frame. The
//! moments a later change could break unnoticed are goldens. The other acceptance frames can be drawn by giving a scene
//! another time.
//!
//! The words of the conversation are the mock's. The strip and its settings are only as close as the fixtures allow.

use super::direct_agent::{done, finish, reply, start};
use crate::direct_agent::tests::{snapshot, strip::reported};
use farhelm_proto::LaunchHarness;
use farhelm_proto::direct_agent::{
    ActiveTurn, DirectAgentOutput as Event, MidTurnBehavior, NoticeKind, PromptWait, QueuedPrompt,
    StopReason, ToolKind, ToolOutcome, UnreadPrompt, WaitsOn, queued_prompt_bytes,
};

/// The mock's scenes, by what they show.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scene {
    /// `codex`: a message Codex accepted waits for the current step.
    CurrentStep,
    /// `turn`: a message waits until Claude's turn ends.
    TurnEnd,
    /// `idle`: Claude has the prompt and shows no sign of it.
    NotPickedUp,
    /// `hook`: a Claude hook blocks two prompts, the second with a long reason.
    Blocked,
    /// `agy`: a message for Antigravity, which never says that it read one.
    Unconfirmed,
}

/// One paused frame of the mock.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Moment {
    pub(super) scene: Scene,
    /// On the scene's own clock, in milliseconds.
    pub(super) at: u64,
}

const FIRST: &str = "Run the parser tests and fix what fails.";
const MORE: &str = "Also cover nested quotes.";
const TEST: &str = "cargo test parser";

/// What the supervisor makes of the mock's long hook reason: one paragraph, cut after 300 characters.
const LONG_REASON: &str = "This prompt seems to contain a password after “with”. Remove it and send the prompt again. \
    Keep passwords in the project’s secret store and refer to them by name. Claude can use a name without seeing the \
    value. If this is a made-up value for a test, add it to the list of allowed test values…";

impl Moment {
    pub(super) fn harness(self) -> LaunchHarness {
        match self.scene {
            Scene::CurrentStep => LaunchHarness::CodexDirect,
            Scene::TurnEnd | Scene::NotPickedUp | Scene::Blocked => LaunchHarness::ClaudeDirect,
            Scene::Unconfirmed => LaunchHarness::AntigravityAcp,
        }
    }

    /// What a view that attaches at this moment gets, with `now` as the viewer's clock.
    pub(super) fn snapshot(self, now: u64) -> Event {
        let mut told = Story {
            now,
            at: self.at,
            events: Vec::new(),
            turn: None,
            turns: 0,
            queued: Vec::new(),
            unread: Vec::new(),
        };
        let (settings, mid_turn) = match self.scene {
            Scene::CurrentStep => {
                told.current_step();
                (
                    ["GPT-6.3-Astra", "medium", "Workspace write"],
                    MidTurnBehavior::Steer,
                )
            }
            Scene::Unconfirmed => {
                told.unconfirmed();
                (["Gemini Neon", "High", "Default"], MidTurnBehavior::Split)
            }
            claude => {
                match claude {
                    Scene::TurnEnd => told.turn_end(),
                    Scene::NotPickedUp => told.not_picked_up(),
                    _ => told.blocked(),
                }
                (["Opus 5.6", "high", "Default"], MidTurnBehavior::Steer)
            }
        };
        let Event::Snapshot(mut snapshot) = snapshot(told.events, told.turn, vec![]) else {
            unreachable!()
        };
        snapshot.meta = reported(settings.map(Some));
        snapshot.meta.mid_turn_behavior = mid_turn;
        snapshot.queued_prompts = told.queued;
        snapshot.unread_prompts = told.unread;
        Event::Snapshot(snapshot)
    }
}

/// A conversation told up to [`Self::at`]. Each step takes the time it happens and does nothing before then, so a scene
/// reads like the mock's own script.
struct Story {
    now: u64,
    at: u64,
    events: Vec<Event>,
    turn: Option<ActiveTurn>,
    turns: u64,
    queued: Vec<QueuedPrompt>,
    unread: Vec<UnreadPrompt>,
}

impl Story {
    /// The wall clock at `ms` of the scene, if that has come.
    fn when(&self, ms: u64) -> Option<u64> {
        (self.at >= ms).then(|| self.now - (self.at - ms))
    }

    /// The user's `text`, named by it, as the prompt of a new turn.
    fn prompt(&mut self, ms: u64, text: &str) {
        let Some(at) = self.when(ms) else { return };
        self.turns += 1;
        self.turn = Some(ActiveTurn {
            turn: self.turns,
            started_at_ms: at,
            uncertain: false,
        });
        self.events.push(Event::TurnStarted {
            turn: self.turns,
            started_at_ms: at,
        });
        self.row(text);
    }

    /// The user's `text` in its place in the conversation, in whatever turn runs.
    fn row(&mut self, text: &str) {
        self.events.push(Event::UserPrompt {
            synthetic: false,
            text: text.into(),
            attachments: vec![],
            recordings: vec![],
            prompt_id: Some(text.into()),
        });
    }

    fn says(&mut self, ms: u64, text: &str) {
        if let Some(at) = self.when(ms) {
            self.events.push(reply(text, at));
        }
    }

    /// A tool call that runs from `from` to `to`.
    fn tool(&mut self, from: u64, to: u64, kind: ToolKind, title: &str) {
        let id = format!("{title}-{from}");
        if let Some(at) = self.when(from) {
            self.events.push(start(&id, kind, title, at, vec![]));
        }
        if let Some(at) = self.when(to) {
            self.events
                .push(finish(&id, at, ToolOutcome::Completed, None));
        }
    }

    fn ends(&mut self, ms: u64, stop_reason: StopReason) {
        let Some(at) = self.when(ms) else { return };
        let Event::TurnFinished { turn, .. } = done(self.turns, at) else {
            unreachable!()
        };
        self.events.push(Event::TurnFinished {
            turn,
            stop_reason,
            finished_at_ms: Some(at),
        });
        self.turn = None;
    }

    /// [`MORE`] in the host's listing from `from` until `to`.
    fn lists(&mut self, from: u64, to: u64, on: WaitsOn) {
        if let Some(at) = self.when(from)
            && self.at < to
        {
            self.queued.push(QueuedPrompt {
                wait: Some(PromptWait {
                    on,
                    since_ms: Some(at),
                }),
                synthetic: false,
                checkpoint_bytes: queued_prompt_bytes(MORE, &[], &[], Some(MORE)),
                text: MORE.into(),
                attachments: vec![],
                recordings: vec![],
                prompt_id: MORE.into(),
            });
        }
    }

    /// The prompt `text` without a sign of a read from `from` until `to`.
    fn unread(&mut self, from: u64, to: u64, text: &str, reports_reads: bool) {
        if let Some(at) = self.when(from)
            && self.at < to
        {
            self.unread.push(UnreadPrompt {
                prompt_id: text.into(),
                since_ms: Some(at),
                reports_reads,
            });
        }
    }

    /// Every scene with a message during a turn starts with a prompt that is taken quickly and a test that runs until
    /// 35 seconds.
    fn opening(&mut self) {
        self.prompt(2_000, FIRST);
        self.tool(3_500, 4_000, ToolKind::Read, "parser.rs");
        self.tool(4_500, 5_000, ToolKind::Read, "parser_tests.rs");
        self.says(6_000, "I’ll run the parser tests first.");
    }

    /// The two scenes that begin with Claude idle do so after an earlier exchange.
    fn earlier(&mut self) {
        // Before the scene's clock starts, so these count back from it.
        let start_of_scene = self.now - self.at;
        let ago = |seconds: u64| start_of_scene - seconds * 1_000;
        self.turns = 1;
        self.events.push(Event::TurnStarted {
            turn: 1,
            started_at_ms: ago(290),
        });
        self.row("Run the parser tests.");
        self.events
            .push(start("earlier", ToolKind::Execute, TEST, ago(285), vec![]));
        self.events
            .push(finish("earlier", ago(250), ToolOutcome::Completed, None));
        self.events
            .push(reply("All 12 parser tests pass.", ago(245)));
        self.events.push(done(1, ago(244)));
    }

    /// The rest of the work after [`MORE`] was read, with its edit, its test run and the answer at these times.
    fn finishes(&mut self, edit: u64, test: u64, tested: u64, answer: u64, end: u64) {
        self.tool(edit, test, ToolKind::Edit, "parser.rs");
        self.tool(test, tested, ToolKind::Execute, TEST);
        self.says(answer, "All 14 parser tests pass, including nested quotes.");
        self.ends(end, StopReason::EndTurn);
    }

    fn current_step(&mut self) {
        self.opening();
        self.tool(8_000, 35_000, ToolKind::Execute, TEST);
        self.lists(13_000, 36_000, WaitsOn::CurrentStep);
        if self.when(36_000).is_some() {
            self.row(MORE);
        }
        self.says(38_000, "I’ll add nested quotes to the same test.");
        self.finishes(41_000, 44_000, 52_000, 53_000, 55_000);
    }

    fn turn_end(&mut self) {
        self.opening();
        self.tool(8_000, 35_000, ToolKind::Execute, TEST);
        self.lists(13_000, 41_000, WaitsOn::TurnEnd);
        self.says(37_000, "All 12 parser tests pass.");
        self.ends(41_000, StopReason::EndTurn);
        self.prompt(41_000, MORE);
        self.unread(41_000, 43_500, MORE, true);
        self.says(44_000, "I’ll add nested quotes to the tests.");
        self.finishes(46_000, 48_000, 54_000, 55_000, 57_000);
    }

    fn not_picked_up(&mut self) {
        const ASK: &str = "Which parser tests are still missing?";
        self.earlier();
        self.prompt(2_000, ASK);
        self.unread(2_000, 86_000, ASK, true);
        self.says(
            86_000,
            "Nested quotes and empty input. The other cases have tests.",
        );
        self.ends(90_000, StopReason::EndTurn);
    }

    fn blocked(&mut self) {
        self.earlier();
        for (sent, text, reason) in [
            (
                2_000,
                "Why does login fail with the password “example-only”?",
                "This prompt seems to contain a password. Remove it and send the prompt again.",
            ),
            (
                9_000,
                "Sign in as the test user with “example-only” and check the export.",
                LONG_REASON,
            ),
        ] {
            self.prompt(sent, text);
            self.unread(sent, sent + 1_000, text, true);
            if self.when(sent + 1_000).is_some() {
                self.events.push(Event::Notice {
                    kind: NoticeKind::Warning,
                    text: format!("Blocked by a Claude hook: {reason}"),
                });
            }
            self.ends(sent + 1_000, StopReason::Blocked);
        }
    }

    fn unconfirmed(&mut self) {
        self.opening();
        // The message ends the turn and takes the running test along.
        if let Some(at) = self.when(8_000) {
            self.events
                .push(start("test", ToolKind::Execute, TEST, at, vec![]));
        }
        self.ends(13_000, StopReason::Superseded);
        self.prompt(13_000, MORE);
        self.unread(13_000, 38_000, MORE, false);
        if let Some(at) = self.when(35_000) {
            self.events
                .push(finish("test", at, ToolOutcome::Completed, None));
        }
        self.says(38_000, "I’ll add nested quotes to the same test.");
        self.finishes(41_000, 43_000, 50_000, 51_000, 53_000);
    }
}
