//! Row heights and places kept from one frame to the next ([`super::super::geometry`]).
//!
//! Every frame of every test here compares them with GPUI's own layout: the view does so in a debug build, and a kept
//! height that no longer holds panics there. So what these tests add is the changes that a height has to survive or not
//! survive, and how many rows had to be measured for each ([`Stage::HeightsLearned`]). Without the counts, a view that
//! forgot everything on every frame would pass.
//!
//! Where a line wraps matters here, so these tests use the real text system.

use std::time::{Duration, UNIX_EPOCH};

use super::super::geometry::{Clocks, Moment};
use super::super::tally::Stage;
use super::rendering::{Fixture, four_columns, reply, work};
use super::*;
use crate::launcher::view_tests::with_real_text_system;

impl Harness<'_> {
    /// How many rows had to be measured in the frames `step` caused.
    fn learned(&mut self, step: impl FnOnce(&mut Self)) -> usize {
        self.work_of(step).total(Stage::HeightsLearned)
    }
}

/// Prose that wraps in every pane of these tests.
fn long(words: &str) -> String {
    format!("{words} and more of it ").repeat(12)
}

/// Why: a row that is measured again on every frame has to be laid out for it, which is what makes a long transcript
/// slow. A frame that changes no row must not need any height it doesn't have (R-9AFFA).
///
/// Spec: with two tables and prose drawn, a pulse, a redraw for the sidebar, a turn of the wheel and a pane that gets
/// taller measure nothing. A line of output measures only the rows it adds. A row added to the table at the end measures
/// itself.
#[test]
fn a_height_is_measured_once() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let transcript = Fixture::TwoTables.transcript();
        h.attach(snapshot(transcript, turn_one(), Vec::new()));
        assert_eq!(h.learned(|h| h.pulse()), 0, "a pulse");
        assert_eq!(h.learned(|h| h.sidebar()), 0, "the sidebar");
        assert_eq!(h.learned(|h| h.turn_wheel(300.)), 0, "the wheel");
        assert_eq!(h.learned(|h| h.resize(PANE.1 + 40.)), 0, "a taller pane");
        let row = "\n| 200 | one more | worker-1 | done |";
        let rows = h.rows().len();
        assert_eq!(h.learned(|h| h.send(reply(row))), 1, "a table row");
        assert_eq!(h.rows().len(), rows + 1, "the premise: it joined the table");
        let rows = h.rows().len();
        let learned = h.learned(|h| h.send(reply("\n\nAfter the table.")));
        assert_eq!(learned, h.rows().len() - rows, "prose");
    });
}

/// Why: text wraps by the pane's width, the text size and the display's scale. A height kept through a change of one of
/// them would leave gaps or lay rows over each other, and at a fractional scale the error would add up over thousands of
/// rows.
///
/// Spec: for a transcript of prose, code and a table, another pane width, text size or display scale measures every row
/// again, and the same change back does too. The frame after each measures nothing.
#[test]
fn a_new_width_size_or_scale_measures_every_row() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let text = format!(
            "{}\n\n> {}\n\n```\n{}\n```\n\n{}\n\nafter",
            long("prose"),
            long("a quote"),
            long("code"),
            four_columns(20).join("\n"),
        );
        h.attach(snapshot(vec![reply(&text)], turn_one(), Vec::new()));
        let steps: [(_, fn(&mut Harness)); 8] = [
            ("narrow", |h| h.pane_width(520.)),
            ("wide", |h| h.pane_width(PANE.0)),
            ("larger text", |h| {
                h.cx.update(|_, cx| text_size::step(3, cx))
            }),
            ("smaller text", |h| {
                h.cx.update(|_, cx| text_size::step(-3, cx))
            }),
            ("scale 1.25", |h| h.cx.simulate_scale_factor_change(1.25)),
            ("scale 1.5", |h| h.cx.simulate_scale_factor_change(1.5)),
            ("scale 1.75", |h| h.cx.simulate_scale_factor_change(1.75)),
            ("scale 2", |h| h.cx.simulate_scale_factor_change(2.)),
        ];
        for (what, step) in steps {
            let rows = h.rows().len();
            assert!(h.learned(step) >= rows, "{what}");
            assert_eq!(h.learned(|h| h.sidebar()), 0, "after {what}");
        }
    });
}

