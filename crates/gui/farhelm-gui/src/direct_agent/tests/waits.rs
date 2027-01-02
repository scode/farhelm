//! The lines that say what a message waits for (R-P2FZ3, R-F20D9), on the real surface.
//!
//! [`super::super::waits`] has the words and the delays with their boundaries. Here is where a line stands, when none
//! may show, and that it stays a status: it takes no part in a selection, in the count of new lines or in the reader's
//! place, and nothing announces it.

use farhelm_proto::direct_agent::{PromptWait, QueuedPrompt, UnreadPrompt, WaitsOn};

use super::*;
use crate::launcher::view_tests::with_real_text_system;
use crate::terminal::TextSize;

const TURN_END: &str = "Waiting for the turn to end";
const CURRENT_STEP: &str = "Waiting for the current step";
const NOT_PICKED_UP: &str = "Not picked up yet";
const UNCONFIRMED: &str = "Sent, can't confirm pickup";
const PERMISSION: &str = "Waiting for your answer to the permission request";

/// A line with its time, as drawn. The space after the dot doesn't break.
fn counted(words: &str, time: &str) -> String {
    format!("{words} ·\u{a0}{time}")
}

/// Turn 1, started at `started_at_ms`.
fn turn(started_at_ms: u64) -> Option<ActiveTurn> {
    Some(ActiveTurn {
        turn: 1,
        started_at_ms,
        uncertain: false,
    })
}

/// The listed prompts `waits`, with IDs counting from 1. Each waits for the given thing since the given time.
fn listing(waits: &[(&str, WaitsOn, Option<u64>)]) -> Vec<QueuedPrompt> {
    let texts: Vec<&str> = waits.iter().map(|(text, ..)| *text).collect();
    let mut prompts = queue(&texts, 1);
    for (prompt, &(_, on, since_ms)) in prompts.iter_mut().zip(waits) {
        prompt.wait = Some(PromptWait { on, since_ms });
    }
    prompts
}

/// The unread prompt `id`, waiting since `since_ms`.
fn unread(id: &str, since_ms: Option<u64>, reports_reads: bool) -> UnreadPrompt {
    UnreadPrompt {
        prompt_id: id.into(),
        since_ms,
        reports_reads,
    }
}

/// `snapshot` with what its host lists as waiting and as unread.
fn waiting(
    snapshot: DirectAgentOutput,
    queued: Vec<QueuedPrompt>,
    unread: Vec<UnreadPrompt>,
) -> DirectAgentOutput {
    let DirectAgentOutput::Snapshot(mut snapshot) = snapshot else {
        panic!("waiting() takes a snapshot");
    };
    snapshot.queued_prompts = queued;
    snapshot.unread_prompts = unread;
    DirectAgentOutput::Snapshot(snapshot)
}

/// Claude's session, whose strip gives the agent its name, with `prompt` handed over as turn 1 at `started_at_ms` and
/// no sign of a read.
fn handed_over<'a>(cx: &'a mut TestAppContext, prompt: &str, ago_ms: u64) -> Harness<'a> {
    let mut h = harness_with_sessions(cx, direct_sessions_for(LaunchHarness::ClaudeDirect), vec![]);
    let since = h.pin_timing() - ago_ms;
    h.attach(waiting(
        snapshot(
            vec![
                DirectAgentOutput::TurnStarted {
                    turn: 1,
                    started_at_ms: since,
                },
                echo(prompt, Some("p".into())),
            ],
            turn(since),
            vec![],
        ),
        vec![],
        vec![unread("p", Some(since), true)],
    ));
    h
}

