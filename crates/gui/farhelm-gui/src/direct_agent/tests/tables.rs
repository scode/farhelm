//! Tables in replies as the user meets them: drawn in the real view, scrolled, panned, copied and clicked.
//!
//! How a table is recognized, how wide its columns are and which wheel events pan it are tested where they are decided
//! ([`crate::direct_agent::table`], [`crate::direct_agent::columns`], [`crate::direct_agent::pan`]). That the view hands
//! that decision everything it needs, such as a held Shift or a pointer that moved, and keeps the transcript still while
//! a table pans, is tested here.

use super::super::columns::tests::{WORKERS, settled_workers};
use super::super::grid::{MEASURED_ROWS, WEIGHED_TABLES};
use super::super::tally::Stage;
use super::super::transcript::RowText;
use super::*;
use crate::components::{CONFIRMATION, COPIED};

/// The lines of a table too wide for [`PANE`], with `rows` rows below its heading.
fn wide(rows: usize) -> String {
    sized(rows, 14)
}

/// The lines of a table with `rows` rows below its heading. Each column takes about nine characters and can't get
/// narrower. Cell `c` of row `r` holds `cell<r>x<c>`.
fn sized(rows: usize, columns: usize) -> String {
    let line = |cell: &dyn Fn(usize) -> String| {
        let cells: Vec<String> = (0..columns).map(cell).collect();
        format!("| {} |", cells.join(" | "))
    };
    let mut lines = vec![
        line(&|column| format!("Title {column}")),
        line(&|_| "---".into()),
    ];
    lines.extend((0..rows).map(|row| line(&|column| format!("cell{row}x{column}"))));
    lines.join("\n")
}

fn reply(text: &str) -> DirectAgentOutput {
    reply_with_id("table", text)
}

/// Independent replies can each contain a table at byte zero.
fn reply_with_id(id: &str, text: &str) -> DirectAgentOutput {
    DirectAgentOutput::AssistantTextDelta {
        item_id: id.into(),
        revision: crate::direct_agent::tests::next_revision(),
        replace: false,
        observed_at_ms: None,
        text: text.into(),
    }
}

/// Anything after a reply says that the reply is complete.
fn notice(text: &str) -> DirectAgentOutput {
    DirectAgentOutput::Notice {
        kind: farhelm_proto::direct_agent::NoticeKind::Info,
        text: text.into(),
    }
}

impl Harness<'_> {
    /// What a fresh frame draws for assistive technology under exactly this name.
    fn named(&mut self, name: &str) -> Option<gpui::DriverNode> {
        test_support::frame(self.cx)
            .into_iter()
            .find(|node| node.label.as_deref() == Some(name))
    }

    pub(super) fn place(&mut self, name: &str) -> gpui::Bounds<gpui::Pixels> {
        self.named(name)
            .unwrap_or_else(|| panic!("nothing is named {name:?}"))
            .bounds
    }

    /// A wheel or trackpad event at `at` that moves the content by `x` and `y`, in the middle of a gesture and with no
    /// key held.
    fn swipe(&mut self, at: gpui::Point<gpui::Pixels>, x: f32, y: f32) {
        self.swipe_with(at, x, y, Modifiers::none(), gpui::TouchPhase::Moved);
    }

    /// [`Self::swipe`] with `modifiers` held, at `phase` of its gesture.
    fn swipe_with(
        &mut self,
        at: gpui::Point<gpui::Pixels>,
        x: f32,
        y: f32,
        modifiers: Modifiers,
        phase: gpui::TouchPhase,
    ) {
        self.cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(x), px(y))),
            modifiers,
            touch_phase: phase,
            ..Default::default()
        });
        settle(self.cx);
    }

    /// Where everything of exactly this name begins, from the top down: the same cell of several equal tables.
    fn lefts(&mut self, name: &str) -> Vec<gpui::Pixels> {
        self.each(name).iter().map(|bounds| bounds.left()).collect()
    }

    /// The bounds of everything of exactly this name in a fresh frame, from the top down, rows scrolled out of view
    /// included ([`Self::in_view`] tells).
    fn each(&mut self, name: &str) -> Vec<gpui::Bounds<gpui::Pixels>> {
        test_support::frame(self.cx)
            .iter()
            .filter(|node| node.label.as_deref() == Some(name))
            .map(|node| node.bounds)
            .collect()
    }

    /// Whether what is drawn at `bounds` is all on screen, not scrolled out of the transcript.
    fn in_view(&mut self, bounds: gpui::Bounds<gpui::Pixels>) -> bool {
        let transcript = self.place(super::super::view::TRANSCRIPT_STOP_LABEL);
        transcript.top() <= bounds.top() && bounds.bottom() <= transcript.bottom()
    }

    /// Draw the pane `width` wide.
    pub(super) fn pane_width(&mut self, width: f32) {
        let pane = self.pane.clone();
        self.cx.update(|_, cx| {
            pane.update(cx, |pane, cx| {
                pane.width = px(width);
                cx.notify();
            });
        });
        settle(self.cx);
    }

    /// [`Self::place`] in the last frame instead of a fresh one, for a test of whether that frame came by itself.
    fn drawn(&mut self, name: &str) -> gpui::Bounds<gpui::Pixels> {
        let nodes = self.cx.update(|window, _| window.driver_nodes().to_vec());
        let node = nodes
            .iter()
            .find(|node| node.label.as_deref() == Some(name));
        node.unwrap_or_else(|| panic!("nothing is named {name:?}"))
            .bounds
    }

    /// Draw the pane just wide enough for a table's columns, padding included, to share `cells` cells.
    fn table_cells(&mut self, cells: u16) {
        let cell = self.cell();
        // The gutter takes two. The first column's padding hangs into it. The half keeps rounding out of it.
        self.pane_width(16. + cell * (f32::from(cells) + 1.5));
    }

    /// How wide a character is.
    fn cell(&mut self) -> f32 {
        let metrics = self
            .cx
            .update(|_, cx| CellMetrics::measure(text_size::current(cx), cx));
        metrics.unwrap().char_width().into()
    }

    /// The widths in cells of the columns under `titles`, padding included.
    fn columns(&mut self, titles: &[&str]) -> Vec<f32> {
        let cell = self.cell();
        let nodes = test_support::frame(self.cx);
        titles
            .iter()
            .map(|title| {
                let node = nodes
                    .iter()
                    .find(|node| node.label.as_deref() == Some(title));
                let width = f32::from(node.expect("a column").bounds.size.width) / cell;
                assert!((width - width.round()).abs() < 0.2, "{title}: {width}");
                width.round()
            })
            .collect()
    }

    fn clipboard(&mut self) -> Option<String> {
        self.cx.read_from_clipboard().and_then(|item| item.text())
    }
}

/// Why this matters: a table is the one place in the transcript where which column a value is under is the information,
/// and a screen reader can't see columns.
///
/// Specified: each value is named with its column's title, an empty one too, the row and column counts are there, and
/// the values of a column start at the same place in every row. A cell the agent left out takes no node of its own. The
/// pipes and the delimiter are gone.
#[gpui::test]
fn a_reply_table_reads_as_columns(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let table =
        "Before\n\n| When | Plan |\n|---|:--|\n| Mon | long name of a plan |\n| Tue | |\n| Wed |";
    h.attach(snapshot(
        vec![reply(table), notice("after")],
        None,
        Vec::new(),
    ));
    let monday = h.place("When: Mon");
    assert_eq!(h.place("When: Tue").left(), monday.left());
    assert_eq!(h.place("When: Wed").left(), monday.left());
    assert_eq!(h.place("When").left(), monday.left());
    let plan = h.place("Plan: long name of a plan");
    assert_eq!(plan.top(), monday.top());
    assert!(plan.left() >= monday.right());
    assert_eq!(h.place("Plan: empty").left(), plan.left());
    let empty = test_support::frame(h.cx)
        .into_iter()
        .filter(|node| node.label.as_deref() == Some("Plan: empty"))
        .count();
    assert_eq!(empty, 1);
    let (texts, _) = h.painted();
    for gone in ["|", "---", ":--"] {
        assert!(texts.iter().all(|text| !text.contains(gone)), "{texts:?}");
    }
    assert!(h.named("3 rows").is_some());
}

/// Why this matters: a table in a list item is indented by the agent. Drawn at the edge it would look like it belongs to
/// something else, and in a narrow pane the indentation must not take the room the values need.
///
/// Specified: an indented table's cells, a row with too many of them included, are as many characters further in than
/// the same table's without the indentation. In a pane where that would be more than half of the room for text, it is
/// half. The table still ends at the pane's right edge, so panning brings its last column into view whole.
#[gpui::test]
fn an_indented_table_is_drawn_further_in(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let lead = " ".repeat(12);
    let lines = ["|a|b|", "|-|-|", "|one|two|", "|x|y|zzz|"];
    let indented = lines.map(|line| format!("{lead}{line}")).join("\n");
    h.attach(snapshot(
        vec![
            reply(
                &lines
                    .join("\n")
                    .replace("one", "flush")
                    .replace("two", "flat"),
            ),
            notice("between"),
            reply_with_id("second", &indented),
            notice("after"),
        ],
        None,
        Vec::new(),
    ));
    let cell = h.cell();
    let further = |h: &mut Harness<'_>| {
        let (flush, inner) = (h.place("a: flush").left(), h.place("a: one").left());
        f32::from(inner - flush) / cell
    };
    assert!((further(&mut h) - 12.).abs() < 0.1, "{}", further(&mut h));
    let surplus: Vec<_> = test_support::frame(h.cx)
        .into_iter()
        .filter(|node| node.label.as_deref() == Some("|x|y|zzz|"))
        .map(|node| f32::from(node.bounds.left()) / cell)
        .collect();
    assert_eq!(surplus.len(), 2, "the premise: a surplus row in each table");
    assert!((surplus[1] - surplus[0] - 12.).abs() < 0.1, "{surplus:?}");

    // 16 cells for a table's columns are 15 for text, so half of that is less than the 12 the agent wrote.
    h.table_cells(16);
    let narrow = further(&mut h);
    assert!((7. ..=8.).contains(&narrow), "{narrow}");
    let edge = 16. + cell * 17.5;
    assert!(f32::from(h.place("b: two").right()) > edge, "the premise");
    let at = h.place("a: one").center();
    h.swipe(at, -100_000., 0.);
    let end = f32::from(h.place("b: two").right());
    assert!(end <= edge && end > edge - cell * 2., "{end} of {edge}");
}

/// Why this matters: the reader spends nearly all their time going up and down, and a table that catches the wheel on
/// the way makes the whole transcript feel broken.
///
/// Specified: the same vertical turns move the transcript equally whether the pointer rests on a wide table's heading,
/// its cells or its scrollbar, or on prose, and they never pan it, also when they are a little crooked. That holds for a
/// table that is panned halfway, which could go either way, and for one at its end.
#[gpui::test]
fn vertical_turns_over_a_table_scroll_as_over_prose(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = format!("{}\n\nprose here\n\n{}", wide(4), "line\n".repeat(80));
    h.attach(snapshot(
        vec![reply(&text), notice("after")],
        None,
        Vec::new(),
    ));
    h.choose();
    let spots = ["Title 1", "Title 1: cell3x1", "Table columns", "prose here"];
    keys(h.cx, "shift-tab home tab");
    let unpanned = h.place("Title 0").left();
    for pan in [-60., -100_000.] {
        let table = h.place("Title 0: cell1x0").center();
        h.swipe(table, pan, 0.);
        for spot in spots {
            keys(h.cx, "shift-tab home tab");
            assert_eq!(h.scroll().0, px(0.), "the premise: at the top");
            // Only the heights matter for the ones that a pan moved out of view.
            let at = gpui::point(table.x, h.place(spot).center().y);
            let left = h.place("Title 0").left();
            assert!(left < unpanned, "the premise: it is panned");
            h.swipe(at, 0., -30.);
            assert_eq!(h.scroll().0, px(-30.), "{spot}");
            h.swipe(at, 4., -20.);
            assert_eq!(h.scroll().0, px(-50.), "{spot}");
            assert_eq!(h.place("Title 0").left(), left, "{spot}");
            h.swipe(at, -4., 25.);
            assert_eq!(h.scroll().0, px(-25.), "{spot}");
            assert_eq!(h.place("Title 0").left(), left, "{spot}");
        }
    }
}

/// Why this matters: the columns that don't fit can only be read by panning, and a pan that also moved the transcript,
/// or another table, would lose the row the reader was on.
///
/// Specified: with the transcript scrolled so that it could go either way, a sideways swipe over one of two equal tables
/// moves all of that table's rows together and leaves the other table and the transcript where they are. The table stops
/// at both ends, and a swipe that goes on there still doesn't scroll the transcript.
#[gpui::test]
fn a_sideways_swipe_pans_one_table(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let above = format!("prose here\n{}\n{}", "line\n".repeat(7), wide(2));
    let below = format!("{}\n\n{}", wide(2), "line\n".repeat(80));
    h.attach(snapshot(
        vec![
            reply(&above),
            notice("between"),
            reply_with_id("second", &below),
            notice("after"),
        ],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-tab home tab");
    let prose = h.place("prose here").center();
    h.swipe(prose, 0., -60.);
    let (offset, max) = h.scroll();
    assert!(
        -max + px(60.) < offset && offset <= px(-60.),
        "the premise: room both ways: {offset:?} of {max:?}"
    );
    let before = h.lefts("Title 0: cell0x0");
    let cells = h.each("Title 1: cell1x1");
    assert!(
        cells.len() == 2 && cells.into_iter().all(|cell| h.in_view(cell)),
        "the premise: two tables in view"
    );
    let at = h.place("Title 1: cell1x1").center();
    // Checked after each swipe: one back the other way could undo what one of them scrolled.
    let pan = |h: &mut Harness<'_>, x: f32, y: f32| {
        h.swipe(at, x, y);
        assert_eq!(h.scroll().0, offset, "{x} {y}: the transcript stays");
    };
    pan(&mut h, -40., 6.);
    for name in ["Title 0", "Title 0: cell0x0", "Title 0: cell1x0"] {
        assert_eq!(h.lefts(name), [before[0] - px(40.), before[1]], "{name}");
    }
    pan(&mut h, -100_000., 0.);
    let last = h.place("Title 13").right();
    pan(&mut h, -50., 0.);
    assert_eq!(h.place("Title 13").right(), last, "stops at the right");
    assert!(last <= px(PANE.0), "the last column is in view: {last:?}");
    pan(&mut h, 100_000., 0.);
    assert_eq!(h.lefts("Title 0: cell0x0"), before);
    pan(&mut h, 50., 0.);
    assert_eq!(h.lefts("Title 0: cell0x0"), before, "stops at the left");
}

/// Why this matters: a plain mouse has only the one wheel, so Shift is how its user sees the columns that don't fit. The
/// decision is [`crate::direct_agent::pan`]'s, which can only make it if the view says that Shift is held.
///
/// Specified: a vertical wheel turn with Shift held over a wide table pans it by that distance and leaves the transcript
/// where it is, though there is room to scroll.
#[gpui::test]
fn a_wheel_turned_with_shift_pans_the_table(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = format!("{}\n\n{}", wide(3), "line\n".repeat(80));
    h.attach(snapshot(
        vec![reply(&text), notice("after")],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-tab home tab");
    let (offset, max) = h.scroll();
    assert!(
        offset == px(0.) && max > px(60.),
        "the premise: at the top with room below: {offset:?} of {max:?}"
    );
    let left = h.place("Title 0").left();
    let at = h.place("Title 1: cell1x1").center();
    h.swipe_with(at, 0., -60., Modifiers::shift(), gpui::TouchPhase::Moved);
    assert_eq!(h.place("Title 0").left(), left - px(60.));
    assert_eq!(h.scroll().0, offset);
}

/// Why this matters: what is left of a pan's momentum must not move another table that comes under the pointer, but a
/// user who swipes again, or first moves the pointer to another table, means that one. Without this the new swipe does
/// nothing until the user happens to pause. The view has to tell [`crate::direct_agent::pan`] of both.
///
/// Specified: after a pan of one table, a sideways event over a second one pans nothing. With no time passing, so that no
/// pause ends the pan, the next one pans the second table if it begins a gesture, or if the pointer moved before it.
#[gpui::test]
fn a_new_gesture_or_a_moved_pointer_lets_go_of_a_table(cx: &mut TestAppContext) {
    for moves in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(snapshot(
            vec![
                reply(&wide(2)),
                notice("between"),
                reply_with_id("second", &wide(2)),
                notice("after"),
            ],
            None,
            Vec::new(),
        ));
        let [first, second] = h.each("Title 1: cell1x1")[..] else {
            panic!("the premise: two tables");
        };
        assert!(
            h.in_view(first) && h.in_view(second),
            "the premise: both in view"
        );
        let left = h.lefts("Title 0")[0];
        let panned = left - px(40.);
        let began = h.cx.executor().now();
        h.swipe(first.center(), -40., 0.);
        h.swipe(second.center(), -40., 0.);
        assert_eq!(
            h.lefts("Title 0"),
            [panned, left],
            "the premise: the pan is still the first table's"
        );
        if moves {
            h.rest_on(second.center());
            h.swipe(second.center(), -40., 0.);
        } else {
            let begins = gpui::TouchPhase::Started;
            h.swipe_with(second.center(), -40., 0., Modifiers::none(), begins);
        }
        assert_eq!(
            h.lefts("Title 0"),
            [panned, panned],
            "pointer moved: {moves}"
        );
        assert_eq!(h.cx.executor().now(), began, "the premise: no pause");
        app.quit();
    }
}

/// Why this matters: the arrows are how a reader sees that a wide table goes on. An arrow the table was panned to the end
/// of has nothing to say, and it used to stay silent after the table was panned back under a resting pointer.
///
/// Specified: with the pointer resting on a wide table's right arrow, its help shows, goes when the table is panned to
/// its end, and shows again once the table is panned back.
#[gpui::test]
fn an_arrows_help_comes_back_after_a_pan_to_the_end(cx: &mut TestAppContext) {
    const RIGHT: &str = "More columns to the right";
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![reply(&wide(2)), notice("after")],
        None,
        Vec::new(),
    ));
    let arrow = h.place(RIGHT).center();
    h.rest_on(arrow);
    let help = |h: &mut Harness<'_>| {
        test_support::redraw(h.cx);
        test_support::advance(h.cx, crate::layers::HOVER_DELAY);
        let shown =
            h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx));
        shown.map(|shown| shown.text.to_string())
    };
    assert_eq!(help(&mut h).as_deref(), Some(RIGHT));
    h.swipe(arrow, -100_000., 0.);
    assert!(h.named(RIGHT).is_none(), "the premise: panned to its end");
    assert_eq!(help(&mut h), None);
    h.swipe(arrow, 100_000., 0.);
    assert!(h.named(RIGHT).is_some(), "the premise: panned back");
    assert_eq!(help(&mut h).as_deref(), Some(RIGHT));
}

