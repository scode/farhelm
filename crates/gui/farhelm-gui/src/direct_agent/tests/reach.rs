//! Leaving out the rows that are out of reach ([`super::super::geometry`], "The rows in reach").
//!
//! None of it may show. So most tests here do the same things to two views, one of which draws every row
//! ([`Rendering::Whole`]), and compare what there is to see, to press or to hear. In every frame of every test the
//! blank space for the rows left out also checks that it is out of view itself.
//!
//! Where a line wraps decides how tall a row is, so these tests use the real text system.

use super::super::tally::Stage;
use super::super::view::Rendering;
use super::rendering::{Fixture, four_columns, reply, work};
use super::*;
use crate::launcher::view_tests::with_real_text_system;

/// Numbers for a test to choose its steps by, the same in every run.
struct Dice(u64);

impl Dice {
    /// The next number below `sides`.
    fn roll(&mut self, sides: u16) -> u16 {
        // The generator of Knuth's MMIX, whose upper bits are the good ones.
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005);
        self.0 = self.0.wrapping_add(1_442_695_040_888_963_407);
        u16::try_from((self.0 >> 40) % u64::from(sides)).unwrap()
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[usize::from(self.roll(u16::try_from(of.len()).unwrap()))]
    }

    /// Somewhere over the transcript of a pane that hasn't been made smaller than [`Harness::anything`] makes it.
    fn place(&mut self) -> gpui::Point<gpui::Pixels> {
        gpui::point(
            px(20. + f32::from(self.roll(380))),
            px(10. + f32::from(self.roll(120))),
        )
    }
}

impl Harness<'_> {
    pub(super) fn draw(&mut self, rendering: Rendering) {
        let view = self.view.clone();
        self.cx
            .update(|_, cx| view.update(cx, |view, cx| view.set_rendering(rendering, cx)));
        settle(self.cx);
    }

    /// Everything that a user could tell this frame from another by: each element in view with where it is, what it
    /// says and whether it has focus, how far the transcript is and can be scrolled, and what is on the clipboard.
    fn look(&mut self) -> Vec<String> {
        let nodes = test_support::frame(self.cx);
        let scroll = self.read(|view, _| (view.scroll_offset(), view.scroll_max()));
        let copied = self.cx.read_from_clipboard().and_then(|item| item.text());
        let mut look = vec![format!("{scroll:?}, copied {copied:?}")];
        let in_view = |bounds: &gpui::Bounds<gpui::Pixels>| {
            bounds.size.width > px(0.) && bounds.size.height > px(0.)
        };
        for node in nodes.iter().filter(|node| in_view(&node.visible_bounds)) {
            let texts = node.texts.iter();
            let texts = texts.filter(|text| in_view(&text.visible_bounds));
            let texts: Vec<_> = texts
                .map(|text| format!("{:?} at {:?}", text.text, text.visible_bounds))
                .collect();
            look.push(format!(
                "{:?} {:?} {:?} at {:?} focused {} {texts:?}",
                node.element_id, node.role, node.label, node.visible_bounds, node.flags.focused,
            ));
        }
        look
    }

    /// Do one of the things that a user, the agent or the window can do to a transcript, as `dice` has it. Returns
    /// what that was. `transcript` is what the supervisor sends of it when the link to it comes back.
    fn anything(&mut self, dice: &mut Dice, transcript: &[DirectAgentOutput]) -> String {
        match dice.roll(30) {
            0..=5 => {
                let most = dice.pick(&[40, 400, 4_000, 30_000]);
                let by = f32::from(dice.roll(2 * most)) - f32::from(most);
                self.turn_wheel(by);
                format!("the wheel by {by}")
            }
            6..=9 => {
                let key = dice.pick(&[
                    "home",
                    "end",
                    "pageup",
                    "pagedown",
                    "tab",
                    "shift-tab",
                    "shift-pageup",
                    "shift-pagedown",
                    "right",
                ]);
                keys(self.cx, key);
                key.into()
            }
            10 => {
                let width = 420. + f32::from(dice.roll(1200));
                self.pane_width(width);
                format!("{width} wide")
            }
            11 => {
                let height = 260. + f32::from(dice.roll(500));
                self.resize(height);
                format!("{height} high")
            }
            12 | 13 => {
                let words = "and so on ".repeat(usize::from(dice.roll(30)));
                self.send(reply(&format!("\n| {words} | a | b | c |")));
                format!("a row of {} letters", words.len())
            }
            14 => {
                self.send(reply(&format!(
                    "\n\nProse, which ends the table.\n\n{}",
                    four_columns(usize::from(dice.roll(30))).join("\n"),
                )));
                "a new table".into()
            }
            15 => {
                let step = dice.pick(&[-1, 1]);
                self.cx.update(|_, cx| text_size::step(step, cx));
                format!("text size by {step}")
            }
            16 => {
                self.pulse();
                "a pulse".into()
            }
            17 => {
                let at = dice.place();
                self.click_at(at);
                format!("a click at {at:?}")
            }
            18 => {
                let scale = dice.pick(&[1., 1.25, 1.5, 1.75, 2.]);
                self.cx.simulate_scale_factor_change(scale);
                format!("display scale {scale}")
            }
            20 | 21 => {
                self.cx.simulate_input("abc");
                "typing".into()
            }
            22 => {
                self.send(reply(
                    "\n\nSee https://example.com/more for the rest of this.\nA line.",
                ));
                "a link".into()
            }
            23 => {
                let turn = 100 + usize::from(dice.roll(1000));
                for event in work(turn) {
                    self.fake().output(event);
                }
                settle(self.cx);
                "a prompt, work and a reply".into()
            }
            24 | 25 => {
                let heads: Vec<_> = self
                    .rows()
                    .into_iter()
                    .filter_map(|row| row.drawer)
                    .collect();
                let Some(head) = heads.get(usize::from(dice.roll(1000)) % heads.len().max(1))
                else {
                    return "nothing to open".into();
                };
                let view = self.view.clone();
                self.cx
                    .update(|_, cx| view.update(cx, |view, cx| view.toggle_drawer(head, cx)));
                format!("{:?} opened or closed", head.key)
            }
            26 | 27 => {
                // Both before the next frame, so that it has a new width and another place to go to.
                let width = 420. + f32::from(dice.roll(1200));
                let key = dice.pick(&["home", "end", "pageup", "pagedown"]);
                let pane = self.pane.clone();
                self.cx.update(|window, cx| {
                    pane.update(cx, |pane, cx| {
                        pane.width = px(width);
                        cx.notify();
                    });
                    window.dispatch_keystroke(gpui::Keystroke::parse(key).unwrap(), cx);
                });
                format!("{key} while it gets {width} wide")
            }
            28 => {
                let at = dice.place();
                self.cx
                    .simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
                self.cx
                    .simulate_mouse_move(dice.place(), MouseButton::Left, Modifiers::none());
                self.fake().drop_proven_link();
                settle(self.cx);
                self.cx
                    .simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
                self.attach(snapshot(transcript.to_vec(), turn_one(), Vec::new()));
                "the link lost while selecting, and back".into()
            }
            _ => {
                let (from, to) = (dice.place(), dice.place());
                let by = f32::from(dice.roll(6_000)) - 3_000.;
                self.cx
                    .simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
                self.turn_wheel(by);
                self.cx
                    .simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
                self.cx
                    .simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
                format!("a selection from {from:?} to {to:?} after the wheel by {by}")
            }
        }
    }
}

