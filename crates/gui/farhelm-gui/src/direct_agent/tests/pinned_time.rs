//! The two live times on the activity line: the turn's beside its status, and the current tool call's after its title.
//! A subagent's clock belongs to its row and can keep ticking after both times disappear.
//!
//! The line is read here the way a user reads it, from what a frame paints, on a clock that moves only as a test
//! advances it. Where the line sits in the pane, when its spinner moves and what its states mean are tested with the
//! rest of the view.

use farhelm_proto::direct_agent::{
    ActiveTurn, DirectAgentOutput as Event, DirectAgentPhase, NoticeKind, PermissionOutcome,
    PermissionRequest, PlanEntry, PlanStatus, Subagent, SubagentState, Subagents, ToolBody,
    ToolKind, ToolOutcome,
};

use super::super::view::question_dock::{DOCK_ID, IDLE_AFTER};
use super::super::view::{TOOL_TIME_ID, TURN_TIME_ID};
use super::*;
use crate::launcher::view_tests::with_real_text_system;
use crate::theme;

/// The title in the approved frames.
const COMMAND: &str = "cargo test";

/// A child can outlive its parent turn. A live roster replacement must leave root timing,
/// transcript layout and the user's focus alone. After the turn only the child's clock
/// advances. A pending decision takes precedence over the background count.
#[gpui::test]
fn a_child_counts_time_across_the_end_of_the_turn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    h.attach(snapshot(
        Vec::new(),
        Some(turn_since(now, 20_000)),
        Vec::new(),
    ));
    h.choose();
    assert!(h.editor_focused());
    h.reads("Working (20s)", [Some("20s"), None], "Turn 1 · Working");
    let before = h.read(|view, _| view.transcript().generation());
    let pins = Subagents {
        rows: vec![Subagent {
            key: 7,
            label: "Review\u{202e}".into(),
            assignment: Some("Check\nthe patch\u{1b}".into()),
            state: SubagentState::Running,
            started_at_ms: Some(now - 8_000),
        }],
        // A background command contributes to the count but has no pinned child row.
        background_count: 2,
        ..Default::default()
    };
    h.send(Event::SubagentsUpdated(pins));
    assert_eq!(h.read(|view, _| view.transcript().generation()), before);
    assert!(h.editor_focused());
    h.reads("Working (20s)", [Some("20s"), None], "Turn 1 · Working");
    h.check_times(&[("0:08", "Subagent elapsed 0:08")]);
    assert_eq!(h.clock_handles(), (1, 0));
    let row = "direct-agent-child-7";
    let name = "Subagent · Running · Review<U+202E> · Check the patch<U+001B>";
    assert_eq!(
        h.exposed(row),
        Some((Some(gpui::Role::Label), Some(name.into())))
    );
    let nodes = test_support::frame(h.cx);
    assert!(node_bounds(&nodes, row).bottom() <= node_bounds(&nodes, ACTIVITY_LINE_ID).top());
    let painted: String = crate::session_list::tests::texts_within(&nodes, row)
        .into_iter()
        .map(|text| text.text.to_string())
        .collect();
    assert!(crate::host_text::tests::paints_isolated(
        &painted,
        "Review<U+202E>"
    ));

    h.send(turn_one_done());
    advance(h.cx, Duration::from_secs(3));
    let background = "Working · 2 in background";
    h.reads(background, [None, None], background);
    h.check_times(&[("0:11", "Subagent elapsed 0:11")]);
    h.send(Event::PermissionRequested(three_way_ask("p", None)));
    h.reads(
        "◆ Waiting for your answer",
        [None, None],
        "Waiting for your answer",
    );
    h.send(withdrawn("p"));
    h.reads(background, [None, None], background);
    h.send(Event::SubagentsUpdated(Subagents::default()));
    assert!(h.idles());
    assert_eq!(h.exposed(row), None);
    assert_eq!(h.clock_handles(), (0, 0));
}

/// A reconnect can recover fewer observations than the viewer had before. Drop the old
/// rows while disconnected and display exactly the new snapshot, including uncertainty
/// and the overflow count. Neither is evidence that any work is still running.
#[gpui::test]
fn a_reattach_replaces_the_pinned_rows(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    let worker = Subagent {
        key: 1,
        label: "Builder".into(),
        assignment: None,
        state: SubagentState::Running,
        started_at_ms: Some(now - 50_000),
    };
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.send(Event::SubagentsUpdated(Subagents {
        rows: vec![worker],
        background_count: 1,
        ..Default::default()
    }));
    h.check_times(&[("0:50", "Subagent elapsed 0:50")]);
    h.fake().drop_proven_link();
    settle(h.cx);
    assert!(h.read(|view, _| view.reconnecting()));
    assert_eq!(h.exposed("direct-agent-child-1"), None);
    assert_eq!(h.clock_handles(), (0, 0));

    let Event::Snapshot(mut attach) = snapshot(Vec::new(), None, Vec::new()) else {
        unreachable!()
    };
    let child = |key, label: &str, state| Subagent {
        key,
        label: label.into(),
        assignment: None,
        state,
        started_at_ms: None,
    };
    attach.subagents = Subagents {
        rows: vec![
            child(1, "Builder", SubagentState::Unknown),
            child(3, "Reviewer", SubagentState::Failed),
            child(5, "Tester", SubagentState::Interrupted),
        ],
        background_count: 0,
        overflow: 4,
        incomplete: true,
    };
    h.attach(Event::Snapshot(attach));
    assert_eq!(
        h.exposed("direct-agent-child-1").unwrap().1.as_deref(),
        Some("Subagent · Unknown · Builder")
    );
    assert_eq!(
        h.exposed("direct-agent-child-3").unwrap().1.as_deref(),
        Some("Subagent · Failed · Reviewer")
    );
    assert_eq!(
        h.exposed("direct-agent-child-5").unwrap().1.as_deref(),
        Some("Subagent · Interrupted · Tester")
    );
    assert_eq!(
        h.exposed("direct-agent-child-summary")
            .unwrap()
            .1
            .as_deref(),
        Some("+4 more subagents · list incomplete")
    );
    assert_eq!(h.clock_handles(), (0, 0));
    assert!(h.idles());
    assert!(h.rows().is_empty());
}

/// A running child whose row is `direct-agent-child-<key>`.
fn child(key: u64, label: &str, assignment: Option<&str>) -> Subagent {
    Subagent {
        key,
        label: label.into(),
        assignment: assignment.map(Into::into),
        state: SubagentState::Running,
        started_at_ms: None,
    }
}

fn roster(rows: Vec<Subagent>) -> Event {
    Event::SubagentsUpdated(Subagents {
        background_count: rows.len() as u32,
        rows,
        ..Default::default()
    })
}