/// Why: a table's rows wrap in its columns. A row that comes later can move every column (R-PW8TS), and then no row of
/// that table is as high as it was, while the prose and the other tables stay as they were.
///
/// Spec: below a table and prose, a second table gets rows until its columns move. The rows before that measure only
/// themselves. The one that moves the columns measures the second table and nothing outside it.
#[test]
fn moved_columns_measure_their_own_table() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let rows = super::super::columns::tests::WORKERS;
        let line = |cells: &[&str; 4]| format!("\n| {} |", cells.join(" | "));
        let before = format!(
            "{}\n\n{}\n{}\n| --- | --- | --- | --- |{}",
            four_columns(20).join("\n"),
            long("prose"),
            line(&rows[0]),
            line(&rows[1]),
        );
        h.attach(snapshot(vec![reply(&before)], turn_one(), Vec::new()));
        let above = 21 + 3;
        let mut moved = 0;
        for cells in &rows[2..] {
            let learned = h.learned(|h| h.send(reply(&line(cells))));
            let table = h.rows().len() - above;
            match learned {
                1 => {}
                _ if learned == table => moved += 1,
                _ => panic!("{cells:?} measured {learned} rows, with {table} in its table"),
            }
        }
        assert!(moved > 0, "the premise: the columns moved");
    });
}

/// Why: opening some work puts its rows between others, whose numbers change while they do not. Told apart by number,
/// they would take each other's heights.
///
/// Spec: with ten turns of folded work, opening the group of one turn measures the rows that appear and the group's own
/// heading, which says something else now. Folding it again measures no more than the heading. Opening a call inside is
/// the same one level down.
#[test]
fn a_fold_measures_what_it_shows() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let transcript = (0..10).flat_map(work).collect();
        h.attach(snapshot(transcript, None, Vec::new()));
        let folded = h.rows().len();
        let headings = |h: &mut Harness| -> Vec<usize> {
            let rows = h.rows().into_iter().enumerate();
            rows.filter(|(_, row)| row.drawer.is_some())
                .map(|(at, _)| at)
                .collect()
        };
        let group = headings(&mut h)[5];
        let toggle = |h: &mut Harness, row: usize| {
            let head = h.rows()[row].drawer.clone().unwrap();
            let view = h.view.clone();
            h.cx.update(|_, cx| view.update(cx, |view, cx| view.toggle_drawer(&head, cx)));
        };
        let learned = h.learned(|h| toggle(h, group));
        let opened = h.rows().len() - folded;
        assert!(opened > 0, "the premise: it opened");
        assert_eq!(learned, opened + 1, "the group");
        let call = group + 1;
        let learned = h.learned(|h| toggle(h, call));
        let inside = h.rows().len() - folded - opened;
        assert!(inside > 0, "the premise: the call opened");
        assert_eq!(learned, inside + 1, "the call");
        assert_eq!(h.learned(|h| toggle(h, call)), 1, "the call, folded");
        assert_eq!(h.learned(|h| toggle(h, group)), 1, "the group, folded");
        assert_eq!(h.rows().len(), folded);
    });
}

/// Why: opening a line writes the whole of a path or a link's destination into it. That can wrap the line without any
/// change in what the agent wrote.
///
/// Spec: opening a link with a long destination measures its row alone and makes it higher. Closing it measures it again
/// and gives it its old height.
#[test]
fn an_open_destination_measures_its_row() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        // Non-web destinations still open and close with the whole line. A web label
        // can reveal its address independently of that fold.
        let link = format!("[docs](file:///docs/{})", "long/".repeat(60));
        let text = format!("before\n{link}\nafter");
        h.attach(snapshot(vec![reply(&text)], turn_one(), Vec::new()));
        let height = |h: &mut Harness| h.read(|view, _| view.geometry().height(1)).unwrap();
        let closed = height(&mut h);
        let view = h.view.clone();
        let learned = h.learned(|h| h.cx.update(|_, cx| open_line(&view, &link, cx)));
        assert_eq!(learned, 1, "opened");
        assert!(height(&mut h) > closed * 1.5, "the premise: it wraps");
        let learned = h.learned(|h| {
            let key = FoldKey::Line(link.clone());
            let at = gpui::point(px(0.), px(0.));
            h.cx.update(|_, cx| {
                view.update(cx, |view, cx| view.toggle_line(&key, true, at, cx));
            });
        });
        assert_eq!(learned, 1, "closed");
        assert_eq!(height(&mut h), closed);
    });
}