/// What `trace` sees while a view does `rendering`, in an app of its own so that every ID in it starts over.
fn seen<R>(rendering: Rendering, trace: impl FnOnce(&mut Harness) -> R) -> R {
    let mut result = None;
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.draw(rendering);
        result = Some(trace(&mut h));
    });
    result.unwrap()
}

/// Prompts, folded work, a long reply, a table, and short replies, `times` as many of each.
fn conversation(times: usize) -> Vec<DirectAgentOutput> {
    let mut transcript = Fixture::Work(8 * times).transcript();
    transcript.extend(Fixture::LongReply(40 * times).transcript());
    transcript.push(user_prompt("And in a table?"));
    transcript.push(reply(&four_columns(20 * times).join("\n")));
    transcript.push(user_prompt("Go on."));
    transcript.extend(Fixture::Plain(20 * times).transcript());
    transcript
}

/// Two tables of eighty rows each with a line between them: long enough to leave rows out of either, and short enough
/// to go through in small steps.
fn two_tables() -> Vec<DirectAgentOutput> {
    let mut lines = four_columns(80);
    lines.push("\nBetween them.\n".into());
    lines.extend(four_columns(80));
    vec![reply(&lines.join("\n"))]
}

/// Do `steps` random things to `transcript` in a view that draws every row and in one that leaves rows out, and compare
/// what there is to see after each. `seed` chooses the things.
#[track_caller]
fn compare(transcript: &[DirectAgentOutput], seed: u64, steps: usize) {
    let trace = |h: &mut Harness| {
        h.attach(snapshot(transcript.to_vec(), turn_one(), Vec::new()));
        h.choose();
        let mut dice = Dice(seed);
        let mut fewest = usize::MAX;
        let steps: Vec<_> = (0..steps)
            .map(|_| {
                let mut did = String::new();
                let work = h.work_of(|h| did = h.anything(&mut dice, transcript));
                assert_eq!(work.total(Stage::GapsSeen), 0, "blank space in view, {did}");
                settle(h.cx);
                let work = h.work_of(|h| h.sidebar());
                fewest = fewest.min(work.total(Stage::RowsBuilt));
                (did, h.look())
            })
            .collect();
        (steps, fewest)
    };
    let (expected, most) = seen(Rendering::Whole, trace);
    let (steps, fewest) = seen(Rendering::InReachForDriver, trace);
    assert!(
        fewest < most * 3 / 4,
        "the premise: not all of them, {fewest} of {most}"
    );
    let mut before = Vec::new();
    for ((did, look), (_, expected)) in steps.into_iter().zip(expected) {
        before.push(did);
        for (line, (now, then)) in look.iter().zip(&expected).enumerate() {
            assert_eq!(now, then, "line {line} with seed {seed} after {before:?}");
        }
        assert_eq!(look.len(), expected.len(), "seed {seed} after {before:?}");
    }
}

