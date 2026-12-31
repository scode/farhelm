//! A conversation shorter than the pane stands right above the prompt, with the spare space above it (R-P2FZ3, R-Q76YA).
//!
//! How much space is left depends on how the lines wrap, so these tests use the real text system and compare what a
//! frame draws. The transcript's own padding is measured on a conversation that fills the pane ([`Edges::measure`]):
//! a short one has to keep the same room below its last row, and one that just overflows the same room above its first.
//!
//! Opening work at the bottom suspends following even if a fold puts the reader right back at the bottom. Check both
//! sides of the point where the pane fills, including which line stays in place when a command's preview changes.
//! On overflow the reader can get back to the end with the scrollbar or Latest. A press that moves nothing has to
//! leave the reading position alone.

use super::super::transcript::RowText;
use super::super::view::{NEW_LINES_ID, TRANSCRIPT_ID};
use super::*;
use crate::launcher::view_tests::with_real_text_system;

const SCROLLBAR: &str = "direct-agent-scrollbar";

/// What the transcript keeps around its rows, and how tall one unwrapped line is. Lines have a fractional height and
/// GPUI puts each on a whole device pixel, so one line's own bounds don't give it.
struct Edges {
    above: gpui::Pixels,
    below: gpui::Pixels,
    line: gpui::Pixels,
}

impl Edges {
    /// Measure a conversation of 100 lines, scrolled to its end and to its beginning. It is in an app of its own, so
    /// call this before the test's own [`with_real_text_system`]. [`TestAppContext::new_app`] would not do: the app it
    /// makes has GPUI's stub text system, whose lines have another height.
    fn measure() -> Self {
        let mut measured = None;
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
            let (offset, max) = h.scroll();
            assert!(max > px(0.), "the premise: it fills the pane");
            assert_eq!(offset, -max, "the premise: it follows its end");
            let view = h.seen();
            let last = h.row_bounds("line 100");
            let line = (last.top() - h.row_bounds("line 1").top()) / 99.;
            h.wheel(100_000.);
            settle(h.cx);
            measured = Some(Self {
                above: h.row_bounds("line 1").top() - view.top(),
                below: view.bottom() - last.bottom(),
                line,
            });
        });
        measured.expect("the measuring app ran")
    }
}

/// Whether two places are the same, to within a pixel: each is on a whole device pixel, and `expected` is a sum of
/// fractional line heights. A line is many times as tall, so this can't pass for a row that is one off.
#[track_caller]
fn assert_place(actual: gpui::Pixels, expected: gpui::Pixels, what: &str) {
    assert!(
        (actual - expected).abs() <= px(1.),
        "{what}: {actual:?} is not at {expected:?}"
    );
}

/// `text` as the next part of the agent's reply.
fn more(text: &str) -> DirectAgentOutput {
    DirectAgentOutput::AssistantTextDelta {
        item_id: "reply".into(),
        revision: crate::direct_agent::tests::next_revision(),
        replace: false,
        observed_at_ms: None,
        text: text.into(),
    }
}

impl Harness<'_> {
    /// The part of the window the transcript is seen through.
    fn seen(&mut self) -> gpui::Bounds<gpui::Pixels> {
        test_support::bounds(self.cx, TRANSCRIPT_ID)
    }

    /// Make the pane as tall as it has to be for `lines` lines to fill the transcript, to the next whole pixel.
    fn room_for(&mut self, lines: u8, edges: &Edges) {
        let room = (edges.above + edges.below + edges.line * f32::from(lines)).ceil();
        let pane = self.pane.read_with(self.cx, |pane, _| pane.height);
        let height = pane + room - self.seen().size.height;
        self.resize(f32::from(height));
        assert_place(self.seen().size.height, room, "the premise: the room");
    }

    /// Check that the row named `last` ends right above the prompt.
    #[track_caller]
    fn assert_last(&mut self, last: &str, edges: &Edges) {
        let bottom = self.seen().bottom() - edges.below;
        assert_place(self.row_bounds(last).bottom(), bottom, last);
    }
}

/// A keyboard tab switch need not move the pointer. The transcript must forget both
/// an existing hover and one delivered to its last frame after the switch.
#[gpui::test]
fn returning_to_chat_does_not_restore_a_stale_scrollbar_hover(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, vec![]));
    let inside = h.seen().center();
    let away = gpui::point(px(-10.), px(-10.));
    for late in [false, true] {
        h.rest_on(if late { away } else { inside });
        assert_eq!(h.read(|view, _| view.scrollbar_shown()), !late);
        let view = h.view.clone();
        h.cx.update(|window, cx| {
            view.update(cx, |view, cx| view.tab_hidden(cx));
            if late {
                window.dispatch_event(
                    gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                        position: inside,
                        pressed_button: None,
                        modifiers: Modifiers::none(),
                    }),
                    cx,
                );
            }
            assert!(!view.read(cx).scrollbar_shown());
        });
        h.show(false);
        h.rest_on(away);
        h.show(true);
        assert!(!h.read(|view, _| view.scrollbar_shown()));
    }
}