/// The right arrow shares a corner with the transcript scrollbar and, when the rail
/// is pinned, the jump button. Even the last pixel of the arrow must pan the table.
/// Both arrows move three quarters of the visible width and leave the draft focused.
#[gpui::test]
fn table_arrows_pan_without_taking_focus(cx: &mut TestAppContext) {
    const RIGHT: &str = "More columns to the right";
    const LEFT: &str = "More columns to the left";
    for rows in [2, 60] {
        let mut h = harness(cx);
        h.pane_width(400.);
        h.attach(snapshot(
            vec![reply(&wide(rows)), notice(&"after\n".repeat(80))],
            None,
            Vec::new(),
        ));
        h.choose();
        h.wheel(100_000.);
        settle(h.cx);
        let scroll = h.scroll();
        assert!(scroll.1 > px(0.) && scroll.0 == px(0.));
        assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
        assert!(h.editor_focused());
        let start = h.place("Title 0").left();
        assert!(h.named(LEFT).is_none());
        let right = h.named(RIGHT).expect("the table overflows");
        assert_eq!(right.role, Some(crate::components::Role::Button));
        let arrow = right.bounds;
        assert!(h.in_view(arrow));
        let track = h.place("Transcript history");
        assert!(
            (track.left() - arrow.right()).abs() <= px(1.),
            "the full-width table's arrow {arrow:?} abuts the track {track:?}"
        );
        let last_row = h.place(&format!("Title 0: cell{}x0", rows - 1));
        assert_eq!(
            last_row.bottom() > arrow.bottom(),
            rows == 60,
            "pinned rail"
        );
        let at = gpui::point(arrow.right() - px(1.), arrow.center().y);
        h.rest_on(at);
        h.click_at(at);
        let left = h
            .named(LEFT)
            .unwrap_or_else(|| panic!("click at {at:?} did not pan the {rows}-row table"));
        assert_eq!(left.role, Some(crate::components::Role::Button));
        let step = (arrow.right() - left.bounds.left()) * 0.75;
        assert!((start - h.place("Title 0").left() - step).abs() <= px(2.));
        assert_eq!(h.scroll(), scroll);
        assert!(h.editor_focused());
        h.rest_on(left.bounds.center());
        h.click_at(left.bounds.center());
        assert_eq!(h.place("Title 0").left(), start);
        assert!(h.named(LEFT).is_none());
        assert_eq!(h.scroll(), scroll);
        assert!(h.editor_focused());
    }
}

/// A form can leave too little room to put Latest above the pinned scrollbar.
/// The button must stay on screen without taking clicks meant for the right arrow.
#[gpui::test]
fn latest_and_the_table_arrow_share_a_short_transcript(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pane_width(400.);
    h.attach(snapshot(
        vec![reply(&wide(60)), notice("after")],
        None,
        Vec::new(),
    ));
    let label = super::super::view::TRANSCRIPT_STOP_LABEL;
    let height = h.place(label).size.height;
    h.resize(PANE.1 - f32::from(height) + 32.);
    h.wheel(400.);
    settle(h.cx);
    let pane = h.place(label);
    assert!((pane.size.height - px(32.)).abs() <= px(1.));
    let arrow = h.place("More columns to the right");
    let jump = h.place("↓ Latest");
    assert!(pane.contains(&arrow.center()) && pane.contains(&jump.center()));
    assert!(!jump.intersects(&arrow));
    h.click_at(arrow.center());
    assert!(h.named("More columns to the left").is_some());
    h.click_at(jump.center());
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max);
}

/// Why this matters: a pan is something a reader does while reading up in the transcript. If it counted as reaching the
/// bottom, the next output would throw them there.
///
/// Specified: panning a table while scrolled up leaves the new-lines pill counting.
#[gpui::test]
fn panning_does_not_follow_new_output(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = format!("{}\n\n{}", wide(3), "line\n".repeat(80));
    h.attach(snapshot(vec![reply(&text)], None, Vec::new()));
    h.choose();
    keys(h.cx, "shift-tab home tab");
    let at = h.place("Title 1: cell1x1").center();
    let left = h.place("Title 0").left();
    h.swipe(at, -40., 0.);
    assert!(h.place("Title 0").left() < left, "the premise: it panned");
    h.send(notice("one\ntwo"));
    assert_eq!(h.scroll().0, px(0.));
    assert_eq!(h.pill().as_deref(), Some("↓ 2 new lines"));
}

/// The only control outside the chat in this window follows it, so Tab from
/// there wraps into the chat just as Tab from the top bar does in the app.
/// Twenty complete, wide tables would otherwise add forty stops on the way in.
#[gpui::test]
fn tab_skips_tables_above_the_reader_in_both_directions(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let tables = format!("{}\n\n", wide(1)).repeat(20);
    let text = format!("{tables}{}", "prose\n".repeat(80));
    h.attach(snapshot(
        vec![reply(&text), notice("end")],
        None,
        Vec::new(),
    ));
    h.choose();
    test_support::follow(h.cx, &Rc::new(Cell::new(focus::TabReach::EveryControl)));
    assert!(h.editor_focused());
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    let rails = h.each("Table columns");
    assert_eq!(rails.len(), 20);
    assert!(rails.iter().all(|bar| bar.bottom() <= view.top()));
    assert_eq!(h.each("Copy table").len(), 20);
    let bottom = h.scroll();
    assert!(bottom.1 > px(0.) && bottom.0 == -bottom.1);
    for (key, expected) in [
        ("tab", AFTER_ID),
        ("tab", TRANSCRIPT_STOP_ID),
        ("tab", COMPOSER_ID),
        ("shift-tab", TRANSCRIPT_STOP_ID),
        ("shift-tab", AFTER_ID),
    ] {
        keys(h.cx, key);
        assert!(
            test_support::focus_in(h.cx, expected),
            "{key} should reach {expected}"
        );
        assert_eq!(
            h.scroll(),
            bottom,
            "focus must not scroll back to an old table"
        );
    }

    // Bring the first tables back. Their controls belong between the outside
    // button and Transcript again, in reading order, even on a forward walk.
    keys(h.cx, "tab home");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(TRANSCRIPT_STOP_ID)
    );
    assert_eq!(h.scroll().0, px(0.));
    let copies: Vec<_> = test_support::frame(h.cx)
        .into_iter()
        .filter(|node| {
            node.label.as_deref() == Some("Copy table") && node.bounds.bottom() <= view.bottom()
        })
        .map(|node| node.element_id.unwrap().to_string())
        .collect();
    assert!(copies.len() >= 2, "two tables are back in view");
    keys(h.cx, "tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::super::view::NEW_LINES_ID)
    );
    keys(h.cx, "tab tab");
    assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(AFTER_ID));
    for copy in &copies[..2] {
        keys(h.cx, "tab");
        assert_eq!(test_support::focused_id(h.cx).as_ref(), Some(copy));
        keys(h.cx, "tab");
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            copy.strip_suffix("-copy")
        );
    }
}

/// End scrolls after render. Asking for a frame between the keys could hide a
/// one-frame delay in making the table at the end reachable (R-7Q1B1).
#[gpui::test]
fn shift_tab_reaches_the_table_end_just_revealed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = format!("{}\n{}\n\n{}", wide(2), "\nprose".repeat(80), wide(2));
    h.attach(snapshot(
        vec![reply(&text), notice("end")],
        None,
        Vec::new(),
    ));
    h.choose();
    assert!(h.editor_focused());
    keys(h.cx, "shift-tab home");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(TRANSCRIPT_STOP_ID)
    );
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    let buttons: Vec<_> = test_support::frame(h.cx)
        .into_iter()
        .filter(|node| node.label.as_deref() == Some("Copy table"))
        .collect();
    assert_eq!(buttons.len(), 2);
    assert!(h.in_view(buttons[0].bounds));
    assert!(buttons[1].bounds.top() > view.bottom());
    let last = buttons[1]
        .element_id
        .as_deref()
        .unwrap()
        .strip_suffix("-copy")
        .unwrap();
    keys(h.cx, "end shift-tab");
    assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(last));
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max);
}

/// Copy table is an ordinary button under the Mac keyboard setting. The pan
/// stop is still reachable, and Option-Tab can still get to the button.
#[gpui::test]
fn restricted_tab_skips_copy_table_but_reaches_the_pan_stop(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![reply(&wide(2)), notice("end")],
        None,
        Vec::new(),
    ));
    h.choose();
    test_support::follow(
        h.cx,
        &Rc::new(Cell::new(focus::TabReach::TextFieldsAndPopups)),
    );
    assert!(h.editor_focused());
    let copy = h
        .named("Copy table")
        .unwrap()
        .element_id
        .unwrap()
        .to_string();
    let pan = copy.strip_suffix("-copy").unwrap();
    keys(h.cx, "shift-tab shift-tab");
    assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(pan));
    keys(h.cx, "shift-tab");
    assert!(h.editor_focused(), "both ordinary buttons were skipped");
    keys(h.cx, "tab");
    assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(pan));
    keys(h.cx, "alt-shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(copy.as_str())
    );
}

/// A focused button stays in the order when the user scrolls past it. Its
/// sibling pan stop does not. Withdrawing the table itself must hand focus
/// back to Transcript, even while the button is off screen.
#[gpui::test]
fn a_focused_copy_button_survives_scrolling_but_not_withdrawal(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = format!("{}\n\n{}", wide(2), "line\n".repeat(80));
    h.attach(snapshot(
        vec![reply(&text), notice("end")],
        None,
        Vec::new(),
    ));
    h.choose();
    assert!(h.editor_focused());
    test_support::follow(h.cx, &Rc::new(Cell::new(focus::TabReach::EveryControl)));
    let copy = h
        .named("Copy table")
        .unwrap()
        .element_id
        .unwrap()
        .to_string();
    keys(h.cx, "shift-tab");
    for withdraw in [false, true] {
        keys(h.cx, "home shift-tab shift-tab");
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(copy.as_str())
        );
        h.wheel(-10000.);
        settle(h.cx);
        let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
        assert!(h.place("Table columns").bottom() < view.top());
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(copy.as_str())
        );
        if withdraw {
            h.send(replace_reply(""));
            assert!(h.named("Copy table").is_none());
        } else {
            keys(h.cx, "tab");
        }
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(TRANSCRIPT_STOP_ID)
        );
    }
}

/// Why this matters: a user without a pointer has to be able to reach the columns outside the pane, and must not get
/// stuck in a table on the way through the transcript.
///
/// Specified: going back from the editor reaches the transcript first, as without any table, then the wide table and then
/// its Copy table. On the table Left and Right pan it, and Down and End scroll the transcript instead.
/// End leaves focus on the table until Tab moves it to Transcript. The table is now out of view and the next
/// Shift-Tab skips it.
#[gpui::test]
fn the_keyboard_reaches_and_pans_a_wide_table(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = format!("{}\n\n{}", wide(3), "line\n".repeat(80));
    h.attach(snapshot(
        vec![reply(&text), notice("after")],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::super::view::TRANSCRIPT_STOP_ID)
    );
    keys(h.cx, "home shift-tab");
    let table = test_support::focused_id(h.cx).expect("a focused control");
    keys(h.cx, "shift-tab");
    let copy = test_support::focused_id(h.cx).expect("a focused control");
    assert_eq!(copy, format!("{table}-copy"));
    keys(h.cx, "tab");
    assert_eq!(test_support::focused_id(h.cx).as_ref(), Some(&table));
    let titles: Vec<String> = (0..14).map(|column| format!("Title {column}")).collect();
    let stop = h.place(&format!("Table: {}", titles.join(", ")));
    let left = h.place("Title 0").left();
    keys(h.cx, "right right");
    let panned = h.place("Title 0").left();
    assert!(panned < left);
    keys(h.cx, "left");
    let back = h.place("Title 0").left();
    assert!(panned < back && back < left);
    let (offset, _) = h.scroll();
    keys(h.cx, "down");
    assert!(h.scroll().0 < offset);
    assert_eq!(test_support::focused_id(h.cx).as_ref(), Some(&table));
    assert_eq!(h.place("Title 0").left(), back);
    keys(h.cx, "end");
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max);
    assert!(stop.size.height > px(0.));
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    assert!(h.place("Table columns").bottom() < view.top());
    assert_eq!(test_support::focused_id(h.cx).as_ref(), Some(&table));
    keys(h.cx, "tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(TRANSCRIPT_STOP_ID)
    );
    keys(h.cx, "shift-tab");
    assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(AFTER_ID));
}

/// Why this matters: someone who tabbed to a table and then made the pane wider loses that stop, and with it any way
/// to go on with the keyboard, unless focus goes somewhere.
///
/// Specified: when the focused table's stop goes away because the table now fits, the transcript has focus.
#[gpui::test]
fn focus_returns_to_the_transcript_when_a_table_fits(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![reply(&wide(3)), notice("after")],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-tab shift-tab");
    let table = test_support::focused_id(h.cx).expect("a focused control");
    assert!(table.starts_with("direct-agent-table-"), "{table}");
    assert!(!table.ends_with("-copy"), "{table}");
    let pane = h.pane.clone();
    h.cx.update(|_, cx| {
        pane.update(cx, |pane, cx| {
            pane.width = px(4000.);
            cx.notify();
        });
    });
    settle(h.cx);
    test_support::redraw(h.cx);
    settle(h.cx);
    assert!(h.named("Table columns").is_none(), "the premise: it fits");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(super::super::view::TRANSCRIPT_STOP_ID)
    );
}

/// Why this matters: a table is copied to be pasted into a spreadsheet or a message, so the columns outside the pane
/// have to come along, and nothing the user couldn't see may (R-Z6HX9).
///
/// Specified: Copy table writes every row with tabs between the cells the agent wrote, keeps an empty cell it wrote,
/// adds none for cells it left out, spells a tab out, keeps a line with too many cells as it is on one line, and leaves
/// out a link's hidden destination. Leading reply padding must not shift the copied range past the heading.
/// It goes through the tracked write. A table that is still arriving can't be copied.
#[gpui::test]
fn copy_table_copies_what_every_cell_shows(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let table = "\n \t\n| A | B | C |\n|---|---|---|\n| 1 | | **x** |\n| 2\tb |\n| 3 | 4 | 5 | 6 |\n\
                 | [name](https://example.com/hidden) | `p \\| q` | |";
    h.attach(snapshot(vec![reply(table)], None, Vec::new()));
    assert!(h.named("Copy table").is_none(), "still arriving");
    h.send(notice("after"));
    h.assert_table_copy("A\tB\tC\n1\t\tx\n2<U+0009>b\n| 3 | 4 | 5 | 6 |\nname\tp | q\t");
}