/// Why: R-P2FZ3, R-F20D9. A message sent during a turn can sit for minutes, and the user wants to know what for. An
/// ordinary one goes sooner than the line comes, so most never have one.
///
/// Spec: a message accepted for the current step and a queued one, both taken just now, have no line at 2,999 ms. A
/// millisecond later each says what it waits for, `3s`, readable on demand and outside every live status. A second later
/// both say `4s`. One clock serves both. Each line goes with its message's wait.
#[gpui::test]
fn a_listed_message_says_what_it_waits_for_after_three_seconds(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    let both = listing(&[
        ("guide", WaitsOn::CurrentStep, Some(now)),
        ("later", WaitsOn::TurnEnd, Some(now)),
    ]);
    // Without a known start the turn needs no clock of its own.
    h.attach(waiting(snapshot(vec![], turn(0), vec![]), both, vec![]));
    h.present();
    assert_eq!(h.clock_handles(), (1, 0), "the lines are still to show");
    advance(h.cx, Duration::from_millis(2_999));
    let (texts, _) = h.painted();
    assert!(
        !texts.iter().any(|text| text.starts_with("Waiting for")),
        "{texts:?}"
    );
    advance(h.cx, Duration::from_millis(1));
    for seconds in ["3s", "4s"] {
        let lines = [CURRENT_STEP, TURN_END].map(|words| counted(words, seconds));
        h.check_times(&lines.each_ref().map(|line| (line.as_str(), line.as_str())));
        advance(h.cx, Duration::from_secs(1));
    }
    h.present();
    assert_eq!(h.clock_handles(), (1, 0));

    h.send(DirectAgentOutput::QueueUpdated {
        prompts: listing(&[("later", WaitsOn::TurnEnd, Some(now))]),
        retracted: None,
    });
    assert!(!h.paints(&counted(CURRENT_STEP, "5s")));
    assert!(h.paints(&counted(TURN_END, "5s")));
    h.send(DirectAgentOutput::QueueUpdated {
        prompts: vec![],
        retracted: None,
    });
    h.present();
    assert!(!h.paints(&counted(TURN_END, "5s")));
    assert_eq!(h.clock_handles(), (0, 0));
}

/// Why: R-F20D9, R-ACCKR. While a permission request waits nothing else holds a message up, and the user is the one who
/// can end it. So that takes the line's place at once, also for a message the agent already accepted.
///
/// Spec: with an accepted and a queued message waiting for 20 seconds, a request replaces both lines with its own words
/// and no time. The answer brings both back with their own times. A request also shows under messages younger than three
/// seconds.
#[gpui::test]
fn a_permission_request_takes_the_lines_place_while_it_waits(cx: &mut TestAppContext) {
    for ago in [20_000, 0] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let now = h.pin_timing();
        let both = listing(&[
            ("guide", WaitsOn::CurrentStep, Some(now - ago)),
            ("later", WaitsOn::TurnEnd, Some(now - ago)),
        ]);
        h.attach(waiting(snapshot(vec![], turn(0), vec![]), both, vec![]));
        let lines = [CURRENT_STEP, TURN_END].map(|words| counted(words, "20s"));
        let shown = |h: &mut Harness<'_>| {
            let (texts, _) = h.painted();
            let count = |line: &str| texts.iter().filter(|text| *text == line).count();
            ([count(&lines[0]), count(&lines[1])], count(PERMISSION))
        };
        let own = if ago > 0 { [1, 1] } else { [0, 0] };
        assert_eq!(shown(&mut h), (own, 0), "{ago}");
        h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
            "r1", None,
        )));
        assert_eq!(shown(&mut h), ([0, 0], 2), "{ago}");
        h.send(resolved("r1", "o-no"));
        assert_eq!(shown(&mut h), (own, 0), "{ago}");
        app.quit();
    }
}

/// Why: R-P2FZ3. Claude can take a prompt and show nothing for a while, which used to look like work and, after a
/// minute, to warn in the conversation. The user should see whose move it is and for how long, and nothing of it once
/// Claude reacts.
///
/// Spec: from the start of the turn the activity line says `Waiting for Claude` with the turn's time and a moving
/// spinner. At 9,999 ms the prompt has no line. At 10 seconds `Not picked up yet` stands right under it with the same
/// time as the turn's, and a minute later still counts, with no row added. The first sign of a read takes it away and
/// makes the activity line say `Working`.
#[gpui::test]
fn a_prompt_claude_has_not_read_says_so_until_it_does(cx: &mut TestAppContext) {
    let mut h = handed_over(cx, "hello", 0);
    assert_eq!(h.activity_painted(), moving("Waiting for Claude (0s)"));
    assert!(h.animates());
    let rows = h.rows().len();
    advance(h.cx, Duration::from_millis(9_999));
    let (texts, _) = h.painted();
    assert!(
        !texts.iter().any(|text| text.starts_with(NOT_PICKED_UP)),
        "{texts:?}"
    );
    advance(h.cx, Duration::from_millis(1));
    let line = counted(NOT_PICKED_UP, "10s");
    h.check_times(&[(&line, &line), ("10s", "Turn elapsed 10s")]);
    let (prompt, below) = (h.row_bounds("hello"), h.row_bounds(&line));
    assert!(below.top() >= prompt.bottom(), "{below:?} under {prompt:?}");
    advance(h.cx, Duration::from_secs(70));
    assert!(h.paints(&counted(NOT_PICKED_UP, "1m 20s")));
    assert!(h.activity_painted().contains("Waiting for Claude (1m 20s)"));
    assert_eq!(h.rows().len(), rows, "nothing joined the conversation");

    h.send(DirectAgentOutput::UnreadUpdated { prompts: vec![] });
    let (texts, _) = h.painted();
    assert!(
        !texts.iter().any(|text| text.starts_with(NOT_PICKED_UP)),
        "{texts:?}"
    );
    assert!(h.activity_painted().contains("Working (1m 20s)"));
}