/// The track must appear on the first overflow, even if the agent goes quiet then.
/// Following output alone leaves the thumb hidden. A scroll shows it briefly and
/// a drag back to the end resumes following without taking focus from the draft.
#[gpui::test]
fn transcript_scrollbar_tracks_user_scrolling_without_taking_focus(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(1)], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    let away = gpui::point(px(-10.), px(-10.));
    h.rest_on(away);
    advance(h.cx, Duration::from_secs(1));
    assert_eq!(h.scroll().1, px(0.));
    assert!(!test_support::drawn(h.cx, SCROLLBAR));

    h.send(more(&"\nnext".repeat(100)));
    // Check the frame the append caused before asking for any more frames.
    let bar = test_support::bounds(h.cx, SCROLLBAR);
    let pane = h.seen();
    assert_eq!(bar.top_right(), pane.top_right());
    assert_eq!(bar.bottom_right(), pane.bottom_right());
    assert_eq!(bar.size.width, px(8.));
    let shown = |h: &mut Harness<'_>| h.read(|view, _| view.scrollbar_shown());
    let (offset, max) = h.scroll();
    assert!(max > pane.size.height);
    assert_eq!(offset, -max);
    assert!(!shown(&mut h), "following output is not a user scroll");

    keys(h.cx, "shift-pageup");
    assert!(h.scroll().0 > offset);
    advance(h.cx, Duration::from_millis(799));
    assert!(shown(&mut h));
    advance(h.cx, Duration::from_millis(1));
    assert!(!shown(&mut h));
    h.rest_on(pane.center());
    assert!(shown(&mut h));

    let top = gpui::point(bar.center().x, bar.top() + px(2.));
    let bottom = gpui::point(bar.center().x, bar.bottom() + px(20.));
    h.rest_on(top);
    h.cx.simulate_mouse_down(top, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.scroll().0, px(0.));
    assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
    assert!(test_support::bounds(h.cx, NEW_LINES_ID).right() <= bar.left());
    assert!(h.editor_focused());
    h.cx.simulate_mouse_move(bottom, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.scroll().0, -max);
    assert!(h.read(|view, _| view.following()));
    assert_eq!(h.pill(), None);
    // Let the last move's hold expire with the pointer outside the transcript.
    // Only the release can start the next one.
    advance(h.cx, Duration::from_secs(1));
    h.cx.simulate_mouse_up(bottom, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(shown(&mut h));
    advance(h.cx, Duration::from_millis(800));
    assert!(!shown(&mut h));
    assert!(h.editor_focused());
}

/// An open form can leave just 17 px for the transcript. Even there the thumb
/// must have enough travel to drag up and back down in the same gesture.
#[gpui::test]
fn a_one_line_transcript_can_drag_back_to_the_end(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, vec![]));
    let height = h.seen().size.height;
    h.resize(PANE.1 - f32::from(height) + 17.);
    let bar = test_support::bounds(h.cx, SCROLLBAR);
    assert_place(bar.size.height, px(17.), "the compact track");
    let (offset, max) = h.scroll();
    assert!(max > bar.size.height && offset == -max);
    let grab = gpui::point(bar.center().x, bar.bottom() - px(3.));
    h.rest_on(grab);
    h.cx.simulate_mouse_down(grab, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert_eq!(h.scroll().0, -max);
    let drag = |h: &mut Harness<'_>, y| {
        h.cx.simulate_mouse_move(gpui::point(grab.x, y), MouseButton::Left, Modifiers::none());
        settle(h.cx);
        h.scroll().0
    };
    let middle = drag(&mut h, grab.y - px(4.));
    assert!(middle > -max && middle < px(0.), "{middle:?} of {max:?}");
    assert_eq!(drag(&mut h, bar.top()), px(0.));
    assert_eq!(drag(&mut h, grab.y), -max);
    h.cx.simulate_mouse_up(grab, MouseButton::Left, Modifiers::none());
    settle(h.cx);
    assert!(h.read(|view, _| view.following()));
}

/// A large append shrinks the thumb even when the reader stays at the top.
/// Pressing the newly exposed track must jump there. The agent can go quiet
/// at this point, so there may be no later frame to correct a stale thumb.
#[gpui::test]
fn the_scrollbar_uses_the_new_extent_on_the_frame_that_grew(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(50)], None, vec![]));
    h.wheel(100_000.);
    settle(h.cx);
    let (offset, old_max) = h.scroll();
    assert!(old_max > px(0.) && offset == px(0.));
    let bar = test_support::bounds(h.cx, SCROLLBAR);
    let height = f32::from(bar.size.height);
    let thumb = |max| height * height / (height + f32::from(max));
    let y = thumb(old_max) / 2.;
    assert!(y > 20., "the press clears even a minimum-sized thumb");
    let at = gpui::point(bar.center().x, bar.top() + px(y));
    h.rest_on(at);
    assert!(h.read(|view, _| view.scrollbar_shown()));

    h.cx.update(|_, cx| crate::render_count::reset(cx));
    h.send(more(&"\nnext".repeat(300)));
    assert_eq!(
        h.cx.update(|_, cx| crate::render_count::count("direct-agent", cx)),
        1,
        "an append to an overflowing transcript needs only one frame"
    );
    // h.scroll() would redraw and give the bar a second chance to catch up.
    let (offset, max) = h.read(|view, _| (view.scroll_offset(), view.scroll_max()));
    assert_eq!(offset, px(0.));
    assert!(thumb(max) < y - 1., "the press is now on the track");
    h.click_at(at);
    assert!(h.scroll().0 < px(0.), "a thumb press would stay at the top");
}

/// The scrollbar is tall and sits at the right edge. Its help belongs to
/// the left, at the pointer's height, even after the pointer moves down it.
#[gpui::test]
fn transcript_scrollbar_help_appears_to_its_left(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, vec![]));
    let node = test_support::frame(h.cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(SCROLLBAR))
        .expect("the transcript overflows");
    assert_eq!(node.label.as_deref(), Some("Transcript history"));
    assert_eq!(node.role, Some(gpui::Role::ScrollBar));
    let bar = node.bounds;
    for y in [bar.top() + px(90.), bar.bottom() - px(90.)] {
        h.rest_on(gpui::point(bar.center().x, y));
        advance(h.cx, crate::layers::HOVER_DELAY);
        let help =
            h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                .unwrap();
        assert_eq!(
            help.text.as_ref(),
            "Drag to scroll back through the conversation"
        );
        let card = test_support::bounds(h.cx, "tooltip-card");
        assert!(card.right() < bar.left());
        assert_place(card.center().y, y, "the scrollbar's help");
    }
}