impl Harness<'_> {
    /// What the one tooltip says, if it shows.
    fn help_shown(&mut self) -> Option<String> {
        self.cx
            .update(|window, cx| crate::layers::shown_tooltip(window, cx))
            .map(|shown| shown.text.to_string())
    }

    /// Rest the pointer on a pinned row. Its help only waits until [`crate::layers::HOVER_DELAY`] passes.
    fn rest_on_row(&mut self, id: &str) -> gpui::Point<gpui::Pixels> {
        let at = node_bounds(&test_support::frame(self.cx), id).center();
        self.rest_on(at);
        at
    }

    /// Deliver one batch and draw once, then say whether that frame still painted a box the size of `card`. Cleanup
    /// that runs after the frame would hide a card painted just once more, so nothing else may run in between.
    fn first_frame_paints(&mut self, batch: Vec<Event>, card: gpui::Bounds<gpui::Pixels>) -> bool {
        let view = self.view.clone();
        self.cx.update(|window, cx| {
            let size = card.scale(window.scale_factor()).size;
            let painted = |window: &gpui::Window| {
                test_support::painted_boxes(window)
                    .iter()
                    .any(|b| b.bounds.size == size && b.fill.is_some())
            };
            assert!(painted(window), "the premise: the card was up");
            view.update(cx, |view, cx| view.deliver_batch_now(batch, cx));
            window.draw(cx).clear(cx);
            painted(window)
        })
    }
}

/// Why: R-F20D9, R-P2FZ3 and R-KYSGE. Three compact rows cut most names and assignments, and the cut part is often what
/// tells two children apart. Claude's progress changes every few seconds, so help that followed it, or closed on it,
/// could never be read.
///
/// Spec: in a narrow window, resting on a row shows its whole name and assignment as separate paragraphs, hidden
/// characters spelled out, on a card inside the window. The row keeps its height, its full label and the editor's focus.
/// New progress and clock ticks change the row but not the help. The next hover has the newest words. Without an
/// assignment there is just the name.
#[test]
fn hovering_a_subagent_shows_all_of_its_words() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let now = h.pin_timing();
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.minimum_pane();
        h.choose();
        // The longest texts a row can have. Claude joins two 256-byte ones into its assignment.
        let name = format!("ui/{}\u{202e}", &"review ".repeat(36)[..250]);
        let task = format!("{}\u{1b}", &"check the patch ".repeat(33)[..515]);
        assert_eq!((name.len(), task.len()), (256, 516));
        let running = |task: &str| {
            roster(vec![Subagent {
                started_at_ms: Some(now - 8_000),
                ..child(7, &name, Some(task))
            }])
        };
        h.send(running(&task));
        let row = "direct-agent-child-7";
        let spelled = name.replace('\u{202e}', "<U+202E>");
        let words = format!("{spelled}\n\n{}", task.replace('\u{1b}', "<U+001B>"));
        let bounds = |h: &mut Harness<'_>| node_bounds(&test_support::frame(h.cx), row);
        let before = (bounds(&mut h), h.exposed(row), h.scroll());
        assert_eq!(
            before.1.as_ref().unwrap().1.as_deref(),
            Some(format!("Subagent · Running · {}", words.replace("\n\n", " · ")).as_str())
        );

        h.rest_on_row(row);
        assert_eq!(h.help_shown(), None, "the usual delay");
        advance(h.cx, crate::layers::HOVER_DELAY);
        h.present();
        assert_eq!(h.help_shown().as_deref(), Some(words.as_str()));
        let card = test_support::bounds(h.cx, "tooltip-card");
        let window = h.cx.update(|window, _| window.visual_viewport_bounds());
        assert_eq!(card.intersect(&window), card);
        // Short help stops at eight lines and all help at the window's height. Between the two, nothing was cut.
        assert!(
            card.size.height
                > theme::metrics::TOOLTIP_LINE_HEIGHT * theme::metrics::TOOLTIP_MAX_LINES as f32
                && card.size.height < window.size.height - px(8.),
            "{card:?} in {window:?}"
        );
        assert_eq!((bounds(&mut h), h.exposed(row), h.scroll()), before);
        assert!(h.editor_focused());

        h.send(running("latest progress"));
        advance(h.cx, Duration::from_secs(3));
        h.check_times(&[("0:11", "Subagent elapsed 0:11")]);
        assert!(
            h.exposed(row)
                .unwrap()
                .1
                .unwrap()
                .ends_with("latest progress")
        );
        assert_eq!(h.help_shown().as_deref(), Some(words.as_str()));
        h.rest_on(gpui::point(px(1.), px(1.)));
        assert_eq!(h.help_shown(), None);
        assert_eq!(h.hover_help(row), format!("{spelled}\n\nlatest progress"));

        h.rest_on(gpui::point(px(1.), px(1.)));
        h.send(roster(vec![child(7, "fb1", None)]));
        assert_eq!(h.hover_help(row), "fb1");
    });
}

/// Why: R-F20D9. Rows come and go under a resting pointer. Help left from the child that was there would describe the
/// wrong one.
///
/// Spec: waiting or showing help goes when its row does, whether the list empties, another child takes the same place or
/// the connection drops. Another child's help then shows its own words. The same child back after a reattach starts
/// over.
#[gpui::test]
fn a_subagents_help_goes_with_its_row(cx: &mut TestAppContext) {
    for showing in [false, true] {
        for after in ["nothing", "another child", "a dropped connection"] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            h.attach(snapshot(Vec::new(), None, Vec::new()));
            h.send(roster(vec![child(1, "review", Some("Check the patch"))]));
            let at = h.rest_on_row("direct-agent-child-1");
            if showing {
                advance(h.cx, crate::layers::HOVER_DELAY);
            }
            let premise = showing.then(|| "review\n\nCheck the patch".to_owned());
            assert_eq!(h.help_shown(), premise);
            match after {
                "nothing" => h.send(Event::SubagentsUpdated(Subagents::default())),
                "another child" => h.send(roster(vec![child(2, "build", None)])),
                _ => {
                    h.fake().drop_proven_link();
                    settle(h.cx);
                }
            }
            h.present();
            assert_eq!(h.exposed("direct-agent-child-1"), None, "{after}");
            let stale = |help: &Option<String>| help.as_ref().is_some_and(|t| t.contains("review"));
            let help = h.help_shown();
            assert!(!stale(&help), "{after}, showing = {showing}");
            advance(h.cx, crate::layers::HOVER_DELAY);
            let help = h.help_shown();
            assert!(!stale(&help), "{after}, showing = {showing}, later");
            if after == "another child" {
                let row = node_bounds(&test_support::frame(h.cx), "direct-agent-child-2");
                assert!(row.contains(&at), "the premise: it took the same place");
                assert_eq!(help.as_deref(), Some("build"));
            }
            if after == "a dropped connection" {
                let Event::Snapshot(mut attach) = snapshot(Vec::new(), None, Vec::new()) else {
                    unreachable!()
                };
                attach.subagents.rows = vec![child(1, "review again", None)];
                h.attach(Event::Snapshot(attach));
                h.rest_on(gpui::point(px(1.), px(1.)));
                assert_eq!(h.hover_help("direct-agent-child-1"), "review again");
            }
            app.quit();
        }
    }
}