/// Why this matters: a reader must never be able to tell that rows out of view aren't there. Every way to scroll, every
/// change of size and every new line goes by where those rows would be (R-Q76YA, R-PW8TS, R-NZ6AQ).
///
/// Specified: for a random sequence of wheel turns, keys, sizes, scales, new rows, tables and prompts, opened and
/// closed drawers, text sizes, clicks, typing, lost links to the supervisor, and copies from selections that go beyond
/// the view, every step leaves the same things in the same places, the same focus, the same scroll range and the same
/// text on the clipboard as when every row is drawn. No frame on the way shows blank space. Some rows are left out. That
/// goes for two long tables, and for a conversation of prompts, folded work, a long reply and a table.
#[test]
fn leaving_out_rows_shows_in_nothing() {
    compare(&two_tables(), 1, 30);
    compare(&conversation(1), 7, 30);
}

/// Why this matters: where one table ends and the next begins, one heading lets go of the top of the view and another
/// takes it, while rows of either come and go. The random steps of [`leaving_out_rows_shows_in_nothing`] mostly jump
/// over that place (R-PW8TS).
///
/// Specified: the line between two tables goes from below the view to above it and back, in steps of less than two
/// rows. Every step shows the same as when every row is drawn, and leaves rows out.
#[test]
fn scrolling_from_one_table_to_the_next_shows_the_same_at_every_step() {
    let trace = |h: &mut Harness| {
        h.attach(snapshot(two_tables(), None, Vec::new()));
        // One heading and eighty rows are above the line.
        let line = |h: &mut Harness| {
            h.read(|view, _| view.geometry().top(81).unwrap() + view.scroll_offset())
        };
        let height = h.read(|view, _| view.scroll_view().size.height);
        let to_bottom = height - line(h);
        h.turn_wheel(f32::from(to_bottom) + 40.);
        assert!(line(h) > height, "the premise: the line is below the view");
        let (mut looks, mut most) = (Vec::new(), 0);
        // Another step on the way back, so that the frames aren't at the same places.
        for by in [-37., 31.] {
            let turns = 1 + (f32::from(height + px(120.)) / f32::abs(by)) as usize;
            for _ in 0..turns {
                let work = h.work_of(|h| h.turn_wheel(by));
                assert_eq!(work.total(Stage::GapsSeen), 0, "blank space in view");
                most = most.max(work.total(Stage::BodyRowsBuilt));
                looks.push(h.look());
            }
            let gone = if by < 0. {
                line(h) < px(-40.)
            } else {
                line(h) > height
            };
            assert!(gone, "the premise: the line has gone through the view");
        }
        (looks, most)
    };
    let (expected, all) = seen(Rendering::Whole, trace);
    let (looks, most) = seen(Rendering::InReachForDriver, trace);
    assert_eq!(all, 160, "the premise: every row of both tables");
    assert!(most < all, "the premise: never all of them, {most}");
    assert_eq!(looks.len(), expected.len());
    for (step, (look, expected)) in looks.iter().zip(&expected).enumerate() {
        assert_eq!(look, expected, "step {step}");
    }
}