/// A full-width address ends right beside the track. A wider hit area than
/// the pane's padding would make the last characters scroll the transcript.
#[test]
fn the_scrollbar_leaves_the_right_edge_of_a_row_clickable() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let url = "https://example.com/this-link-fills-the-line";
        h.attach(snapshot(
            vec![more(&format!("{}{url}\nafter", "above\n".repeat(80)))],
            None,
            vec![],
        ));
        // Fit the pane to the address the text system actually drew. Leave one
        // pixel for rounding before the eight pixels of right padding.
        let pane = h.seen();
        let y = h.link_point(80, 0).y;
        let width = (0..f32::from(pane.size.width) as usize)
            .rev()
            .find(|x| {
                let at = gpui::point(pane.left() + px(*x as f32), y);
                h.read(|view, _| view.links.on_link(80, at))
            })
            .expect("the address is clickable");
        h.pane_width(width as f32 + 10.);
        let bar = test_support::bounds(h.cx, SCROLLBAR);
        let at = gpui::point(bar.left() - px(3.), h.link_point(80, 0).y);
        assert!(
            h.read(|view, _| view.links.on_link(80, at)),
            "the last character is here"
        );
        h.rest_on(at);
        h.click_at(at);
        assert_eq!(h.cx.opened_url().as_deref(), Some(url));
    });
}

/// A fold can leave the inspected work exactly at the bottom. Grabbing
/// and releasing the thumb there must not count as asking to follow again.
#[gpui::test]
fn grabbing_the_slider_at_the_bottom_keeps_work_under_inspection(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(
        vec![long_reply(100), running_read("a"), read_finished("a")],
        None,
        vec![],
    ));
    h.open_work();
    let call = h.rows().len() - 1;
    h.click_drawer(call);
    assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
    h.click_drawer(call);
    let (offset, max) = h.scroll();
    assert!(max > px(0.) && offset == -max);
    assert!(h.read(|view, _| view.transcript().inspecting() && !view.following()));
    assert_eq!(h.pill(), None);
    let bar = test_support::bounds(h.cx, SCROLLBAR);
    let thumb = gpui::point(bar.center().x, bar.bottom() - px(5.));
    h.rest_on(thumb);
    h.click_at(thumb);
    assert_eq!(h.scroll().0, offset);
    assert!(h.read(|view, _| view.transcript().inspecting() && !view.following()));
    h.send(three_line_notice());
    assert_eq!(h.scroll().0, offset);
    assert_eq!(h.pill().as_deref(), Some("↓ 3 new lines"));
}

/// Latest disappears on activation. A keyboard reader must land back in
/// the draft, with the transcript following, even if no new lines arrived.
#[gpui::test]
fn activating_latest_returns_focus_to_the_editor(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(vec![long_reply(100)], None, vec![]));
    h.choose();
    assert!(h.editor_focused());
    keys(h.cx, "shift-pageup");
    assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(NEW_LINES_ID)
    );
    keys(h.cx, "enter");
    settle(h.cx);
    assert_eq!(h.pill(), None);
    assert!(h.editor_focused());
    let (offset, max) = h.scroll();
    assert_eq!(offset, -max);
    assert!(h.read(|view, _| view.following()));
}

/// Why: the answer, the current work and the draft are read together, so a conversation that has only begun belongs next
/// to the prompt and not at the far end of a tall pane (R-P2FZ3). The spare space must be gone the moment the
/// conversation fills the pane, or its first rows couldn't be reached by scrolling any more (R-Q76YA).
///
/// Spec: an empty transcript has no rows and nothing to scroll. In a pane with room for exactly ten lines, a reply
/// grows line by line: each time its newest line ends right above the prompt, and the lines before it stand on it.
/// Nothing scrolls up to and including the tenth. The tenth then grows by wrapping: its end stays above the prompt, the
/// transcript scrolls by the lines that no longer fit, and at the top the first line is where a full pane has it.
#[test]
fn a_short_conversation_stands_on_the_prompt_until_it_fills_the_pane() {
    let edges = Edges::measure();
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
        assert!(h.rows().is_empty(), "the premise: nothing was said");
        assert_eq!(h.scroll(), (px(0.), px(0.)));
        h.room_for(10, &edges);
        for line in 1..=10_u8 {
            let before = if line == 1 { "" } else { "\n" };
            h.send(more(&format!("{before}line {line}")));
            h.assert_last(&format!("line {line}"), &edges);
            let (view, first) = (h.seen(), h.row_bounds("line 1"));
            let expected = view.bottom() - edges.below - edges.line * f32::from(line);
            assert_place(first.top(), expected, &format!("line 1 of {line}"));
            assert_eq!(h.scroll(), (px(0.), px(0.)), "{line} lines fit");
        }
        let view = h.seen();
        assert_place(
            h.row_bounds("line 1").top(),
            view.top() + edges.above,
            "the exact fit",
        );

        let rows = h.rows().len();
        let words = " word".repeat(100);
        h.send(more(&words));
        let last = format!("line 10{words}");
        assert_eq!(h.rows().len(), rows, "the premise: no row was added");
        let over = h.row_bounds(&last).size.height - edges.line;
        assert!(over >= edges.line, "the premise: the last line wrapped");
        h.assert_last(&last, &edges);
        let (offset, max) = h.scroll();
        assert_place(max, over, "what no longer fits");
        assert_eq!(offset, -max, "the newest line is followed");
        assert_eq!(h.pill(), None);
        h.wheel(100_000.);
        settle(h.cx);
        assert_eq!(h.scroll().0, px(0.));
        let first = h.row_bounds("line 1").top();
        assert_place(first, view.top() + edges.above, "scrolled to the top");
    });
}