/// Why: R-F20D9 and R-N40W8. The overlay is built from the last frame's tooltip, so a card whose row just went can paint
/// once more, over the request that pushed the row out.
///
/// Spec: the first frame drawn after the connection drops has no card, nor has the one after a single update in which a
/// hidden fourth child starts waiting, takes the hovered row's place and brings its request.
#[test]
fn a_subagents_help_never_paints_after_its_row_is_gone() {
    for dropped in [false, true] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.attach(snapshot(Vec::new(), None, Vec::new()));
            h.choose();
            let crew = |last: u64| {
                let rows = [1, 2, last].map(|key| child(key, &format!("task {key}"), Some("Go")));
                Subagents {
                    rows: rows.to_vec(),
                    overflow: 1,
                    background_count: 4,
                    incomplete: false,
                }
            };
            h.send(Event::SubagentsUpdated(crew(3)));
            h.rest_on_row("direct-agent-child-3");
            advance(h.cx, crate::layers::HOVER_DELAY);
            h.present();
            assert_eq!(h.help_shown().as_deref(), Some("task 3\n\nGo"));
            let card = test_support::bounds(h.cx, "tooltip-card");
            let batch = if dropped {
                // A second snapshot on one connection is a fault that ends it at once.
                vec![snapshot(Vec::new(), None, Vec::new())]
            } else {
                let mut next = crew(4);
                next.rows[2].state = SubagentState::Waiting;
                vec![
                    Event::SubagentsUpdated(next),
                    Event::PermissionRequested(three_way_ask("r1", None)),
                ]
            };
            assert!(!h.first_frame_paints(batch, card), "dropped = {dropped}");
            settle(h.cx);
            assert_eq!(h.exposed("direct-agent-child-3"), None);
            assert_eq!(h.has_element(ASK_BAR_ID), !dropped);
            assert_eq!(h.help_shown(), None);
        });
    }
}

/// Why: R-F20D9, R-N40W8 and R-YC4WY. The rows sit right above a request or a form, so their help could cover what the
/// user has to answer. An inert surface gives none either. Afterwards a user whose pointer never left would otherwise
/// have to leave the row and come back.
///
/// Spec: waiting and showing help both go when a permission request or a form arrives, including a form put away, and
/// when the surface goes inert. None starts while that lasts, though the row stays. Once it ends, help returns under a
/// pointer that never moved.
#[test]
fn subagent_help_makes_way_for_requests_and_forms() {
    for showing in [false, true] {
        for cover in [
            "a request",
            "an open form",
            "a form put away",
            "an inert surface",
        ] {
            with_real_text_system(|cx| {
                let mut h = harness(cx);
                h.attach(snapshot(Vec::new(), None, Vec::new()));
                h.choose();
                if cover == "a form put away" {
                    h.type_in("a draft in progress");
                } else {
                    advance(h.cx, IDLE_AFTER);
                }
                h.send(roster(vec![child(1, "review", Some("Check the patch"))]));
                let row = "direct-agent-child-1";
                let words = Some("review\n\nCheck the patch".to_owned());
                let at = h.rest_on_row(row);
                if showing {
                    advance(h.cx, crate::layers::HOVER_DELAY);
                }
                assert_eq!(h.help_shown(), words.clone().filter(|_| showing));
                let inert = |h: &mut Harness<'_>, inert| {
                    let view = h.view.clone();
                    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(inert, cx)));
                    settle(h.cx);
                };
                match cover {
                    "a request" => {
                        h.send(Event::PermissionRequested(three_way_ask("r1", None)));
                    }
                    "an inert surface" => inert(&mut h, true),
                    _ => {
                        h.send(Event::QuestionRequested(questions::export_format("q1")));
                    }
                }
                h.present();
                assert_eq!(h.has_element(DOCK_ID), cover == "an open form", "{cover}");
                assert!(h.exposed(row).is_some(), "{cover}: the row stays");
                let none = |h: &mut Harness<'_>, when: &str| {
                    assert_ne!(
                        h.help_shown(),
                        words,
                        "{cover}, {when}, showing = {showing}"
                    );
                };
                // Only a form put away leaves the row under the pointer, so only here can the two checks below show that
                // help stays away by itself. In the other cases the row moves, and the fresh hover shows it.
                if cover == "a form put away" {
                    let under = node_bounds(&test_support::frame(h.cx), row);
                    assert!(under.contains(&at), "{cover}: the premise, {under:?}");
                }
                none(&mut h, "at once");
                advance(h.cx, crate::layers::HOVER_DELAY);
                none(&mut h, "later");
                let over = h.rest_on_row(row);
                advance(h.cx, crate::layers::HOVER_DELAY);
                none(&mut h, "hovered afresh");
                // The request or form pushed the row up. Go back to where the row will be.
                if over != at {
                    h.rest_on(at);
                }
                match cover {
                    "a request" => h.send(withdrawn("r1")),
                    "an inert surface" => inert(&mut h, false),
                    _ => h.send(questions::settled(
                        &questions::export_format("q1"),
                        farhelm_proto::direct_agent::QuestionOutcome::Cancelled,
                    )),
                }
                h.present();
                advance(h.cx, crate::layers::HOVER_DELAY);
                h.present();
                let back = node_bounds(&test_support::frame(h.cx), row);
                assert!(back.contains(&at), "{cover}: the premise, {back:?}");
                assert_eq!(h.help_shown(), words, "{cover}, over");
            });
        }
    }
}

/// Turn 1, open for `ago` milliseconds at `now`.
fn turn_since(now: u64, ago: u64) -> ActiveTurn {
    ActiveTurn {
        turn: 1,
        started_at_ms: now - ago,
        uncertain: false,
    }
}

/// The same turn after something cost the view its time.
fn undated_turn(now: u64) -> ActiveTurn {
    ActiveTurn {
        uncertain: true,
        ..turn_since(now, 1_000)
    }
}

/// A command the host first saw at `started_at_ms`.
fn command(id: &str, title: &str, started_at_ms: Option<u64>) -> Event {
    Event::ToolCallStarted {
        diff_totals: None,
        omitted_parts: 0,
        started_at_ms,
        id: id.into(),
        kind: ToolKind::Execute,
        title: title.into(),
        locations: Vec::new(),
        body: Vec::new(),
    }
}

fn updated(id: &str, title: Option<&str>) -> Event {
    Event::ToolCallUpdated {
        diff_totals: None,
        omitted_parts: 0,
        id: id.into(),
        title: title.map(Into::into),
        locations: None,
        body: None,
    }
}

fn finished(id: &str) -> Event {
    Event::ToolCallFinished {
        exit_code: None,
        diff_totals: None,
        omitted_parts: 0,
        finished_at_ms: None,
        id: id.into(),
        outcome: ToolOutcome::Completed,
        body: None,
    }
}

/// A plan of `total` steps with the first `done` completed.
fn plan(done: usize, total: usize) -> Event {
    Event::PlanUpdated {
        entries: (0..total)
            .map(|step| PlanEntry {
                content: format!("step {step}"),
                status: if step < done {
                    PlanStatus::Completed
                } else {
                    PlanStatus::Pending
                },
            })
            .collect(),
    }
}