/// A burst longer than two views puts the selection out of reach of the new end. Holding
/// the offset alone would then leave blank space under the pointer (R-9AFFA). Keep drawing
/// the selected rows in place until release copies them and takes the reader to the new end.
#[test]
fn a_drag_keeps_the_selected_rows_drawn_until_release() {
    seen(Rendering::InReachForDriver, |h| {
        h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
        let (bottom, max) = h.scroll();
        assert!(max > px(0.) && bottom == -max);
        let height = h.read(|view, _| view.scroll_view().size.height);
        let at = h.start_row_drag("line 95", "line 96");
        let nodes = test_support::frame(h.cx);
        assert!(
            !nodes
                .iter()
                .any(|node| node.label.as_deref() == Some("line 1")),
            "the driver must leave distant rows out"
        );
        let work = h.work_of(|h| h.send(reply(&"\nmore".repeat(200))));
        assert_eq!(
            work.total(Stage::GapsSeen),
            0,
            "blank space during the burst"
        );
        let (held, grown) = h.scroll();
        assert!(grown - max > height * 2., "the burst must exceed two views");
        assert_eq!(held, bottom);
        assert_eq!(h.row_bounds("line 96").center(), at);
        assert_eq!(h.pill(), None);

        h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.clipboard_text().as_deref(), Some("line 95\nline 96"));
        assert_eq!(h.scroll().0, -grown);
        assert_eq!(h.pill(), None);
    });
}

/// Why this matters: one sequence of steps in a hundred can be the one that shows a difference, and that many take too
/// long for every run of the tests.
///
/// Specified: as [`leaving_out_rows_shows_in_nothing`], for more and longer sequences and with longer transcripts.
#[test]
#[ignore = "takes minutes; run it on an optimized build after a change to which rows are drawn"]
fn leaving_out_rows_shows_in_nothing_for_long() {
    for seed in (100..106).step_by(2) {
        compare(&Fixture::TwoTables.transcript(), seed, 60);
        compare(&conversation(5), seed + 1, 60);
    }
}

/// Why this matters: an agent's dots move four times a second while it works, and a transcript that costs more the
/// longer it is takes a processor core for that. This is what the rows are left out for (R-9AFFA).
///
/// Specified: with a table of 2,000 rows, a pulse, a change in the sidebar, a small turn of the wheel and a new row that
/// fits the columns each build no more rows than three views and a half have lines, at the end of the table and in its
/// middle. With the table more than a view away, the first three build none but its heading. A driver of the window
/// still gets every row unless the test says otherwise.
#[test]
fn a_frame_builds_the_table_rows_in_reach() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(
            Fixture::Table(2000).transcript(),
            turn_one(),
            Vec::new(),
        ));
        let steps: [(_, fn(&mut Harness)); 3] = [
            ("a pulse", |h| h.pulse()),
            ("the sidebar", |h| h.sidebar()),
            ("the wheel", |h| h.turn_wheel(4.)),
        ];
        let line = h.read(|_, cx| {
            let size = text_size::current(cx);
            CellMetrics::measure(size, cx).unwrap().line_height()
        });
        for place in ["the end", "the middle"] {
            let view = h.read(|view, _| view.scroll_view().size.height);
            let most = (view * 3.5 / line).ceil();
            for (what, step) in steps {
                let work = h.work_of(step);
                let built = work.total(Stage::BodyRowsBuilt) as f32;
                assert!(built > view * 0.3 / line, "{what} at {place}: {built}");
                assert!(built <= most, "{what} at {place}: {built} of {most}");
                for stage in [Stage::HeightsLearned, Stage::RowsPlaced] {
                    assert_eq!(work.total(stage), 0, "{what} at {place}: {stage:?}");
                }
            }
            let row = format!("\n{}", four_columns(8).last().unwrap());
            let work = h.work_of(|h| h.send(reply(&row)));
            let built = work.total(Stage::BodyRowsBuilt) as f32;
            assert!(built <= most, "a new row, {place}: {built} of {most}");
            assert_eq!(work.total(Stage::HeightsLearned), 1, "a new row, {place}");
            h.turn_wheel(20_000.);
            let (offset, max) = h.scroll();
            assert!(-max < offset && offset < px(0.), "the premise: the middle");
        }
        h.turn_wheel(-1e7);
        h.send(DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: "a line below the table\n".repeat(120),
        });
        h.turn_wheel(-1e7);
        for (what, step) in steps {
            let work = h.work_of(step);
            assert_eq!(work.total(Stage::BodyRowsBuilt), 0, "{what} below it");
            assert_eq!(work.total(Stage::TablesVisited), 1, "{what} below it");
        }
        h.cx.update(|window, _| window.set_driver_enabled(true));
        let work = h.work_of(|h| h.sidebar());
        let rows = 2000 + 2;
        assert_eq!(work.total(Stage::BodyRowsBuilt), rows, "for a driver");
    });
}

