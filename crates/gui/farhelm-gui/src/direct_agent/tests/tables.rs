//! Tables in replies as the user meets them: drawn in the real view, scrolled, panned, copied and clicked.
//!
//! How a table is recognized, how wide its columns are and which wheel events pan it are tested where they are decided
//! ([`crate::direct_agent::table`], [`crate::direct_agent::columns`], [`crate::direct_agent::pan`]).

use super::*;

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
    DirectAgentOutput::AssistantTextDelta {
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

    fn place(&mut self, name: &str) -> gpui::Bounds<gpui::Pixels> {
        self.named(name)
            .unwrap_or_else(|| panic!("nothing is named {name:?}"))
            .bounds
    }

    /// A wheel or trackpad event at `at` that moves the content by `x` and `y`.
    fn swipe(&mut self, at: gpui::Point<gpui::Pixels>, x: f32, y: f32) {
        self.cx.simulate_event(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(x), px(y))),
            modifiers: Modifiers::none(),
            ..Default::default()
        });
        settle(self.cx);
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
/// Specified: a sideways swipe over one of two equal tables moves all of that table's rows together, leaves the other
/// table and the transcript where they are, and stops at both ends without scrolling anything.
#[gpui::test]
fn a_sideways_swipe_pans_one_table(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![
            reply(&wide(2)),
            notice("between"),
            reply(&wide(2)),
            notice("after"),
        ],
        None,
        Vec::new(),
    ));
    let lefts = |h: &mut Harness<'_>, name: &str| -> Vec<gpui::Pixels> {
        test_support::frame(h.cx)
            .iter()
            .filter(|node| node.label.as_deref() == Some(name))
            .map(|node| node.bounds.left())
            .collect()
    };
    let before = lefts(&mut h, "Title 0: cell0x0");
    assert_eq!(before.len(), 2, "the premise: two tables");
    let (offset, _) = h.scroll();
    let at = h.place("Title 1: cell1x1").center();
    h.swipe(at, -40., 6.);
    for name in ["Title 0", "Title 0: cell0x0", "Title 0: cell1x0"] {
        assert_eq!(
            lefts(&mut h, name),
            [before[0] - px(40.), before[1]],
            "{name}"
        );
    }
    h.swipe(at, -100_000., 0.);
    let last = h.place("Title 13").right();
    h.swipe(at, -50., 0.);
    assert_eq!(h.place("Title 13").right(), last, "stops at the right");
    assert!(last <= px(PANE.0), "the last column is in view: {last:?}");
    h.swipe(at, 100_000., 0.);
    assert_eq!(lefts(&mut h, "Title 0: cell0x0"), before);
    assert_eq!(h.scroll().0, offset);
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

/// Why this matters: a user without a pointer has to be able to reach the columns outside the pane, and must not get
/// stuck in a table on the way through the transcript.
///
/// Specified: going back from the editor reaches the transcript first, as without any table, then the wide table and then
/// its Copy table. On the table Left and Right pan it, and Down and End scroll the transcript instead.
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
    assert_eq!(test_support::focused_id(h.cx), Some(table));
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
    assert_eq!(h.place("Title 0").left(), back);
    keys(h.cx, "end");
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max);
    assert!(stop.size.height > px(0.));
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
/// out a link's hidden destination. It goes through the tracked write. A table that is still arriving can't be copied.
#[gpui::test]
fn copy_table_copies_what_every_cell_shows(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let table = "| A | B | C |\n|---|---|---|\n| 1 | | **x** |\n| 2\tb |\n| 3 | 4 | 5 | 6 |\n\
                 | [name](https://example.com/hidden) | `p \\| q` | |";
    h.attach(snapshot(vec![reply(table)], None, Vec::new()));
    assert!(h.named("Copy table").is_none(), "still arriving");
    h.send(notice("after"));
    let writes = h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
    let button = h.place("Copy table").center();
    h.click_at(button);
    assert_eq!(
        h.clipboard().as_deref(),
        Some("A\tB\tC\n1\t\tx\n2<U+0009>b\n| 3 | 4 | 5 | 6 |\nname\tp | q\t")
    );
    assert_ne!(
        h.cx.update(|_, cx| crate::components::clipboard_writes(cx)),
        writes
    );
}

/// Why this matters: selecting rows is how everything else in the transcript is copied, and a panned table shows only
/// some of what a row holds.
///
/// Specified: a drag from the heading to the last row of a panned table copies all of every row, the way Copy table
/// spells them.
#[gpui::test]
fn a_selection_copies_whole_table_rows(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![reply(&wide(2)), notice("after")],
        None,
        Vec::new(),
    ));
    let at = h.place("Title 1: cell1x1").center();
    h.swipe(at, -60., 0.);
    let from = h.place("Title 2").center();
    let to = h.place("Title 2: cell1x2").center();
    h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    let line = |cell: &dyn Fn(usize) -> String| (0..14).map(cell).collect::<Vec<_>>().join("\t");
    let expected = [
        line(&|column| format!("Title {column}")),
        line(&|column| format!("cell0x{column}")),
        line(&|column| format!("cell1x{column}")),
    ];
    assert_eq!(h.clipboard(), Some(expected.join("\n")));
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