/// Copy can beat the frame that measures a resumed table. Confirm the
/// bytes just written, then retire that confirmation when they change.
#[gpui::test]
fn a_table_copied_before_repaint_confirms_the_new_text(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![reply("| A | B |\n|---|---|\n| one | tw"), notice("after")],
        None,
        Vec::new(),
    ));
    let at = h.place("Copy table").center();
    h.rest_on(at);
    let view = h.view.clone();
    h.cx.update(|window, cx| {
        view.update(cx, |view, cx| view.output_now(reply("o"), cx));
        test_support::click_before_redraw(at, window, cx);
    });
    settle(h.cx);
    assert_eq!(h.clipboard().as_deref(), Some("A\tB\none\ttwo"));
    assert!(h.named(COPIED).is_some());
    h.send(reply(" | "));
    assert!(h.named(COPIED).is_some());
    h.send(reply("\n| three | four |"));
    assert!(h.named("Copy table").is_some());
}

/// Two tables can contain the same text. The reader needs to know which button
/// they pressed, and it must stay under the pointer for a second click.
/// Both the painted and accessible names change for 1.5 seconds from the last copy.
#[gpui::test]
fn copy_table_confirms_only_the_table_copied(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let table = "| A | B |\n|---|---|\n| one | two |";
    h.attach(snapshot(
        vec![
            reply(&format!("{table}\n\nbetween\n\n{table}")),
            notice("after"),
        ],
        None,
        Vec::new(),
    ));
    let copies = h.each("Copy table");
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|button| h.in_view(*button)));
    let headings = h.each("A");
    assert_eq!(headings.len(), 2);
    // Match each button by its original bounds so shrinking or swapping labels fails too.
    let check = |h: &mut Harness<'_>, confirming: bool| {
        let expected = if confirming { COPIED } else { "Copy table" };
        let nodes = test_support::frame(h.cx);
        for (bounds, label) in [(copies[0], expected), (copies[1], "Copy table")] {
            let button = nodes
                .iter()
                .find(|node| node.bounds == bounds && node.label.as_deref() == Some(label))
                .unwrap_or_else(|| panic!("expected {label} at {bounds:?}"));
            let id = button.element_id.as_deref().expect("copy button id");
            let painted = crate::session_list::tests::texts_within(&nodes, id);
            assert!(painted.iter().any(|line| line.text == label), "{label}");
        }
        assert_eq!(h.each("A"), headings);
    };
    check(&mut h, false);
    h.rest_on(copies[0].center());
    h.click_at(copies[0].center());
    assert_eq!(h.clipboard().as_deref(), Some("A\tB\none\ttwo"));
    check(&mut h, true);
    advance(h.cx, Duration::from_secs(1));
    h.click_at(copies[0].center());
    advance(h.cx, Duration::from_secs(1));
    check(&mut h, true);
    advance(h.cx, CONFIRMATION - Duration::from_secs(1));
    check(&mut h, false);
}

/// A cell's center can be empty padding. Aim at the indicated boundary in the
/// painted text, including when the column is right aligned or has wrapped.
fn cell_point(
    h: &mut Harness<'_>,
    row: usize,
    column: usize,
    byte: usize,
) -> gpui::Point<gpui::Pixels> {
    h.read(|view, _| view.selection_point(row, column, byte))
        .unwrap_or_else(|| panic!("no painted boundary at row {row}, column {column}, byte {byte}"))
}

/// Reversing a drag gives the same clipboard contents. Count writes so a missed
/// release can't pass by leaving the previous drag's text in place.
fn assert_drag(
    h: &mut Harness<'_>,
    from: gpui::Point<gpui::Pixels>,
    to: gpui::Point<gpui::Pixels>,
    expected: &str,
) {
    h.rest_on(from);
    let before = h.web_writes();
    assert_eq!(drag_rows(h, from, to), before + 1);
    assert_eq!(h.clipboard().as_deref(), Some(expected));
}

/// A drag can end inside the next value, even when it is flush right.
/// Only the button copies the whole table after a partial selection.
#[test]
fn a_selection_copies_partial_cells() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let table = "| First | Second value | Third |\n|---|---:|---|\n| Alpha | Beta | Gamma |";
        h.attach(snapshot(
            vec![reply(table), notice("after")],
            None,
            Vec::new(),
        ));
        let beta = h.place("Second value: Beta");
        let p = cell_point(&mut h, 1, 0, 2);
        let be = cell_point(&mut h, 1, 1, 2);
        assert!(be.x > beta.center().x, "the premise: Beta is flush right");
        let a = cell_point(&mut h, 1, 0, 4);
        assert_drag(&mut h, p, a, "ph");
        assert_drag(&mut h, p, be, "pha\tBe");
        assert_drag(&mut h, be, p, "pha\tBe");
        h.assert_table_copy("First\tSecond value\tThird\nAlpha\tBeta\tGamma");
        assert!(h.named(COPIED).is_some());
    });
}

/// A later reply settles the table widths. Extending the earlier reply
/// starts fresh measurements but keeps the same selected cell prefix.
#[test]
fn a_resumed_table_keeps_the_selected_prefix() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(
            vec![
                reply("| A | B | C |\n|---|---|---|\n| Alpha | Beta"),
                reply_with_id("later", "after"),
            ],
            None,
            Vec::new(),
        ));
        let start = cell_point(&mut h, 1, 0, 2);
        let end = cell_point(&mut h, 1, 1, 2);
        let before = h.place("C").left();
        h.cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_move(end, Some(MouseButton::Left), Modifiers::none());
        h.send(reply("longenoughtomovethecolumn"));
        h.send(reply(" | Gamma |"));
        h.present();
        h.place("C: Gamma");
        assert_eq!(h.place("C").left(), before);
        h.cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.clipboard().as_deref(), Some("pha\tBe"));
        assert!(h.place("C").left() > before, "the wider cell now counts");
        let writes = h.web_writes();
        h.copy_key();
        assert_eq!(h.web_writes(), writes + 1);
        assert_eq!(h.clipboard().as_deref(), Some("pha\tBe"));
    });
}

/// A visual wrap inside a cell adds no separator. Check the actual fill on
/// either side of both endpoints so a full-row tint with a correct copy fails.
/// Word and cell clicks on that same text also stop at the column boundary.
#[test]
fn a_wrapped_cell_highlights_only_the_selected_text() {
    use crate::theme;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.table_cells(32);
        let value = "left several words that wrap over multiple lines feature-sized";
        let table = format!("| A | B |\n|---|---|\n| {value} | next |");
        h.attach(snapshot(
            vec![reply(&table), notice("after")],
            None,
            Vec::new(),
        ));
        let from = cell_point(&mut h, 1, 0, 2);
        let end = value.len() - 2;
        let to = cell_point(&mut h, 1, 0, end);
        assert!(from.y < to.y, "the premise: the first cell wrapped");
        assert_drag(&mut h, from, to, &value[2..end]);
        h.present();
        let half = gpui::point(px(h.cell() / 2.), px(0.));
        let tint = theme::color(theme::TERMINAL.ansi[4]).opacity(0.35);
        h.cx.update(|window, _| {
            let boxes = test_support::painted_boxes(window);
            for (at, selected) in [
                (from - half, false),
                (from + half, true),
                (to - half, true),
                (to + half, false),
            ] {
                let point = gpui::point(
                    at.x.scale(window.scale_factor()),
                    at.y.scale(window.scale_factor()),
                );
                assert_eq!(
                    boxes
                        .iter()
                        .any(|b| b.fill == Some(tint.into()) && b.bounds.contains(&point)),
                    selected,
                    "at {at:?}"
                );
            }
        });
        let word = to + half;
        h.rest_on(word);
        h.click_times(word, 2);
        assert_eq!(h.clipboard().as_deref(), Some("feature-sized"));
        h.click_times(word, 3);
        assert_eq!(h.clipboard().as_deref(), Some(value));
    });
}

/// A paste into a spreadsheet depends on the distinction between empty cells
/// and missing ones. Only explicit cells get tabs, including across a table
/// boundary. A line with too many cells keeps its literal pipes.
#[test]
fn a_drag_through_a_table_keeps_its_explicit_cells() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let table = "before\n| A | B | C |\n|---|---|---|\n| Alpha | | Gamma |\n\
                     | Ragged |\n| 1 | 2 | 3 | 4 |\n| Done | Last | |\nafter";
        h.attach(snapshot(
            vec![reply(table), notice("end")],
            None,
            Vec::new(),
        ));
        assert!(h.named("B: empty").is_some());
        assert_eq!(h.each("C: empty").len(), 1);
        let start = cell_point(&mut h, 2, 0, 2);
        let missing = gpui::point(h.place("C").center().x, h.place("A: Ragged").center().y);
        assert_drag(&mut h, start, missing, "pha\t\tGamma\nRagged");
        let end = cell_point(&mut h, 5, 1, 2);
        assert_drag(
            &mut h,
            start,
            end,
            "pha\t\tGamma\nRagged\n| 1 | 2 | 3 | 4 |\nDone\tLa",
        );
        let before = cell_point(&mut h, 0, 0, 2);
        let after = cell_point(&mut h, 6, 0, 2);
        assert_drag(
            &mut h,
            after,
            before,
            "fore\nA\tB\tC\nAlpha\t\tGamma\nRagged\n| 1 | 2 | 3 | 4 |\nDone\tLast\t\naf",
        );
    });
}

/// A missing cell follows every line of its neighbor. The pointer's height
/// must not truncate the wrapped value or add a tab for the absent column.
#[test]
fn a_missing_column_follows_the_whole_wrapped_value() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.table_cells(32);
        let value = "left several words that wrap over multiple lines feature-sized";
        let table = format!("| A | B | C |\n|---|---|---|\n| {value} |");
        h.attach(snapshot(
            vec![reply(&table), notice("after")],
            None,
            Vec::new(),
        ));
        let start = cell_point(&mut h, 1, 0, 2);
        let end = cell_point(&mut h, 1, 0, value.len() - 1);
        assert!(start.y < end.y);
        let missing = gpui::point(h.place("C").center().x, start.y);
        assert_drag(&mut h, start, missing, &value[2..]);
    });
}

/// A drag between clipped cells still starts and ends at the pointed characters.
/// Dragging down to a later row also takes every intervening column, even those
/// outside the viewport. Panning away afterwards must leave that copy intact.
#[test]
fn a_selection_in_a_panned_table_includes_unseen_columns() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(
            vec![reply(&wide(2)), notice("after")],
            None,
            Vec::new(),
        ));
        // Leave three cells of room for column five, including its padding.
        // The pan reveals more of it while hiding the start of column zero.
        let width = h.columns(&["Title 0", "Title 1", "Title 2", "Title 3", "Title 4"]);
        h.table_cells(width.iter().sum::<f32>() as u16 + 3);
        let edge = h.place("Title 0").left();
        let at = h.place("Title 1: cell1x1").center();
        let cell = h.cell();
        h.swipe(at, -3. * cell, 0.);
        assert!(h.place("Title 0").left() < edge);
        let last = h.named("Title 5: cell0x5").unwrap();
        assert!(last.visible_bounds.right() < last.bounds.right());
        let from = cell_point(&mut h, 0, 0, 4);
        let to = cell_point(&mut h, 2, 0, 5);
        assert!(from.x > edge && to.x > edge);
        let left = cell_point(&mut h, 1, 0, 4);
        let right = cell_point(&mut h, 1, 5, 3);
        assert!(last.visible_bounds.contains(&right));
        assert_drag(
            &mut h,
            left,
            right,
            "0x0\tcell0x1\tcell0x2\tcell0x3\tcell0x4\tcel",
        );
        let mut expected = vec!["e 0".to_owned()];
        expected.extend((1..14).map(|column| format!("Title {column}")));
        let middle = (0..14)
            .map(|column| format!("cell0x{column}"))
            .collect::<Vec<_>>();
        let text = format!("{}\n{}\ncell1", expected.join("\t"), middle.join("\t"));
        assert_drag(&mut h, from, to, &text);
        h.swipe(at, -10000., 0.);
        assert!(h.place("Title 0").right() < edge);
        h.choose();
        let writes = h.web_writes();
        h.copy_key();
        assert_eq!(h.web_writes(), writes + 1);
        assert_eq!(h.clipboard(), Some(text));
    });
}

impl Harness<'_> {
    /// Copy through the button to include any addresses the view has revealed. Check the write
    /// count too, since two successive copies can have the same contents.
    fn assert_table_copy(&mut self, expected: &str) {
        // A second copy can precede the end of the first confirmation.
        let button = self
            .named("Copy table")
            .or_else(|| self.named(COPIED))
            .expect("copy button")
            .bounds
            .center();
        let writes = self
            .cx
            .update(|_, cx| crate::components::clipboard_writes(cx));
        self.click_at(button);
        assert_eq!(
            self.cx
                .update(|_, cx| crate::components::clipboard_writes(cx)),
            writes + 1
        );
        assert_eq!(self.clipboard().as_deref(), Some(expected));
    }
}

/// The same source line can occur twice, with the same link twice on each line. Neither a line fold
/// nor the URL alone identifies the address the user wanted to see. A drag from a disclosed label
/// copies just the crossed parts of both labels. An early press reveals just one cell even
/// if the hover is shown before release. Only that cell adds an address to Copy table.
#[test]
fn only_the_clicked_cell_reveals_its_address() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let url = "https://example.com/docs";
        let row = format!("| [docs]({url}) | [docs]({url}) |");
        let text = format!("| First | Second |\n|---|---|\n{row}\n{row}");
        h.attach(snapshot(
            vec![reply(&text), notice("after")],
            None,
            Vec::new(),
        ));
        let name = format!("Second: docs ({url})");
        assert_eq!(h.each(&name).len(), 2);
        let first = cell_point(&mut h, 1, 0, 1);
        let second = cell_point(&mut h, 1, 1, 2);
        h.disclose_web_label(first, url);
        assert_eq!(
            cell_point(&mut h, 1, 1, 2),
            second,
            "hover moved the next cell"
        );
        let writes = h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
        assert_eq!(drag_rows(&mut h, first, second), writes + 1);
        assert_eq!(h.clipboard().as_deref(), Some("ocs\tdo"));
        h.assert_no_navigation();
        h.assert_table_copy("First\tSecond\ndocs\tdocs\ndocs\tdocs");

        let on = h.link_point(2, 1);
        h.rest_on(on);
        assert!(h.points_at(2));
        assert_eq!(
            h.hover_visibility(),
            Err(crate::terminal::disclosure::Hidden::Unpresented)
        );
        h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        assert!(h.read(|view, _| view.links.pressing()));
        test_support::show_next_frame(h.cx);
        h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        h.assert_no_navigation();
        assert_eq!(h.each(&name).len(), 2, "each name still has one address");
        h.assert_table_copy(&format!("First\tSecond\ndocs\tdocs\ndocs\tdocs ({url})"));
        let printed = h.link_point(2, 2);
        h.rest_on(printed);
        h.click_at(printed);
        assert_eq!(h.cx.opened_url().as_deref(), Some(url));
    });
}

/// Panning a later column behind the edge invalidates a waiting Copy. A fresh
/// secondary press on the remaining glyphs cannot open another menu either.
#[test]
fn panning_closes_a_web_menu() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let text = wide(1).replace("cell0x1", "[manual](https://example.com/docs)");
        h.attach(snapshot(
            vec![reply(&text), notice("after")],
            None,
            Vec::new(),
        ));
        let edge = h.place("Title 0").left();
        let first = h.link_point(1, 0);
        let cell = h.cell();
        let before = h.web_writes();
        h.right_press_label(first);
        test_support::press(h.cx, "enter", false);
        let over = gpui::point(edge + px(4.), first.y);
        assert!(!test_support::bounds(h.cx, "web-menu").contains(&over));
        h.swipe(over, f32::from(edge - first.x) - 2. * cell, 0.);
        h.present();
        test_support::release(h.cx, "enter");
        let cut = h.link_point(1, 0);
        let visible = cut + gpui::point(px(4. * cell), px(0.));
        assert!(cut.x < edge && visible.x > edge);
        assert!(!test_support::drawn(h.cx, "web-menu"));
        h.cx.simulate_mouse_down(visible, MouseButton::Right, Modifiers::none());
        h.cx.simulate_mouse_up(visible, MouseButton::Right, Modifiers::none());
        h.present();
        assert!(!test_support::drawn(h.cx, "web-menu"));
        assert_eq!(h.web_writes(), before);
        h.assert_no_navigation();
    });
}