/// Why: the time beside a row takes room from its text. An age that gets a digit can wrap a line that fitted, long after
/// the row was drawn, and nothing in the transcript changes then (R-3WY57).
///
/// Spec: beside two replies and a running call, frames half a minute apart are drawn for five minutes. A row is measured
/// again in the frame in which its time gets another number of characters, and no row is in any other frame: the older
/// reply's age goes from `9m` to `10m`, the newer one's from `<1m` to `1m`, and the call's time from `9:59` to `10:00`.
#[test]
fn a_time_is_measured_again_when_it_gets_wider() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let now = h.pin_timing();
        let said = |text: String, ago: u64| DirectAgentOutput::AssistantTextDelta {
            item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            text,
            observed_at_ms: Some(now - ago * 1000),
        };
        let transcript = vec![
            said(long("older"), 8 * 60 + 30),
            user_prompt("go on"),
            said(long("newer"), 0),
            timed_read("a", now - (7 * 60 + 45) * 1000),
        ];
        h.attach(snapshot(transcript, turn_one(), Vec::new()));
        h.open_work();
        let mut learned = Vec::new();
        for half_minutes in 1..=10 {
            let rows = h.learned(|h| {
                // In steps, so that every clock fires when it would.
                for _ in 0..30 {
                    advance(h.cx, Duration::from_secs(1));
                }
            });
            if rows > 0 {
                learned.push((half_minutes, rows));
            }
        }
        // After a minute, a minute and a half, and two and a quarter.
        assert_eq!(learned, [(2, 1), (3, 1), (5, 1)]);
    });
}

/// Why: the line under a waiting prompt is part of the height of the prompt's last row, comes without anything new from
/// the host and can wrap once its time has another character (R-P2FZ3). A missed one would draw rows over each other. One
/// measured every second would cost a layout for each tick.
///
/// Spec: under one prompt among others a line comes after 10 seconds and counts past a minute. Only that prompt's row
/// is measured again, when the line comes, when its time goes from `59s` to `1m 0s` and to `1m 10s`, and when the line
/// goes. No other second measures anything.
#[test]
fn a_wait_line_is_measured_when_it_comes_and_gets_wider() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let now = h.pin_timing();
        let DirectAgentOutput::Snapshot(mut state) = snapshot(
            vec![
                user_prompt("before"),
                echo(&long("waiting"), Some("p".into())),
                user_prompt("after"),
            ],
            turn_one(),
            Vec::new(),
        ) else {
            unreachable!()
        };
        state.unread_prompts = vec![farhelm_proto::direct_agent::UnreadPrompt {
            prompt_id: "p".into(),
            since_ms: Some(now),
            reports_reads: true,
        }];
        h.attach(DirectAgentOutput::Snapshot(state));
        let mut learned = Vec::new();
        for second in 1..=75 {
            let rows = h.learned(|h| advance(h.cx, Duration::from_secs(1)));
            if rows > 0 {
                learned.push((second, rows));
            }
        }
        assert_eq!(learned, [(10, 1), (60, 1), (70, 1)]);
        let gone = h.learned(|h| h.send(DirectAgentOutput::UnreadUpdated { prompts: vec![] }));
        assert_eq!(gone, 1);
    });
}