/// Why this matters: the longest conversations are thousands of prompts and replies, or one reply of thousands of
/// lines. Every reply has a time beside it, too, which takes a line of text to lay out (R-9AFFA, R-3WY57).
///
/// Specified: with 4,000 prompts and replies, and with a reply of 2,000 lines, a pulse, a change in the sidebar, a small
/// turn of the wheel and a new line each build no more rows than three views and a half have lines, at the end and in the
/// middle. The first three work out no more times than that either.
#[test]
fn a_frame_builds_the_prose_rows_in_reach() {
    for fixture in [Fixture::Plain(4000), Fixture::LongReply(2000)] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.attach(snapshot(fixture.transcript(), turn_one(), Vec::new()));
            let steps: [(_, fn(&mut Harness)); 3] = [
                ("a pulse", |h| h.pulse()),
                ("the sidebar", |h| h.sidebar()),
                ("the wheel", |h| h.turn_wheel(4.)),
            ];
            let line = h.read(|_, cx| {
                let size = text_size::current(cx);
                CellMetrics::measure(size, cx).unwrap().line_height()
            });
            for place in ["the end", "the middle"] {
                let view = h.read(|view, _| view.scroll_view().size.height);
                let most = (view * 3.5 / line).ceil();
                for (what, step) in steps {
                    let what = format!("{what} at {place} of {fixture:?}");
                    let work = h.work_of(step);
                    let built = work.total(Stage::RowsBuilt) as f32;
                    assert!(built > view * 0.3 / line, "{what}: {built}");
                    assert!(built <= most, "{what}: {built} of {most}");
                    assert!(work.total(Stage::TimesShown) as f32 <= built, "{what}");
                    for stage in [Stage::HeightsLearned, Stage::RowsPlaced] {
                        assert_eq!(work.total(stage), 0, "{what}: {stage:?}");
                    }
                }
                let work = h.work_of(|h| h.send(reply("\nOne more line.")));
                let built = work.total(Stage::RowsBuilt) as f32;
                assert!(built <= most, "a new line, {place} of {fixture:?}: {built}");
                h.turn_wheel(10_000.);
                let (offset, max) = h.scroll();
                assert!(-max < offset && offset < px(0.), "the premise: the middle");
            }
        });
    }
}

/// Why this matters: blank space that fills a frame later is what a reader sees of rows that were left out by mistake.
///
/// Specified: Home, End, a turn of the wheel over most of the transcript and Tab to the top of a tall visible table
/// each draw their destination in the first frame. Each row is as tall as it was counted.
#[test]
fn a_jump_draws_what_it_goes_to_at_once() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Fixture::TwoTables.transcript(), None, Vec::new()));
        // At this width the first Shift+Tab from Transcript reaches the pan stop.
        // The next reaches Copy and must reveal the header hundreds of rows above.
        h.pane_width(400.);
        h.choose();
        keys(h.cx, "shift-tab");
        let (_, max) = h.scroll();
        let steps: [(_, fn(&mut Harness)); 5] = [
            ("Home", |h| h.cx.simulate_keystrokes("home")),
            ("End", |h| h.cx.simulate_keystrokes("end")),
            ("the wheel", |h| {
                // The usual wheel position is outside this narrow pane.
                let center = h.read(|view, _| view.scroll_view().center());
                h.cx.simulate_event(wheel_at(center, 1e4));
            }),
            ("End again", |h| h.cx.simulate_keystrokes("end")),
            ("the top of the visible table", |h| {
                h.cx.simulate_keystrokes("shift-tab shift-tab");
            }),
        ];
        for (what, step) in steps {
            let (before, _) = h.scroll();
            let drawn = h.work_of(|h| h.sidebar()).total(Stage::BodyRowsBuilt);
            assert!(drawn < 200, "the premise: most rows are left out, {drawn}");
            let work = h.work_of(step);
            let after = h.read(|view, _| view.scroll_offset());
            let view = h.read(|view, _| view.scroll_view().size.height);
            assert!(
                (after - before).abs() > view * 2.,
                "the premise: {what} jumps"
            );
            assert_eq!(work.total(Stage::HeightsLearned), 0, "{what}");
            assert_eq!(h.scroll(), (after, max), "{what}: and stays there");
        }
    });
}