/// Why: the space is whatever the pane has left, and the pane changes as often as the conversation does: the window is
/// resized, the draft grows, an approval comes up (R-Q76YA).
///
/// Spec: five lines end right above the prompt in a taller pane, in one with room for three, where the first two are
/// scrolled out of view, and in the first pane again, where nothing scrolls any more.
#[test]
fn a_short_conversation_stays_on_the_prompt_through_resizes() {
    let edges = Edges::measure();
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(vec![long_reply(5)], None, Vec::new()));
        let resting = h.row_bounds("line 1").top();
        h.assert_last("line 5", &edges);
        h.resize(PANE.1 + 90.);
        h.assert_last("line 5", &edges);
        assert_place(h.row_bounds("line 1").top(), resting + px(90.), "taller");
        h.room_for(3, &edges);
        h.assert_last("line 5", &edges);
        let (offset, max) = h.scroll();
        assert_place(max, edges.line * 2., "two lines don't fit");
        assert_eq!(offset, -max);
        h.resize(PANE.1);
        h.assert_last("line 5", &edges);
        assert_eq!(h.scroll(), (px(0.), px(0.)));
        assert_place(h.row_bounds("line 1").top(), resting, "back");
    });
}

/// Why: a long tool output that is folded away again leaves a short conversation, which must not hang at the top of the
/// pane where its rows happened to be (R-Q76YA).
///
/// Spec: forty reads above a short reply are unfolded, which fills the pane and holds the reader at its top, and folded
/// again. The scrollbar and Latest disappear. The reply is right above the prompt as before, nothing scrolls, and the
/// next line of the reply is followed.
#[test]
fn folding_a_long_output_brings_the_conversation_back_to_the_prompt() {
    let edges = Edges::measure();
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut events: Vec<_> = (0..40)
            .flat_map(|n| {
                let id = format!("r{n}");
                [running_read(&id), read_finished(&id)]
            })
            .collect();
        events.push(long_reply(3));
        h.attach(snapshot(events, None, Vec::new()));
        h.assert_last("line 3", &edges);
        let resting = h.row_bounds("line 1").top();
        h.click_work("40 reads");
        let (work, _) = h.work_row("40 reads");
        h.click_drawer(work + 1);
        let (offset, max) = h.scroll();
        assert!(max > px(0.), "the premise: the reads fill the pane");
        assert_eq!(offset, px(0.), "the reader stays with what they opened");
        assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
        h.click_work("40 reads");
        assert!(!test_support::drawn(h.cx, SCROLLBAR));
        assert!(!test_support::drawn(h.cx, NEW_LINES_ID));
        assert_eq!(h.scroll(), (px(0.), px(0.)));
        assert_place(h.row_bounds("line 1").top(), resting, "folded again");
        h.send(more("\nline 4"));
        h.assert_last("line 4", &edges);
        assert_eq!(h.pill(), None);
    });
}

/// Why: someone who opened the work to read it is held there while output arrives, and a conversation that still fits
/// has nothing to hold it by: its rows stand on the prompt and move up for every new one. The two have to meet where the
/// pane fills up, without a jump and without losing the reader (R-Q76YA).
///
/// Spec: with the work open and all of it in view, lines arrive one by one. While they fit, each lifts the rows by its
/// own height, ends right above the prompt and draws no pill. The first that doesn't fit leaves the transcript at its
/// very top. The heading stays exactly there for the lines after it, which are counted, that first one included.
#[test]
fn open_work_is_held_from_the_moment_the_pane_is_full() {
    let edges = Edges::measure();
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(work::Trace::answer(work::ORIGIN, false).snapshot(23_000));
        h.click_work(work::RETRY);
        let heading = format!("{}, expanded", work::RETRY);
        assert_eq!(h.scroll().1, px(0.), "the premise: all of it fits");
        h.send(more("line 1"));
        let mut line = 1;
        let first = h.row_bounds(&heading).top();
        let mut top = first;
        loop {
            assert!(line < 60, "the premise: the lines fill the pane");
            line += 1;
            h.send(more(&format!("\nline {line}")));
            if h.scroll().1 > px(0.) {
                break;
            }
            h.assert_last(&format!("line {line}"), &edges);
            let lifted = h.row_bounds(&heading).top();
            let expected = first - edges.line * (line - 1) as f32;
            assert_place(lifted, expected, "the heading, lifted by each line");
            assert_eq!(h.pill(), None, "{line} lines are all in view");
            top = lifted;
        }
        assert!(line > 3, "the premise: some lines fitted");
        assert_eq!(h.scroll().0, px(0.));
        assert_eq!(h.pill().as_deref(), Some("↓ 1 new line"));
        let held = h.row_bounds(&heading).top();
        assert!(held <= top, "the pane's last spare space went");
        for count in 2..=6 {
            line += 1;
            h.send(more(&format!("\nline {line}")));
            assert_eq!(h.row_bounds(&heading).top(), held, "line {line}");
            assert_eq!(h.scroll().0, px(0.));
            assert_eq!(h.pill(), Some(format!("↓ {count} new lines")));
        }
    });
}