/// A pan during a press can leave a plausible suffix on screen. That ends the press.
/// Even a fresh hover and click on the suffix must wait until the whole label is visible again.
#[test]
fn a_cut_web_label_does_nothing() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let url = "https://example.com/docs";
        let text = wide(1).replace("cell0x0", &format!("[manual]({url})"));
        h.attach(snapshot(
            vec![reply(&text), notice("after")],
            None,
            Vec::new(),
        ));
        let edge = h.place("Title 0").left();
        let first = h.link_point(1, 0);
        let cell = h.cell();
        let tail = first + gpui::point(px(4. * cell), px(0.));
        h.disclose_web_label(tail, url);
        h.cx.simulate_mouse_down(tail, MouseButton::Left, Modifiers::none());
        assert!(h.read(|view, _| view.links.pressing()));
        h.swipe(tail, -3. * cell, 0.);
        let cut = h.link_point(1, 0);
        let visible = cut + (tail - first);
        assert!(
            cut.x < edge && visible.x > edge,
            "only the suffix is visible"
        );
        assert!(!h.read(|view, _| view.links.pressing()));
        h.cx.simulate_mouse_up(tail, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        h.rest_on(visible);
        assert!(!h.points_at(1));
        h.click_at(visible);
        h.assert_no_navigation();
        assert!(
            h.read(|view, _| view.links.link_point(1, 1)).is_none(),
            "no inline address"
        );
        h.swipe(visible, 3. * cell, 0.);
        h.disclose_web_label(tail, url);
        h.click_at(tail);
        assert_eq!(h.cx.opened_url().as_deref(), Some(url));
    });
}

/// Panning and then widening the pane can put an identical label back under a still pointer.
/// Neither the original press nor another click without movement may borrow the earlier disclosure.
#[test]
fn a_table_move_retires_a_disclosed_label() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.pane_width(520.);
        let url = "https://example.com/docs";
        let row = vec![format!("[docs]({url})"); 14].join(" | ");
        let text = format!("{}\n| {row} |", wide(0));
        h.attach(snapshot(
            vec![reply(&text), notice("after")],
            None,
            Vec::new(),
        ));
        let start = h.link_point(1, 1);
        h.swipe(start, -10_000., 0.);
        let step = h.place("Title 12").left() - h.place("Title 11").left();
        let on = h.link_point(1, 12);
        h.disclose_web_label(on, url);
        h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        assert!(h.read(|view, _| view.links.pressing()));
        h.pane_width(520. + f32::from(step));
        let adjacent = h.link_point(1, 11);
        assert!(
            adjacent.y == on.y && (adjacent.x - on.x).abs() <= px(1.),
            "the adjacent column took its place"
        );
        assert!(!h.read(|view, _| view.links.pressing()));
        h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        h.click_at(on);
        assert!(!h.points_at(1));
        // A secondary press has its own opening path. It cannot lend a menu
        // to the adjacent column before the pointer moves either.
        h.cx.simulate_mouse_down(on, MouseButton::Right, Modifiers::none());
        h.cx.simulate_mouse_up(on, MouseButton::Right, Modifiers::none());
        h.present();
        assert!(!test_support::drawn(h.cx, "web-menu"));
        h.assert_no_navigation();
        assert!(
            h.read(|view, _| view.links.link_point(1, 14)).is_none(),
            "no inline address"
        );
        let near = on + gpui::point(px(2.), px(0.));
        h.disclose_web_label(near, url);
        h.click_at(near);
        assert_eq!(h.cx.opened_url().as_deref(), Some(url));
    });
}

/// A sticky heading covers a row that still has a link. Its buried hit must get neither a hover nor
/// an inline reveal, while a fully visible copy just below the heading opens after disclosure.
#[gpui::test]
fn a_pinned_heading_covers_web_labels(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let url = "https://example.com/docs";
    // Use the same pinned table geometry as the printed-link regression. Extra
    // lines below the table give the heading room to pin before the bottom.
    let row = format!("| [docs]({url}) | b |\n").repeat(30);
    let text = format!("| A | B |\n|---|---|\n{row}\n{}", "line\n".repeat(80));
    h.attach(snapshot(
        vec![reply(&text), notice("after")],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-tab home tab");
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    let first = h.link_point(1, 0);
    let step = h.link_point(2, 0).y - first.y;
    let covered = gpui::point(first.x, view.top() + h.place("A").size.height / 2.);
    let by = covered.y - h.link_point(4, 0).y;
    h.swipe(covered, 0., f32::from(by));
    let heading = h.place("A");
    assert_eq!(heading.top(), view.top());
    assert!(heading.contains(&covered));
    assert_eq!(h.link_point(4, 0), covered);
    h.rest_on(covered);
    assert!(!h.points_at(4));
    h.click_at(covered);
    h.assert_no_navigation();
    let below = covered + gpui::point(px(0.), step * 2.);
    h.disclose_web_label(below, url);
    h.click_at(below);
    assert_eq!(h.cx.opened_url().as_deref(), Some(url));
    // Return to the table tools to check even the rows covered when we clicked.
    h.wheel(100_000.);
    settle(h.cx);
    h.assert_table_copy(&format!("A\tB{}", "\ndocs\tb".repeat(30)));
}

/// A replacement can reuse the cell, its words and even its address. A press is for the
/// original occurrence. It cannot open either destination or reveal an address in the new row.
#[gpui::test]
fn a_rewritten_cell_never_inherits_a_click(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let table = |url: &str| format!("| Title |\n|---|\n| [docs]({url}) |");
    let old = "https://example.com/old";
    let new = "https://example.com/new";
    h.attach(snapshot(
        vec![reply(&table(old)), notice("after")],
        None,
        Vec::new(),
    ));
    for replacement in [old, new] {
        let on = h.link_point(1, 0);
        h.disclose_web_label(on, old);
        h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        assert!(h.read(|view, _| view.links.pressing()));
        h.send(replace_reply(&table(replacement)));
        test_support::redraw(h.cx);
        assert_eq!(h.link_point(1, 0), on);
        assert!(!h.read(|view, _| view.links.pressing()));
        h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        h.assert_no_navigation();
        h.assert_table_copy("Title\ndocs");
    }
    let on = h.link_point(1, 0);
    h.disclose_web_label(on, new);
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some(new));
}

/// Why this matters: tables of pull requests are what this was made for, and panning slides a link under a pointer that
/// never moved. A click meant for the table would then open whatever arrived there.
///
/// Specified: a link in a cell opens on a click. After a pan brought another one under the pointer, a click does
/// nothing until the pointer has moved.
#[gpui::test]
fn a_panned_link_waits_for_the_pointer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let cells: Vec<String> = (0..14)
        .map(|column| format!("https://example.com/{column}"))
        .collect();
    let table = format!("{}\n| {} |", wide(0), cells.join(" | "));
    h.attach(snapshot(
        vec![reply(&table), notice("after")],
        None,
        Vec::new(),
    ));
    let on = h.link_point(1, 1);
    h.rest_on(on);
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://example.com/1"));
    let step = h.place("Title 2").left() - h.place("Title 1").left();
    h.swipe(on, -f32::from(step), 0.);
    h.click_at(on);
    assert_eq!(
        h.cx.opened_url().as_deref(),
        Some("https://example.com/1"),
        "held back"
    );
    h.rest_on(on + gpui::point(px(2.), px(0.)));
    h.click_at(on + gpui::point(px(2.), px(0.)));
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://example.com/2"));
}

/// Why this matters: a table panned to its end moves when its pane gets wider, as a window does by a keyboard shortcut,
/// with the pointer at rest. A click right after that would open a link the user wasn't pointing at (R-NFHM0).
///
/// Specified: with a table at its end and still too wide, the pane gets one column wider, which brings the link one
/// column further left under the pointer. A click there does nothing until the pointer has moved.
#[gpui::test]
fn a_link_a_wider_pane_moves_waits_for_the_pointer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.pane_width(520.);
    let cells: Vec<String> = (0..14)
        .map(|column| format!("https://example.com/{column}"))
        .collect();
    let table = format!("{}\n| {} |", wide(0), cells.join(" | "));
    h.attach(snapshot(
        vec![reply(&table), notice("after")],
        None,
        Vec::new(),
    ));
    let step = h.place("Title 2").left() - h.place("Title 1").left();
    let on = h.link_point(1, 1);
    h.swipe(on, -10_000., 0.);
    let on = h.link_point(1, 12);
    h.rest_on(on);
    h.pane_width(520. + f32::from(step));
    assert_eq!(h.link_point(1, 11), on, "the premise: another link came");
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), None, "held back");
    let near = on + gpui::point(px(2.), px(0.));
    h.rest_on(near);
    h.click_at(near);
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://example.com/11"));
}

/// Why this matters: a wheel or trackpad can move a table while the mouse button is down. The release then lands on
/// something the user never pressed.
///
/// Specified: pressing a link's label, panning the table so that another label is under the pointer, and releasing
/// opens no line, also when another button is pressed and released in between. An ordinary click there does.
#[gpui::test]
fn a_press_ends_when_its_table_is_panned(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let cells: Vec<String> = (0..14)
        .map(|column| format!("[pull request {column}](reviews/{column}.md)"))
        .collect();
    let table = format!("{}\n| {} |", wide(0), cells.join(" | "));
    h.attach(snapshot(
        vec![reply(&table), notice("after")],
        None,
        Vec::new(),
    ));
    let open = |h: &mut Harness<'_>| h.rows()[1].line.as_ref().expect("a line that opens").1;
    let on = h.link_point(1, 1);
    let step = h.place("Title 2").left() - h.place("Title 1").left();
    h.rest_on(on);
    for (by, link, other_button) in [(-step, 2, false), (step, 1, true)] {
        h.cx.simulate_mouse_down(on, gpui::MouseButton::Left, Default::default());
        h.swipe(on, f32::from(by), 0.);
        assert_eq!(h.link_point(1, link), on, "the premise");
        if other_button {
            h.cx.simulate_mouse_down(on, gpui::MouseButton::Right, Default::default());
            h.cx.simulate_mouse_up(on, gpui::MouseButton::Right, Default::default());
        }
        h.cx.simulate_mouse_up(on, gpui::MouseButton::Left, Default::default());
        settle(h.cx);
        assert!(!open(&mut h), "the press ended with the pan");
    }
    h.click_at(on);
    assert!(open(&mut h));
}

/// Leading padding and a possible table delimiter can both arrive as spaces. Only the latter
/// gets a row, and neither counts as new output or disturbs a reader copying earlier lines.
#[test]
fn a_table_after_reply_padding_counts_only_its_heading_until_the_first_value() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(
            vec![long_reply(100), notice("break")],
            turn_one(),
            Vec::new(),
        ));
        h.choose();
        keys(h.cx, "shift-tab home");
        h.drag_rows("line 1", "line 2");
        let selection = h.read(|view, _| view.selected_rows());
        assert_eq!(selection, Some(0..=1));
        let before = h.rows().len();
        assert!(
            h.read(|view, _| view.geometry().height(before - 1))
                .is_some()
        );
        h.send(reply("\n\t\r\n "));
        assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
        assert_eq!(h.rows().len(), before);
        assert_eq!(h.read(|view, _| view.geometry().height(before)), None);
        h.send(reply("\n| A | B |\n  "));
        assert_eq!(h.rows().len(), before + 2);
        assert_eq!(h.pill().as_deref(), Some("↓ 1 new line"));
        h.send(reply("|---|---|\n| x | y |"));
        assert!(h.named("B: y").is_some());
        assert!(
            h.read(|view, _| view.geometry().height(before + 1))
                .is_some()
        );
        assert_eq!(h.read(|view, _| view.geometry().height(before + 2)), None);
        assert_eq!(h.pill().as_deref(), Some("↓ 2 new lines"));
        assert_eq!(h.scroll().0, px(0.));
        assert_eq!(h.read(|view, _| view.selected_rows()), selection);
    });
}

/// Why this matters: a table arrives in pieces, and its first two lines aren't a table until the second is complete.
/// The reader has to see them meanwhile, and their turning into one is not new output.
///
/// Specified: the heading's line shows as written while the delimiter arrives, becomes the heading once it is complete,
/// and to a reader who scrolled up only the two lines that stay count as new.
#[gpui::test]
fn a_table_forms_when_its_delimiter_completes(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], turn_one(), Vec::new()));
    h.wheel(200.);
    settle(h.cx);
    let (up, _) = h.scroll();
    h.send(reply("\n\n| A | B |\n|--"));
    assert!(h.named("| A | B |").is_some());
    let before = h.pill();
    h.send(reply("-|---|\n"));
    assert!(h.named("| A | B |").is_none());
    assert!(h.named("A").is_some());
    assert_eq!(h.pill(), before, "the delimiter was never counted");
    h.send(reply("| 1 | 2 |"));
    assert!(h.named("B: 2").is_some());
    assert_eq!(h.scroll().0, up);
}

/// Why this matters: a tall table's scrollbar would otherwise be somewhere below, and nobody would find out that there
/// are more columns.
///
/// Specified: with the end of a wide table below the view, its scrollbar is at the bottom of the view, dragging it pans
/// the table, and a row it hides can't be pressed through it. Assistive technology still meets it after all of the
/// rows, so it doesn't come between the titles and what they are for.
#[gpui::test]
fn a_tall_tables_scrollbar_stays_in_view(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![reply(&wide(60)), notice("after")],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-tab home");
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    let bar = h.place("Table columns");
    assert!(bar.bottom() <= view.bottom(), "{bar:?} in {view:?}");
    assert!(
        view.bottom() - bar.bottom() < px(10.),
        "{bar:?} in {view:?}"
    );
    let nodes = test_support::frame(h.cx);
    let at = |name: &str| {
        nodes
            .iter()
            .position(|node| node.label.as_deref() == Some(name))
    };
    assert!(at("Title 13") < at("Title 0: cell0x0"));
    assert!(
        at("Title 13: cell59x13").expect("the last cell") < at("Table columns").expect("a bar")
    );
    let left = h.place("Title 0").left();
    let from = gpui::point(bar.left() + px(20.), bar.center().y);
    let to = from + gpui::point(px(100.), px(0.));
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(h.place("Title 0").left() < left - px(50.));
    // Left of the bar, where only what is behind it could take a press.
    let beside = gpui::point(view.left() + px(4.), bar.center().y);
    let row = test_support::frame(h.cx)
        .into_iter()
        .filter(|node| {
            node.label
                .as_deref()
                .is_some_and(|label| label.starts_with("Title 0: "))
        })
        .find(|node| node.bounds.top() <= beside.y && beside.y < node.bounds.bottom());
    assert!(row.is_some(), "the premise: a row is behind it");
    for to in [beside, beside - gpui::point(px(0.), px(60.))] {
        h.cx.simulate_mouse_down(beside, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        assert_eq!(h.read(|view, _| view.selected_rows()), None);
        h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        settle(h.cx);
    }
}

/// Why this matters: the heading at the top of the view and the scrollbar at its bottom take the place of rows there.
/// Paging on by the whole view would then go past rows that were never seen.
///
/// Specified: Shift+PageDown and Shift+PageUp from the editor, in the middle of a tall wide table, go on by the view's
/// height less both of theirs. So does Shift+PageDown while the heading is still in its place, since it will be at the
/// top after that. Above a table that isn't in view yet, it goes on by all of the view's height. The transcript's own
/// Page Up, Page Down and Space, and those of the table's Tab stop, go on by no more than that either.
#[gpui::test]
fn paging_skips_no_row_behind_a_heading_or_scrollbar(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![
            reply(&format!("{}\n\n{}", "line\n".repeat(120), wide(120))),
            notice("after"),
        ],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-tab home tab tab");
    assert!(h.editor_focused());
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    let page = |h: &mut Harness<'_>, key: &str| {
        let (before, _) = h.scroll();
        keys(h.cx, key);
        (before - h.scroll().0).abs()
    };
    assert!(
        h.place("Title 0").top() > view.bottom() + view.size.height,
        "the premise: the table is further down"
    );
    assert_eq!(page(&mut h, "shift-pagedown"), view.size.height);
    let to_table = h.place("Title 0").top() - view.top();
    h.wheel(-f32::from(to_table) + 50.);
    settle(h.cx);
    let bar = h.place("Table columns");
    assert!(bar.bottom() <= view.bottom(), "the premise: it is in view");
    let heading = h.place("Title 0");
    assert!(heading.top() > view.top(), "the premise: in its place");
    // Its line is a pixel of its own under the titles.
    let rows = view.size.height - px(super::super::grid::RAIL) - heading.size.height - px(1.);
    for key in ["shift-pagedown", "shift-pagedown", "shift-pageup"] {
        let moved = page(&mut h, key);
        assert!((moved - rows).abs() < px(0.1), "{key}: {moved:?} {rows:?}");
        assert_eq!(h.place("Title 0").top(), view.top(), "pinned");
    }
    h.resize(376.);
    let height = h
        .place(super::super::view::TRANSCRIPT_STOP_LABEL)
        .size
        .height;
    let rows = rows - (view.size.height - height);
    assert!(
        rows < height * 0.875 - px(1.),
        "the premise: an ordinary page would skip some"
    );
    // From the editor, pass Latest on the way to Transcript, then go to the table.
    for stop in ["shift-tab shift-tab", "shift-tab"] {
        keys(h.cx, stop);
        let on = test_support::focused_id(h.cx).expect("a focused stop");
        for key in ["pagedown", "space", "pageup"] {
            let moved = page(&mut h, key);
            assert!(
                (moved - rows).abs() < px(0.1),
                "{key} on {on}: {moved:?} {rows:?}"
            );
        }
    }
}