/// Why: R-ACCKR, R-F20D9. Messages that waited together reach Claude as one, so they are picked up together. The same
/// count under each of them would read as several things to wait for.
///
/// Spec: of two messages handed over in one turn 10 seconds ago, only the second has the line, under its own row. Once
/// Claude read both, neither has.
#[gpui::test]
fn messages_handed_over_together_share_one_line(cx: &mut TestAppContext) {
    let mut h = harness_with_sessions(cx, direct_sessions_for(LaunchHarness::ClaudeDirect), vec![]);
    let since = h.pin_timing() - 10_000;
    h.attach(waiting(
        snapshot(
            vec![
                echo("first", Some("a".into())),
                echo("second", Some("b".into())),
                DirectAgentOutput::TurnStarted {
                    turn: 1,
                    started_at_ms: since,
                },
            ],
            turn(since),
            vec![],
        ),
        vec![],
        vec![
            unread("a", Some(since), true),
            unread("b", Some(since), true),
        ],
    ));
    h.present();
    let line = counted(NOT_PICKED_UP, "10s");
    let lines: Vec<_> = test_support::frame(h.cx)
        .into_iter()
        .filter(|node| node.label.as_deref() == Some(line.as_str()))
        .map(|node| node.bounds.top())
        .collect();
    let [only] = lines[..] else {
        panic!("one line for both, not {}", lines.len())
    };
    assert!(h.row_bounds("second").bottom() <= only);
    h.send(DirectAgentOutput::UnreadUpdated { prompts: vec![] });
    h.present();
    assert!(!h.paints(&line));
}

/// Why: R-F20D9. `Waiting for Claude` stands in for `Working` alone. A tool action, a request for the user or a stop
/// says more than that, and the turn's end leaves nothing to wait for, whatever order the host's updates come in.
///
/// Spec: with the prompt unread, a running read, a permission request and a stop each take the activity line as in any
/// turn. After the turn's end the line is gone although the host hasn't emptied the list yet.
#[gpui::test]
fn waiting_for_the_agent_gives_way_to_all_that_says_more(cx: &mut TestAppContext) {
    let mut h = handed_over(cx, "hello", 1_000);
    h.choose();
    assert!(h.activity_painted().contains("Waiting for Claude"));
    h.send(running_read("a"));
    assert!(h.activity_painted().contains("Working (1s) · read"));
    h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
        "r1", None,
    )));
    assert!(h.activity_painted().contains("Waiting for your answer"));
    h.send(resolved("r1", "o-no"));
    keys(h.cx, "escape");
    assert_eq!(h.sent(), [stop(1)]);
    assert!(h.activity_painted().contains("Stopping"));
    h.send(turn_one_done());
    assert!(!h.activity_painted().contains("Waiting for"));
}