/// A user can open a drawer while following, or while already reading its work group. In either case closing just
/// that drawer puts the reader exactly at the bottom without asking to follow again. The next notice must wait
/// below the same rows until the reader scrolls there (R-Q76YA).
#[test]
fn opening_and_closing_an_inner_drawer_keeps_the_work_under_inspection() {
    let reply = long_reply(100);
    let thought = DirectAgentOutput::ThoughtDelta {
        item_id: "thinking".into(),
        revision: next_revision(),
        replace: false,
        text: "which\nway".into(),
    };
    for work in [
        vec![running_read("a"), read_finished("a")],
        vec![thought],
        vec![
            running_read("a"),
            read_finished("a"),
            running_read("b"),
            read_finished("b"),
        ],
    ] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            let mut events = vec![reply.clone()];
            events.extend(work.clone());
            h.attach(snapshot(events, None, vec![]));
            h.open_work();
            let inner = h.rows().len() - 1;
            assert!(!h.rows()[inner].drawer.as_ref().unwrap().open);
            assert!(h.read(|view, _| view.following()));
            let before = h.row_bounds("line 100");
            assert!(h.seen().contains(&before.center()));
            h.click_drawer(inner);
            assert!(h.rows().len() > inner + 1);
            assert_place(h.row_bounds("line 100").top(), before.top(), "opened");
            assert!(h.read(|view, _| view.transcript().inspecting()));
            h.click_drawer(inner);
            assert_eq!(h.rows().len(), inner + 1);
            let (offset, max) = h.scroll();
            assert!(max > px(0.));
            assert_eq!(offset, -max);
            assert!(h.read(|view, _| view.transcript().inspecting()));
            h.send(three_line_notice());
            assert_place(
                h.row_bounds("line 100").top(),
                before.top(),
                "still reading",
            );
            assert_eq!(h.pill().as_deref(), Some("↓ 3 new lines"));
            h.wheel(-100_000.);
            settle(h.cx);
            assert!(h.read(|view, _| view.following()));
            assert_eq!(h.pill(), None);
        });

        // In a short conversation both levels fit without scrolling. An inner click must
        // keep the hold the outer click already established, even across a reconnect.
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.attach(snapshot(work.clone(), None, vec![]));
            assert_eq!(h.rows().len(), 1);
            h.click_drawer(0);
            assert_eq!(h.rows().len(), 2);
            assert!(h.read(|view, _| view.transcript().inspecting()));
            h.click_drawer(1);
            assert!(h.rows().len() > 2);
            h.click_drawer(1);
            assert_eq!(h.rows().len(), 2);
            assert_eq!(h.scroll(), (px(0.), px(0.)));
            h.fake().drop_proven_link();
            settle(h.cx);
            assert!(!h.read(|view, _| view.is_live()));
            h.attach(snapshot(work, None, vec![]));
            assert!(h.read(|view, _| view.is_live()));
            assert!(h.read(|view, _| view.transcript().inspecting()));
            h.send(long_reply(100));
            assert!(h.scroll().1 > px(0.));
            assert_eq!(h.scroll().0, px(0.));
            assert!(h.pill().is_some());
        });
    }
}

/// Leave a command's preview at the bottom with room for both the title and the toggle.
/// Scrolling there after opening the call clears the reading hold from that click. The
/// expansion control now has to establish a hold of its own.
fn command_preview(h: &mut Harness<'_>, completed: bool, edges: &Edges) {
    let mut events = vec![long_reply(100), running_command("build", "make", 80)];
    if completed {
        events.push(read_finished("build"));
    }
    h.attach(snapshot(events, None, vec![]));
    h.room_for(20, edges);
    h.open_work();
    let call = h.rows().len() - 1;
    assert!(matches!(
        h.rows()[call].drawer.as_ref().unwrap().key,
        FoldKey::Tool(_)
    ));
    h.click_drawer(call);
    assert!(h.rows()[call].drawer.as_ref().unwrap().open);
    h.wheel(-100_000.);
    settle(h.cx);
    let (offset, max) = h.scroll();
    assert!(max > px(0.));
    assert_eq!(offset, -max);
    assert!(h.read(|view, _| view.following()));
}

/// A click to see hidden output should leave the first newly disclosed line in reach. Following to the end
/// would skip dozens of lines. For a completed call line 13 takes the toggle's place. For a running one the
/// toggle stays above the output and the reader can collapse it again without losing the hold (R-Q76YA).
#[test]
fn expanding_command_output_at_the_bottom_keeps_the_start_in_sight() {
    let edges = Edges::measure();
    for completed in [true, false] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            command_preview(&mut h, completed, &edges);
            let toggle = h.row_bounds(if completed {
                "… 68 more lines"
            } else {
                "… 68 earlier lines"
            });
            assert!(h.seen().contains(&toggle.center()));
            let before = h.row_bounds("line 100");
            assert!(h.seen().contains(&before.center()));
            h.click_at(toggle.center());
            assert_place(
                h.row_bounds("line 100").top(),
                before.top(),
                "above the command",
            );
            assert!(!h.read(|view, _| view.following()));
            assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
            if completed {
                assert_place(h.row_bounds("out 13").top(), toggle.top(), "line 13");
            } else {
                let collapse = h.row_bounds("Show last 12 lines");
                assert_place(collapse.top(), toggle.top(), "the collapse control");
                assert!(h.seen().contains(&h.row_bounds("out 1").center()));
                h.click_at(collapse.center());
                assert_place(
                    h.row_bounds("… 68 earlier lines").top(),
                    toggle.top(),
                    "collapsed",
                );
                let (offset, max) = h.scroll();
                assert_eq!(offset, -max);
                assert!(h.read(|view, _| view.transcript().inspecting()));
            }
            h.send(three_line_notice());
            assert_place(h.row_bounds("line 100").top(), before.top(), "after output");
            assert_eq!(h.pill().as_deref(), Some("↓ 3 new lines"));
        });
    }
}