fn withdrawn(request_id: &str) -> Event {
    Event::PermissionResolved {
        resolved_at_ms: None,
        request_id: request_id.into(),
        outcome: PermissionOutcome::Cancelled,
    }
}

impl Harness<'_> {
    /// The activity line as one string, without the marks that only steer drawing. Every step of the moving dots reads
    /// as the first, since the tests here are about the words beside them.
    fn line(&mut self) -> String {
        let painted: String = self
            .activity_painted()
            .chars()
            .filter(|mark| !matches!(mark, '\u{2066}'..='\u{2069}'))
            .collect();
        super::super::view::DOTS
            .iter()
            .find_map(|dots| painted.strip_prefix(dots))
            .map_or(painted.clone(), |rest| {
                format!("{}{rest}", super::super::view::DOTS[0])
            })
    }

    /// What a screen reader gets for the turn's time and for the tool call's.
    fn live_times(&mut self) -> [Option<String>; 2] {
        [TURN_TIME_ID, TOOL_TIME_ID].map(|id| {
            self.exposed(id).map(|(role, name)| {
                assert_eq!(role, Some(gpui::Role::Label), "{id}");
                name.unwrap_or_else(|| panic!("{id} has no name"))
            })
        })
    }

    /// The line paints `words` after the dots, or as they are when they bring a glyph of their own or there are none,
    /// and each time in it can be read by itself. The line's own name stays `name`, without a glyph or a time.
    fn reads(&mut self, words: &str, times: [Option<&str>; 2], name: &str) {
        let expected = if words.is_empty() || words.starts_with('◆') {
            words.to_owned()
        } else {
            moving(words)
        };
        assert_eq!(self.line(), expected);
        let [turn, tool] = times;
        let spoken = [
            turn.map(|time| format!("Turn elapsed {time}")),
            tool.map(|time| format!("Current tool elapsed {time}")),
        ];
        assert_eq!(self.live_times(), spoken, "{words}");
        assert_eq!(
            self.exposed(ACTIVITY_LINE_ID),
            Some((Some(gpui::Role::Label), Some(name.to_owned()))),
            "{words}"
        );
    }

    fn set_width(&mut self, width: f32) {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| {
            pane.update(cx, |pane, cx| {
                pane.width = px(width);
                cx.notify();
            });
        });
        settle(self.cx);
    }
}

/// Why: R-P2FZ3 and R-3WY57. The turn's time used to sit at the far right, where nobody looked for it, and nothing said
/// that one command had been running for a minute. The maintainer approved these exact frames.
///
/// Spec: one turn goes from the sent prompt through thinking, a command, two more beside it, a permission request and
/// back to ready, and at each step the line reads exactly as approved, with each time also readable by itself and the
/// line's own name free of both. `Sending` and `Ready` have no time. The turn's time goes on through the request, while
/// the command and its time make way for it and return with the command's age since its start. The user's draft and
/// focus stay put throughout.
#[gpui::test]
fn one_turn_reads_as_the_approved_frames(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let start = h.pin_timing();
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    h.submit("go");
    h.reads("Sending", [None, None], "Sending");
    h.send_ours(user_prompt("go"));
    h.send(Event::TurnStarted {
        turn: 1,
        started_at_ms: start,
    });
    h.type_in("and then");
    h.reads("Working (0s)", [Some("0s"), None], "Turn 1 · Working");
    advance(h.cx, Duration::from_secs(12));
    h.send(Event::ThoughtDelta {
        item_id: "thought".into(),
        revision: crate::direct_agent::tests::next_revision(),
        replace: false,
        text: "hm".into(),
    });
    h.reads(
        "Working (12s) · Thinking",
        [Some("12s"), None],
        "Turn 1 · Thinking",
    );
    advance(h.cx, Duration::from_secs(48));
    h.send(command("a", COMMAND, Some(start + 60_000)));
    advance(h.cx, Duration::from_secs(5));
    h.reads(
        "Working (1m 5s) · run cargo test",
        [Some("1m 5s"), None],
        "Turn 1 · run cargo test",
    );
    advance(h.cx, Duration::from_secs(1));
    h.reads(
        "Working (1m 6s) · run cargo test (6s)",
        [Some("1m 6s"), Some("6s")],
        "Turn 1 · run cargo test",
    );
    h.send(command("b", "ls", Some(start + 66_000)));
    h.send(command("c", "pwd", Some(start + 66_000)));
    h.send(plan(3, 7));
    h.send(updated("a", None));
    advance(h.cx, Duration::from_secs(32));
    h.reads(
        "Working (1m 38s) · run cargo test (38s) (+2 more) · plan 3/7",
        [Some("1m 38s"), Some("38s")],
        "Turn 1 · run cargo test (+2 more) · plan 3/7",
    );
    h.send(Event::PermissionRequested(three_way_ask("r1", None)));
    advance(h.cx, Duration::from_secs(4));
    let waiting = "◆ Waiting for your answer · turn 1m 42s · plan 3/7";
    let waiting_name = "Turn 1 · Waiting for your answer · plan 3/7";
    h.reads(waiting, [Some("1m 42s"), None], waiting_name);
    h.send(withdrawn("r1"));
    h.send(finished("b"));
    h.send(finished("c"));
    advance(h.cx, Duration::from_secs(23));
    h.reads(
        "Working (2m 5s) · run cargo test (1m 5s) · plan 3/7",
        [Some("2m 5s"), Some("1m 5s")],
        "Turn 1 · run cargo test · plan 3/7",
    );
    assert_eq!(
        h.read(|view, cx| view.draft(cx)).as_deref(),
        Some("and then")
    );
    assert!(h.editor_focused());
    h.send(finished("a"));
    h.reads(
        "Working (2m 5s) · plan 3/7",
        [Some("2m 5s"), None],
        "Turn 1 · Working · plan 3/7",
    );
    h.send(turn_one_done());
    h.reads("", [None, None], "Ready");
}

/// Why: R-3WY57. The pinned line has its own spelling. A user compares it with the seconds they've been waiting, so it
/// never drops or pads a unit, unlike the settled work above it.
///
/// Spec: turns open for each of these spans read as listed, rounded down, over three digits of hours and with a start
/// slightly ahead of this machine's clock.
#[gpui::test]
fn the_turns_time_keeps_every_unit_unpadded(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    let hour = 3_600_000;
    for (turn, (ago, reads)) in (1..).zip([
        (999, "0s"),
        (59_999, "59s"),
        (60_000, "1m 0s"),
        (65_000, "1m 5s"),
        (hour - 1, "59m 59s"),
        (hour, "1h 0m 0s"),
        (hour + 5_000, "1h 0m 5s"),
        (hour + 123_000, "1h 2m 3s"),
        (25 * hour, "25h 0m 0s"),
        (123 * hour + 4_000, "123h 0m 4s"),
    ]) {
        h.send(Event::TurnStarted {
            turn,
            started_at_ms: now - ago,
        });
        assert_eq!(h.line(), moving(&format!("Working ({reads})")));
    }
    h.send(Event::TurnStarted {
        turn: 11,
        started_at_ms: now + 90_000,
    });
    assert_eq!(h.line(), moving("Working (0s)"));
}