/// Why this matters: an unavailable session's transcript stays readable behind its card, but nothing in it may take a
/// key or a click (R-40VYY).
///
/// Specified: an inert surface draws the table without its controls, the transcript
/// scrollbar or the button that would jump to the bottom.
#[gpui::test]
fn an_inert_table_has_no_controls(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![reply(&wide(2)), notice(&"after\n".repeat(80))],
        None,
        Vec::new(),
    ));
    h.wheel(100_000.);
    settle(h.cx);
    let stops = |h: &mut Harness<'_>| {
        test_support::frame(h.cx)
            .iter()
            .filter(|node| {
                node.label
                    .as_deref()
                    .is_some_and(|label| label.starts_with("Table: "))
            })
            .count()
    };
    assert!(h.named("Copy table").is_some(), "the premise");
    assert_eq!(stops(&mut h), 1, "the premise");
    assert!(h.named("Transcript history").is_some());
    assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    settle(h.cx);
    assert!(h.named("Title 0: cell0x0").is_some());
    for gone in ["Copy table", "Table columns", "Transcript history"] {
        assert!(h.named(gone).is_none(), "{gone}");
    }
    assert_eq!(h.pill(), None);
    assert_eq!(stops(&mut h), 0);
}

/// Why this matters: the pill tells a reader further up how much they have missed. A delimiter goes away again as it
/// completes a table, so a connection that drops at that moment must not make the pill offer a line that isn't there, or
/// lose one that is.
///
/// Specified: for a reader scrolled up, the count of new lines is the same before and after a reattach, both when the
/// snapshot completes a delimiter that was still arriving and when it has the start of one that wasn't there yet.
#[gpui::test]
fn a_reattach_counts_no_delimiter(cx: &mut TestAppContext) {
    for (before, after) in [("|--", "|---|---|\n"), ("", "|--")] {
        let mut h = harness(cx);
        let above = "line\n".repeat(200);
        h.attach(snapshot(vec![reply(&above)], turn_one(), Vec::new()));
        h.wheel(600.);
        settle(h.cx);
        h.send(reply(&format!("one more\n\n| A | B |\n{before}")));
        let pill = |h: &mut Harness<'_>| h.pill().expect("a pill");
        let missed = pill(&mut h);
        h.fake().drop_proven_link();
        settle(h.cx);
        let text = format!("{above}one more\n\n| A | B |\n{after}");
        h.attach(snapshot(vec![reply(&text)], turn_one(), Vec::new()));
        assert_eq!(pill(&mut h), missed, "{before:?} then {after:?}");
    }
}

/// Why this matters: a table is read while it arrives. Columns that kept moving with every row would be unreadable, and
/// ones that came out different after a reattach would look like a different table.
///
/// Specified: a row that is still arriving doesn't move the second column. Each of the first three complete rows may. A
/// much longer value in the fourth does so once it is complete, because it would take three lines otherwise. An even
/// longer one right after it wraps instead, until no more of the reply can come: another item follows, or output was
/// lost, also in the middle of that row. Then it gets its room as well, and a snapshot that ends the same way has the
/// same columns.
#[test]
fn the_first_rows_settle_the_columns() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let gap = DirectAgentOutput::OutputGap { omitted: None };
        let lost = DirectAgentOutput::Notice {
            kind: NoticeKind::OutputLost,
            text: "Some output is missing.".into(),
        };
        for (line_end, end) in [(" |\n", notice("after")), (" |\n", gap), ("", lost)] {
            let mut h = harness(cx);
            let head = "| A | B |\n|---|---|\n";
            h.attach(snapshot(vec![reply(head)], turn_one(), Vec::new()));
            let mut text = head.to_owned();
            let mut last = h.place("B").left();
            for value in [
                "abcdefghijklmn",
                "abcdefghijklmnopqr",
                "abcdefghijklmnopqrstuv",
            ] {
                let half = format!("| {value} | b");
                h.send(reply(&half));
                assert_eq!(h.place("B").left(), last, "{value} is still arriving");
                h.send(reply(" |\n"));
                let now = h.place("B").left();
                assert!(now > last, "{value}");
                last = now;
                text += &format!("{half} |\n");
            }
            let short = h.place("A: abcdefghijklmn").size.height;
            let long = "several words that need a lot more room than those did";
            h.send(reply(&format!("| {long} | b")));
            assert_eq!(h.place("B").left(), last, "the fourth is still arriving");
            assert!(h.place(&format!("A: {long}")).size.height > short);
            h.send(reply(" |\n"));
            let now = h.place("B").left();
            assert!(now > last);
            assert_eq!(h.place(&format!("A: {long}")).size.height, short);
            let longer = format!("{long} and then some that follow right away");
            h.send(reply(&format!("| {longer} | b{line_end}")));
            assert_eq!(h.place("B").left(), now, "it only just moved");
            assert!(h.place(&format!("A: {longer}")).size.height > short);
            h.send(end.clone());
            let last = h.place("B").left();
            assert!(last > now, "after {end:?}");
            assert_eq!(h.place(&format!("A: {longer}")).size.height, short);
            h.fake().drop_proven_link();
            settle(h.cx);
            text += &format!("| {long} | b |\n| {longer} | b{line_end}");
            h.attach(snapshot(vec![reply(&text), end], None, Vec::new()));
            assert_eq!(h.place("B").left(), last, "after a reattach");
        }
    });
}

/// The lines of [`WORKERS`] as an agent writes them, the heading's with the delimiter under it.
fn workers() -> Vec<String> {
    let mut lines: Vec<String> = WORKERS
        .iter()
        .map(|row| format!("| {} |\n", row.join(" | ")))
        .collect();
    lines[0] += "|---|---|---|---|\n";
    lines
}

/// Why this matters: this is the table that made later rows count. Three short names came first, and four long ones
/// then wrapped into five lines each beside a column with room to spare.
///
/// Specified, in a pane with 168 cells for the columns: the name column keeps the first rows' width through the fifth.
/// It takes the unused room for the first long name and the last cells it needs once there are four of them. It then
/// has the width the complete table has. Every value keeps its name for assistive technology.
#[test]
fn a_column_of_later_long_names_gets_its_room() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.table_cells(168);
        let lines = workers();
        h.attach(snapshot(vec![reply(&lines[0])], turn_one(), Vec::new()));
        for (row, name) in lines[1..]
            .iter()
            .zip([7., 7., 7., 7., 7., 25., 25., 25., 29.])
        {
            h.send(reply(row));
            assert_eq!(h.columns(&["Worker"]), [name + 2.], "{row}");
        }
        assert_eq!(h.columns(&WORKERS[0]), [31., 23., 34., 80.]);
        h.send(notice("after"));
        assert_eq!(h.columns(&WORKERS[0]), [31., 23., 34., 80.], "complete");
        for (title, values) in WORKERS[0]
            .iter()
            .zip([WORKERS[1], WORKERS[9]].iter().flatten())
        {
            assert!(h.named(&format!("{title}: {values}")).is_some());
        }
    });
}

/// Why this matters: the columns are chosen by lines that are counted, not drawn. If the count went wrong by a cell
/// somewhere between the measuring and the drawing, tables would get columns that make them taller, and nothing would
/// say so.
///
/// Specified: with the terminal's real font, a complete table has the columns the sizing gives it in every pane from 24
/// cells below to 4 above the one that fits it, every row is as many lines tall as the sizing counts, and the prose
/// below starts right after them. One cell more or less makes a row wrap differently somewhere in between.
#[test]
fn rows_are_as_tall_as_they_were_counted() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.table_cells(148);
        let text = format!("{}\nbelow", workers().concat());
        h.attach(snapshot(
            vec![reply(&text), notice("after")],
            None,
            Vec::new(),
        ));
        let gap = {
            let last = h.place("Worker: kilo (sunny-canyon-maple-owl)");
            h.place("below").top() - last.bottom()
        };
        let mut wraps = std::collections::HashSet::new();
        for cells in 148..=176 {
            h.table_cells(cells);
            advance(h.cx, Duration::from_millis(200));
            let (widths, lines) = settled_workers(f32::from(cells));
            assert_eq!(h.columns(&WORKERS[0]), widths, "in {cells}");
            // Two values on one line and one that wraps give the padding and a line's height.
            let first = h.place("Worker: w-south");
            let line = h.place("Worker: w-east").top() - first.top() - px(6.);
            assert_eq!(lines[2], 1, "the premise: a row of one line");
            for (row, lines) in WORKERS.iter().zip(&lines).skip(1) {
                let tallest = row
                    .iter()
                    .zip(&WORKERS[0])
                    .map(|(value, title)| h.place(&format!("{title}: {value}")).size.height)
                    .fold(px(0.), gpui::Pixels::max);
                let expected = line * *lines as f32 + px(6.);
                assert!(
                    (tallest - expected).abs() < px(1.),
                    "{row:?} in {cells}: {tallest:?}, not {lines} lines"
                );
            }
            let end = h.place("Worker: kilo (sunny-canyon-maple-owl)").top()
                + line * lines[9] as f32
                + px(6.);
            assert!(
                (h.place("below").top() - end - gap).abs() < px(1.),
                "in {cells}"
            );
            wraps.insert(lines);
        }
        assert!(wraps.len() > 1, "the premise: the width matters");
    });
}

/// Why this matters: how a reply was cut up on its way, and how it ended, is nothing the reader knows about. A table
/// that came out different for it would look like a mistake, and so would one that changed on a reconnect.
///
/// Specified: the table has the columns of the complete one whether its last rows came byte by byte, row by row, in
/// bursts or in one piece with the rest, whether its last line ended or not, and whether another item, the end of the
/// turn, a cancellation or lost output came after it. Two equal tables in one reply have equal columns. After each, so
/// does a snapshot, also one whose reply begins in the middle of something else.
#[test]
fn a_complete_table_looks_the_same_however_it_came() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        const ROOM: u16 = 168;
        let (expected, _) = settled_workers(f32::from(ROOM));
        let lines = workers();
        let whole = lines.concat();
        let whole = whole.trim_end();
        let split = lines[..6].concat().len();
        let bytes: Vec<String> = whole[split..].chars().map(String::from).collect();
        let rows: Vec<String> = whole[split..]
            .split_inclusive('\n')
            .map(String::from)
            .collect();
        let bursts = vec![rows[..3].concat(), rows[3..].concat()];
        let over = |stop_reason| DirectAgentOutput::TurnFinished {
            turn: 1,
            stop_reason,
            finished_at_ms: None,
        };
        let lost = DirectAgentOutput::Notice {
            kind: NoticeKind::OutputLost,
            text: "Some output is missing.".into(),
        };
        for (pieces, end) in [
            (bytes, notice("after")),
            (rows.clone(), over(StopReason::EndTurn)),
            (rows, over(StopReason::Cancelled)),
            (bursts, lost),
            (vec![whole[split..].to_owned()], reply("\n\nprose after it")),
        ] {
            let mut h = harness(cx);
            h.table_cells(ROOM);
            h.attach(snapshot(
                vec![reply(&whole[..split])],
                turn_one(),
                Vec::new(),
            ));
            for piece in &pieces {
                h.send(reply(piece));
            }
            // The final prose event was constructed before the pieces above. Date its revision
            // in delivery order so it actually closes this table.
            let mut end = end;
            if let DirectAgentOutput::AssistantTextDelta { revision, .. } = &mut end {
                *revision = next_revision();
            }
            h.send(end.clone());
            let came = format!("in {} pieces, then {end:?}", pieces.len());
            assert_eq!(h.columns(&WORKERS[0]), expected, "{came}");
            h.fake().drop_proven_link();
            settle(h.cx);
            let twice = format!("d of a row |\n\n{whole}\n\nbetween\n\n{whole}");
            h.attach(snapshot(
                vec![reply(&twice), notice("after")],
                None,
                Vec::new(),
            ));
            let cell = h.cell();
            let names: Vec<f32> = test_support::frame(h.cx)
                .iter()
                .filter(|node| node.label.as_deref() == Some("Worker"))
                .map(|node| (f32::from(node.bounds.size.width) / cell).round())
                .collect();
            assert_eq!(names, [expected[0]; 2], "after a reattach");
        }
    });
}

/// How a gesture in the transcript can end.
#[derive(Clone, Copy, Debug)]
enum LetGo {
    Released,
    OtherButton,
    WindowInactive,
    Inert,
    Hidden,
}

/// A line of prose with a link, and a table whose fourth row will want more room than the first three.
const GROWING: &str =
    "see https://example.com/up here\n\n| A | B |\n|---|---|\n| a1 | b |\n| a2 | b |\n| a3 | b |\n";
const LONG_ROW: &str = "| several words that need a lot more room than those did | b |\n";

/// Why this matters: a table that gets shorter also moves everything below it. If that happened between a press and its
/// release, the user would select or open something they never pointed at. But a table that waited for a release that
/// never comes would keep columns made for its first rows for good.
///
/// Specified, in a full pane: from a press on a line of prose or on a link until it is over, a long new row doesn't move
/// the columns of a table elsewhere in the transcript, whether or not the table is complete by then. A press on a line begins a
/// selection and one on a link does both, so there a call listed above changes its title first, which ends the
/// selection alone. They move with nothing else happening when the button is released, when another button takes over,
/// and when the window loses focus. They have also moved when the surface comes back from being inert or hidden.
#[test]
fn columns_hold_still_under_a_press() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let ends = [
            LetGo::Released,
            LetGo::OtherButton,
            LetGo::WindowInactive,
            LetGo::Inert,
            LetGo::Hidden,
        ];
        for end in ends {
            for (on_link, complete) in [(false, false), (true, false), (false, true), (true, true)]
            {
                let case = format!("{end:?}, link {on_link}, complete {complete}");
                let mut h = harness(cx);
                // In a full pane a new row scrolls the others. In a short one it lifts them, which ends a link's press
                // (R-NFHM0).
                h.attach(snapshot(
                    vec![long_reply(60), running_read("c1"), reply(GROWING)],
                    turn_one(),
                    Vec::new(),
                ));
                // A selection outlasts a heading that is only reworded, so the call has to have a row of its own.
                h.open_work();
                assert!(h.scroll().1 > px(0.), "{case}, the premise: a full pane");
                let prose = h.rows().iter().position(
                    |row| matches!(&row.text, RowText::Host(text) if text.starts_with("see ")),
                );
                let link = h.link_point(prose.unwrap(), 0);
                let on = if on_link {
                    link
                } else {
                    gpui::point(
                        h.place("see https://example.com/up here").left() + px(2.),
                        link.y,
                    )
                };
                h.rest_on(on);
                h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
                settle(h.cx);
                if on_link {
                    h.send(DirectAgentOutput::ToolCallUpdated {
                        diff_totals: None,
                        omitted_parts: 0,
                        id: "c1".into(),
                        title: Some("another plan".into()),
                        locations: None,
                        body: None,
                    });
                }
                assert_eq!(
                    h.read(|view, _| view.pending_gestures()),
                    (on_link, !on_link),
                    "{case}, the premise"
                );
                let before = h.place("B").left();
                h.send(reply(LONG_ROW));
                if complete {
                    h.send(notice("after"));
                }
                assert_eq!(h.place("B").left(), before, "{case}");
                let view = h.view.clone();
                match end {
                    LetGo::Released => {
                        h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
                    }
                    LetGo::OtherButton => {
                        h.cx.simulate_mouse_down(on, MouseButton::Right, Modifiers::none());
                    }
                    LetGo::WindowInactive => h.cx.deactivate_window(),
                    LetGo::Inert => {
                        h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
                        settle(h.cx);
                        h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
                    }
                    LetGo::Hidden => {
                        h.show(false);
                        h.cx.update(|_, cx| view.update(cx, |view, cx| view.tab_hidden(cx)));
                        h.show(true);
                    }
                }
                settle(h.cx);
                assert!(h.drawn("B").left() > before, "{case}");
            }
        }
    });
}