/// Why: R-P2FZ3. Antigravity never says when it reads a message, so a count would suggest something is late. Each message
/// has to keep its own line, since later output can prove one read and not the other.
///
/// Spec: two messages sent during one turn each have `Sent, can't confirm pickup` right under their own row from 3
/// seconds on, without a time, and the activity line goes on saying `Working`. Once both show nothing counts any more.
/// With only the second still unread, only its line is left. A prompt the host doesn't name never has one.
#[gpui::test]
fn each_unconfirmed_message_has_its_own_line(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    let sent = |id: &str| echo(id, Some(id.into()));
    h.attach(waiting(
        snapshot(
            vec![sent("first"), sent("second"), sent("third")],
            turn(0),
            vec![],
        ),
        vec![],
        vec![
            unread("second", Some(now), false),
            unread("third", Some(now), false),
        ],
    ));
    let places = |h: &mut Harness<'_>| -> Vec<gpui::Pixels> {
        test_support::frame(h.cx)
            .into_iter()
            .filter(|node| node.label.as_deref() == Some(UNCONFIRMED))
            .map(|node| node.bounds.top())
            .collect()
    };
    advance(h.cx, Duration::from_millis(2_999));
    h.present();
    assert!(places(&mut h).is_empty());
    assert_eq!(h.clock_handles(), (1, 0));
    advance(h.cx, Duration::from_millis(1));
    h.present();
    let (second, third) = (h.row_bounds("second"), h.row_bounds("third"));
    let [one, two] = places(&mut h)[..] else {
        panic!("one line for each")
    };
    assert!(second.bottom() <= one && one < third.top(), "{one:?}");
    assert!(third.bottom() <= two, "{two:?}");
    assert!(h.paints(UNCONFIRMED), "no time beside the words");
    assert!(h.activity_painted().contains("Working"));
    assert_eq!(h.clock_handles(), (0, 0), "nothing counts");

    h.send(DirectAgentOutput::UnreadUpdated {
        prompts: vec![unread("third", Some(now), false)],
    });
    let third = h.row_bounds("third");
    let [only] = places(&mut h)[..] else {
        panic!("one line left")
    };
    assert!(third.bottom() <= only);
}

/// Why: R-P2FZ3. A prompt can take several rows, and a line between two of them would look like part of what the user
/// wrote.
///
/// Spec: a prompt of two lines with a file has one line, below both lines and the file and above the next item.
#[gpui::test]
fn the_line_goes_under_everything_the_prompt_has(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    h.attach(waiting(
        snapshot(
            vec![
                DirectAgentOutput::UserPrompt {
                    synthetic: false,
                    text: "upper\nlower".into(),
                    attachments: vec!["/srv/notes.txt".into()],
                    recordings: vec![],
                    prompt_id: Some("p".into()),
                },
                long_reply(1),
            ],
            turn(0),
            vec![],
        ),
        vec![],
        vec![unread("p", Some(now - 20_000), true)],
    ));
    let nodes = test_support::frame(h.cx);
    let places = |words: &str| -> Vec<gpui::Bounds<gpui::Pixels>> {
        nodes
            .iter()
            .filter(|node| node.label.as_deref().is_some_and(|l| l.contains(words)))
            .map(|node| node.bounds)
            .collect()
    };
    let [line] = places(NOT_PICKED_UP)[..] else {
        panic!("one line for the whole prompt")
    };
    for part in ["upper", "lower", "notes.txt"] {
        let rows = places(part);
        assert!(!rows.is_empty(), "{part}");
        assert!(rows.iter().all(|row| row.bottom() <= line.top()), "{part}");
    }
    assert!(
        places("line 1")
            .iter()
            .all(|row| line.bottom() <= row.top())
    );
}

/// Why: R-3WY57. The wait belongs to the message and not to this window. A line that started over on every reconnect
/// would hide how long it has been, and one that came late would hide that it waits at all. After an upgrade the host
/// may not know the start.
///
/// Spec: the first frame after attaching shows waits of over an hour in full. A wait without a start shows its words at
/// once without a time. One that starts in the future shows nothing yet.
#[gpui::test]
fn a_reattached_view_shows_the_whole_wait_at_once(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    let long = Some(now - 3_723_000);
    let queued = listing(&[
        ("long", WaitsOn::CurrentStep, long),
        ("undated", WaitsOn::TurnEnd, None),
    ]);
    h.attach(waiting(
        snapshot(
            vec![
                echo("ahead", Some("ahead".into())),
                echo("old", Some("old".into())),
            ],
            turn(0),
            vec![],
        ),
        queued,
        vec![
            unread("ahead", Some(now + 60_000), true),
            unread("old", long, true),
        ],
    ));
    let (texts, _) = h.painted();
    let waits: Vec<&String> = texts
        .iter()
        .filter(|text| {
            [CURRENT_STEP, TURN_END, NOT_PICKED_UP]
                .iter()
                .any(|w| text.starts_with(w))
        })
        .collect();
    assert_eq!(
        waits,
        [
            &counted(NOT_PICKED_UP, "1h 2m 3s"),
            &counted(CURRENT_STEP, "1h 2m 3s"),
            &TURN_END.to_owned(),
        ]
    );
}