/// Why: R-3WY57 and R-F20D9. With the turn's own time lost and the work folded, nothing else on screen counts seconds.
/// The view has to keep its clock from the call's start on, or the line would show no time until something else
/// happened to redraw it. Under reduced motion there isn't even a spinner to do that.
///
/// Spec: with an undated turn, closed work and reduced motion, a call that just started holds the one seconds clock
/// and no animation. Each second draws a frame. At 5 seconds the line shows no time for the call, at 6 it does. All the
/// while the transcript doesn't change, the reader stays where they scrolled to, and the call's finish lets the clock go.
#[gpui::test]
fn a_tool_calls_time_appears_after_five_seconds_by_itself(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    h.cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    h.attach(snapshot(
        vec![long_reply(100), command("a", COMMAND, Some(now))],
        Some(undated_turn(now)),
        Vec::new(),
    ));
    h.present();
    assert_eq!(h.clock_handles(), (1, 0));
    assert!(!h.cx.update(|_, cx| crate::ticker::holds_animation_task(cx)));
    let still = |h: &mut Harness<'_>| {
        let generation = h.read(|view, _| view.transcript().generation());
        (generation, h.scroll(), h.clock_handles())
    };
    let before = still(&mut h);
    for second in 1..=6 {
        h.cx.update(|_, cx| crate::render_count::reset(cx));
        advance(h.cx, Duration::from_secs(1));
        assert!(
            h.cx.update(|_, cx| crate::render_count::count("direct-agent", cx)) > 0,
            "second {second} drew nothing"
        );
        let suffix = if second > 5 { " (6s)" } else { "" };
        assert_eq!(
            h.line(),
            format!("● Working · run cargo test{suffix}"),
            "second {second}"
        );
    }
    assert_eq!(
        h.live_times(),
        [None, Some("Current tool elapsed 6s".into())]
    );
    assert_eq!(still(&mut h), before);
    h.send(finished("a"));
    h.present();
    assert_eq!(h.clock_handles(), (0, 0));
    assert_eq!(h.line(), "● Working");
}

/// Why: R-3WY57. The threshold is on the seconds the line would show. Rounding the other way, or comparing
/// milliseconds with five seconds, would show `(5s)`.
///
/// Spec: a call open for 5,999 ms has no time on the line, one open for 6,000 ms reads `(6s)`.
#[gpui::test]
fn a_tool_calls_time_starts_at_six_whole_seconds(cx: &mut TestAppContext) {
    for (ago, reads) in [(5_999, ""), (6_000, " (6s)")] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let now = h.pin_timing();
        h.attach(snapshot(
            vec![command("a", COMMAND, Some(now - ago))],
            Some(turn_since(now, 10_000)),
            Vec::new(),
        ));
        assert_eq!(
            h.line(),
            moving(&format!("Working (10s) · run cargo test{reads}"))
        );
        app.quit();
    }
}

/// Why: R-3WY57. A guessed start would show a time nobody measured, and holding the seconds clock for one would wake
/// the app every second to draw the same line.
///
/// Spec: with the turn's time unknown, a call without a start and one the host dated at zero show no time and hold no
/// clock. One dated ahead of this machine's clock shows none either but holds the clock, since it will count. None of
/// them puts anything where the turn's time goes.
#[gpui::test]
fn only_a_usable_start_counts(cx: &mut TestAppContext) {
    for (start, clocks) in [(None, 0), (Some(0), 0), (Some(90_000), 1)] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let now = h.pin_timing();
        let start = start.map(|ahead| if ahead == 0 { 0 } else { now + ahead });
        h.attach(snapshot(
            vec![command("a", COMMAND, start)],
            Some(undated_turn(now)),
            Vec::new(),
        ));
        h.reads(
            "Working · run cargo test",
            [None, None],
            "Turn 1 · run cargo test",
        );
        h.present();
        assert_eq!(h.clock_handles(), (clocks, 0), "{start:?}");
        advance(h.cx, Duration::from_secs(10));
        assert_eq!(h.line(), moving("Working · run cargo test"));
        app.quit();
    }
}

/// Why: R-3WY57 and R-F20D9. Agents run several calls at once, often with the same title. The time has to belong to
/// the call the line names, or a fresh command would look stuck for as long as its neighbor has run.
///
/// Spec: of two calls with one title the newest report picks the call, and the time jumps to that call's own at once,
/// also while the title stays the same. An undated repeat of a start, a new title, new output and a prompt sent into the
/// turn leave the call's time alone. When the named call ends, the other shows its own. A call that began before the turn shows its real age, more
/// than the turn's.
#[gpui::test]
fn the_time_follows_the_call_the_line_names(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    h.attach(snapshot(
        vec![
            command("old", COMMAND, Some(now - 70_000)),
            command("new", COMMAND, Some(now - 9_000)),
        ],
        Some(turn_since(now, 20_000)),
        Vec::new(),
    ));
    let new = "Working (20s) · run cargo test (9s) (+1 more)";
    let old = "Working (20s) · run cargo test (1m 10s) (+1 more)";
    assert_eq!(h.line(), moving(new));
    h.send(updated("old", None));
    assert_eq!(h.line(), moving(old));
    h.send(updated("new", None));
    assert_eq!(h.line(), moving(new));
    h.send(command("old", COMMAND, None));
    assert_eq!(h.line(), moving(old), "a repeated start");
    h.send(updated("old", Some("cargo test --all")));
    assert_eq!(
        h.line(),
        moving("Working (20s) · run cargo test --all (1m 10s) (+1 more)")
    );
    let renamed = h.line();
    h.send(Event::ToolCallUpdated {
        diff_totals: None,
        omitted_parts: 0,
        id: "old".into(),
        title: None,
        locations: None,
        body: Some(vec![ToolBody::Text {
            text: "running 3 tests".into(),
        }]),
    });
    h.send(user_prompt("use nextest instead"));
    assert_eq!(h.line(), renamed, "output and a prompt into the turn");
    h.send(finished("old"));
    assert_eq!(h.line(), moving("Working (20s) · run cargo test (9s)"));
    h.send(finished("new"));
    assert_eq!(h.line(), moving("Working (20s)"));
}