/// Why this matters: a screen reader reads a table from its first row to its last, wherever the user has scrolled, and
/// in GPUI it can only read what is drawn (R-PW8TS, R-R6TZG). One can connect at any time, long after rows were left
/// out.
///
/// Specified: once a screen reader connects with the middle of a table in view, the window's accessibility tree is the
/// same as with every row drawn, with every cell in it. That stays so through a pulse, a sideways pan, focus on another
/// table, other pane widths, new rows, an opened link destination, an inert surface, and a time behind a shell tab.
#[test]
fn a_screen_reader_that_connects_late_gets_every_row() {
    let trace = |h: &mut Harness| {
        let mut titles = four_columns(150);
        titles[0] = "| # | A title | An owner | Any state |".into();
        let mut lines = titles;
        lines.push("\nBetween them.\n".into());
        lines.extend(four_columns(150));
        h.attach(snapshot(
            vec![reply(&lines.join("\n"))],
            turn_one(),
            Vec::new(),
        ));
        h.pane_width(620.);
        h.turn_wheel(4_000.);
        let work = h.work_of(|h| h.sidebar());
        let before = work.total(Stage::BodyRowsBuilt);
        let steps: [(_, fn(&mut Harness)); 10] = [
            ("connecting", |h| h.cx.simulate_accessibility_activation()),
            ("a pulse", |h| h.pulse()),
            // Only in a pane this narrow is there something to pan to, and a table that Tab stops at.
            ("a pan", |h| {
                h.pane_width(400.);
                h.cx.simulate_event(gpui::ScrollEvent {
                    position: gpui::point(px(200.), px(200.)),
                    delta: gpui::ScrollDelta::Pixels(gpui::point(px(-60.), px(0.))),
                    ..Default::default()
                });
            }),
            ("focus", |h| {
                h.choose();
                // Only visible tables participate, so bring the first back before reaching its Copy button.
                keys(h.cx, "shift-tab shift-tab home shift-tab shift-tab");
            }),
            ("a wider pane", |h| h.pane_width(620.)),
            ("a narrower pane", |h| h.pane_width(480.)),
            ("a new row", |h| h.send(reply("\n| new | a | b | c |"))),
            ("a link's destination", |h| {
                let link = h.visible_link().expect("the premise: a link in view");
                h.click_with(link, cmd());
            }),
            ("an inert surface", |h| {
                let view = h.view.clone();
                h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
            }),
            ("a shell tab, and back", |h| {
                h.show(false);
                h.show(true);
            }),
        ];
        let trees: Vec<_> = steps
            .into_iter()
            .map(|(what, step)| {
                step(h);
                settle(h.cx);
                (what, test_support::accessibility_tree(h.cx))
            })
            .collect();
        (before, trees)
    };
    let (most, expected) = seen(Rendering::Whole, trace);
    let (before, trees) = seen(Rendering::InReach, trace);
    assert_eq!(most, 300, "the premise: every row");
    assert!(
        before < 150,
        "the premise: {before} rows before it connects"
    );
    for ((what, tree), (_, expected)) in trees.iter().zip(&expected) {
        let named = |name: &str| {
            let named = tree.iter().filter(|node| node["aria"]["label"] == name);
            named.count()
        };
        assert_eq!(named("#: 0"), 2, "{what}: the first row of each");
        assert_eq!(named("#: 149"), 2, "{what}: the last row of each");
        if *what == "focus" {
            // Read the existing tree. Enabling the test driver would force every row to draw.
            let focus = tree.last().expect("the accessibility focus");
            assert!(
                tree.iter()
                    .any(|node| &node["id"] == focus && node["aria"]["label"] == "Copy table"),
                "the premise: focus on the only finished table's Copy button"
            );
        }
        if ["a pan", "focus"].contains(what) {
            let both = named("Table columns");
            assert_eq!(both, 2, "the premise, {what}: both tables can be panned");
            let panned = named("More columns to the left");
            assert_eq!(panned, 1, "the premise, {what}: one of them is");
        }
        for (node, expected) in tree.iter().zip(expected) {
            assert_eq!(node, expected, "{what}");
        }
        assert_eq!(tree.len(), expected.len(), "{what}");
    }
}