/// Success moves the collapse control from above the output to below it. Keep the same line at the same pixel
/// inset, even when the first visible row is the control itself. Following that row to its new location would
/// take the reader all the way to the end of the output (R-Q76YA).
#[test]
fn finishing_an_expanded_command_preserves_the_visible_output() {
    let edges = Edges::measure();
    for (first, held) in [("Show last 12 lines", "out 1"), ("out 30", "out 30")] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            command_preview(&mut h, false, &edges);
            let toggle = h.row_bounds("… 68 earlier lines");
            assert!(h.seen().contains(&toggle.center()));
            h.click_at(toggle.center());
            let view = h.seen();
            // Clip a few pixels of the intended anchor so rounding can't leave the previous row visible.
            let dy = view.top() - px(4.) - h.row_bounds(first).top();
            h.wheel(f32::from(dy));
            settle(h.cx);
            let row = h.row_bounds(first);
            assert!(
                row.top() < view.top() && row.bottom() > view.top(),
                "{first} straddles the top"
            );
            let before = h.row_bounds(held);
            assert!(view.contains(&before.center()));
            h.send(read_finished("build"));
            assert_eq!(
                h.rows().last().unwrap().text,
                RowText::App("Show first 12 lines".into())
            );
            assert_place(h.row_bounds(held).top(), before.top(), held);
            assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
        });
    }
}

/// Why: an agent can report a command as finished and then correct that to failed, which moves the collapse control
/// from below the output to above it. Following the control would throw a reader who had it on top back to the start of
/// the output (R-Q76YA).
///
/// Spec: with all 80 output lines shown, the control straddling the top of the view and a reply below it, the correction
/// leaves the reply where it is. The output's last line ends right above it, even if it wraps and is taller than the
/// control was. A later update that shortens the output to 15 lines, so that the line on top is gone, leaves the reply
/// where it is too, with the new last line right above it.
#[test]
fn correcting_an_expanded_command_to_failed_keeps_what_follows_in_place() {
    let edges = Edges::measure();
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        command_preview(&mut h, true, &edges);
        let toggle = h.row_bounds("… 68 more lines");
        h.click_at(toggle.center());
        h.send(DirectAgentOutput::AssistantTextDelta {
            item_id: "after".into(),
            revision: crate::direct_agent::tests::next_revision(),
            replace: false,
            observed_at_ms: None,
            text: (1..=60).map(|n| format!("after {n}\n")).collect(),
        });
        let view = h.seen();
        // Clip a few pixels of the control so rounding can't leave the line above it visible.
        let dy = view.top() - px(4.) - h.row_bounds("Show first 12 lines").top();
        h.wheel(f32::from(dy));
        settle(h.cx);
        let control = h.row_bounds("Show first 12 lines");
        assert!(
            control.top() < view.top() && control.bottom() > view.top(),
            "the premise: the control straddles the top"
        );
        let before = h.row_bounds("after 1");
        assert!(view.contains(&before.center()));
        let last = format!("out 80{}", " wraps".repeat(60));
        let mut failed = call_failed("build");
        let DirectAgentOutput::ToolCallFinished { body, .. } = &mut failed else {
            unreachable!()
        };
        *body = Some(vec![ToolBody::Text {
            text: (1..80).map(|n| format!("out {n}\n")).collect::<String>() + &last,
        }]);
        h.send(failed);
        assert_place(h.row_bounds("after 1").top(), before.top(), "after 1");
        let last = h.row_bounds(&last);
        assert!(
            last.size.height > control.size.height + px(4.),
            "the premise: the last line wraps"
        );
        assert_place(last.bottom(), control.bottom(), "the last line's end");

        let mut shorter = call_failed("build");
        let DirectAgentOutput::ToolCallFinished { body, .. } = &mut shorter else {
            unreachable!()
        };
        *body = Some(vec![ToolBody::Text {
            text: (1..=15).map(|n| format!("new {n}\n")).collect(),
        }]);
        h.send(shorter);
        assert_place(h.row_bounds("after 1").top(), before.top(), "after 1");
        assert_place(
            h.row_bounds("new 15").bottom(),
            control.bottom(),
            "the shorter output's end",
        );
    });
}

/// Why: a snapshot can be much shorter than what the view had: a `/clear`, or a transcript whose start was cut off. It
/// has to come up in place, and not where the scroll offset of the old one would put it (R-Q76YA).
///
/// Spec: after a reconnect, three lines below the marker of a cut transcript take the place of a hundred. The last is
/// right above the prompt, the marker is the first row, below the spare space, and nothing scrolls or is counted as new.
#[test]
fn a_shorter_snapshot_comes_up_on_the_prompt() {
    let edges = Edges::measure();
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(vec![long_reply(100)], None, Vec::new()));
        assert!(h.scroll().1 > px(0.), "the premise: it fills the pane");
        h.fake().drop_proven_link();
        settle(h.cx);
        let DirectAgentOutput::Snapshot(mut cut) = snapshot(vec![long_reply(3)], None, Vec::new())
        else {
            unreachable!()
        };
        cut.earlier_omitted = true;
        h.attach(DirectAgentOutput::Snapshot(cut));
        h.assert_last("line 3", &edges);
        let marker =
            h.row_bounds("Earlier messages were omitted to stay within the transcript size limit");
        assert!(marker.bottom() <= h.row_bounds("line 1").top());
        assert!(marker.top() > h.seen().top() + edges.above);
        assert_eq!(h.scroll(), (px(0.), px(0.)));
        assert_eq!(h.pill(), None);
    });
}