/// Why: R-VVYHG and R-3WY57. After a loss the view can't know whether a call went on or ended and began again, so an
/// old start would be a guess. A call reported since is as well known as ever.
///
/// Spec: after lost output, after a gap, and after the host says it is unsure of the turn, both times and the command
/// are gone. An update of the command brings back its title without a time and holds no clock. A new dated call shows its
/// own time beside a turn that still has none, and so does the next turn.
#[gpui::test]
fn lost_output_takes_the_times_until_a_new_start(cx: &mut TestAppContext) {
    for (what, losses) in [
        (
            "lost output",
            vec![
                Event::TurnUncertain { turn: 1 },
                Event::Notice {
                    kind: NoticeKind::OutputLost,
                    text: "Some output was lost".into(),
                },
            ],
        ),
        ("a gap", vec![Event::OutputGap { omitted: Some(3) }]),
        ("an unsure turn", vec![Event::TurnUncertain { turn: 1 }]),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let now = h.pin_timing();
        h.attach(snapshot(
            vec![command("a", COMMAND, Some(now - 30_000))],
            Some(turn_since(now, 40_000)),
            Vec::new(),
        ));
        assert_eq!(
            h.line(),
            moving("Working (40s) · run cargo test (30s)"),
            "the premise"
        );
        for loss in losses {
            h.send(loss);
        }
        assert_eq!(h.line(), moving("Working"), "{what}");
        assert_eq!(h.live_times(), [None, None], "{what}");
        h.send(updated("a", None));
        assert_eq!(h.line(), moving("Working · run cargo test"), "{what}");
        h.present();
        assert_eq!(h.clock_handles(), (0, 0), "{what}");
        h.send(command("b", "ls", Some(now - 8_000)));
        assert_eq!(
            h.line(),
            moving("Working · run ls (8s) (+1 more)"),
            "{what}"
        );
        h.send(turn_one_done());
        h.send(Event::TurnStarted {
            turn: 2,
            started_at_ms: now - 3_000,
        });
        assert_eq!(
            h.line(),
            moving("Working (3s) · run ls (8s) (+1 more)"),
            "{what}"
        );
        app.quit();
    }
}

/// Why: R-S4ME6 and R-N40W8. A request is what the user has to act on, so it takes the line whether or not a turn is
/// open, and a time beside it must not pass for the request's own wait, which the ask bar shows.
///
/// Spec: a request in a turn that began an hour ago reads `turn 1h 0m 5s` with the plan, and hides the command and its
/// time. Without a known turn time the word `turn` goes too. An answer or a withdrawal brings the command back with its
/// age. Between turns the line has no time at all, though the ask bar's wait still holds the clock.
#[gpui::test]
fn a_waiting_request_labels_the_turns_time(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    let ask = |id: &str| PermissionRequest {
        requested_at_ms: Some(now),
        ..three_way_ask(id, None)
    };
    h.attach(snapshot(
        vec![command("a", COMMAND, Some(now - 3_601_000))],
        Some(turn_since(now, 3_602_000)),
        Vec::new(),
    ));
    h.send(plan(1, 2));
    for settle_it in [resolved("r1", "o-no"), withdrawn("r1")] {
        h.send(Event::PermissionRequested(ask("r1")));
        assert_eq!(
            h.live_times()[1],
            None,
            "the command makes way: {:?}",
            h.line()
        );
        h.send(settle_it);
        assert!(h.line().contains("run cargo test"), "{:?}", h.line());
    }
    h.send(Event::PermissionRequested(ask("r2")));
    advance(h.cx, Duration::from_secs(3));
    h.reads(
        "◆ Waiting for your answer · turn 1h 0m 5s · plan 1/2",
        [Some("1h 0m 5s"), None],
        "Turn 1 · Waiting for your answer · plan 1/2",
    );
    h.send(resolved("r2", "o-no"));
    h.reads(
        "Working (1h 0m 5s) · run cargo test (1h 0m 4s) · plan 1/2",
        [Some("1h 0m 5s"), Some("1h 0m 4s")],
        "Turn 1 · run cargo test · plan 1/2",
    );
    h.send(Event::PermissionRequested(ask("r3")));
    h.send(Event::TurnUncertain { turn: 1 });
    h.reads(
        "◆ Waiting for your answer · plan 1/2",
        [None, None],
        "Turn 1 · Waiting for your answer · plan 1/2",
    );
    h.send(resolved("r3", "o-no"));
    h.send(turn_one_done());
    h.send(Event::PermissionRequested(ask("r4")));
    h.reads(
        "◆ Waiting for your answer",
        [None, None],
        "Waiting for your answer",
    );
    h.present();
    assert_eq!(h.clock_handles(), (1, 0), "the ask bar counts");
    h.send(withdrawn("r4"));
    h.reads("", [None, None], "Ready");
}