/// Why: the viewer's clock can be set back, by a user or by the network, and every age is younger then. If only the times
/// that are due were read, the others would keep the room of the older age until long after.
///
/// Spec: [`Clocks`] of a reply ten minutes old name its row when the clock goes back to a minute after it, and again
/// when the ten minutes have passed once more. The same holds for a running call, which also has no time while the stream
/// is down.
#[gpui::test]
fn a_clock_set_back_makes_times_narrower(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let said = DirectAgentOutput::AssistantTextDelta {
        item_id: format!("item-{}", crate::direct_agent::tests::next_revision()),
        revision: crate::direct_agent::tests::next_revision(),
        replace: false,
        text: "said".into(),
        observed_at_ms: Some(1_000_000),
    };
    let transcript = vec![said, timed_read("a", 1_000_000)];
    h.attach(snapshot(transcript, turn_one(), Vec::new()));
    h.open_work();
    let rows = h.rows();
    let timed: Vec<usize> = (0..rows.len())
        .filter(|&row| rows[row].timing.is_some())
        .collect();
    let [said, call] = timed[..] else {
        panic!("the premise: two rows with a time: {rows:?}");
    };
    let at = |seconds: u64, live: bool| Moment {
        now: UNIX_EPOCH + Duration::from_secs(1000 + seconds),
        live,
        waits: true,
    };
    let mut clocks = Clocks::new(&rows, Default::default(), at(600, true));
    let wide = |clocks: &Clocks| [said, call].map(|row| clocks.characters(row));
    assert_eq!(wide(&clocks), ["10m".len(), "10:00".len()]);
    assert_eq!(clocks.follow(at(60, true)), [said, call]);
    assert_eq!(wide(&clocks), ["1m".len(), "1:00".len()]);
    assert_eq!(clocks.follow(at(599, true)), [0; 0]);
    assert_eq!(clocks.follow(at(600, true)), [said, call]);
    assert_eq!(clocks.follow(at(601, false)), [call]);
    assert_eq!(wide(&clocks), ["10m".len(), 0], "no stream, no count");
    assert_eq!(clocks.follow(at(602, true)), [call]);
}

/// Why: a snapshot after a reconnect takes the place of everything, and a trim takes the oldest rows away while new ones
/// come in at the end. Neither may leave a height or a place of a row that is gone (R-Q76YA).
///
/// Spec: the same conversation again, one with its start cut off and a short one that doesn't fill the pane are each
/// measured whole, and so is what a trim leaves. The next frame measures nothing in any of them.
///
/// A trim could keep the heights of the rows that stay. It is so rare that nothing looks for them.
#[test]
fn nothing_is_left_of_rows_that_were_replaced() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let conversation = || snapshot(Fixture::Work(10).transcript(), turn_one(), Vec::new());
        h.attach(conversation());
        let short = || snapshot(vec![reply("short")], turn_one(), Vec::new());
        for (what, next) in [
            ("the same", conversation()),
            ("cut", cut(conversation())),
            ("short", short()),
            ("long again", conversation()),
        ] {
            h.fake().drop_proven_link();
            let learned = h.learned(|h| h.attach(next));
            assert_eq!(learned, h.rows().len(), "{what}");
            assert_eq!(h.learned(|h| h.sidebar()), 0, "after {what}");
        }
        // Three of these are more than the view keeps ([`super::super::transcript::MAX_ITEM_BYTES`]).
        let big = |id: &str| DirectAgentOutput::ToolCallStarted {
            diff_totals: None,
            omitted_parts: 0,
            id: id.into(),
            started_at_ms: None,
            kind: ToolKind::Read,
            title: id.into(),
            locations: Vec::new(),
            body: vec![ToolBody::Text {
                text: "x".repeat(700 * 1024),
            }],
        };
        h.fake().drop_proven_link();
        let transcript = vec![
            user_prompt("one"),
            big("a"),
            reply(&long("first")),
            user_prompt("two"),
            big("b"),
            super::rendering::reply_with_id("second", &long("second")),
        ];
        h.attach(snapshot(transcript, turn_one(), Vec::new()));
        assert_eq!(h.read(|view, _| view.transcript().trimmed_rows()), 0);
        let learned = h.learned(|h| h.send(big("c")));
        let trimmed = h.read(|view, _| view.transcript().trimmed_rows());
        assert!(trimmed > 0, "the premise: it was trimmed");
        assert_eq!(learned, h.rows().len(), "a trim");
        assert_eq!(h.learned(|h| h.sidebar()), 0, "after a trim");
    });
}