/// Why this matters: what a user must not miss, such as a warning or what they approved, may be far above the view when
/// their screen reader connects (R-R6TZG).
///
/// Specified: a conversation starts with a notice, a warning, a shortened path, a link with a closed destination,
/// folded work and a settled form, and goes on for a long time. Once a screen reader connects at its end or in its
/// middle, the window's accessibility tree is the same as with every row drawn, with all of those in it. That stays so
/// through a pulse, a narrower pane, a new line, and a time behind a shell tab.
#[test]
fn a_screen_reader_that_connects_late_hears_all_of_the_conversation() {
    use super::questions::{export_format, settled};
    let start = || {
        let said = |kind, text: &str| DirectAgentOutput::Notice {
            kind,
            text: text.into(),
        };
        let mut start = vec![
            said(NoticeKind::Info, "A notice from the host"),
            said(NoticeKind::Warning, "A warning from the host"),
            reply(
                "The file is /srv/project/some/deep/directory/of/it/main.rs, and \
                 [the manual](https://example.com/manual) says more.",
            ),
        ];
        start.extend(work(1));
        start.push(settled(
            &export_format("q1"),
            farhelm_proto::direct_agent::QuestionOutcome::Declined,
        ));
        start.extend(Fixture::Plain(400).transcript());
        start
    };
    for turned in [0., 3_000.] {
        let trace = |h: &mut Harness| {
            h.attach(snapshot(start(), turn_one(), Vec::new()));
            h.turn_wheel(turned);
            let before = h.work_of(|h| h.sidebar()).total(Stage::RowsBuilt);
            let steps: [(_, fn(&mut Harness)); 5] = [
                ("connecting", |h| h.cx.simulate_accessibility_activation()),
                ("a pulse", |h| h.pulse()),
                ("a narrower pane", |h| h.pane_width(480.)),
                ("a new line", |h| h.send(reply("\nOne more line."))),
                ("a shell tab, and back", |h| {
                    h.show(false);
                    h.show(true);
                }),
            ];
            let trees: Vec<_> = steps
                .into_iter()
                .map(|(what, step)| {
                    step(h);
                    settle(h.cx);
                    (what, test_support::accessibility_tree(h.cx))
                })
                .collect();
            (before, trees)
        };
        let (most, expected) = seen(Rendering::Whole, trace);
        let (before, trees) = seen(Rendering::InReach, trace);
        assert!(
            before < most / 2,
            "the premise: {before} rows of {most} before it connects"
        );
        for ((what, tree), (_, expected)) in trees.iter().zip(&expected) {
            let all = serde_json::Value::from(tree.clone()).to_string();
            for says in [
                "A notice from the host",
                "A warning from the host",
                "/srv/project/some/deep/directory/of/it/main.rs",
                "https://example.com/manual",
                "6 reads",
                "Question declined: ",
            ] {
                assert!(all.contains(says), "{what}: {says}");
            }
            for (node, expected) in tree.iter().zip(expected) {
                assert_eq!(node, expected, "{what}");
            }
            assert_eq!(tree.len(), expected.len(), "{what}");
        }
    }
}

/// Why this matters: a row that is no longer drawn has no place on screen, so a hover or a press that was on it is on
/// nothing. A click that ended there would open a link that the user can't see.
///
/// Specified: a link in a table is under the pointer and pressed. The wheel takes it so far away that its row isn't
/// drawn. It is no longer hovered, and letting go opens nothing, also once the wheel has brought it back under the
/// pointer that hasn't moved.
#[test]
fn a_row_that_leaves_reach_takes_its_hover_and_press_along() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Fixture::Table(600).transcript(), None, Vec::new()));
        h.turn_wheel(5_000.);
        let link = h.visible_link().expect("the premise: a link in view");
        h.rest_on(link);
        let row = (0..h.rows().len())
            .find(|row| h.points_at(*row))
            .expect("the premise: the pointer is on it");
        h.cx.simulate_mouse_down(link, MouseButton::Left, Modifiers::none());
        let work = h.work_of(|h| h.turn_wheel(4_000.));
        assert!(
            work.total(Stage::BodyRowsBuilt) < 300,
            "the premise: not every row is drawn"
        );
        assert!(!h.points_at(row));
        h.turn_wheel(-4_000.);
        assert!(!h.points_at(row), "the pointer hasn't moved");
        h.cx.simulate_mouse_up(link, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.cx.opened_url(), None);
        // The same click on it does open it once the pointer has moved, so that it isn't just a bad place to click.
        h.rest_on(link + gpui::point(px(3.), px(0.)));
        h.click_at(link + gpui::point(px(3.), px(0.)));
        assert!(h.cx.opened_url().is_some());
    });
}

/// Why this matters: a file check is a request to the session's host. One for every path that comes near the view would
/// send hundreds of them for one turn of the wheel (R-NFHM0).
///
/// Specified: with a table that has a file path in every row and the pointer resting beside them, scrolling through the
/// table asks about no file. Moving the pointer onto a path asks about that one.
#[test]
fn rows_that_come_into_reach_ask_about_no_file() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut lines = vec!["| File | Size |".to_string(), "| --- | --- |".into()];
        lines.extend((0..400).map(|row| format!("| /srv/project/file-{row}.rs | {row} |")));
        h.attach(snapshot(vec![reply(&lines.join("\n"))], None, Vec::new()));
        h.rest_pointer();
        let drawn = h.work_of(|h| h.sidebar()).total(Stage::BodyRowsBuilt);
        assert!(drawn < 200, "the premise: most rows are left out, {drawn}");
        let (end, _) = h.scroll();
        for _ in 0..20 {
            h.turn_wheel(400.);
        }
        assert_eq!(h.scroll().0, end + px(8_000.), "the premise: it scrolled");
        settle(h.cx);
        assert!(h.transfers.take().is_empty());
        let link = h.visible_link().expect("the premise: a path in view");
        h.rest_on(link);
        let (file, _) = h.file_check();
        assert!(file.starts_with("/srv/project/file-"), "{file}");
    });
}