/// Why: R-0STE1 and R-F20D9. A time left behind by a turn that is over, or by a stream that stopped, would keep saying
/// that the agent works.
///
/// Spec: with both times on the line, each way the turn or the stream can end takes both away: the turn's end, a failed
/// setup, a lost connection, the agent's exit, a restart and a stream that stopped for good. A view that outlives its
/// UI session keeps the turn's words, since it never hears how the turn ended, but no times.
#[gpui::test]
fn both_times_go_when_the_turn_or_the_stream_ends(cx: &mut TestAppContext) {
    type End = Box<dyn Fn(&mut Harness<'_>)>;
    let sends = |event: Event| -> End { Box::new(move |h| h.send(event.clone())) };
    let ends: [(&str, End); 7] = [
        (ACTIVITY_READY.words, sends(turn_one_done())),
        (
            ACTIVITY_FAILED.words,
            sends(phase_changed(DirectAgentPhase::Failed)),
        ),
        (
            ACTIVITY_LOST.words,
            sends(phase_changed(DirectAgentPhase::SessionLost)),
        ),
        (
            ACTIVITY_ENDED.words,
            sends(Event::Exited {
                code: Some(0),
                signal: None,
            }),
        ),
        (
            ACTIVITY_READY.words,
            sends(Event::Notice {
                kind: NoticeKind::Info,
                text: farhelm_proto::direct_agent::RESTART_SEPARATOR.into(),
            }),
        ),
        (
            super::super::view::ACTIVITY_NOT_CONNECTED.words,
            Box::new(|h| {
                h.fake().detach(
                    Some(farhelm_proto::DetachCode::Stalled),
                    farhelm_proto::DETACH_REASON_STALLED,
                );
                settle(h.cx);
            }),
        ),
        (
            "Turn 1 · run cargo test",
            Box::new(|h| {
                h.helm.break_channel();
                settle(h.cx);
                assert!(h.cx.update(|_, cx| h.session.read(cx).is_retired()));
            }),
        ),
    ];
    for (name, end) in ends {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let now = h.pin_timing();
        h.attach(snapshot(
            vec![command("a", COMMAND, Some(now - 30_000))],
            Some(turn_since(now, 40_000)),
            Vec::new(),
        ));
        assert_eq!(
            h.live_times().map(|time| time.is_some()),
            [true; 2],
            "the premise"
        );
        end(&mut h);
        assert_eq!(h.live_times(), [None, None], "{name}");
        assert_eq!(h.exposed(ACTIVITY_LINE_ID).unwrap().1.unwrap(), name);
        h.present();
        assert_eq!(h.clock_handles(), (0, 0), "{name}");
        app.quit();
    }
}

/// Why: R-3WY57 and R-F20D9. The times come from when the host saw things start, so how long the user looked elsewhere
/// or was disconnected can't change them, and a surface nobody sees has no reason to count.
///
/// Spec: a hidden surface holds no clock, and drawn again both times include the time away. A dropped link leaves no
/// time while it reconnects, and the new snapshot brings both back from the same starts, the turn's also when a trim
/// left none of its transcript.
#[gpui::test]
fn time_away_is_part_of_both_times(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    let working = |calls| snapshot(calls, Some(turn_since(now, 40_000)), Vec::new());
    let call = || vec![command("a", COMMAND, Some(now - 30_000))];
    h.attach(working(call()));
    h.present();
    assert_eq!(h.clock_handles(), (1, 0), "the premise");
    let view = h.view.clone();
    h.cx.update(|_, cx| {
        view.update(cx, DirectAgentView::tab_hidden);
        assert_eq!(crate::ticker::clock_holders(view.entity_id(), cx), (0, 0));
    });
    h.cx.executor().advance_clock(Duration::from_secs(10));
    h.present();
    assert_eq!(h.line(), moving("Working (50s) · run cargo test (40s)"));
    assert_eq!(h.clock_handles(), (1, 0));

    h.fake().drop_proven_link();
    settle(h.cx);
    assert!(h.read(|view, _| view.reconnecting()), "the premise");
    assert_eq!(h.live_times(), [None, None]);
    h.attach(working(call()));
    assert!(
        h.line().starts_with(&moving("Working (5")),
        "{:?}",
        h.line()
    );
    assert_eq!(
        h.live_times().map(|time| time.is_some()),
        [true; 2],
        "back with the stream"
    );

    h.fake().drop_proven_link();
    settle(h.cx);
    let Event::Snapshot(mut trimmed) = working(Vec::new()) else {
        unreachable!()
    };
    trimmed.earlier_omitted = true;
    h.attach(Event::Snapshot(trimmed));
    assert!(
        h.line().starts_with(&moving("Working (5")) && h.line().ends_with("s)"),
        "{:?}",
        h.line()
    );
}

/// Why: R-F20D9. The drawer and the line both time one call, each in its own spelling. A screen reader user has to be
/// able to tell them apart, and folding the drawer must not take the line's time.
///
/// Spec: with the call's drawer drawn, the frame has `Tool elapsed 0:30` in the transcript and `Current tool elapsed
/// 30s` on the line. With the work folded only the line's remains, and the view holds one seconds clock both times.
#[gpui::test]
fn the_drawer_and_the_line_time_a_call_apart(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    h.attach(snapshot(
        vec![command("a", COMMAND, Some(now - 30_000))],
        Some(turn_since(now, 40_000)),
        Vec::new(),
    ));
    let drawer = |h: &mut Harness<'_>| h.painted().1.contains(&"Tool elapsed 0:30".to_owned());
    let line = Some("Current tool elapsed 30s".to_owned());
    assert!(!drawer(&mut h), "the premise: folded");
    assert_eq!(h.live_times()[1], line);
    assert_eq!(h.clock_handles(), (1, 0));
    h.open_work();
    h.present();
    assert!(drawer(&mut h), "{:?}", h.painted().1);
    assert_eq!(h.live_times()[1], line);
    assert_eq!(h.clock_handles(), (1, 0));
}

// ---- Layout, with the real text system -------------------------------------------------------------------------------

/// How the line drew itself: which of its optional parts are there. The number of digits is left out.
#[derive(Debug, PartialEq, Eq)]
struct Form {
    status: String,
    tool: bool,
    /// The line's text size, by the width of its first cell.
    cell: gpui::Pixels,
}

/// Every part of the drawn line is where a user can read it: on one row inside the pane, touching the part before it
/// and never over it, and whole, except for the action, which may end in an ellipsis after a few letters. Returns how
/// the line drew itself.
fn check_line(h: &mut Harness<'_>, case: &str) -> Form {
    let nodes = test_support::frame(h.cx);
    let bounds = node_bounds(&nodes, ACTIVITY_LINE_ID);
    let texts = crate::session_list::tests::texts_within(&nodes, ACTIVITY_LINE_ID);
    let shown: Vec<_> = texts.iter().map(|text| text.text.to_string()).collect();
    let case = format!("{case}: {shown:?}");
    let status = &texts[0];
    assert!(
        (status.bounds.left() - bounds.left() - px(8.)).abs() <= px(1.),
        "{case}"
    );
    let cell = status.bounds.size.width / status.text.chars().count() as f32;
    let action = shown
        .iter()
        .position(|text| text == " · ")
        .map(|dot| dot + 1);
    for (index, pair) in texts.windows(2).enumerate() {
        let gap = pair[1].bounds.left() - pair[0].visible_bounds.right();
        // A cut title ends on a whole letter, short of the room it was given. That letter can take two columns.
        let slack = if Some(index) == action {
            cell * 3.
        } else {
            px(1.5)
        };
        assert!(gap >= px(-1.5) && gap <= slack, "{case}: {gap:?} apart");
        assert_eq!(pair[0].bounds.top(), pair[1].bounds.top(), "{case}");
    }
    for (index, text) in texts.iter().enumerate() {
        assert!(text.bounds.right() <= bounds.right() - px(7.), "{case}");
        assert!(
            text.visible_bounds.size.width + px(0.5) >= text.bounds.size.width,
            "{case}: {:?} is clipped",
            text.text
        );
        let cut = text.text.contains('…');
        if Some(index) == action {
            let columns: usize = text
                .text
                .trim_matches(|mark| !char::is_alphanumeric(mark))
                .chars()
                .map(|letter| if letter.is_ascii() { 1 } else { 2 })
                .sum();
            assert!(!cut || columns >= 6, "{case}: unreadable action");
        } else {
            assert!(!cut, "{case}");
        }
    }
    let labels: Vec<_> = nodes
        .iter()
        .filter_map(|node| node.element_id.as_deref())
        .collect();
    Form {
        status: status.text.to_string(),
        tool: labels.contains(&TOOL_TIME_ID),
        cell,
    }
}

/// A title far too long for any pane.
fn long_title() -> String {
    "long title ".repeat(100)
}

/// Attach a view whose line has something in every slot: both times, a call named `title`, other calls and a plan.
/// `turn` is how long the turn has been open, or `None` when that is unknown.
fn attach_busy(h: &mut Harness<'_>, now: u64, turn: Option<u64>, tool: u64, title: &str) {
    h.attach(snapshot(
        vec![
            command("b", "ls", None),
            command("c", "pwd", None),
            command("a", title, Some(now - tool)),
        ],
        Some(turn.map_or(undated_turn(now), |ago| turn_since(now, ago))),
        Vec::new(),
    ));
    h.send(plan(3, 7));
}

/// Why: R-P2FZ3 and R-F20D9. In the narrowest pane, or with large text, the whole line doesn't fit. What the user needs
/// most must stay whole, next to the spinner: the turn's time, the counts and the plan. A long title used to be able to
/// push the time out of sight.
///
/// Spec: at 1020 and 320 pixels, at the default and at the largest text size, a line with every part in it draws each
/// one whole, in order, touching and inside the pane, with a readable start of the title, for spans from a second to
/// more than a hundred hours. The wide pane shows everything in full, unless a time in hours meets the largest text.
/// The narrow one draws no `Working` beside the turn's time and drops the call's time before it shrinks the text. A
/// waiting request shortens to `Waiting` and keeps `turn` beside its time. The line's name and height don't depend on
/// the width.
#[test]
fn a_narrow_line_keeps_the_time_the_counts_and_the_plan() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        for largest in [false, true] {
            for (turn, tool) in [
                (9_000, 6_000),
                (65_000, 9_000),
                (3_605_000, 65_000),
                (445_000_000, 400_000_000),
            ] {
                let case = format!("turn {turn}, largest: {largest}");
                let mut app = cx.new_app();
                let mut h = harness(&mut app);
                let now = h.pin_timing();
                h.cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
                if largest {
                    h.cx.update(|_, cx| text_size::step(14, cx));
                    settle(h.cx);
                }
                h.set_width(1020.);
                attach_busy(&mut h, now, Some(turn), tool, &long_title());
                let name = h.exposed(ACTIVITY_LINE_ID);
                let height = test_support::bounds(h.cx, ACTIVITY_LINE_ID).size.height;
                let wide = check_line(&mut h, &case);
                // At the largest text size a time in hours is too long even for the wide pane.
                if !largest || turn < 3_600_000 {
                    assert_eq!(
                        (wide.status.as_str(), wide.tool),
                        ("● Working", true),
                        "{case}"
                    );
                }
                h.set_width(320.);
                let narrow = check_line(&mut h, &case);
                assert_eq!(
                    (narrow.status.as_str(), narrow.tool),
                    ("●", false),
                    "{case}"
                );
                assert_eq!(h.exposed(ACTIVITY_LINE_ID), name, "{case}");
                assert_eq!(
                    test_support::bounds(h.cx, ACTIVITY_LINE_ID).size.height,
                    height,
                    "{case}"
                );
                h.send(Event::PermissionRequested(three_way_ask("r1", None)));
                let waiting = check_line(&mut h, &case);
                assert_eq!(waiting.status, "◆ Waiting", "{case}");
                assert!(h.line().contains(" · turn "), "{case}: {:?}", h.line());
                assert_eq!(
                    h.exposed(ACTIVITY_LINE_ID).unwrap().1.unwrap(),
                    "Turn 1 · Waiting for your answer · plan 3/7"
                );
                app.quit();
            }
        }
    });
}