/// Why: R-F20D9. What the host last said may no longer hold once the stream is down, and before the agent is ready or
/// while a form or a `/clear` waits everything waits for that instead. A line that went on counting would name the
/// wrong reason.
///
/// Spec: a queued message and an unread prompt, each waiting for 20 seconds, both have a line in a running turn. Neither
/// has one while the agent starts, while a blocking form or a `/clear` waits, or after the connection dropped. No clock
/// runs for them then (a `/clear` has one for its own wait), and a fresh snapshot brings both back. A `/clear` that
/// comes while they show takes both away, and both are back with the whole time when it is given up. The conversation
/// doesn't change for that, so nothing else makes the view look at the times again.
#[gpui::test]
fn no_line_shows_while_something_else_holds_everything(cx: &mut TestAppContext) {
    let lines = |h: &mut Harness<'_>| {
        let (texts, _) = h.painted();
        [TURN_END, NOT_PICKED_UP].map(|words| texts.contains(&counted(words, "20s")))
    };
    for case in ["running", "starting", "form", "clear", "dropped"] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let since = Some(h.pin_timing() - 20_000);
        let base = || {
            waiting(
                snapshot(vec![echo("sent", Some("p".into()))], turn(0), vec![]),
                listing(&[("later", WaitsOn::TurnEnd, since)]),
                vec![unread("p", since, true)],
            )
        };
        let DirectAgentOutput::Snapshot(mut state) = base() else {
            unreachable!()
        };
        match case {
            "starting" => state.phase = DirectAgentPhase::Starting,
            "form" => state.pending_questions = vec![questions::export_format("q1")],
            "clear" => {
                state.pending = Some(PendingChange {
                    id: 5,
                    kind: PendingKind::Clear {
                        can_give_up: true,
                        named: false,
                    },
                })
            }
            _ => {}
        }
        h.attach(DirectAgentOutput::Snapshot(state));
        if case == "dropped" {
            assert_eq!(lines(&mut h), [true, true], "the premise");
            h.fake().drop_proven_link();
            settle(h.cx);
        }
        assert_eq!(lines(&mut h), [case == "running"; 2], "{case}");
        h.present();
        // The `/clear` counts its own wait on the activity line.
        assert_eq!(
            h.clock_handles().0,
            usize::from(matches!(case, "running" | "clear")),
            "{case}"
        );
        if case == "running" {
            let clear = PendingChange {
                id: 5,
                kind: PendingKind::Clear {
                    can_give_up: true,
                    named: false,
                },
            };
            for (pending, shown) in [(Some(clear), false), (None, true)] {
                h.send(DirectAgentOutput::PendingChanged { pending });
                assert_eq!(lines(&mut h), [shown; 2], "a live `/clear`");
            }
        }
        if case == "dropped" {
            h.attach(base());
            assert_eq!(lines(&mut h), [true, true], "back after {case}");
        }
        app.quit();
    }
}

/// Why: R-Q76YA. The line comes by itself, also under a prompt far above what is on screen, and makes its row higher. A
/// reader must not be moved by that, nor told of new output that isn't there.
///
/// Spec: with an unread prompt above a reply of 100 lines and the reader scrolled up inside the reply, the line comes
/// and then counts. The first reply line in view stays at its exact place, and no button counts new lines. A view at the
/// bottom stays at the bottom, with a taller transcript.
#[gpui::test]
fn a_line_out_of_view_moves_no_reader_and_is_no_output(cx: &mut TestAppContext) {
    for reading in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let now = h.pin_timing();
        h.attach(waiting(
            snapshot(
                vec![echo("sent", Some("p".into())), long_reply(100)],
                turn(0),
                vec![],
            ),
            vec![],
            vec![unread("p", Some(now - 8_000), true)],
        ));
        h.choose();
        if reading {
            keys(h.cx, "shift-pageup");
        }
        let (_, before) = h.scroll();
        let seen = h.first_line_seen();
        for seconds in [2, 1, 60] {
            advance(h.cx, Duration::from_secs(seconds));
            let (offset, max) = h.scroll();
            assert!(max > before, "the line made the transcript taller");
            assert_eq!(h.first_line_seen(), seen, "{seconds}, reading: {reading}");
            assert_eq!(offset == -max, !reading);
            // A reader who scrolled up always has the button. It only counts when something new came.
            let (texts, _) = h.painted();
            let button = texts.iter().filter(|text| text.starts_with('↓'));
            let expected: &[&str] = if reading { &["↓ Latest"] } else { &[] };
            assert_eq!(button.collect::<Vec<_>>(), expected, "{seconds}");
        }
        app.quit();
    }
}

