//! Tables in replies as the user meets them: drawn in the real view, scrolled, panned, copied and clicked.
//!
//! How a table is recognized, how wide its columns are and which wheel events pan it are tested where they are decided
//! ([`crate::direct_agent::table`], [`crate::direct_agent::columns`], [`crate::direct_agent::pan`]).

use super::*;

/// The lines of a table too wide for [`PANE`], with `rows` rows below its heading. Cell `c` of row `r` holds `r-c end`.
fn wide(rows: usize) -> String {
    let line = |cell: &dyn Fn(usize) -> String| {
        let cells: Vec<String> = (0..14).map(cell).collect();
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
    h.swipe(at, -40., 0.);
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
/// the table, and a row it hides can't be pressed through it.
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

/// Why this matters: the scrollbar at the bottom of the view takes the place of the row there. Paging on by the whole
/// view would then go past a row that was never seen.
///
/// Specified: Shift+PageDown from the editor, in the middle of a tall wide table, goes on by the view's height less the
/// scrollbar's. Above a table that isn't in view yet, it goes on by all of the view's height.
#[gpui::test]
fn paging_skips_no_row_behind_a_scrollbar(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![
            reply(&format!("{}\n\n{}", "line\n".repeat(120), wide(60))),
            notice("after"),
        ],
        None,
        Vec::new(),
    ));
    h.choose();
    keys(h.cx, "shift-tab home tab");
    let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
    let page = |h: &mut Harness<'_>| {
        let (before, _) = h.scroll();
        keys(h.cx, "shift-pagedown");
        before - h.scroll().0
    };
    assert!(
        h.place("Title 0").top() > view.bottom() + view.size.height,
        "the premise: the table is further down"
    );
    assert_eq!(page(&mut h), view.size.height);
    let to_table = h.place("Title 0").top() - view.top();
    h.wheel(-f32::from(to_table));
    settle(h.cx);
    let bar = h.place("Table columns");
    assert!(bar.bottom() <= view.bottom(), "the premise: it is in view");
    assert_eq!(
        page(&mut h),
        view.size.height - px(super::super::grid::RAIL)
    );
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
/// going inert and coming back, the row counts.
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
    for inert in [true, false] {
        h.cx.update(|_, cx| view.update(cx, |view, cx| view.set_inert(inert, cx)));
        settle(h.cx);
    }
    assert!(step(&mut h) > before);
}

/// Why this matters: replies stream in while the user reads further up. If any table forming somewhere below took the
/// link under the pointer away, clicks would do nothing now and then, with no reason on screen.
///
/// Specified: a click on a link in prose opens it after a table formed further down in the same reply, without the
/// pointer having moved.
#[gpui::test]
fn a_table_elsewhere_leaves_a_link_alone(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let text = "see https://example.com/up here\n\n| A | B |\n|--";
    h.attach(snapshot(vec![reply(text)], turn_one(), Vec::new()));
    let on = h.link_point(0, 0);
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
/// the table and when it is a row in the middle of it.
#[test]
fn a_table_that_rewraps_keeps_the_readers_place() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let prose = "several words of ordinary prose that wrap in a narrow column";
        let rows: String = (0..8)
            .map(|row| format!("| row{row} {prose} | {prose} | {prose} |\n"))
            .collect();
        let lines: String = (0..80).map(|line| format!("line {line}\n")).collect();
        h.attach(snapshot(
            vec![
                reply(&format!("| A | B | C |\n|---|---|---|\n{rows}\n{lines}")),
                notice("after"),
            ],
            None,
            Vec::new(),
        ));
        let resize = |h: &mut Harness<'_>, width| {
            let pane = h.pane.clone();
            h.cx.update(|_, cx| {
                pane.update(cx, |pane, cx| {
                    pane.width = px(width);
                    cx.notify();
                });
            });
            settle(h.cx);
        };
        resize(&mut h, 1200.);
        for reading in [format!("A: row4 {prose}"), "line 30".into()] {
            let view = h.place(super::super::view::TRANSCRIPT_STOP_LABEL);
            let away = view.top() - px(5.) - h.place(&reading).top();
            h.wheel(f32::from(away));
            settle(h.cx);
            let before = h.place(&reading).top();
            assert_eq!(before, view.top() - px(5.), "the premise: it is at the top");
            let (_, max) = h.scroll();
            resize(&mut h, 520.);
            assert!(h.scroll().1 > max, "the premise: the table grew");
            assert_eq!(h.place(&reading).top(), before, "{reading}");
            resize(&mut h, 1200.);
            assert_eq!(h.place(&reading).top(), before, "{reading}, and back");
        }
    });
}