/// Why this matters: a new row lifts everything in a short conversation, so a link that is being pressed is no longer
/// under the pointer and its press is over (R-NFHM0). Nothing reports that to a table that waited for the release. It
/// has to notice by itself, or it would keep columns made for its first rows.
///
/// Specified: in a conversation shorter than the pane, a long new row ends the press on a link above the table. The
/// columns move with nothing else happening, and the release opens nothing. The press's selection is ended first, as in
/// `columns_hold_still_under_a_press`, since it would hold the columns too.
#[test]
fn a_row_that_lifts_a_pressed_link_frees_the_columns() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(
            vec![running_read("c1"), reply(GROWING)],
            turn_one(),
            Vec::new(),
        ));
        h.open_work();
        assert_eq!(h.scroll().1, px(0.), "the premise: a short conversation");
        let prose = h
            .rows()
            .iter()
            .position(|row| matches!(&row.text, RowText::Host(text) if text.starts_with("see ")));
        let on = h.link_point(prose.unwrap(), 0);
        h.rest_on(on);
        h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        h.send(DirectAgentOutput::ToolCallUpdated {
            diff_totals: None,
            omitted_parts: 0,
            id: "c1".into(),
            title: Some("another plan".into()),
            locations: None,
            body: None,
        });
        assert_eq!(
            h.read(|view, _| view.pending_gestures()),
            (true, false),
            "the premise: only the link's press is left"
        );
        let before = h.place("B").left();
        h.send(reply(LONG_ROW));
        settle(h.cx);
        assert_eq!(h.read(|view, _| view.pending_gestures()), (false, false));
        assert!(h.drawn("B").left() > before);
        h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.cx.opened_url(), None);
    });
}

/// Why this matters: a pan has no end that anyone reports, only a pause. Columns that moved during its momentum would
/// jump under the hand, and ones that waited for an event after it might wait until the user happens to do something.
///
/// Specified: a longer row arriving right after a swipe over its table doesn't move the columns, nor while more of the
/// swipe keeps coming. A fifth of a second after the last of it they move with nothing else happening. The same goes
/// for a key that pans the table. A swipe over another table doesn't hold them.
#[test]
fn columns_hold_still_while_their_table_pans() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let long = format!("| {} |\n", ["a_longer_value"; 14].join(" | "));
        let step = |h: &mut Harness<'_>| h.place("Title 1").left() - h.place("Title 0").left();
        let mut h = harness(cx);
        h.attach(snapshot(
            vec![reply(&format!("{}\n", wide(1)))],
            turn_one(),
            Vec::new(),
        ));
        let at = h.place("Title 1: cell0x1").center();
        let before = step(&mut h);
        h.swipe(at, -40., 0.);
        h.send(reply(&long));
        assert_eq!(step(&mut h), before);
        advance(h.cx, Duration::from_millis(150));
        h.swipe(at, -10., 0.);
        advance(h.cx, Duration::from_millis(150));
        assert_eq!(step(&mut h), before, "it is still being panned");
        advance(h.cx, Duration::from_millis(50));
        let after = h.drawn("Title 1").left() - h.drawn("Title 0").left();
        assert!(after > before);

        let mut h = harness(cx);
        h.attach(snapshot(
            vec![reply(&format!("{}\n", wide(1)))],
            turn_one(),
            Vec::new(),
        ));
        h.choose();
        keys(h.cx, "shift-tab shift-tab");
        let (before, left) = (step(&mut h), h.place("Title 0").left());
        keys(h.cx, "right");
        assert!(h.place("Title 0").left() < left, "the premise: it panned");
        h.send(reply(&long));
        assert_eq!(step(&mut h), before);
        advance(h.cx, Duration::from_millis(200));
        let after = h.drawn("Title 1").left() - h.drawn("Title 0").left();
        assert!(after > before);

        let mut h = harness(cx);
        let text = format!("{}\n\nbetween\n\n{GROWING}", wide(1));
        h.attach(snapshot(vec![reply(&text)], turn_one(), Vec::new()));
        let at = h.place("Title 1: cell0x1").center();
        h.swipe(at, -40., 0.);
        let before = h.place("B").left();
        h.send(reply(LONG_ROW));
        assert!(h.place("B").left() > before, "another table's pan");
    });
}

/// Why this matters: which way to share a pane is best can change from one width to the next and back, so columns that
/// followed that would jump back and forth under a dragged edge. Yet where the edge comes to rest, the table must look
/// as if it had always been that wide.
///
/// Specified, for a complete table: one change of the width gives it the best columns at once. More changes right after
/// it only adapt the ones it has to the room, for some widths to others than the best. A fifth of a second after the
/// last, with nothing else happening, it has the best ones for every width it ends up at.
#[test]
fn a_dragged_pane_edge_settles_at_rest() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        const REST: Duration = Duration::from_millis(200);
        let best = |cells: u16| settled_workers(f32::from(cells)).0;
        let mut h = harness(cx);
        h.table_cells(168);
        h.attach(snapshot(
            vec![reply(&workers().concat()), notice("after")],
            None,
            Vec::new(),
        ));
        advance(h.cx, REST);
        let mut kept = 0;
        for cells in (60..=164).step_by(8) {
            h.table_cells(168);
            assert_eq!(h.columns(&WORKERS[0]), best(168), "back from a rest");
            h.table_cells(cells + 1);
            h.table_cells(cells);
            kept += usize::from(h.columns(&WORKERS[0]) != best(cells));
            advance(h.cx, REST);
            let settled = h.drawn("Worker").size.width / px(h.cell());
            assert_eq!(settled.round(), best(cells)[0], "at rest in {cells}");
            assert_eq!(h.columns(&WORKERS[0]), best(cells), "at rest in {cells}");
        }
        assert!(kept > 0, "the premise: the best way changes");
    });
}

/// Why this matters: the spinner and the clock redraw the transcript for as long as the agent works. Measuring its
/// tables again each time would keep a CPU busy for nothing.
///
/// Specified: redraws without news measure no row and choose no columns. A new row is measured once, and the table it
/// belongs to is the only one whose columns are chosen again. Output below the tables costs them nothing.
#[gpui::test]
fn a_redraw_leaves_the_columns_alone(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = format!("{}\n\nbetween\n\n{GROWING}", sized(30, 3));
    h.attach(snapshot(vec![reply(&text)], turn_one(), Vec::new()));
    let counts = |h: &mut Harness<'_>, step: &dyn Fn(&mut Harness<'_>)| {
        h.cx.update(|_, cx| crate::render_count::reset(cx));
        step(h);
        h.cx.update(|_, cx| {
            let count = |name| crate::render_count::count(name, cx);
            assert!(count("direct-agent") > 0, "the premise: it was drawn");
            (count(MEASURED_ROWS), count(WEIGHED_TABLES))
        })
    };
    let idle = counts(&mut h, &|h| {
        for _ in 0..20 {
            advance(h.cx, Duration::from_millis(100));
            test_support::redraw(h.cx);
        }
    });
    assert_eq!(idle, (0, 0));
    assert_eq!(counts(&mut h, &|h| h.send(reply(LONG_ROW))), (1, 1));
    // The first line of prose completes the table.
    assert_eq!(counts(&mut h, &|h| h.send(reply("\nprose"))), (0, 1));
    assert_eq!(counts(&mut h, &|h| h.send(reply(" goes on\n"))), (0, 0));
}

/// Why this matters: a table's own columns can shorten it well after the prose below it arrived. The links there then
/// slide under a pointer that never moved, and the reader's line slides away.
///
/// Specified, for a table that completes while a line is pressed and gets shorter on the release: a link in the prose
/// below that comes to lie under the pointer does nothing until the pointer moves. A reader further down keeps their
/// line in place and gains no new lines to catch up on. One who follows the output stays at its end.
#[test]
fn a_shrinking_table_disturbs_nothing_below() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let links: String = (0..80)
            .map(|n| format!("https://example.com/{n:02}\n"))
            .collect();
        let after = format!("{LONG_ROW}\n{links}");
        let pressed = |cx: &mut TestAppContext, step: &mut dyn FnMut(&mut Harness<'_>)| {
            let mut h = harness(cx);
            h.attach(snapshot(vec![reply(GROWING)], turn_one(), Vec::new()));
            let on = h.link_point(0, 0);
            h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
            settle(h.cx);
            h.send(reply(&after));
            // The press now holds the table where it is. Scroll to the new output explicitly
            // so the three release cases below still start at the last link.
            h.wheel(-100_000.);
            settle(h.cx);
            step(&mut h);
        };
        // The links start two rows after the table's last, which is row 6.
        const FIRST: usize = 8;
        pressed(cx, &mut |h| {
            keys(h.cx, "shift-tab home");
            let on = h.link_point(FIRST, 0);
            h.cx.simulate_mouse_move(on, Some(MouseButton::Left), Modifiers::none());
            h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
            settle(h.cx);
            assert!(
                h.link_point(FIRST, 0).y < on.y,
                "the premise: the table got shorter"
            );
            let other = (FIRST..FIRST + 80)
                .find(|row| h.read(|view, _| view.link_point(*row, 0)) == Some(on))
                .expect("the premise: another link is there now");
            h.click_at(on);
            assert_eq!(h.cx.opened_url(), None, "held back");
            let on = on + gpui::point(px(2.), px(0.));
            h.rest_on(on);
            h.click_at(on);
            let expected = format!("https://example.com/{:02}", other - FIRST);
            assert_eq!(h.cx.opened_url(), Some(expected));
        });
        pressed(cx, &mut |h| {
            let end = h.scroll();
            assert_eq!(-end.0, end.1, "the premise: at the end");
            let on = h.link_point(FIRST + 79, 0);
            h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
            settle(h.cx);
            let now = h.scroll();
            assert!(now.1 < end.1, "the premise: the table got shorter");
            assert_eq!(-now.0, now.1, "still at the end");
        });
        pressed(cx, &mut |h| {
            h.wheel(200.);
            settle(h.cx);
            let reading = "https://example.com/60";
            let (_, end) = h.scroll();
            let (before, pill) = (h.place(reading), h.pill());
            h.cx.simulate_mouse_up(before.center(), MouseButton::Left, Modifiers::none());
            settle(h.cx);
            assert!(h.scroll().1 < end, "the premise: the table got shorter");
            assert_eq!(h.place(reading), before);
            assert_eq!(h.pill(), pill);
        });
    });
}

/// Why this matters: rows that say nothing about a column must not size it, and what the user does with the rows must
/// not either, or the columns would move for no reason they can see.
///
/// Specified: a line with too many cells, which is drawn across the pane, moves nothing however long it is, nor does a
/// row without the cell in question. Text selected before the columns move stays selected and copies as before. A link
/// opened to its full destination makes no column wider, also when the text size changes and all is measured again.
#[test]
fn only_what_a_row_says_sizes_its_columns() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let text = GROWING.replace("a2", "[label](docs/a/long/destination.md)");
        h.attach(snapshot(vec![reply(&text)], turn_one(), Vec::new()));
        let before = h.place("B").left();
        let long = "words ".repeat(12);
        h.send(reply(&format!("| {long} | {long} | {long} |\n|\n| |\n")));
        assert_eq!(h.place("B").left(), before, "a surplus and two sparse rows");

        let from = cell_point(&mut h, 3, 0, 1);
        let to = cell_point(&mut h, 5, 0, 1);
        assert_drag(&mut h, from, to, "1\tb\nlabel\tb\na");
        let selected = h.read(|view, _| view.selected_rows());
        assert_eq!(selected, Some(3..=5), "the premise");
        let copied = h.clipboard();
        h.send(reply(LONG_ROW));
        let moved = h.place("B").left();
        assert!(moved > before);
        assert_eq!(h.read(|view, _| view.selected_rows()), selected);
        h.choose();
        let writes = h.web_writes();
        h.copy_key();
        assert_eq!(h.web_writes(), writes + 1);
        assert_eq!(h.clipboard(), copied);

        h.send(notice("after"));
        let columns = h.columns(&["A", "B"]);
        let on = h.link_point(4, 0);
        h.click_at(on);
        assert!(
            h.rows()[4].line.as_ref().is_some_and(|(_, open)| *open),
            "the premise: open"
        );
        h.cx.update(|_, cx| text_size::step(1, cx));
        settle(h.cx);
        assert_eq!(h.columns(&["A", "B"]), columns);
    });
}

/// Why this matters: columns that change their widths under a hand dragging the scrollbar make the table jump. But a
/// drag can end without a release, when the surface goes inert or another window gets the focus, and a table that still
/// believed in it would keep widths that were only meant for its first row.
///
/// Specified: while the scrollbar is dragged, a new row doesn't move the columns, and neither does the end of the
/// table. Both count as soon as the button is released or the window loses focus. After the surface went inert they
/// count once it is back, also if the pointer moved once more over the frame drawn before that.
#[gpui::test]
fn a_drag_holds_the_columns_until_it_ends(cx: &mut TestAppContext) {
    let step = |h: &mut Harness<'_>| h.drawn("Title 1").left() - h.drawn("Title 0").left();
    for end in [LetGo::Released, LetGo::WindowInactive, LetGo::Inert] {
        for complete in [false, true] {
            let case = format!("{end:?}, complete {complete}");
            let mut h = harness(cx);
            h.attach(snapshot(
                vec![reply(&format!("{}\n", wide(1)))],
                turn_one(),
                Vec::new(),
            ));
            let bar = h.place("Table columns");
            let from = gpui::point(bar.left() + px(20.), bar.center().y);
            let to = from + gpui::point(px(5.), px(0.));
            h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
            h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
            settle(h.cx);
            let before = step(&mut h);
            let cells = ["a_longer_value"; 14].join(" | ");
            h.send(reply(&format!("| {cells} |\n")));
            if complete {
                h.send(notice("after"));
            }
            assert_eq!(step(&mut h), before, "{case}");
            match end {
                LetGo::Released => {
                    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
                }
                LetGo::WindowInactive => h.cx.deactivate_window(),
                LetGo::Inert => {
                    let view = h.view.clone();
                    h.cx.update(|window, cx| {
                        view.update(cx, |view, cx| view.set_inert(true, cx));
                        window.dispatch_event(
                            gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                                position: to + gpui::point(px(5.), px(0.)),
                                pressed_button: Some(MouseButton::Left),
                                modifiers: Modifiers::none(),
                            }),
                            cx,
                        );
                    });
                    settle(h.cx);
                    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(false, cx)));
                }
                LetGo::OtherButton | LetGo::Hidden => unreachable!("not among the cases"),
            }
            settle(h.cx);
            assert!(step(&mut h) > before, "{case}");
        }
    }
}

/// Why this matters: replies stream in while the user reads further up. If any table forming somewhere below took the
/// link under the pointer away, clicks would do nothing now and then, with no reason on screen.
///
/// Specified: with the reader scrolled up a little in a full pane, a click on a link in prose opens it after a table
/// formed further down in the same reply, without the pointer having moved.
#[gpui::test]
fn a_table_elsewhere_leaves_a_link_alone(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = "\nsee https://example.com/up here\n\n| A | B |\n|--";
    h.attach(snapshot(
        vec![long_reply(60), reply(text)],
        turn_one(),
        Vec::new(),
    ));
    h.wheel(30.);
    settle(h.cx);
    assert!(
        !h.read(|view, _| view.following()),
        "the premise: the reader scrolled up"
    );
    let on = h.link_point(60, 0);
    h.rest_on(on);
    h.send(reply("-|---|\n| 1 | 2 |\n"));
    assert!(h.named("B: 2").is_some(), "the premise: a table");
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://example.com/up"));
}

/// Why this matters: a reader halfway down a long table who tabs to it to pan it wants to pan the rows they are looking
/// at.
///
/// Specified: Shift+Tab from the editor to a complete table that fills the view doesn't scroll.
#[gpui::test]
fn reaching_a_table_from_the_editor_keeps_the_readers_place(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![reply(&wide(80)), notice("after")],
        None,
        Vec::new(),
    ));
    h.choose();
    h.wheel(600.);
    settle(h.cx);
    let (offset, max) = h.scroll();
    assert!(offset < px(-300.) && offset > px(300.) - max, "the premise");
    keys(h.cx, "shift-tab shift-tab shift-tab");
    let table = test_support::focused_id(h.cx).expect("a focused control");
    assert!(table.starts_with("direct-agent-table-"), "{table}");
    assert_eq!(h.scroll().0, offset);
}