/// Why: the space above a short conversation is part of the transcript and looks like it, but there is nothing in it to
/// select. A row picked up from a press there would be copied over whatever the user has on the clipboard (R-NZ6AQ).
///
/// Spec: a click and a drag in the space above three lines select nothing and write nothing to the clipboard. A drag
/// over the lines, where they are drawn, selects and copies those three.
#[test]
fn the_space_above_a_short_conversation_selects_nothing() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(vec![long_reply(3)], None, Vec::new()));
        let view = h.seen();
        let first = h.row_bounds("line 1");
        let above = gpui::point(view.left() + px(60.), view.top() + px(20.));
        let lower = gpui::point(above.x + px(80.), above.y + px(40.));
        assert!(lower.y < first.top(), "the premise: both above the rows");
        let writes = h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
        h.click_at(above);
        assert_eq!(drag_rows(&mut h, above, lower), writes);
        assert!(h.read(|view, _| view.selected_rows().is_none()));

        // One move can skip both earlier rows. The spacer extends a
        // drag to the start, even though a press there selects nothing.
        let last = h.read(|view, _| view.selection_point(2, 0, 6)).unwrap();
        drag_rows(&mut h, last, above);
        assert_eq!(
            h.clipboard_text().as_deref(),
            Some("line 1\nline 2\nline 3")
        );
        let middle = h.read(|view, _| view.selection_point(2, 0, 2)).unwrap();
        let below = gpui::point(middle.x, view.bottom() + px(10.));
        // A release can arrive without a preceding move at that position.
        h.cx.simulate_mouse_down(middle, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_up(below, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.clipboard_text().as_deref(), Some("ne 3"));
    });
}

/// Why: in a short conversation every new line moves all the others up, with no scrolling to show for it. A press that
/// began on one link must not open the one that took its place, and yet a pointer that rests while output arrives has to
/// see the link it is on, as it does when following the output scrolls one there (R-NFHM0).
///
/// Spec: with links on three lines and the pointer resting on the first, a new line brings the second under it, which
/// is hovered with no movement. The button goes down there, another line brings the third, and the release opens
/// neither. A click then opens the third, still with no movement in between.
#[test]
fn a_link_lifted_by_output_loses_its_press_and_the_next_one_gets_the_hover() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(
            vec![more(
                "see https://example.com/1\nsee https://example.com/2\nsee https://example.com/3",
            )],
            turn_one(),
            Vec::new(),
        ));
        let at = h.link_point(0, 0);
        h.rest_on(at);
        assert!(h.points_at(0), "the premise: the first link is hovered");
        h.send(more("\nmore"));
        assert!(!h.points_at(0));
        assert!(h.points_at(1), "the second came under the pointer");

        h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        let pressing = |h: &mut Harness<'_>| h.read(|view, _| view.links.pressing());
        assert!(pressing(&mut h), "the premise: the second is pressed");
        h.send(more("\nand more"));
        assert!(
            h.read(|view, _| view.links.on_link(2, at)),
            "the premise: the third is under the pointer"
        );
        // The release below is on another row, which alone is reason enough to open nothing. What ends the press and the
        // hover is the move.
        assert!(!pressing(&mut h));
        assert!(!h.points_at(1));
        h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.cx.opened_url(), None, "the press was on another link");
        assert!(h.points_at(2));
        h.click_at(at);
        assert_eq!(h.cx.opened_url().as_deref(), Some("https://example.com/3"));
    });
}

/// Why: GPUI's click asks only whether the button went down and came up on the same element, so a heading that moved a
/// little in between still counts. What the user pressed isn't where it was, and folding it moves everything again
/// (R-NFHM0).
///
/// Spec: with a tool call's heading pressed, the pane gets a few pixels shorter, which moves the heading but leaves it
/// under the pointer. The release opens nothing. A click after it does.
#[test]
fn a_heading_that_moves_while_pressed_does_not_open() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(
            vec![running_read("a"), read_finished("a")],
            None,
            Vec::new(),
        ));
        h.open_work();
        let call = h
            .rows()
            .iter()
            .position(|row| {
                row.drawer
                    .as_ref()
                    .is_some_and(|head| matches!(head.key, FoldKey::Tool(_)))
            })
            .expect("the premise: the call is a row");
        let open = |h: &mut Harness<'_>| h.rows()[call].drawer.as_ref().unwrap().open;
        assert!(!open(&mut h), "the premise: the call is folded");
        let id = super::super::view::control_id(
            super::super::view::DRAWER_ID,
            h.rows()[call].drawer.as_ref().unwrap(),
        );
        let heading = |h: &mut Harness<'_>| {
            let frame = test_support::frame(h.cx);
            let node = frame
                .iter()
                .find(|node| node.element_id.as_ref() == Some(&id));
            node.expect("the heading is drawn").bounds
        };
        let at = heading(&mut h).center();
        h.rest_on(at);
        h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        let before = heading(&mut h);
        h.resize(PANE.1 - 5.);
        let moved = heading(&mut h);
        assert_place(moved.top(), before.top() - px(5.), "the premise: it moved");
        assert!(moved.contains(&at), "the premise: still under the pointer");
        h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(h.cx);
        assert!(!open(&mut h));
        h.click_at(at);
        assert!(open(&mut h));
    });
}

