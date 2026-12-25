//! Leaving out the table rows that are out of reach ([`super::super::geometry`], "The rows in reach").
//!
//! None of it may show. So most tests here do the same things to two views, one of which draws every row
//! ([`Rendering::Whole`]), and compare what there is to see, to press or to hear. In every frame of every test the
//! blank space for the rows left out also checks that it is out of view itself.
//!
//! Where a line wraps decides how tall a row is, so these tests use the real text system.

use super::super::tally::Stage;
use super::super::view::Rendering;
use super::rendering::{Fixture, four_columns, reply};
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
    /// what that was.
    fn anything(&mut self, dice: &mut Dice) -> String {
        match dice.roll(21) {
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
                let work = h.work_of(|h| did = h.anything(&mut dice));
                assert_eq!(work.total(Stage::GapsSeen), 0, "blank space in view, {did}");
                settle(h.cx);
                let work = h.work_of(|h| h.sidebar());
                fewest = fewest.min(work.total(Stage::BodyRowsBuilt));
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
/// change of size and every new line goes by where those rows would be (R-Q76YA, R-PW8TS).
///
/// Specified: for a random sequence of wheel turns, keys, sizes, display scales, new rows and tables, text sizes,
/// clicks, and copies from selections that go beyond the view, every step leaves the same things in the same places,
/// the same focus, the same scroll range and the same text on the clipboard as when every row is drawn. No frame on the
/// way shows blank space. Some rows are left out.
#[test]
fn leaving_out_rows_shows_in_nothing() {
    let mut lines = four_columns(80);
    lines.push("\nBetween them.\n".into());
    lines.extend(four_columns(80));
    let transcript = [reply(&lines.join("\n"))];
    for seed in 1..=2 {
        compare(&transcript, seed, 30);
    }
}

/// Why this matters: one sequence of steps in a hundred can be the one that shows a difference, and that many take too
/// long for every run of the tests.
///
/// Specified: as [`leaving_out_rows_shows_in_nothing`], for more and longer sequences and with longer tables.
#[test]
#[ignore = "takes minutes; run it on an optimized build after a change to which rows are drawn"]
fn leaving_out_rows_shows_in_nothing_for_long() {
    for seed in 100..106 {
        compare(&Fixture::TwoTables.transcript(), seed, 60);
    }
}

/// Why this matters: an agent's dots move four times a second while it works, and a transcript that costs more the
/// longer it is takes a processor core for that. This is what the rows are left out for (R-9AFFA).
///
/// Specified: with a table of 2,000 rows, a pulse, a change in the sidebar and a small turn of the wheel each build no
/// more rows than three views and a half have lines, at the end of the table and in its middle. With the table more
/// than a view away, they build none but its heading. A driver of the window still gets every row unless the test says
/// otherwise.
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
        assert_eq!(work.total(Stage::BodyRowsBuilt), 2000, "for a driver");
    });
}

/// Why this matters: blank space that fills a frame later is what a reader sees of rows that were left out by mistake.
///
/// Specified: Home, End, a turn of the wheel over most of the transcript and Tab to a table far away each draw what
/// they go to in the first frame they cause. Each row of that frame is as tall as it was counted.
#[test]
fn a_jump_draws_what_it_goes_to_at_once() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Fixture::TwoTables.transcript(), None, Vec::new()));
        h.choose();
        keys(h.cx, "shift-tab");
        let (_, max) = h.scroll();
        let steps: [(_, fn(&mut Harness)); 5] = [
            ("Home", |h| h.cx.simulate_keystrokes("home")),
            ("End", |h| h.cx.simulate_keystrokes("end")),
            ("the wheel", |h| h.turn_wheel(1e4)),
            ("End again", |h| h.cx.simulate_keystrokes("end")),
            ("a table far away", |h| {
                h.cx.simulate_keystrokes("shift-tab shift-tab shift-tab shift-tab");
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
/// table, a narrower pane, new rows, an opened link destination, an inert surface, and a time behind a shell tab.
#[test]
fn a_screen_reader_that_connects_late_gets_every_row() {
    fn tree(h: &mut Harness) -> Vec<serde_json::Value> {
        let tree = h.cx.update(|window, _| window.debug_a11y_tree_json());
        let mut tree: serde_json::Value =
            serde_json::from_str(&tree.expect("the premise: a screen reader")).unwrap();
        let nodes = tree["nodes"].as_object_mut().unwrap();
        let mut nodes: Vec<_> = std::mem::take(nodes)
            .into_iter()
            .map(|(id, mut node)| {
                node["id"] = id.into();
                node
            })
            .collect();
        nodes.push(tree["gpui_focus"].take());
        nodes
    }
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
        let steps: [(_, fn(&mut Harness)); 9] = [
            ("connecting", |h| h.cx.simulate_accessibility_activation()),
            ("a pulse", |h| h.pulse()),
            ("a pan", |h| {
                h.cx.simulate_event(gpui::ScrollEvent {
                    position: gpui::point(px(200.), px(200.)),
                    delta: gpui::ScrollDelta::Pixels(gpui::point(px(-60.), px(0.))),
                    ..Default::default()
                });
            }),
            ("focus", |h| {
                h.choose();
                keys(h.cx, "shift-tab shift-tab shift-tab shift-tab");
            }),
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
                (what, tree(h))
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
        for (node, expected) in tree.iter().zip(expected) {
            assert_eq!(node, expected, "{what}");
        }
        assert_eq!(tree.len(), expected.len(), "{what}");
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
/// shows blank space for a row, in any frame. The row at the top of the view keeps its place, and back again.
#[test]
fn a_much_wider_pane_shows_no_blank_space() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let words = "several words that wrap in a narrow column ".repeat(6);
        let mut lines = vec!["| A | B | C |".to_string(), "|---|---|---|".into()];
        lines.extend((0..300).map(|row| format!("| {row} {words} | {words} | {words} |")));
        h.attach(snapshot(vec![reply(&lines.join("\n"))], None, Vec::new()));
        h.pane_width(420.);
        h.turn_wheel(60.);
        let middle = f32::from(h.scroll().1) / 2.;
        h.turn_wheel(middle);
        h.draw(Rendering::InReachForDriver);
        let heading = h.place("A").size.height;
        let top = |h: &mut Harness| {
            let view = h.read(|view, _| view.scroll_view());
            let row = h.read(|view, _| {
                let y = view_top(view) + heading;
                view.geometry().first_below(y)
            });
            let top = h.read(|view, _| view.geometry().top(row).unwrap() + view.scroll_offset());
            (row, top, view.size.height)
        };
        let before = top(&mut h);
        for width in [3_000., 420., 1_500., 420.] {
            let work = h.work_of(|h| h.pane_width(width));
            assert!(work.passes.len() > 1, "{width}: it takes another frame");
            let gone = work.passes[0][&Stage::BodyRowsBuilt] < 300;
            assert!(gone, "the premise: rows are left out in the first one");
        }
        assert_eq!(top(&mut h), before);
    });
}

/// Why this matters: prompts that wait for their turn stand below the transcript, and a few long ones fill a small
/// pane. The agent's dots move all the while (R-9AFFA).
///
/// Specified: with a long table, and waiting prompts taller than the pane, a reader who scrolled up within those
/// prompts gets no more of the table's rows drawn than one at the end of the table would.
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
    });
}

/// How far down the content the top of the view is.
fn view_top(view: &DirectAgentView) -> gpui::Pixels {
    -view.scroll_offset()
}