/// Why this matters: narrowing the window wraps the cells of every table above the reader, which would push what they
/// are reading out of the view. The rows of a table sit deeper in the layout than others, so this is also where a place
/// taken from the scroller's own children would go wrong.
///
/// Specified: when a table's rows get taller, the first row in view stays at its place, both when that is a line below
/// the table and when it is a row in the middle of it, where the first one in view is below the pinned heading. If that
/// heading gets taller too, the row stays at its place under the heading instead of sliding behind it.
#[test]
fn a_table_that_rewraps_keeps_the_readers_place() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let prose = "several words of ordinary prose that wrap in a narrow column";
        let title = "a title that wraps in a narrow column";
        let rows: String = (0..8)
            .map(|row| format!("| row{row} {prose} | {prose} | {prose} |\n"))
            .collect();
        let lines: String = (0..80).map(|line| format!("line {line}\n")).collect();
        h.attach(snapshot(
            vec![
                reply(&format!(
                    "| A | B | {title} |\n|---|---|---|\n{rows}\n{lines}"
                )),
                notice("after"),
            ],
            None,
            Vec::new(),
        ));
        h.pane_width(1200.);
        for reading in [format!("A: row4 {prose}"), "line 30".into()] {
            let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
            let in_table = !reading.starts_with("line");
            let heading = h.place(title).size.height;
            let top = view.top() + if in_table { heading } else { px(0.) };
            let away = top - px(5.) - h.place(&reading).top();
            h.wheel(f32::from(away));
            settle(h.cx);
            let before = h.place(&reading).top();
            assert_eq!(before, top - px(5.), "the premise: it is the first in view");
            let (_, max) = h.scroll();
            h.pane_width(520.);
            assert!(h.scroll().1 > max, "the premise: the table grew");
            let taller = h.place(title).size.height - heading;
            assert!(taller > px(0.), "the premise: the heading grew too");
            let expected = before + if in_table { taller } else { px(0.) };
            assert_eq!(h.place(&reading).top(), expected, "{reading}");
            h.pane_width(1200.);
            assert_eq!(h.place(&reading).top(), before, "{reading}, and back");
        }
    });
}

/// Why this matters: a heading that starts to be pinned appears over whatever is at the top of the view, which is the
/// row the user is reading.
///
/// Specified: when a heading that was too tall to be pinned gets short enough, because the pane got wider or taller,
/// the row at the top of the view moves down to right below it. When the heading gets too tall again, the row goes
/// back. That also holds near the table's end, where less of the table is left than the tall heading's height.
#[test]
fn a_heading_that_comes_into_view_covers_no_row() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let title = ["a title that goes on and on"; 12].join(" ");
        let rows: String = (0..40)
            .map(|row| format!("| row{row} | some words | more |\n"))
            .collect();
        let lines = "line\n".repeat(80);
        let table = format!("| A | B | {title} |\n|---|---|---|\n{rows}\n{lines}");
        h.attach(snapshot(
            vec![reply(&table), notice("after")],
            None,
            Vec::new(),
        ));
        type Set = fn(&mut Harness<'_>, f32);
        let changes: [(Set, f32, f32); 2] = [
            (|h, width| h.pane_width(width), 420., 1200.),
            (|h, height| h.resize(height), 300., PANE.1),
        ];
        h.pane_width(1200.);
        let cases = changes
            .into_iter()
            .flat_map(|change| [("A: row12", false), ("A: row38", true)].map(|row| (change, row)));
        for ((set, tall, short), (reading, near_end)) in cases {
            set(&mut h, tall);
            let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
            let away = view.top() - h.place(reading).top();
            h.wheel(f32::from(away));
            settle(h.cx);
            assert_eq!(h.place(reading).top(), view.top(), "the premise");
            let heading = h.place(&title);
            assert!(
                heading.top() < view.top(),
                "the premise: unpinned {heading:?} {view:?}"
            );
            let left = h.place("A: row39").bottom() - view.top();
            assert_eq!(
                left < heading.size.height,
                near_end,
                "the premise: {left:?} left"
            );
            set(&mut h, short);
            let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
            let heading = h.place(&title);
            assert_eq!(heading.top(), view.top(), "the premise: pinned");
            let below = h.place(reading).top() - heading.bottom();
            // The line under the titles, a pixel high.
            assert!((below - px(1.)).abs() < px(0.1), "{reading}: {below:?}");
            set(&mut h, tall);
            let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
            assert_eq!(h.place(reading).top(), view.top(), "{reading}, and back");
            set(&mut h, short);
        }
    });
}

/// Why this matters: the clock and the activity line redraw the transcript while the user is reading, and the text
/// must stay put. At the end of a table that is easy to get wrong, since rows are drawn on whole pixels and the
/// scroll position can be between two.
///
/// Specified: scrolling past a table's end in steps with a fraction, a redraw after each step moves nothing.
#[gpui::test]
fn redraws_move_nothing_while_a_heading_is_pushed_out(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = format!("{}\n\n{}", sized(12, 3), "line\n".repeat(80));
    h.attach(snapshot(
        vec![reply(&text), notice("after")],
        None,
        Vec::new(),
    ));
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    let away = view.top() + px(60.) - h.place("Title 0: cell11x0").bottom();
    h.wheel(f32::from(away));
    settle(h.cx);
    let (mut at, _) = h.scroll();
    let (mut pushed, mut past) = (false, false);
    for _ in 0..50 {
        h.wheel(-1.3);
        at -= px(1.3);
        for redraw in 0..3 {
            let off = h.scroll().0 - at;
            assert!(
                off.abs() < px(0.01),
                "{off:?} off at {at:?}, redraw {redraw}"
            );
        }
        let heading = h.place("Title 0");
        pushed |= heading.top() < view.top() && heading.bottom() > view.top();
        past |= heading.bottom() <= view.top();
    }
    assert!(pushed && past, "the premise: it was pushed out and is gone");
}

/// Why this matters: a request for permission takes height from the transcript. If that makes a heading too tall to
/// stay pinned, the rows move up under a pointer that never moved, and a click meant for one link would open another.
///
/// Specified: after such a move, a click does nothing until the pointer has moved. After that it opens the link that is
/// there now.
#[gpui::test]
fn a_link_moved_by_a_heading_waits_for_the_pointer(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let title = ["a title that goes on and on"; 12].join(" ");
    let rows: String = (0..60)
        .map(|row| format!("| https://example.com/{row} | more |\n"))
        .collect();
    let table = format!(
        "| Link | {title} |\n|---|---|\n{rows}\n{}",
        "line\n".repeat(80)
    );
    h.attach(snapshot(
        vec![reply(&table), notice("after")],
        None,
        Vec::new(),
    ));
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    let away = view.top() - h.place("Link: https://example.com/20").top();
    h.wheel(f32::from(away));
    settle(h.cx);
    let heading = h.place(&title);
    assert_eq!(heading.top(), view.top(), "the premise: pinned");
    h.resize(300.);
    assert!(h.place(&title).top() < view.top(), "the premise: unpinned");
    let on = h.link_point(25, 0);
    h.resize(PANE.1);
    assert_eq!(h.place(&title), heading, "the premise: pinned again");
    h.rest_on(on);
    h.resize(300.);
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), None, "held back");
    h.rest_on(on + gpui::point(px(2.), px(0.)));
    h.click_at(on);
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://example.com/24"));
}

/// Why this matters: at a fractional display scale a pinned heading's height, measured in two ways, differs in its last
/// bits. That once passed for a heading that had changed on every redraw, and each change holds links back, so no link
/// in the transcript could be clicked while a heading was pinned. Resting the pointer on one also redrew the window
/// without end, so if that comes back, this test runs into the runner's time limit instead of failing an assertion.
///
/// Specified, at a scale of 1.5 and with a heading pinned: a click on a link the pointer has moved to opens it. Whether
/// the two heights differ depends on how far down the transcript the table is, so this tries several tables.
#[gpui::test]
fn links_open_below_a_pinned_heading_at_a_fractional_scale(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.cx.simulate_scale_factor_change(1.5);
    let tables: String = (0..8)
        .map(|table| {
            let above = "line\n".repeat(table + 1);
            let rows: String = (0..30)
                .map(|row| format!("| https://example.com/{table}/{row} | more |\n"))
                .collect();
            format!("{above}\n| Table {table} | Note |\n|---|---|\n{rows}\n")
        })
        .collect();
    let text = format!("{tables}{}", "line\n".repeat(80));
    h.attach(snapshot(
        vec![reply(&text), notice("after")],
        None,
        Vec::new(),
    ));
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    for table in 0..8 {
        let cell = |row| format!("Table {table}: https://example.com/{table}/{row}");
        let away = view.top() - h.place(&cell(10)).top();
        h.wheel(f32::from(away));
        settle(h.cx);
        let heading = h.place(&format!("Table {table}"));
        assert!(
            (heading.top() - view.top()).abs() < px(1.),
            "the premise: pinned"
        );
        let link = h.place(&cell(14));
        let on = gpui::point(link.left() + px(24.), link.center().y);
        h.rest_on(on);
        h.click_at(on);
        assert_eq!(
            h.cx.opened_url(),
            Some(format!("https://example.com/{table}/14"))
        );
    }
}

/// Why this matters: ten rows down, a column of numbers says nothing without its title. But a pinned heading mustn't
/// change how the transcript moves, take a click for a row it hides, or outstay its table.
///
/// Specified, scrolling down past a table and back in small steps, with and without a pan: every row moves by exactly
/// each step, as prose does. The heading is at the view's top from when it reaches it until the last row pushes it out,
/// is there once, and stays over its columns.
#[gpui::test]
fn the_heading_stays_until_its_table_ends(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = format!(
        "before\n\n{}\n\nprose here\n{}",
        sized(16, 6),
        "line\n".repeat(60)
    );
    h.attach(snapshot(
        vec![reply(&text), notice("after")],
        None,
        Vec::new(),
    ));
    h.pane_width(400.);
    h.choose();
    for pan in [0., -40.] {
        keys(h.cx, "shift-tab home tab");
        let at = h.place("Title 1: cell3x1").center();
        h.swipe(at, pan, 0.);
        let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
        let heading = h.place("Title 2");
        // The line under the titles is not part of the cell.
        let height = heading.size.height + px(1.);
        let start = h.place("prose here").top();
        let end = h.place("Title 2: cell15x2").bottom();
        let steps = (f32::from(end - view.top()) / 17.) as usize + 2;
        let mut pinned = 0;
        for step in 1..=steps {
            h.swipe(at, 0., -17.);
            let moved = px(-17. * step as f32);
            let nodes = test_support::frame(h.cx);
            let named = |name: &str| -> Vec<gpui::Bounds<gpui::Pixels>> {
                nodes
                    .iter()
                    .filter(|node| node.label.as_deref() == Some(name))
                    .map(|node| node.bounds)
                    .collect()
            };
            assert_eq!(named("prose here")[0].top(), start + moved);
            let expected = view
                .top()
                .min(end + moved - height)
                .max(heading.top() + moved);
            if expected + height > view.top() {
                let titles = named("Title 2");
                assert_eq!(titles.len(), 1);
                assert!(
                    (titles[0].top() - expected).abs() < px(0.01),
                    "{titles:?} {expected:?}"
                );
                assert_eq!(titles[0].left(), heading.left());
                pinned += usize::from(expected == view.top());
            }
        }
        assert!(pinned > 8, "the premise: it was pinned for a while");
        h.swipe(at, 0., 17. * steps as f32);
        assert_eq!(h.scroll().0, px(0.));
        assert_eq!(h.place("Title 2"), heading);
    }
}

/// Why this matters: a pinned heading is drawn where a row of links may be. A click on the heading must not open what
/// is out of sight behind it.
///
/// Specified: a link opens on a click at its place, and once the heading is there instead, a click there opens nothing.
#[gpui::test]
fn a_link_behind_the_heading_cannot_be_clicked(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let row = "| https://example.com/a | b |\n".repeat(30);
    let text = format!("| A | B |\n|---|---|\n{row}\n{}", "line\n".repeat(80));
    h.attach(snapshot(
        vec![reply(&text), notice("after")],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-tab home tab");
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    let heading = h.place("A");
    let step = h.link_point(2, 0).y - h.link_point(1, 0).y;
    let on = gpui::point(h.link_point(1, 0).x, view.top() + heading.size.height / 2.);
    // Bring some row's link exactly there.
    let by = (h.link_point(1, 0).y - on.y) + step * 3.;
    h.swipe(on, 0., -f32::from(by));
    assert_eq!(h.place("A").top(), view.top(), "the premise: pinned");
    h.rest_on(on);
    h.click_at(on);
    assert_eq!(h.cx.opened_url(), None);
    let below = on + gpui::point(px(0.), step * 2.);
    h.rest_on(below);
    h.click_at(below);
    assert_eq!(h.cx.opened_url().as_deref(), Some("https://example.com/a"));
}

/// Why this matters: the row to copy from is often the first in view, and a drag up to it easily goes a few pixels too
/// far. The heading there belongs to the top of the table, so taking it at its word would copy rows by the dozen that
/// the user never saw selected.
///
/// A drag up to the heading stops at the start of the first readable row.
/// Starting on the heading instead can select a part of it alone, or continue
/// through the rows scrolled out of view.
#[test]
fn a_drag_onto_a_pinned_heading_ends_below_it() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let text = format!("{}\n{}", sized(60, 2), "line\n".repeat(80));
        h.attach(snapshot(
            vec![reply(&text), notice("after")],
            None,
            Vec::new(),
        ));
        h.choose();
        keys(h.cx, "shift-tab home");
        let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
        // Leave the first few pixels of row 20 covered. It still counts.
        let top = view.top() + h.place("Title 0").size.height;
        let by = h.place("Title 0: cell20x0").top() - top + px(3.);
        h.swipe(view.center(), 0., -f32::from(by));
        let heading = h.place("Title 0");
        assert_eq!(heading.top(), view.top(), "the premise: pinned");
        let first = h.place("Title 0: cell20x0");
        assert!(first.top() < heading.bottom() && heading.bottom() < first.center().y);
        let on_heading = cell_point(&mut h, 0, 0, 2);
        let along = cell_point(&mut h, 0, 1, 3);
        // Row zero is the heading. Body row numbers in the fixture start at zero too.
        let low = cell_point(&mut h, 24, 0, 4);
        let line = |row: usize| format!("cell{row}x0\tcell{row}x1");
        let body = |first| (first..23).map(line).collect::<Vec<_>>().join("\n");
        assert_drag(&mut h, low, on_heading, &format!("{}\ncell", body(20)));
        // Without a move the release still hits the painted heading,
        // not the body rows scrolled underneath it.
        let writes = h.web_writes();
        h.cx.simulate_mouse_down(on_heading, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_up(along, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.web_writes(), writes + 1);
        assert_eq!(h.clipboard().as_deref(), Some("tle 0\tTit"));
        assert_drag(&mut h, on_heading, along, "tle 0\tTit");
        assert_drag(
            &mut h,
            on_heading,
            low,
            &format!("tle 0\tTitle 1\n{}\ncell", body(0)),
        );
    });
}