/// Why: R-NZ6AQ, R-Z6HX9. The line is the app's word about the prompt. Pasting a prompt with `Not picked up yet` under
/// it would put words in the user's mouth.
///
/// Spec: with the line showing, a drag from the prompt through the reply below it copies just the two. After the line
/// counted on, and after it went, the same selection still copies the same text.
#[gpui::test]
fn a_selection_never_takes_the_line(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let now = h.pin_timing();
    h.attach(waiting(
        snapshot(
            vec![echo("sent words", Some("p".into())), long_reply(1)],
            turn(0),
            vec![],
        ),
        vec![],
        vec![unread("p", Some(now - 20_000), true)],
    ));
    h.choose();
    assert!(h.paints(&counted(NOT_PICKED_UP, "20s")), "the premise");
    h.drag_rows("sent words", "line 1");
    assert_eq!(h.clipboard_text().as_deref(), Some("sent words\nline 1"));
    let copy_again = |h: &mut Harness<'_>, when: &str| {
        h.cx.write_to_clipboard(ClipboardItem::new_string("other".into()));
        h.copy_key();
        assert_eq!(
            h.clipboard_text().as_deref(),
            Some("sent words\nline 1"),
            "{when}"
        );
    };
    advance(h.cx, Duration::from_secs(40));
    assert!(h.paints(&counted(NOT_PICKED_UP, "1m 0s")), "the premise");
    copy_again(&mut h, "counting");
    h.send(DirectAgentOutput::UnreadUpdated { prompts: vec![] });
    h.present();
    copy_again(&mut h, "gone");
}

/// Why: R-4WW0S. Less motion must not cost the user what the line says or how long it has been.
///
/// Spec: with reduced motion the activity line reads `● Waiting for Claude` and holds no animation, and both it and the
/// line under the prompt go on counting.
#[gpui::test]
fn reduced_motion_keeps_the_words_and_the_time(cx: &mut TestAppContext) {
    let mut h = handed_over(cx, "hello", 12_000);
    h.cx.update(|_, cx| crate::ticker::set_reduced_motion(true, cx));
    for seconds in ["12s", "13s"] {
        assert_eq!(
            h.activity_painted(),
            format!("● Waiting for Claude ({seconds})")
        );
        assert!(h.paints(&counted(NOT_PICKED_UP, seconds)));
        assert!(!h.cx.update(|_, cx| crate::ticker::holds_animation_task(cx)));
        advance(h.cx, Duration::from_secs(1));
    }
}

/// Why: R-F20D9, R-P2FZ3. At the narrowest pane and the largest text both lines still have to be readable. The activity
/// line keeps one line by dropping the agent's name, whose full form assistive technology still hears.
///
/// Spec: for the largest and the ordinary text size in a 320 px pane and an ordinary one, the line under the prompt is
/// inside the pane, below the prompt and above the activity line. At 320 px and the largest size the activity line says
/// `Waiting (1m 20s)`, named `Waiting for Claude`.
#[test]
fn the_lines_fit_a_narrow_pane_and_large_text() {
    for (width, points) in [
        (320., TextSize::MAX),
        (320., TextSize::DEFAULT.points()),
        (PANE.0, TextSize::MAX),
    ] {
        with_real_text_system(|cx| {
            let mut h = handed_over(cx, "hello", 80_000);
            h.pane_width(width);
            h.zoom(points);
            let case = format!("{width} at {points}");
            let nodes = test_support::frame(h.cx);
            let activity = node_bounds(&nodes, ACTIVITY_LINE_ID);
            let prompt = h.row_bounds("hello");
            let line = h.row_bounds(&counted(NOT_PICKED_UP, "1m 20s"));
            assert!(line.right() <= activity.right(), "{case}: {line:?}");
            assert!(line.top() >= prompt.bottom(), "{case}: {line:?}");
            assert!(line.bottom() <= activity.top(), "{case}: {line:?}");
            if width == 320. && points == TextSize::MAX {
                assert!(h.activity_painted().ends_with("Waiting (1m 20s)"));
            }
            assert_eq!(
                h.exposed(ACTIVITY_LINE_ID).and_then(|(_, name)| name),
                Some("Turn 1 · Waiting for Claude".to_owned()),
                "{case}"
            );
        });
    }
}