/// Why: opening a thought moves its heading up by what it shows, so the last line of it lands under a pointer that never
/// moved. If that line holds a link, the second click of a double-click would open it (R-NFHM0).
///
/// Spec: in a short conversation that ends with a folded thought whose last line is an address, a click on the heading
/// opens the thought and puts the address under the pointer. It isn't hovered and a second click there opens nothing.
/// Once the pointer moves it is a link like any other.
#[test]
fn opening_a_thought_holds_back_the_link_it_lifts() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let address = format!("https://example.com/{}", "long".repeat(12));
        h.attach(snapshot(
            vec![DirectAgentOutput::ThoughtDelta {
                item_id: "thought".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                text: format!("Look this up\nin the manual\n{address}"),
            }],
            None,
            Vec::new(),
        ));
        h.open_work();
        let rows = h.rows();
        let thought = rows
            .iter()
            .position(|row| {
                row.drawer
                    .as_ref()
                    .is_some_and(|head| matches!(head.key, FoldKey::Thought(_)))
            })
            .expect("the premise: the thought is a row");
        assert_eq!(thought, rows.len() - 1, "the premise: it is folded");
        let id = super::super::view::control_id(
            super::super::view::DRAWER_ID,
            rows[thought].drawer.as_ref().unwrap(),
        );
        let head = node_bounds(&test_support::frame(h.cx), &id);
        let at = gpui::point(head.left() + px(120.), head.center().y);
        h.rest_on(at);
        h.click_at(at);
        let last = h.rows().len() - 1;
        assert!(last > thought, "the premise: it opened");
        assert!(
            h.read(|view, _| view.links.on_link(last, at)),
            "the premise: the address is under the pointer"
        );
        assert!(!h.points_at(last));
        h.click_at(at);
        assert_eq!(h.cx.opened_url(), None);
        let moved = at + gpui::point(px(2.), px(0.));
        h.rest_on(moved);
        assert!(h.points_at(last));
        h.click_at(moved);
        assert_eq!(h.cx.opened_url(), Some(address));
    });
}

/// Why: a frame can be drawn for a blinking dot or a clock while nothing moved. If such a frame took the rows for moved,
/// presses would be lost at random, and at a fractional display scale the same layout can come out a hair different
/// (R-NFHM0).
///
/// Spec: at display scales of 1, 1.5 and 2, a short conversation's rows are in the same place in every one of several
/// further frames, and a click on a link with frames drawn between the press and the release opens it.
#[test]
fn a_frame_that_changes_nothing_moves_nothing() {
    for scale in [1., 1.5, 2.] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.cx.simulate_scale_factor_change(scale);
            h.attach(snapshot(
                vec![long_reply(4), more("\nsee https://example.com/up")],
                None,
                Vec::new(),
            ));
            let rows = |h: &mut Harness<'_>| ["line 1", "line 4"].map(|line| h.row_bounds(line));
            let before = rows(&mut h);
            let at = h.link_point(4, 0);
            h.rest_on(at);
            h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            for _ in 0..4 {
                h.present();
                assert_eq!(rows(&mut h), before, "scale {scale}");
            }
            h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            settle(h.cx);
            assert_eq!(
                h.cx.opened_url().as_deref(),
                Some("https://example.com/up"),
                "scale {scale}"
            );
        });
    }
}

/// Why: a table's heading is pinned while its rows scroll, and both are placed from the same measurements as the space
/// above a short conversation. Counted twice or not at all, that space would pin the heading in the middle of the pane
/// or let a click land on another row (R-Q76YA, R-NFHM0).
///
/// Spec: in a wide pane a table and the line after it stand on the prompt with space above, the heading at its own
/// place. In a narrow one the cells wrap and fill the pane: the last line is still right above the prompt and the
/// heading is pinned at the top. Wide again, all is where it was. A link in the last row opens each time.
#[test]
fn a_table_stands_on_the_prompt_and_pins_its_heading_once_the_pane_is_full() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let prose = "several words of ordinary prose that wrap in a narrow column";
        let rows: String = (0..12)
            .map(|row| format!("| https://example.com/{row} | {prose} |\n"))
            .collect();
        let after = DirectAgentOutput::Notice {
            kind: farhelm_proto::direct_agent::NoticeKind::Info,
            text: "after".into(),
        };
        h.attach(snapshot(
            vec![
                more(&format!("| Address | Note |\n|---|---|\n{rows}")),
                after,
            ],
            None,
            Vec::new(),
        ));
        let mut places = Vec::new();
        for width in [1200., 420., 1200.] {
            h.pane_width(width);
            let view = h.seen();
            let (offset, max) = h.scroll();
            assert_eq!(offset, -max, "{width}: the end is in view");
            let heading = h.row_bounds("Address").top();
            assert_eq!(max > px(0.), width == 420., "the premise: {width}");
            if max > px(0.) {
                assert_place(heading, view.top(), "the pinned heading");
            } else {
                assert!(heading > view.top() + px(40.), "space above it");
            }
            places.push((heading, view.bottom() - h.row_bounds("after").bottom()));

            let cell = "Address: https://example.com/11";
            let cell = h.row_bounds(cell);
            let row = (0..40)
                .find(|&row| {
                    h.read(|view, _| view.links.link_point(row, 0))
                        .is_some_and(|at| cell.contains(&at))
                })
                .expect("the last row's address is a link");
            let at = h.link_point(row, 0);
            h.rest_on(at);
            h.click_at(at);
            assert_eq!(
                h.cx.opened_url().as_deref(),
                Some("https://example.com/11"),
                "{width}"
            );
        }
        assert_eq!(places[0], places[2], "wide again");
        assert_place(places[1].1, places[0].1, "the room below the last line");
    });
}