/// Why this matters: this is what "scrolling past a table feels like scrolling the transcript" means when measured. A
/// heading that stays, a scrollbar that stays and a pan could each swallow or add a few pixels somewhere on the way.
///
/// Specified: one long gesture down across two tall wide tables and back, slanted, with decaying deltas and a reversal,
/// leaves the transcript at the same offset after every event as the same gesture over plain lines does. A sideways
/// turn on the way pans and changes nothing else. That holds for tables that are not panned, partly panned or panned to
/// their end, with the pointer where the cells pass, where the heading stays or where the scrollbar does.
#[gpui::test]
fn a_long_scroll_across_tables_matches_plain_lines(cx: &mut TestAppContext) {
    let turn = (0..8)
        .map(|n| -190. * 0.65_f32.powi(n))
        .map(|y| (y * 0.2, y));
    let mut gesture: Vec<(f32, f32)> = turn.clone().collect();
    // While the first table fills the view, its heading pinned, so that the pointer is on it in every run.
    gesture.splice(1..1, [(-9., 0.), (9., 0.)]);
    gesture.extend(turn.clone());
    gesture.extend([(0., 14.), (0., -14.), (0., -3.)]);
    gesture.extend(turn);
    let back: Vec<_> = gesture.iter().rev().map(|(x, y)| (-x, -y)).collect();
    gesture.extend(back);

    let mut h = harness(cx);
    h.pane_width(400.);
    let plain = "line\n".repeat(120);
    let tables = format!("{}\n\nbetween\n\n{}\n\n{plain}", sized(34, 6), sized(20, 6));
    let mut offsets: Vec<Vec<gpui::Pixels>> = Vec::new();
    for (text, pan, down) in [
        (&plain, 0., 0.5),
        (&tables, 0., 0.5),
        (&tables, -20., 0.02),
        (&tables, -20., 0.98),
        (&tables, -100_000., 0.5),
    ] {
        if !offsets.is_empty() {
            h.fake().drop_proven_link();
            settle(h.cx);
        }
        h.attach(snapshot(
            vec![reply(text), notice("after")],
            None,
            Vec::new(),
        ));
        h.choose();
        // Reattaching can leave the reader at the top, with Latest between the editor and Transcript.
        h.wheel(100_000.);
        settle(h.cx);
        let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
        if pan != 0. {
            h.swipe(view.center(), pan, 0.);
        }
        let at = gpui::point(view.center().x, view.top() + view.size.height * down);
        let before = h.lefts("Title 1");
        let mut seen = Vec::new();
        for (x, y) in &gesture {
            // Over prose, a sideways event scrolls down or up instead, as in any other list.
            if *y != 0. || text != &plain {
                h.swipe(at, *x, *y);
            }
            seen.push(h.read(|view, _| view.scroll_offset()));
        }
        let end = *seen.last().expect("a gesture");
        assert!(end.abs() < px(0.01), "the premise: back at the top");
        assert!(
            seen.iter().min() < Some(&px(-1400.)),
            "the premise: past both"
        );
        // Only the two sideways turns pan. They cancel out, except at an end, which stops the one going past it.
        let after = h.lefts("Title 1");
        assert_eq!(after.len(), before.len());
        for (now, then) in after.iter().zip(&before) {
            assert!((*now - *then).abs() <= px(9.), "{before:?} {after:?}");
        }
        offsets.push(seen);
    }
    let (plain, tables) = offsets.split_first().expect("the runs");
    for run in tables {
        for (n, (at, expected)) in run.iter().zip(plain).enumerate() {
            assert!(
                (*at - *expected).abs() < px(0.01),
                "event {n}: {at:?} {expected:?}"
            );
        }
    }
}

/// Why this matters: titles can be long, and in a short pane a heading that takes most of it would leave no room for
/// the rows it is there to explain.
///
/// Specified: a heading taller than a quarter of the view scrolls away with its table.
#[test]
fn a_tall_heading_scrolls_away() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let title = "a rather long title ".repeat(30);
        let rows = "| 1 | 2 |\n".repeat(40);
        let text = format!(
            "| {title} | B |\n|---|---|\n{rows}\n{}",
            "line\n".repeat(80)
        );
        h.attach(snapshot(
            vec![reply(&text), notice("after")],
            None,
            Vec::new(),
        ));
        h.choose();
        keys(h.cx, "shift-tab home");
        let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
        let heading = h.place("B");
        let title = h.place(title.trim());
        assert!(title.size.height > view.size.height / 4., "the premise");
        h.swipe(view.center(), 0., -300.);
        assert_eq!(h.place("B").top(), heading.top() - px(300.));
    });
}

/// Why this matters: GPUI keeps layout and text measurements from one frame to the next and reuses what it takes to be
/// unchanged. The table lays its parts out through an element of its own, inside a list that measures its rows itself.
/// If anything they depend on escaped GPUI's comparison, a table would keep the row heights or column places of an
/// earlier text size or pane width, with text cut off or drawn over the next row.
///
/// Specified: with the real text system, a reply holding prose that wraps, a table that wraps its cells and one too
/// wide for the pane is drawn, then taken through other text sizes and pane widths. Where it ends up, every element and
/// every line of text is exactly where a pane that started at that size and width draws it. That holds at a smaller and
/// a larger text size, and in a narrower and a wider pane.
#[test]
fn a_changed_text_size_or_width_leaves_no_old_layout_behind() {
    let long =
        "a sentence long enough to wrap in its column at every width this test uses ".repeat(3);
    let text = format!(
        "{long}\n\n| When | What |\n|---|---|\n| Mon | {long} |\n| Tue | short |\n\nbetween\n\n{}\n\nafter",
        wide(3)
    );
    // Text size in points and pane width, by step. The last step is where the drawing is compared.
    let drawn = |steps: &[(u8, f32)]| {
        let mut places = Vec::new();
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.cx.simulate_resize(gpui::size(px(1600.), px(3000.)));
            h.cx.update(|_, cx| {
                h.pane.update(cx, |pane, cx| {
                    pane.height = px(2900.);
                    cx.notify();
                })
            });
            // Before the transcript arrives, so a pane with one step has never drawn it any other way.
            let set = |h: &mut Harness<'_>, (points, width): (u8, f32)| {
                let step = points as i8 - h.read(|view, _| view.text_size()).points() as i8;
                h.cx.update(|_, cx| text_size::step(step, cx));
                h.pane_width(width);
                h.present();
            };
            set(&mut h, steps[0]);
            h.attach(snapshot(
                vec![reply(&text), notice("after")],
                None,
                Vec::new(),
            ));
            h.present();
            for &step in &steps[1..] {
                set(&mut h, step);
            }
            assert_eq!(
                h.read(|view, _| view.text_size()).points(),
                steps[steps.len() - 1].0
            );
            places = test_support::frame(h.cx)
                .into_iter()
                .map(|node| {
                    let texts: Vec<_> = node
                        .texts
                        .into_iter()
                        .map(|text| (text.text, text.bounds))
                        .collect();
                    (node.element_id, node.label, node.bounds, texts)
                })
                .collect();
        });
        places
    };
    let default = crate::terminal::TextSize::DEFAULT.points();
    for (points, width) in [
        (default - 3, 700.),
        (default + 6, 700.),
        (default, 420.),
        (default, 1300.),
    ] {
        let fresh = drawn(&[(points, width)]);
        assert!(
            fresh
                .iter()
                .any(|(_, label, ..)| label.as_deref() == Some("Title 1: cell2x1")),
            "the premise: the whole reply is drawn"
        );
        let moved = drawn(&[
            (default, 700.),
            (default + 2, 900.),
            (default - 1, 500.),
            (points, width),
        ]);
        assert_eq!(
            moved.len(),
            fresh.len(),
            "at {points} points and {width} pixels"
        );
        for (moved, fresh) in moved.iter().zip(&fresh) {
            assert_eq!(moved, fresh, "at {points} points and {width} pixels");
        }
    }
}

/// Why this matters: a click belongs to the row that was pressed. After a reconnect another row can be in its place and
/// happen to have the same link, and a user who pressed the old one never saw the new one before they let go (R-NFHM0).
///
/// Specified: a link is pressed, and the conversation is replaced by one that has a row with the same text at the same
/// place before the button is released. The release opens nothing. Without the replacement it opens the link.
#[gpui::test]
fn a_press_is_not_for_the_same_link_in_another_row(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let conversation = || snapshot(vec![reply("See https://example.com/a")], None, Vec::new());
    h.attach(conversation());
    let link = h.visible_link().expect("the premise: a link in view");
    for replaced in [true, false] {
        h.rest_on(link);
        h.cx.simulate_mouse_down(link, MouseButton::Left, Modifiers::none());
        let before = h.rows();
        if replaced {
            h.fake().drop_proven_link();
            h.attach(conversation());
        }
        let after = h.rows();
        assert_eq!(after[0].text, before[0].text, "the premise: the same text");
        assert_eq!(after[0].source != before[0].source, replaced);
        assert_eq!(h.visible_link(), Some(link), "the premise: the same place");
        h.cx.simulate_mouse_up(link, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        let opened = h.cx.opened_url();
        assert_eq!(opened.is_none(), replaced, "{opened:?}");
    }
}

/// Why this matters: whether the transcript was still on screen used to be read off the rows' link probes, which rows
/// without a link no longer have. A press that reaches the frame from before a shell tab came in front must go on doing
/// nothing there, and the same rows must go on working while they are on screen (R-NFHM0).
///
/// Specified: in a transcript without a single link, no link probe is made, and a drag over a line of prose, a click on a
/// call, a drag of a wide table's scrollbar and clicks on its arrow and Copy table each do their work. Sent to the last
/// frame right after a shell tab hid the transcript, the same events select, open, pan and copy nothing. The table
/// buttons also ignore clicks after the transcript goes inert. Neither case may leave a copy confirmation behind.
#[gpui::test]
fn rows_without_links_work_until_they_are_hidden(cx: &mut TestAppContext) {
    /// What the gestures can change: the rows drawn, the selection, how far the table is panned, the clipboard.
    fn state(h: &mut Harness) -> (usize, bool, gpui::Pixels, Option<String>) {
        (
            h.rows().len(),
            h.read(|view, _| view.selected_rows().is_some()),
            h.place("Title 0").left(),
            h.clipboard(),
        )
    }
    let mut h = harness(cx);
    let transcript = vec![
        running_read("c1"),
        reply(&format!("plain words\n\n{}", wide(2))),
        notice("after"),
    ];
    h.attach(snapshot(transcript, turn_one(), Vec::new()));
    h.open_work();
    let made = h.work_of(|h| h.present());
    assert!(
        made.total(Stage::RowsBuilt) > 0,
        "the premise: it was drawn"
    );
    assert_eq!(made.total(Stage::ProbesMade), 0);
    let rows = h.rows();
    let call = rows.iter().rposition(|row| row.drawer.is_some()).unwrap();
    let call = super::super::view::control_id(
        super::super::view::DRAWER_ID,
        rows[call].drawer.as_ref().unwrap(),
    );
    // The drag over prose is last, since what it selects would keep a click from opening the call.
    for gesture in ["call", "scrollbar", "arrow", "Copy table", "prose"] {
        let (from, to) = match gesture {
            "prose" => {
                let row = h.place("plain words");
                (
                    gpui::point(row.left() + px(2.), row.center().y),
                    gpui::point(row.left() + px(42.), row.center().y),
                )
            }
            "call" => {
                let nodes = test_support::frame(h.cx);
                let node = nodes
                    .iter()
                    .find(|node| node.element_id.as_ref() == Some(&call));
                let at = node.expect("the call's row").bounds.center();
                (at, at)
            }
            "scrollbar" => {
                let bar = h.place("Table columns");
                let from = gpui::point(bar.left() + px(20.), bar.center().y);
                (from, from + gpui::point(px(30.), px(0.)))
            }
            "arrow" => {
                let at = h.place("More columns to the right").center();
                (at, at)
            }
            _ => {
                let at = h.place("Copy table").center();
                (at, at)
            }
        };
        let before = state(&mut h);
        assert!(!before.1, "the premise: nothing is selected");
        for surface in ["hidden", "inert", "live"] {
            if surface == "inert" && !matches!(gesture, "arrow" | "Copy table") {
                continue;
            }
            let view = h.view.clone();
            h.cx.update(|window, cx| {
                if surface == "hidden" {
                    view.update(cx, |view, cx| view.tab_hidden(cx));
                } else if surface == "inert" {
                    view.update(cx, |view, cx| view.set_inert(true, cx));
                }
                let [down, _] = test_support::click_at(from);
                let [_, up] = test_support::click_at(to);
                let moved = gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                    position: to,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Modifiers::none(),
                });
                window.dispatch_event(down, cx);
                if from != to {
                    window.dispatch_event(moved, cx);
                }
                window.dispatch_event(up, cx);
                if surface == "inert" {
                    view.update(cx, |view, cx| view.set_inert(false, cx));
                }
            });
            // Drawing again is coming back to it.
            h.present();
            let after = state(&mut h);
            assert_eq!(
                after == before,
                surface != "live",
                "{gesture}, {surface}: {after:?}"
            );
            if gesture == "Copy table" {
                assert_eq!(h.named(COPIED).is_some(), surface == "live", "{surface}");
            }
        }
    }
}

/// The same table can change after the next reply has arrived. The empty replacement is
/// a withdrawal, so even the previously cached copy and accessible names must disappear.
fn replace_reply(text: &str) -> DirectAgentOutput {
    DirectAgentOutput::AssistantTextDelta {
        item_id: "table".into(),
        revision: next_revision(),
        replace: true,
        observed_at_ms: None,
        text: text.into(),
    }
}

/// A revised reply must give an attached reader the same column widths, wrapping, accessible
/// names and row positions as a new viewer gets. Put the revised table above the viewport
/// so a stale height would move the line being read, even before the reader scrolls back.
#[test]
fn a_rewritten_table_and_a_withdrawal_match_a_fresh_view() {
    use crate::launcher::view_tests::with_real_text_system;
    #[derive(Clone, Copy, Debug)]
    enum Delivery {
        Fresh,
        Live,
        Reattached,
    }
    let original = format!(
        "| Route | Detail |\n|---|---|\n| https://example.com/obsolete | {} |",
        "old information ".repeat(34)
    );
    let revised = format!(
        "| Route | Detail |\n|---|---|\n| {} | https://example.com/new |",
        "updated destination ".repeat(12)
    );
    let drawn = |width, delivery, text: &str| {
        let mut result = None;
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.pane_width(width);
            let current = || {
                let mut events = vec![long_reply(120)];
                if !text.is_empty() {
                    events.insert(0, reply(text));
                }
                snapshot(events, None, Vec::new())
            };
            match delivery {
                Delivery::Fresh => h.attach(current()),
                _ => h.attach(snapshot(
                    vec![reply(&original), long_reply(120)],
                    None,
                    Vec::new(),
                )),
            }
            h.choose();
            keys(h.cx, "shift-pageup");
            let (offset, max) = h.scroll();
            assert!(
                offset > -max && offset < px(0.),
                "the reader is between the ends"
            );
            let place = h.place("line 90").top();
            if !matches!(delivery, Delivery::Fresh) {
                assert!(
                    h.named("Route: https://example.com/obsolete").is_some(),
                    "the old cell has an accessible name"
                );
            }
            match delivery {
                Delivery::Fresh => (),
                Delivery::Live => h.send(replace_reply(text)),
                Delivery::Reattached => {
                    h.fake().drop_proven_link();
                    h.attach(current());
                }
            }
            let after = h.place("line 90").top();
            assert!(
                (after - place).abs() <= px(1.),
                "{delivery:?} at {width}: the surviving line moved from {place:?} to {after:?}"
            );
            let nodes = test_support::frame(h.cx);
            assert!(!nodes.iter().any(|node| {
                node.label
                    .as_deref()
                    .is_some_and(|s| s.contains("obsolete"))
            }));
            assert_eq!(h.named("Route").is_some(), !text.is_empty());
            let count = h.rows().len();
            let positions = h.read(|view, _| {
                (0..count)
                    .map(|i| {
                        (
                            view.geometry().top(i).unwrap(),
                            view.geometry().height(i).unwrap(),
                        )
                    })
                    .collect::<Vec<_>>()
            });
            let widths = if text.is_empty() {
                Vec::new()
            } else {
                h.columns(&["Route", "Detail"])
            };
            let labels = nodes
                .into_iter()
                .filter_map(|node| node.label)
                .filter(|label| {
                    label.contains("Route")
                        || label.contains("Detail")
                        || label.starts_with("line ")
                })
                .collect::<Vec<_>>();
            result = Some((positions, widths, labels, h.scroll().1));
        });
        result.unwrap()
    };
    for width in [420., 1000.] {
        for text in [revised.as_str(), ""] {
            let expected = drawn(width, Delivery::Fresh, text);
            for delivery in [Delivery::Live, Delivery::Reattached] {
                assert_eq!(
                    drawn(width, delivery, text),
                    expected,
                    "{delivery:?}, width {width}"
                );
            }
        }
    }
}

/// A press can span a rewrite, including a new table with a link in the very same cell.
/// Neither that link nor the previous one owns the release. A withdrawal must also retire
/// the selection before a copy can read it.
#[gpui::test]
fn a_replacement_retires_link_presses_and_copy_ranges(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let table = |name: &str| format!("| Destination |\n|---|\n| https://example.com/{name} |");
    h.attach(snapshot(vec![reply(&table("old"))], None, Vec::new()));
    h.choose();
    let on = h.visible_link().expect("the old link is visible");
    h.rest_on(on);
    h.cx.simulate_mouse_down(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(h.read(|view, _| view.pending_gestures().0));
    h.send(replace_reply(&table("new")));
    h.cx.simulate_mouse_up(on, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(h.cx.opened_url().is_none());
    h.send(replace_reply("first line\nsecond line"));
    h.drag_rows("first line", "second line");
    assert_eq!(h.clipboard().as_deref(), Some("first line\nsecond line"));
    h.cx.write_to_clipboard(ClipboardItem::new_string("untouched".into()));
    h.send(replace_reply(""));
    h.copy_key();
    assert_eq!(h.clipboard().as_deref(), Some("untouched"));
    assert!(h.rows().is_empty());
    assert!(h.named("first line").is_none());
}