/// Why this matters: only the layout finds out that the pane got wider, and the rows to draw are chosen before it. In
/// a narrow pane few rows fill the view, and in a wide one many (R-Q76YA).
///
/// Specified: a pane that goes from very narrow to very wide, with the middle of a table of long cells in view, never
/// shows blank space for a row, in any frame. The row that starts at the top of the view keeps its place at every
/// width. The same goes for long lines of prose, with no table to ask for the second frame that measures the rest.
#[test]
fn a_much_wider_pane_shows_no_blank_space() {
    let words = "several words that wrap in a narrow column ".repeat(6);
    let mut table = vec!["| A | B | C |".to_string(), "|---|---|---|".into()];
    table.extend((0..300).map(|row| format!("| {row} {words} | {words} | {words} |")));
    let prose: Vec<_> = (0..300)
        .map(|line| format!("- {line} {}", words.repeat(3)))
        .collect();
    for (lines, heading) in [(table, Some("A")), (prose, None)] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.attach(snapshot(vec![reply(&lines.join("\n"))], None, Vec::new()));
            h.turn_wheel(60.);
            let middle = f32::from(h.scroll().1) / 2.;
            h.turn_wheel(middle);
            // Only now, since the wheel turns at a place that so narrow a pane doesn't reach.
            h.pane_width(420.);
            h.draw(Rendering::InReachForDriver);
            let heading = heading.map_or(px(0.), |name| h.place(name).size.height);
            let top = |h: &mut Harness| {
                h.read(|view, _| {
                    let rows = view.geometry();
                    let row = rows.first_below(view_top(view) + heading);
                    let top = rows.top(row).unwrap() + view.scroll_offset();
                    (row, top, view.scroll_view().size.height)
                })
            };
            // The start of a row goes to the top of the view, or just above. What is held in place is where a row starts,
            // so one that the reader is deep into ends above the view once it gets shorter.
            let up = heading - top(&mut h).1 - px(8.);
            let inside = gpui::point(px(200.), px(150.));
            h.cx.simulate_event(wheel_at(inside, f32::from(up)));
            let before = top(&mut h);
            let middle = (100..200).contains(&before.0);
            assert!(middle, "the premise: at row {}", before.0);
            for width in [3_000., 420., 1_500., 420.] {
                let work = h.work_of(|h| h.pane_width(width));
                assert!(work.passes.len() > 1, "{width}: it takes another frame");
                let gone = work.passes[0][&Stage::RowsBuilt] < 300;
                assert!(gone, "the premise: rows are left out in the first one");
                let (row, place, _) = top(&mut h);
                assert_eq!((row, place), (before.0, before.1), "{width}");
            }
            assert_eq!(top(&mut h), before);
        });
    }
}

/// Why this matters: prompts that wait for their turn stand below the transcript, and a few long ones fill a small
/// pane. The agent's dots move all the while (R-9AFFA).
///
/// Specified: with a long table, and waiting prompts taller than the pane, a reader who scrolled up within those
/// prompts gets no more of the table's rows drawn than one at the end of the table would. That holds also where all
/// that is in view of the table is behind its heading, which its end is pushing out: no row can be read there, so none
/// is held still, and that alone must not draw the whole table.
#[test]
fn reading_the_waiting_prompts_does_not_draw_the_table() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(
            Fixture::Table(600).transcript(),
            turn_one(),
            Vec::new(),
        ));
        h.send(queue_updated(&["and more words ".repeat(400).as_str()], 1));
        h.turn_wheel(-1e7);
        h.turn_wheel(60.);
        let work = h.work_of(|h| h.pulse());
        let past = h.read(|view, _| view.geometry().end_above(view_top(view)));
        assert!(past, "the premise: no row is in view");
        assert!(!h.read(|view, _| view.following()), "the premise");
        let built = work.total(Stage::BodyRowsBuilt);
        assert!(built < 200, "{built}");

        let last = h.rows().len() - 1;
        let end = |h: &mut Harness| {
            h.read(|view, _| {
                let rows = view.geometry();
                rows.top(last).unwrap() + rows.height(last).unwrap() - view_top(view)
            })
        };
        let up = px(10.) - end(&mut h);
        h.turn_wheel(f32::from(up));
        let work = h.work_of(|h| h.pulse());
        let shows = end(&mut h);
        assert!(
            shows > px(5.) && shows < px(15.),
            "the premise: a sliver of the table is in view, {shows:?}"
        );
        assert!(!h.read(|view, _| view.following()), "the premise");
        let built = work.total(Stage::BodyRowsBuilt);
        assert!(built < 200, "{built} with the heading pushed out");
    });
}

/// How far down the content the top of the view is.
fn view_top(view: &DirectAgentView) -> gpui::Pixels {
    -view.scroll_offset()
}