/// Why this matters: a wheel or trackpad can move a table while the mouse button is down. The release then lands on
/// something the user never pressed.
///
/// Specified: pressing a link's label, panning the table so that another label is under the pointer, and releasing
/// opens no line, also when another button is pressed and released in between. An ordinary click there does.
#[gpui::test]
fn a_press_ends_when_its_table_is_panned(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let cells: Vec<String> = (0..14)
        .map(|column| format!("[pull request {column}](https://example.com/{column})"))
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
    keys(h.cx, "shift-tab home tab");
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
    for stop in ["shift-tab", "shift-tab"] {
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
/// Specified: an inert surface draws the table and none of its controls.
#[gpui::test]
fn an_inert_table_has_no_controls(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![reply(&wide(2)), notice("after")],
        None,
        Vec::new(),
    ));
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
    let view = h.view.clone();
    h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(true, cx)));
    settle(h.cx);
    assert!(h.named("Title 0: cell0x0").is_some());
    for gone in ["Copy table", "Table columns"] {
        assert!(h.named(gone).is_none(), "{gone}");
    }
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
/// much longer value in the fourth wraps instead. A snapshot of the same text has the same columns.
#[test]
fn the_first_rows_settle_the_columns() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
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
        let line = format!("| {long} | b |\n");
        h.send(reply(&line));
        assert_eq!(h.place("B").left(), last);
        assert!(h.place(&format!("A: {long}")).size.height > short);
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(snapshot(
            vec![reply(&(text + &line)), notice("after")],
            None,
            Vec::new(),
        ));
        assert_eq!(h.place("B").left(), last, "after a reattach");
    });
}

/// Why this matters: columns that change their widths under a hand dragging the scrollbar make the table jump. But a drag
/// can end without a release, when the surface goes inert, and a table that still believed in it would keep widths that
/// were only meant for its first row.
///
/// Specified: while the scrollbar is dragged, a new row doesn't move the columns. Once the drag ended with the surface
/// going inert and coming back, the row counts, also if the pointer moved once more over the frame drawn before that.
#[gpui::test]
fn a_drag_holds_the_columns_until_it_ends(cx: &mut TestAppContext) {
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
    let step = |h: &mut Harness<'_>| h.place("Title 1").left() - h.place("Title 0").left();
    let before = step(&mut h);
    let cells = ["a_longer_value"; 14].join(" | ");
    h.send(reply(&format!("| {cells} |\n")));
    assert_eq!(step(&mut h), before);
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
    settle(h.cx);
    assert!(step(&mut h) > before);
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
    keys(h.cx, "shift-tab shift-tab");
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
/// Specified: a drag that ends on a pinned heading selects up to the first row below it. One that stays on the heading
/// copies the titles, and one from the heading down copies the table from its top.
#[gpui::test]
fn a_drag_onto_a_pinned_heading_ends_below_it(cx: &mut TestAppContext) {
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
    h.swipe(view.center(), 0., -500.);
    let heading = h.place("Title 0");
    assert_eq!(heading.top(), view.top(), "the premise: pinned");
    let nodes = test_support::frame(h.cx);
    let row_at = |y: gpui::Pixels| -> usize {
        let inside = |node: &&gpui::DriverNode| {
            let Some(label) = node.label.as_deref() else {
                return false;
            };
            label.starts_with("Title 0: ") && node.bounds.top() <= y && y < node.bounds.bottom()
        };
        let node = nodes.iter().find(inside).expect("a row");
        let label = node.label.as_deref().unwrap_or_default();
        let row = label.trim_start_matches("Title 0: cell");
        row.trim_end_matches("x0").parse().expect("a row's number")
    };
    let on_heading = heading.center();
    let first = row_at(heading.bottom() + px(4.));
    assert!(first > 8, "the premise: rows are above the view");
    let low = gpui::point(on_heading.x, heading.bottom() + px(100.));
    let last = row_at(low.y);
    let line = |row: usize| format!("cell{row}x0\tcell{row}x1");
    let titles = "Title 0\tTitle 1".to_owned();
    let up: Vec<String> = (first..=last).map(line).collect();
    let down: Vec<String> = std::iter::once(titles.clone())
        .chain((0..=last).map(line))
        .collect();
    let along = on_heading + gpui::point(px(30.), px(0.));
    for (from, to, copied) in [
        (low, on_heading, up),
        (on_heading, along, vec![titles]),
        (on_heading, low, down),
    ] {
        h.cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        h.cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.clipboard(), Some(copied.join("\n")));
    }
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
        keys(h.cx, "shift-tab home tab");
        let lefts = |h: &mut Harness<'_>| -> Vec<gpui::Pixels> {
            test_support::frame(h.cx)
                .iter()
                .filter(|node| node.label.as_deref() == Some("Title 1"))
                .map(|node| node.bounds.left())
                .collect()
        };
        let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
        if pan != 0. {
            h.swipe(view.center(), pan, 0.);
        }
        let at = gpui::point(view.center().x, view.top() + view.size.height * down);
        let before = lefts(&mut h);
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
        let after = lefts(&mut h);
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