/// Why: R-67S0N and R-F20D9. A title is the agent's text, so it can be empty, span lines or use letters twice as wide.
/// None of that may break the line around it.
///
/// Spec: at 1020 and 320 pixels, a call with an empty title is named by its action word alone, one with several lines by
/// its first, and one in wide letters is cut to a readable start. The times, counts and plan stay whole beside each.
#[test]
fn odd_titles_leave_the_rest_of_the_line_whole() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        for (title, name) in [
            ("", "Turn 1 · run (+2 more) · plan 3/7".to_owned()),
            (
                "first line\nsecond line",
                "Turn 1 · run first line (+2 more) · plan 3/7".to_owned(),
            ),
            (
                "漢字".repeat(100).as_str(),
                format!("Turn 1 · run {} (+2 more) · plan 3/7", "漢字".repeat(100)),
            ),
        ] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            let now = h.pin_timing();
            h.cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
            attach_busy(&mut h, now, Some(65_000), 9_000, title);
            for width in [1020., 320.] {
                h.set_width(width);
                check_line(&mut h, &format!("{title:?} at {width}"));
                assert_eq!(h.live_times()[0].as_deref(), Some("Turn elapsed 1m 5s"));
                assert_eq!(
                    h.exposed(ACTIVITY_LINE_ID),
                    Some((Some(gpui::Role::Label), Some(name.clone())))
                );
            }
            app.quit();
        }
    });
}

/// Why: R-F20D9. Dropping `Working` leaves the turn's time to speak for it. With no such time the line would start with a
/// stray separator, and the call's `(1m 5s)` would sit where the turn's goes.
///
/// Spec: with the turn's time unknown, a 320 pixel pane keeps `Working` at the default and the largest text size, and
/// everything in the line stays readable.
#[test]
fn a_narrow_line_without_the_turns_time_keeps_working() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        for largest in [false, true] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            let now = h.pin_timing();
            h.cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
            if largest {
                h.cx.update(|_, cx| text_size::step(14, cx));
                settle(h.cx);
            }
            h.set_width(320.);
            attach_busy(&mut h, now, None, 65_000, &long_title());
            let form = check_line(&mut h, "an unknown turn");
            assert_eq!(form.status, "● Working");
            assert_eq!(h.live_times()[0], None);
            app.quit();
        }
    });
}

/// Why: R-F20D9. A line that changed its form as the digits ticked would jump about every few seconds in a pane of an
/// unlucky width.
///
/// Spec: in panes from 320 to 900 pixels wide, a turn and a call early in a unit draw the same form as just before the
/// next unit, for seconds, minutes, hours and hundreds of hours, and everything stays readable right up to and past the
/// change of unit. The widths do include more than one form, and a line that still has its status words or the call's
/// time is always at the full text size, since both go before the text shrinks.
#[test]
fn ticking_never_changes_the_lines_form() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let hour = 3_600_000;
        let mut h = harness(cx);
        let now = h.pin_timing();
        h.cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.send(command("b", "ls", None));
        h.send(plan(3, 7));
        let mut turn = 0;
        let mut forms = Vec::new();
        for (first, last) in [
            // The call's time first shows at six seconds.
            (6_000, 59_000),
            (60_000, hour - 1_000),
            (hour, 10 * hour - 1_000),
            (100 * hour, 1_000 * hour - 1_000),
        ] {
            let mut drawn = |h: &mut Harness<'_>, ago: u64| -> Vec<Form> {
                turn += 1;
                h.send(finished("a"));
                h.send(Event::TurnStarted {
                    turn,
                    started_at_ms: now - ago,
                });
                h.send(command("a", &"long title ".repeat(20), Some(now - ago)));
                (320..=900)
                    .step_by(20)
                    .map(|width| {
                        h.set_width(width as f32);
                        check_line(h, &format!("{ago} ms at {width}"))
                    })
                    .collect()
            };
            let early = drawn(&mut h, first);
            assert_eq!(drawn(&mut h, last), early, "{first}");
            // The next unit may bring another form. It must still fit.
            drawn(&mut h, last + 1_000);
            forms.extend(early);
        }
        let full = forms
            .iter()
            .map(|form| form.cell)
            .fold(px(0.), gpui::Pixels::max);
        for form in &forms {
            assert!(
                (form.status == "●" && !form.tool) || full - form.cell < px(0.1),
                "smaller text before the rest gave way: {form:?}"
            );
        }
        for form in [("● Working", true), ("●", true), ("●", false)] {
            assert!(
                forms
                    .iter()
                    .any(|drawn| (drawn.status.as_str(), drawn.tool) == form),
                "the premise: no width drew {form:?}"
            );
        }
    });
}
