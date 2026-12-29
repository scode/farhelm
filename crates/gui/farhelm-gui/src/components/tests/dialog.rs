//! Tests of the dialog frame: a long body scrolls with the answers in view, a frame too tall for the window scrolls as
//! a whole, the answers wrap in a narrow window, the header's Close comes first in Tab's order, and a body given a
//! scroll stop has it whenever it holds nothing to focus, and scrolls by keyboard through it. Notices get the same
//! stop by default, between the body and the answers in Tab order. Both regions scroll on Page Up, Page Down,
//! Home and End from a control inside them. Buttons keep their arrows and Space, and fields keep their
//! editing keys. A growing field brings its typing line into
//! view on edits and leaves manual scrolling alone between edits. The notices sit above the answers' row unless
//! asked to sit under it, and a footer of notices alone draws no empty answers row. And the frame's size caps against
//! the window's content area, as pure arithmetic since no test window reports client decorations.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    FocusHandle, InteractiveElement as _, IntoElement, Modifiers, ParentElement as _, ScrollDelta,
    ScrollEvent, StatefulInteractiveElement as _, Styled as _, TestAppContext, VisualTestContext,
    div, point, px, size,
};

use crate::components::dialog::frame_limits;
use crate::components::text_input::GROWING_MAX_ROWS;
use crate::components::{
    Button, DialogFrame, HoverHelp, Role, TextInput, TextInputState, Tier, scroll_from_controls,
};
use crate::focus::{self, TabReach};
use crate::test_support::{
    bounds, check, click, focused_id, follow, keys, linux_content_area, open, redraw,
};

use super::{each_scroll_key_scrolls, lines, role_and_name};

/// In a short window a long dialog body scrolls while the answers stay inside the visible frame. The old app lost
/// answers below the window edge more than once before its frame guaranteed this; the frame now does it for every
/// dialog.
#[gpui::test]
fn a_long_dialog_body_scrolls_and_the_answers_stay_visible(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        DialogFrame::new(
            "long",
            "A long dialog",
            div().children((0..60).map(|line| div().child(format!("line {line}")))),
            vec![
                Button::new(
                    "cancel",
                    "Cancel",
                    HoverHelp::tooltip("Close"),
                    Role::Button,
                )
                .tier(Tier::Neutral),
                Button::new("ok", "Continue", HoverHelp::tooltip("Go on"), Role::Button)
                    .tier(Tier::Primary),
            ],
        )
        .into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);

    let frame = bounds(cx, "long");
    let answers = bounds(cx, "long-answers");
    let body = bounds(cx, "long-body");
    assert!(
        frame.size.height <= px(400. - 48.),
        "the frame keeps its margin to the window edges: {frame:?}"
    );
    assert!(
        frame.bottom() >= answers.bottom(),
        "the answers are inside the frame: {answers:?} in {frame:?}"
    );
    assert!(
        body.size.height < px(60. * 12.),
        "the body is clipped to scroll, not grown to its content: {body:?}"
    );
}

/// When even the title and the answers do not fit a very short window, the whole frame scrolls, so the answers stay
/// reachable instead of being cut off (the old `.host-dialog-framed`). The body keeps its three-line floor rather than
/// collapsing to nothing.
#[gpui::test]
fn a_frame_too_tall_for_the_window_scrolls_as_a_whole(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        DialogFrame::new(
            "short",
            "A dialog in a very short window",
            div().children((0..20).map(|line| div().child(format!("line {line}")))),
            vec![
                Button::new("ok", "Continue", HoverHelp::tooltip("Go on"), Role::Button)
                    .tier(Tier::Primary),
            ],
        )
        .summary("with a summary line under the title")
        .into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(160.)));
    cx.run_until_parked();
    check(cx);

    let frame = bounds(cx, "short");
    let answers = bounds(cx, "short-answers");
    assert!(
        frame.size.height <= px(160. - 48.),
        "the frame keeps its margin: {frame:?}"
    );
    assert!(
        answers.bottom() > frame.bottom(),
        "the premise: the answers do not fit the frame before scrolling: {answers:?} in {frame:?}"
    );
    assert!(
        bounds(cx, "short-body").size.height >= px(36.),
        "the body keeps its floor"
    );

    cx.simulate_event(ScrollEvent {
        position: frame.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-1000.))),
        modifiers: Modifiers::none(),
        ..Default::default()
    });
    cx.run_until_parked();
    check(cx);
    let frame = bounds(cx, "short");
    let answer = bounds(cx, "ok");
    // The answer button, not the whole footer: GPUI's scroll extent leaves the frame's own border width of the footer's
    // bottom padding below the fold, which hides nothing the user needs.
    assert!(
        answer.top() >= frame.top() && answer.bottom() <= frame.bottom(),
        "scrolling the frame brought the answer into view: {answer:?} in {frame:?}"
    );
}

/// In a narrow window a dialog's answers wrap onto more lines instead of running past the frame's start edge, in each
/// shape the footer has: answers alone, beside a note, and beside a lead. Why this matters: an answers row that cannot
/// wrap is cut at the frame's edge, and the first answer cut off is Cancel, so a question with extra answers (the YOLO
/// question's four) would lose its way out. An earlier version of the footer lead kept the answers from shrinking,
/// which did exactly that to every dialog. Each frame's buttons have ids of their own, since a test finds an element
/// by its id and two elements drawn under one id are one to it.
#[gpui::test]
fn a_dialogs_answers_wrap_in_a_narrow_window_in_every_footer_shape(cx: &mut TestAppContext) {
    const FRAMES: [(&str, [&str; 4]); 3] = [
        ("plain", ["plain-1", "plain-2", "plain-3", "plain-4"]),
        ("noted", ["noted-1", "noted-2", "noted-3", "noted-4"]),
        ("led", ["led-1", "led-2", "led-3", "led-4"]),
    ];
    let answers = |ids: [&'static str; 4]| {
        ids.into_iter()
            .map(|id| {
                Button::new(
                    id,
                    "A rather long answer",
                    HoverHelp::tooltip("Answer"),
                    Role::Button,
                )
                .tier(Tier::Neutral)
            })
            .collect::<Vec<_>>()
    };
    let cx = open(cx, move |_, _| {
        // As wide as the window, as the layer manager's overlay is; the frame caps its own width to the window less its
        // side margins, whatever its parent's width.
        div()
            .w_full()
            .flex()
            .flex_col()
            .child(DialogFrame::new(
                "plain",
                "Plain",
                div().child("Body"),
                answers(FRAMES[0].1),
            ))
            .child(
                DialogFrame::new("noted", "Noted", div().child("Body"), answers(FRAMES[1].1))
                    .note("Most choices save immediately"),
            )
            .child(
                DialogFrame::new("led", "Led", div().child("Body"), answers(FRAMES[2].1))
                    .footer_lead(div().child("What the main action would start")),
            )
            .into_any_element()
    });
    cx.simulate_resize(size(px(360.), px(1400.)));
    cx.run_until_parked();
    check(cx);

    for (frame_id, ids) in FRAMES {
        let frame = bounds(cx, frame_id);
        let (first, last) = (bounds(cx, ids[0]), bounds(cx, ids[3]));
        assert_eq!(
            frame.size.width,
            px(360. - 2. * 20.),
            "the frame is held to the narrow window less its side margins: {frame:?}"
        );
        assert!(
            first.left() >= frame.left() && last.right() <= frame.right(),
            "{frame_id}: the answers stay inside the frame: {first:?} .. {last:?} in {frame:?}"
        );
        assert!(
            last.top() > first.top(),
            "{frame_id}: the answers wrapped onto another line: {first:?} .. {last:?}"
        );
    }
}

/// Why this matters: R-HT9A2 gives editors such as Rename a header holding the title field with Close on its right, and
/// R-SA17S has it first in Rename's Tab order, before the title. The Close must be reachable from the keyboard and
/// come first, or a keyboard user tabbing out of the field would never reach it, and it must do what its dialog says
/// when clicked or pressed.
///
/// Specification: in a frame with a Close, a field and Cancel and Save answers, Tab from nothing focused goes to Close,
/// then the field, then Cancel, then Save, then back to Close; Enter on the focused Close and a click on it each run
/// its handler once. A disabled Close, as Rename draws it while saving (R-SA17S: Close follows Cancel's busy rules),
/// ignores a click.
#[gpui::test]
fn the_dialog_close_comes_first_in_tab_order_and_runs_its_handler(cx: &mut TestAppContext) {
    let closed = Rc::new(Cell::new(0));
    let busy = Rc::new(Cell::new(false));
    let drawn_busy = busy.clone();
    let field: Rc<RefCell<Option<TextInputState>>> = Rc::new(RefCell::new(None));
    let handles: Rc<RefCell<Option<(FocusHandle, FocusHandle)>>> = Rc::new(RefCell::new(None));
    let (count, kept, answers) = (closed.clone(), field.clone(), handles.clone());
    let cx = open(cx, move |window, cx| {
        let state = kept
            .borrow_mut()
            .get_or_insert_with(|| TextInputState::new(window, cx))
            .clone();
        let (cancel, save) = answers
            .borrow_mut()
            .get_or_insert_with(|| {
                (
                    cx.focus_handle().tab_stop(true),
                    cx.focus_handle().tab_stop(true),
                )
            })
            .clone();
        let count = count.clone();
        DialogFrame::new(
            "rename",
            "Rename session",
            TextInput::new("title", &state, "Title", HoverHelp::tooltip("The title")),
            vec![
                Button::new(
                    "cancel",
                    "Cancel",
                    HoverHelp::tooltip("Close"),
                    Role::Button,
                )
                .tier(Tier::Neutral)
                .focus(&cancel),
                Button::new("save", "Save", HoverHelp::tooltip("Save"), Role::Button)
                    .tier(Tier::Primary)
                    .focus(&save),
            ],
        )
        .close(
            "Close rename",
            HoverHelp::tooltip("Close rename; keep the current title"),
            drawn_busy.get(),
            move |_, _, _| count.set(count.get() + 1),
        )
        .into_any_element()
    });
    let (cancel, save) = handles.borrow().clone().expect("the answers were drawn");
    let state = field.borrow().clone().expect("the field was drawn");
    let focused = |cx: &mut VisualTestContext, handle: &FocusHandle| {
        cx.update(|window, _| handle.is_focused(window))
    };

    keys(cx, "tab");
    keys(cx, "enter");
    assert_eq!(
        closed.get(),
        1,
        "the first Tab reached Close, and Enter pressed it"
    );
    keys(cx, "tab x");
    assert_eq!(
        cx.update(|_, cx| state.text(cx)).as_ref(),
        "x",
        "the next Tab reached the field"
    );
    keys(cx, "tab");
    assert!(focused(cx, &cancel), "then Cancel");
    keys(cx, "tab");
    assert!(focused(cx, &save), "then Save");
    keys(cx, "tab enter");
    assert_eq!(closed.get(), 2, "and around to Close again");

    click(cx, "rename-close");
    assert_eq!(closed.get(), 3, "a click on Close ran it");

    busy.set(true);
    redraw(cx);
    click(cx, "rename-close");
    assert_eq!(closed.get(), 3, "a disabled Close ignored the click");
}

/// An announcement-like dialog under `news`, its body `count` lines (`line-0` on) under a link-tier button `link` while
/// `link` holds (the body's only control), with a Close answer focused through `close`, and its body given the stop
/// "Announcement content".
fn announcement(count: usize, link: bool, close: &FocusHandle) -> DialogFrame {
    let body = div()
        .children(link.then(|| {
            Button::new(
                "link",
                "Read more",
                HoverHelp::tooltip("Open the link"),
                Role::Link,
            )
            .tier(Tier::Link)
        }))
        .child(lines(count, "Announcement line"));
    let close = Button::new("close", "Close", HoverHelp::tooltip("Close"), Role::Button)
        .tier(Tier::Neutral)
        .focus(close);
    DialogFrame::new("news", "Announcements", body, vec![close]).scroll_stop("Announcement content")
}

/// Whether the body's stop is drawn: an element with the region role named "Announcement content".
fn body_stop_drawn(cx: &mut VisualTestContext) -> bool {
    role_and_name(cx, "news-body-stop") == (Some(Role::Region), Some("Announcement content".into()))
}

/// Why this matters: R-A06TZ gives a region with nothing focusable in it its own
/// named tab stop. A long announcement without a link, or a list whose every action is disabled, has no other way in
/// for the keyboard; a body with a control is reached through it, so a stop there would only cost a Tab press. As in
/// the old app, the stop does not wait for the body to overflow. Whether the body holds a control is read from its last
/// drawn frame, so when the control goes, nothing but the stop's own request would draw the frame that shows the stop.
///
/// Specified, in a dialog whose short body (it fits) has the stop and a Close answer: while a link is in the body there
/// is no stop and Tab reaches the link; once the link is gone, with focus on Close (one redraw, the stop asking for the
/// frame after it), the body's stop is a region named by its label, and Tab reaches it.
#[gpui::test]
fn a_dialog_body_has_its_own_stop_whenever_it_holds_nothing_to_focus(cx: &mut TestAppContext) {
    let link = Rc::new(Cell::new(true));
    let close = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let drawn_link = link.clone();
    let cx = open(cx, move |_, _| {
        announcement(3, drawn_link.get(), &close).into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);
    assert!(
        bounds(cx, "line-2").bottom() < bounds(cx, "news-body").bottom(),
        "the premise: the short body fits"
    );
    assert!(!body_stop_drawn(cx), "a body holding a link has no stop");
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("link"),
        "Tab reaches the link"
    );
    // Off the link before it goes: a focused control going away redraws for its own reasons (the focus coordinator's
    // recovery), which would hide a stop that did not ask for the frame that shows it.
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("close"),
        "the premise: Close holds focus"
    );

    link.set(false);
    redraw(cx);
    // Tab before anything else draws: the role check below draws a frame of its own, which would show a stop that
    // never asked for one.
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("news-body-stop"),
        "Tab reached the body's stop"
    );
    assert!(body_stop_drawn(cx), "a region named by its label");
}

/// Why this matters: the body can get a control at any moment, when a read answers and a list's buttons become available.
/// If the stop went then, focus would jump to the closest control, and the next Space of a user paging through the text
/// would press it (R-1AA63).
///
/// Specified: the stop holds focus in a dialog whose body holds nothing else to focus. A link appears in the body, and
/// the stop keeps focus and is still a named region. Tab goes from it to the link, and then the stop is gone.
#[gpui::test]
fn a_body_stop_keeps_focus_when_the_body_gets_a_control(cx: &mut TestAppContext) {
    let link = Rc::new(Cell::new(false));
    let close = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let drawn_link = link.clone();
    let cx = open(cx, move |_, _| {
        announcement(3, drawn_link.get(), &close).into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("news-body-stop"),
        "the premise: the stop holds focus"
    );

    link.set(true);
    redraw(cx);
    // The region reports the link in one frame and its owner draws from that in the next.
    check(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("news-body-stop"));
    assert!(body_stop_drawn(cx), "still a region named by its label");
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("link"));
    check(cx);
    assert!(!body_stop_drawn(cx), "nobody is on the stop any more");
}

/// Why this matters: a stop the keys do not scroll leaves the body as unreadable as no stop at all; GPUI scrolls nothing
/// from the keyboard by itself. The keys are the scroll box's (one function draws both stops), and this pins that the
/// dialog's stop is wired to the body's own scroll rather than to some other container.
///
/// Specified: with focus on the stop of a body that overflows by several pages, every scroll key moves the body's
/// content (each_scroll_key_scrolls).
#[gpui::test]
fn the_scroll_keys_scroll_a_dialog_body_through_its_stop(cx: &mut TestAppContext) {
    let close = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let drawn = close.clone();
    let cx = open(cx, move |_, _| {
        announcement(80, false, &drawn).into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);
    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("news-body-stop"),
        "the premise: Tab put focus on the body's stop"
    );
    each_scroll_key_scrolls(cx, "line-0");
}

/// A Trash-like dialog under `trash`: a body holding one archive's Delete (`entry`); notices holding a question of
/// `count` lines (`line-0` on) and then its Cancel (`q-cancel`) and Delete permanently (`q-submit`, counting its
/// presses in `submitted`), usable while `usable` holds. Close sits outside the notices. These are ordinary
/// buttons so we can check their activation independently of the prompt's answer visibility guards.
fn trash_question(count: usize, usable: bool, submitted: Rc<Cell<usize>>) -> DialogFrame {
    let button = |id: &'static str, label: &'static str| {
        Button::new(id, label, HoverHelp::tooltip(label), Role::Button).tier(Tier::Neutral)
    };
    let body = div()
        .child(button("entry", "Delete"))
        .child("One archived checkout");
    let question = div()
        .child(lines(count, "Warning line"))
        .child(button("q-cancel", "Cancel").disabled(!usable))
        .child(
            button("q-submit", "Delete permanently")
                .disabled(!usable)
                .on_click(move |_, _, _| submitted.set(submitted.get() + 1)),
        );
    DialogFrame::new("trash", "Trash", body, vec![button("close", "Close")]).notices(question)
}

/// Why this matters: the old Trash dialog drew its global Delete all question in the same scroll region as a dialog's
/// body, which became a named tab stop whenever none of the question's answers could take focus, so the warning stayed
/// keyboard-scrollable while a deletion was in flight (R-A06TZ). With an answer
/// usable it was no stop, and Tab went straight to the answers.
///
/// Specified, in a dialog with a control in its body, a question in its notices and a Close answer: while the
/// question's answers are usable there is no stop, and Tab goes from the body's control to Cancel, Delete permanently
/// and Close; once both answers are disabled (one redraw, with focus on Close), Shift+Tab from Close reaches the
/// notices' stop, a region named by its label, and Shift+Tab again the body's control, so the stop sits between them,
/// where the old region sat between the body and the footer.
#[gpui::test]
fn the_notices_stop_sits_between_the_body_and_the_answers_while_no_answer_takes_focus(
    cx: &mut TestAppContext,
) {
    let usable = Rc::new(Cell::new(true));
    let drawn = usable.clone();
    let cx = open(cx, move |_, _| {
        trash_question(3, drawn.get(), Rc::default())
            .notices_stop("Global checkout deletion confirmation")
            .into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);
    assert_eq!(
        role_and_name(cx, "trash-notices-stop").0,
        None,
        "notices holding usable answers have no stop"
    );
    for (step, expected) in ["entry", "q-cancel", "q-submit", "close"]
        .into_iter()
        .enumerate()
    {
        keys(cx, "tab");
        assert_eq!(
            focused_id(cx).as_deref(),
            Some(expected),
            "Tab {} reached {expected}",
            step + 1
        );
    }

    usable.set(false);
    redraw(cx);
    // Shift+Tab before anything else draws: the role check below draws a frame of its own, which would show a stop
    // that never asked for one.
    keys(cx, "shift-tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-notices-stop"),
        "Shift+Tab from Close reached the notices' stop"
    );
    assert_eq!(
        role_and_name(cx, "trash-notices-stop"),
        (
            Some(Role::Region),
            Some("Global checkout deletion confirmation".into())
        ),
        "the explicit name overrides the default"
    );
    keys(cx, "shift-tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("entry"),
        "and the body's control comes before it"
    );
}

/// Why this matters: a stop the keys do not scroll leaves the question's warning as unreadable as no stop at all. The
/// keys are the shared scroll stop's; this pins that the notices' stop is wired to the notices' own scroll, not to the
/// body's or the card's.
///
/// Specified: with focus on the stop of notices that overflow by several pages (their answers disabled), every scroll
/// key moves the notices' content (each_scroll_key_scrolls).
#[gpui::test]
fn the_scroll_keys_scroll_the_notices_through_their_stop(cx: &mut TestAppContext) {
    let cx = open(cx, move |_, _| {
        trash_question(80, false, Rc::default()).into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);
    keys(cx, "tab tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-notices-stop"),
        "the premise: the second Tab put focus on the notices' stop"
    );
    each_scroll_key_scrolls(cx, "line-0");
}

/// Why this matters: this is how a keyboard user gets back to a question's heading and the line naming what it deletes
/// once they sit above view (the Trash dialog's global Delete all question at the minimum window): focus starts on an
/// answer, the region is no stop then, and in the old app the browser scrolled the region around the focused answer.
/// The arrows and Space must stay the answer's, as the scroll stop leaves a control's keys to it (Space pressing the
/// button), so only the keys a button has no use for scroll.
///
/// Specified, in notices whose question overflows them and whose answers are usable, with Tab on Delete permanently
/// (which scrolls the notices to show it): Down, Space and Up leave the notices where they are, and Space presses the
/// button once; Page Up scrolls them back toward the start and Home to it; Page Down scrolls them forward again and End
/// to where Tab left them, the end. Another Page Down there must leave the enclosing region alone.
/// Enter and Space each still press the visible button once. Then, with
/// focus on Close in the answers' row, outside the notices, Page Up and Home leave them where they are: the keys come
/// only from a control inside the notices, not from anywhere in the dialog.
#[gpui::test]
fn page_keys_scroll_the_notices_from_an_answer_inside_them(cx: &mut TestAppContext) {
    let submitted = Rc::new(Cell::new(0));
    let count = submitted.clone();
    let outer = gpui::ScrollHandle::new();
    let drawn = outer.clone();
    let cx = open(cx, move |_, _| {
        // The card itself takes no page keys. Give the notices an ancestor that does, with room to scroll.
        let region = div()
            .id("outer")
            .size_full()
            .overflow_y_scroll()
            .child(trash_question(40, true, count.clone()))
            .child(div().h(px(800.)));
        focus::scroll_region(scroll_from_controls(region, &drawn), &drawn).into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);
    let start = bounds(cx, "line-0").top();
    keys(cx, "tab tab tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("q-submit"),
        "the premise: Delete permanently holds focus"
    );
    let revealed = bounds(cx, "line-0").top();
    assert!(
        revealed < start,
        "the premise: the question overflows, so reaching its answer scrolled it"
    );
    let top = |cx: &mut VisualTestContext, key: &str| {
        keys(cx, key);
        bounds(cx, "line-0").top()
    };

    assert_eq!(
        top(cx, "down space up"),
        revealed,
        "the answer's keys moved nothing"
    );
    assert_eq!(submitted.get(), 1, "Space pressed the answer");
    let paged_up = top(cx, "pageup");
    assert!(paged_up > revealed, "Page Up scrolled back: {paged_up:?}");
    assert_eq!(top(cx, "home"), start, "Home scrolled to the start");
    let paged_down = top(cx, "pagedown");
    assert!(
        paged_down < start,
        "Page Down scrolled forward: {paged_down:?}"
    );
    assert_eq!(top(cx, "end"), revealed, "End scrolled to the end");
    assert!(
        outer.max_offset().y > px(0.) && outer.offset().y == px(0.),
        "only the notices scrolled"
    );
    assert_eq!(
        top(cx, "pagedown"),
        revealed,
        "Page Down stopped at the end"
    );
    assert_eq!(
        outer.offset().y,
        px(0.),
        "the key stayed in the nearest region"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("q-submit"),
        "focus stayed on the answer"
    );
    assert_eq!(role_and_name(cx, "trash-notices-stop").0, None);
    let answer = bounds(cx, "q-submit");
    let region = bounds(cx, "trash-notices");
    assert!(answer.top() >= region.top() && answer.bottom() <= region.bottom());
    keys(cx, "enter");
    assert_eq!(
        submitted.get(),
        2,
        "Enter pressed the button once after scrolling"
    );
    keys(cx, "space");
    assert_eq!(submitted.get(), 3, "Space pressed it once after scrolling");

    keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("close"),
        "the premise: Close, outside the notices, holds focus"
    );
    assert_eq!(
        top(cx, "pageup home"),
        revealed,
        "keys from outside the notices moved nothing"
    );
}

/// Plain Tab and Shift+Tab must reach a message even when macOS skips buttons. If a button appears while
/// the user is reading, moving focus to it would turn the next Space into a press. Keep the stop until
/// the user leaves it, then let the button provide the way in.
#[gpui::test]
fn plain_messages_have_a_named_stop_until_focus_leaves_it(cx: &mut TestAppContext) {
    let retry = Rc::new(Cell::new(false));
    let drawn = retry.clone();
    let cx = open(cx, move |_, _| {
        let message = div()
            .child(lines(40, "Message"))
            .children(drawn.get().then(|| {
                Button::new(
                    "retry",
                    "Retry",
                    HoverHelp::tooltip("Try again"),
                    Role::Button,
                )
            }));
        DialogFrame::new("form", "Form", div().child("Details"), Vec::new())
            .scroll_stop("Details")
            .notices(message)
            .into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);
    let reach = Rc::new(Cell::new(TabReach::EveryControl));
    follow(cx, &reach);
    keys(cx, "tab");
    for rule in [TabReach::EveryControl, TabReach::TextFieldsAndPopups] {
        reach.set(rule);
        for key in ["tab", "shift-tab"] {
            assert_eq!(focused_id(cx).as_deref(), Some("form-body-stop"));
            keys(cx, key);
            assert_eq!(focused_id(cx).as_deref(), Some("form-notices-stop"));
            assert_eq!(
                role_and_name(cx, "form-notices-stop"),
                (Some(Role::Region), Some("Dialog messages".into()))
            );
            let region = bounds(cx, "form-notices");
            assert!(bounds(cx, "line-39").top() > region.bottom());
            keys(cx, "end");
            let last = bounds(cx, "line-39");
            assert!(last.top() >= region.top() && last.bottom() <= region.bottom());
            keys(cx, "home tab");
        }
    }
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("form-notices-stop"));
    retry.set(true);
    redraw(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("form-notices-stop"));
    let start = first_line(cx);
    keys(cx, "space");
    assert!(
        first_line(cx) < start,
        "Space still pages through the message"
    );
    keys(cx, "alt-tab");
    assert_eq!(focused_id(cx).as_deref(), Some("retry"));
    assert_eq!(role_and_name(cx, "form-notices-stop").0, None);
}

/// Supplying the name ahead of the message must create neither a footer nor an empty tab stop.
/// Otherwise Tab could land on a region with nothing to read.
#[gpui::test]
fn a_notices_label_alone_adds_no_footer_or_stop(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        DialogFrame::new("form", "Form", div().child("Details"), Vec::new())
            .notices_stop("Save result")
            .into_any_element()
    });
    assert!(cx.debug_bounds("form-body").is_some());
    assert!(cx.debug_bounds("form-answers").is_none());
    assert!(cx.debug_bounds("form-notices-stop").is_none());
}

// ---- The body's page keys -------------------------------------------------------------------------------------------

/// The first line moves exactly as far as the region containing it scrolls.
fn first_line(cx: &mut VisualTestContext) -> gpui::Pixels {
    bounds(cx, "line-0").top()
}

/// Why this matters: R-W4PPP has every scrollable region scrolled from the keyboard,
/// and the old app's browser scrolled the container around a focused control. A body holding controls is no stop of its
/// own, so without these keys the rest of a long body (the Templates editor's) is reached only by tabbing through it.
///
/// Specified, in a dialog whose body holds a button above lines running past it, with Tab on the button: Page Down
/// scrolls the body forward and Home back to the start, focus staying on the button; with focus on Close in the
/// answers' row, outside the body, Page Down leaves the body where it is.
#[gpui::test]
fn page_keys_scroll_a_dialog_body_from_a_button_inside_it(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        let apply = Button::new("apply", "Apply", HoverHelp::tooltip("Apply"), Role::Button);
        let close = Button::new("close", "Close", HoverHelp::tooltip("Close"), Role::Button);
        let body = div().child(apply).child(lines(80, "Body line"));
        DialogFrame::new("form", "A long form", body, vec![close]).into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("apply"), "the premise");
    let (last, body) = (bounds(cx, "line-79"), bounds(cx, "form-body"));
    assert!(last.bottom() > body.bottom(), "the premise: it overflows");
    let start = first_line(cx);
    keys(cx, "pagedown");
    assert!(first_line(cx) < start, "Page Down scrolled the body");
    keys(cx, "home");
    assert_eq!(first_line(cx), start, "Home scrolled it back");
    assert_eq!(focused_id(cx).as_deref(), Some("apply"), "focus stayed");
    keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("close"), "the premise");
    keys(cx, "pagedown");
    assert_eq!(first_line(cx), start, "a key from outside moved nothing");
}

/// Why this matters: the body takes the keys only from a control with no use for them. A body that took a text field's
/// Home and End, or a multi-line box's Page Down, would scroll away from the text being edited and leave its caret.
/// GPUI Kit's single-line field binds Page Up and Page Down but handles them only when multi-line, so they scroll.
///
/// Specified, with lines, a single-line field holding "abc", a multi-line box and a tall block in the body, and Tab on
/// the field (which leaves the body away from both of its ends): End, "y", Home, "x", End, "z" leave "xabcyz" and the
/// body where it is, and Page Down then scrolls it; with Tab on to the box, Page Down leaves the body where it is.
#[gpui::test]
fn a_text_field_in_a_dialog_body_keeps_the_keys_it_uses(cx: &mut TestAppContext) {
    check_field_keys(cx, "form-body");
}

/// The same fields in notices must still get their editing keys. A listener taking Home before the
/// field does would leave the caret where it was and scroll the field out of sight.
#[gpui::test]
fn a_text_field_in_notices_keeps_the_keys_it_uses(cx: &mut TestAppContext) {
    check_field_keys(cx, "form-notices");
}

/// Exercise both kinds of field between long stretches of content so a stolen key in either direction
/// would move the region. Page Down should move it from the single-line field alone.
fn check_field_keys(cx: &mut TestAppContext, region: &'static str) {
    let kept: Rc<RefCell<Option<(TextInputState, TextInputState)>>> = Rc::default();
    let drawn = kept.clone();
    let cx = open(cx, move |window, cx| {
        let (field, notes) = drawn
            .borrow_mut()
            .get_or_insert_with(|| {
                let field = TextInputState::new(window, cx);
                field.set_text("abc", window, cx);
                (field, TextInputState::new_growing(3, window, cx))
            })
            .clone();
        let help = |text: &'static str| HoverHelp::tooltip(text);
        let body = div()
            .child(lines(30, "Body line"))
            .child(TextInput::new("field", &field, "Name", help("Name")))
            .child(TextInput::new("notes", &notes, "Notes", help("Notes")))
            .child(div().debug_selector(|| "tail".into()).h(px(1200.)));
        if region == "form-notices" {
            DialogFrame::new("form", "A long form", div().child("Details"), Vec::new())
                .notices(body)
        } else {
            DialogFrame::new("form", "A long form", body, Vec::new())
        }
        .into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    cx.run_until_parked();
    check(cx);
    let (field, notes) = kept.borrow().clone().expect("the fields were drawn");
    // Both ends out of view, so a key the region took in either direction would move it.
    let away_from_both_ends = |cx: &mut VisualTestContext| {
        let viewport = bounds(cx, region);
        first_line(cx) < viewport.top() && bounds(cx, "tail").bottom() > viewport.bottom()
    };
    keys(cx, "tab");
    assert!(cx.update(|window, cx| field.focus_handle(cx).is_focused(window)));
    assert!(away_from_both_ends(cx), "the premise, on the field");
    let shown = first_line(cx);
    keys(cx, "end");
    assert_eq!(first_line(cx), shown, "End stayed in the field");
    keys(cx, "y home");
    assert_eq!(first_line(cx), shown, "Home stayed in the field");
    keys(cx, "x end z");
    let text = cx.update(|_, cx| field.text(cx));
    assert_eq!(text.as_ref(), "xabcyz", "End and Home moved the caret");
    assert_eq!(first_line(cx), shown, "the region took neither");
    keys(cx, "pagedown");
    assert!(first_line(cx) < shown, "Page Down scrolled the region");
    keys(cx, "tab");
    assert!(cx.update(|window, cx| notes.focus_handle(cx).is_focused(window)));
    assert!(away_from_both_ends(cx), "the premise, on the box");
    let shown = first_line(cx);
    keys(cx, "pagedown");
    assert_eq!(first_line(cx), shown, "the box kept its Page Down");
}

// ---- Editing in a scrolling body ------------------------------------------------------------------------------------

/// Tab brings the one-row box up from below the fold, leaving its bottom against the body's lower edge. The empty
/// space after it gives the body room to scroll too far, even after the field itself stops growing.
fn open_growing_field(cx: &mut TestAppContext) -> (&mut VisualTestContext, TextInputState) {
    let kept: Rc<RefCell<Option<TextInputState>>> = Rc::default();
    let drawn = kept.clone();
    let cx = open(cx, move |window, cx| {
        let field = drawn
            .borrow_mut()
            .get_or_insert_with(|| TextInputState::new_growing(1, window, cx))
            .clone();
        let body = div()
            .child(lines(20, "Body line"))
            .child(TextInput::new(
                "draft",
                &field,
                "Initial prompt",
                HoverHelp::tooltip("Prompt"),
            ))
            .child(div().h(px(600.)));
        let close = Button::new("close", "Close", HoverHelp::tooltip("Close"), Role::Button);
        DialogFrame::new("form", "New session", body, vec![close]).into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(260.)));
    crate::test_support::settle(cx);
    let Some(field) = kept.borrow().clone() else {
        panic!("the field was never drawn")
    };
    let body = bounds(cx, "form-body");
    assert!(draft_bounds(cx, &field).top() > body.bottom());
    keys(cx, "tab");
    assert!(cx.update(|window, cx| field.focus_handle(cx).is_focused(window)));
    let draft = draft_bounds(cx, &field);
    assert!(draft.top() >= body.top() && draft.bottom() <= body.bottom());
    (cx, field)
}

/// TextInput registers its wrapper with the focus coordinator. Its element id isn't a debug selector.
fn draft_bounds(cx: &mut VisualTestContext, field: &TextInputState) -> gpui::Bounds<gpui::Pixels> {
    match cx.update(|window, cx| crate::focus::control_bounds(&field.focus_handle(cx), window, cx))
    {
        Some(bounds) => bounds,
        None => panic!("the dialog didn't draw the prompt"),
    }
}

/// Paste short lines through the Edit menu so the test gets one edit and an unambiguous number of displayed rows.
fn paste_rows(cx: &mut VisualTestContext, field: &TextInputState, row: &str) {
    assert!(cx.update(|window, cx| field.focus_handle(cx).is_focused(window)));
    let text = [row; GROWING_MAX_ROWS].join("\n");
    cx.update(|window, cx| {
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text.clone()));
        window.dispatch_action(crate::components::EditCommand::Paste.action(), cx);
    });
    crate::test_support::settle(cx);
    let text = text.replace('\u{200b}', "<U+200B>");
    assert_eq!(cx.update(|_, cx| field.text(cx)).as_ref(), text);
    assert_eq!(
        cx.update(|_, cx| field.selected_range(cx)),
        text.len()..text.len()
    );
}

/// A long prompt can be taller than the body. Revealing the whole box would strand the caret below the answers.
/// A wrap, a line break and a paste that the owner respells each leave the last row just inside the body.
/// Past the row cap, further typing scrolls inside the field and the dialog stays put.
#[test]
fn a_growing_dialog_field_reveals_the_typing_line_until_it_scrolls_internally() {
    use crate::theme::metrics::GROWING_LINE_HEIGHT;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (cx, field) = open_growing_field(cx);
        let body = bounds(cx, "form-body");
        let one = draft_bounds(cx, &field);
        // Kit pads the field equally above and below. Measure that inset here so the check doesn't use the same
        // caret lookup as the reveal. Allow for rounding the field and its position to device pixels.
        let inset = (one.size.height - GROWING_LINE_HEIGHT) / 2.;
        let last_row = |cx: &mut VisualTestContext| {
            let draft = draft_bounds(cx, &field);
            let gap = body.bottom() - (draft.bottom() - inset);
            assert!(
                (gap - crate::focus::REVEAL_MARGIN).abs() <= px(2.),
                "gap {gap:?}, {draft:?} in {body:?}"
            );
            assert!(cx.update(|window, cx| field.focus_handle(cx).is_focused(window)));
            draft
        };
        let text = "a few more words ".repeat(12);
        cx.simulate_input(&text);
        crate::test_support::settle(cx);
        assert_eq!(cx.update(|_, cx| field.text(cx)).as_ref(), text);
        let wrapped = last_row(cx);
        assert!(wrapped.size.height > one.size.height && wrapped.top() < one.top());
        keys(cx, "shift-enter");
        assert_eq!(cx.update(|_, cx| field.caret_line(cx)), (1, 2));
        let next = last_row(cx);
        assert!((wrapped.top() - next.top() - GROWING_LINE_HEIGHT).abs() <= px(2.));

        crate::test_support::select_all_text(cx);
        // New session spells out hidden characters before the next frame. That replacement must preserve the
        // reveal requested by the paste even though a standalone set_text would cancel it.
        use gpui::AppContext as _;
        let _owner = cx.update(|window, cx| {
            cx.new(|cx| {
                let draft = field.clone();
                field.subscribe(
                    window,
                    cx,
                    move |_: &mut gpui::Subscription, event, window, cx| {
                        if event == crate::components::TextInputEvent::Changed {
                            draft.respell_text(
                                |text| crate::components::respelled(text, true),
                                window,
                                cx,
                            );
                        }
                    },
                )
            })
        });
        paste_rows(cx, &field, "row\u{200b}");
        let capped = last_row(cx);
        assert!(capped.top() < body.top() && capped.top() < next.top());
        keys(cx, "shift-enter a shift-enter b");
        assert_eq!(
            cx.update(|_, cx| field.caret_line(cx)),
            (GROWING_MAX_ROWS + 1, GROWING_MAX_ROWS + 2)
        );
        assert_eq!(draft_bounds(cx, &field), capped, "the dialog overscrolled");
    });
}

/// Wheel over the body's padding so the dialog gets the event even when the field scrolls internally.
fn scroll_away_from_draft_end(
    cx: &mut VisualTestContext,
    field: &TextInputState,
) -> gpui::Bounds<gpui::Pixels> {
    let body = bounds(cx, "form-body");
    let before = draft_bounds(cx, field);
    let position = point(body.left() + px(4.), body.center().y);
    assert!(body.contains(&position) && !before.contains(&position));
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(30.))),
        modifiers: Modifiers::none(),
        ..Default::default()
    });
    crate::test_support::settle(cx);
    let manual = draft_bounds(cx, field);
    assert!(
        manual.top() > before.top()
            && manual.bottom() - crate::theme::metrics::GROWING_LINE_HEIGHT > body.bottom(),
        "{manual:?} in {body:?}"
    );
    manual
}

/// A dialog with no subscriber must follow the marked text as it wraps and the original line when Linux
/// cancels it. While the mark stays put, the user can scroll away and move the caret without losing their place.
#[test]
fn a_dialog_follows_composition_changes_but_not_caret_moves() {
    use crate::theme::metrics::GROWING_LINE_HEIGHT;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (cx, field) = open_growing_field(cx);
        let body = bounds(cx, "form-body");
        let one = draft_bounds(cx, &field);
        let inset = (one.size.height - GROWING_LINE_HEIGHT) / 2.;
        let mark = |cx: &mut VisualTestContext, text: &str| {
            cx.update(|window, cx| field.compose_for_test(Some(text), window, cx));
            crate::test_support::settle(cx);
            cx.update(|window, cx| {
                assert!(field.is_composing(window, cx));
                assert_eq!(field.text(cx).as_ref(), text);
                assert_eq!(field.selected_range(cx), text.len()..text.len());
            });
            let draft = draft_bounds(cx, &field);
            let gap = body.bottom() - (draft.bottom() - inset);
            assert!(
                (gap - focus::REVEAL_MARGIN).abs() <= px(2.),
                "{draft:?} in {body:?}, gap {gap:?}"
            );
            draft
        };

        // Keep both the byte length and the selection unchanged across a revision that adds visual rows.
        let narrow = " ééé".repeat(80) + "a";
        let wide = " WWWWWW".repeat(80) + "a";
        assert_eq!(narrow.len(), wide.len());
        let first = mark(cx, &narrow);
        assert!(first.size.height > one.size.height && first.top() < one.top());
        let manual = scroll_away_from_draft_end(cx, &field);
        redraw(cx);
        assert_eq!(draft_bounds(cx, &field), manual);
        // Place the selection directly. Kit treats the end of the mark as the cursor for arrow dispatch.
        for end in [narrow.len() - 1, narrow.len()] {
            cx.update(|_, cx| field.select_ranges_for_test(std::slice::from_ref(&(end..end)), cx));
            crate::test_support::settle(cx);
            assert!(cx.update(|window, cx| field.is_composing(window, cx)));
            assert_eq!(cx.update(|_, cx| field.selected_range(cx)), end..end);
            assert_eq!(draft_bounds(cx, &field), manual);
        }
        let revised = mark(cx, &wide);
        assert!(
            revised.size.height > first.size.height && revised.top() + one.size.height < body.top(),
            "{first:?} to {revised:?} in {body:?}"
        );

        cx.update(|window, cx| field.cancel_composition_for_test(window, cx));
        crate::test_support::settle(cx);
        cx.update(|window, cx| {
            assert!(field.focus_handle(cx).is_focused(window));
            assert!(!field.is_composing(window, cx));
            assert!(field.text(cx).is_empty());
            assert_eq!(field.selected_range(cx), 0..0);
        });
        let cancelled = draft_bounds(cx, &field);
        let gap = cancelled.top() + inset - body.top();
        assert!(
            (gap - focus::REVEAL_MARGIN).abs() <= px(2.),
            "{cancelled:?} in {body:?}, gap {gap:?}"
        );
    });
}

/// Replacing marked text from the dialog owner ends composition without a user edit.
/// Keep both values equally tall so layout can't hide an unwanted jump to the new caret.
#[test]
fn replacing_marked_text_leaves_the_dialog_where_the_user_scrolled() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (cx, field) = open_growing_field(cx);
        let marked = ["row"; GROWING_MAX_ROWS].join("\n");
        cx.update(|window, cx| field.compose_for_test(Some(&marked), window, cx));
        crate::test_support::settle(cx);
        assert!(cx.update(|window, cx| field.is_composing(window, cx)));
        let manual = scroll_away_from_draft_end(cx, &field);
        let body = bounds(cx, "form-body");
        assert!(manual.top() + crate::theme::metrics::GROWING_LINE_HEIGHT < body.top());

        let replacement = ["new"; GROWING_MAX_ROWS].join("\n");
        cx.update(|window, cx| field.set_text(replacement.clone(), window, cx));
        crate::test_support::settle(cx);
        cx.update(|window, cx| {
            assert!(field.focus_handle(cx).is_focused(window));
            assert!(!field.is_composing(window, cx));
            assert_eq!(field.text(cx).as_ref(), replacement);
            assert_eq!(field.selected_range(cx), 0..0);
        });
        assert_eq!(draft_bounds(cx, &field), manual);
    });
}

/// Scrolling away from the insertion point lets the user read earlier lines. Neither redraws, caret moves nor a
/// replacement from the dialog owner should undo that scroll. The next edit should reveal even the first line of
/// a box that extends past both ends of the viewport.
#[test]
fn a_dialog_keeps_the_users_scroll_until_the_next_edit() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (cx, field) = open_growing_field(cx);
        paste_rows(cx, &field, "row");
        let body = bounds(cx, "form-body");
        let manual = scroll_away_from_draft_end(cx, &field);
        let row = crate::theme::metrics::GROWING_LINE_HEIGHT;
        assert!(manual.top() + row < body.top(), "{manual:?} in {body:?}");
        crate::test_support::advance(cx, std::time::Duration::from_secs(1));
        redraw(cx);
        assert_eq!(draft_bounds(cx, &field), manual);
        let end = cx.update(|_, cx| field.selected_range(cx).end);
        keys(cx, "left");
        assert_eq!(cx.update(|_, cx| field.selected_range(cx).end), end - 1);
        assert_eq!(draft_bounds(cx, &field), manual);
        let at = point(manual.center().x, body.bottom() - px(2.));
        assert!(body.contains(&at) && manual.contains(&at));
        cx.simulate_click(at, Modifiers::none());
        crate::test_support::settle(cx);
        assert!(
            cx.update(|_, cx| field.caret_line(cx).0) < GROWING_MAX_ROWS - 1,
            "the click moved the caret"
        );
        assert_eq!(draft_bounds(cx, &field), manual);
        assert!(cx.update(|window, cx| field.focus_handle(cx).is_focused(window)));
        // Kit puts the caret at the start on set_text. Keep the same row count so layout alone can't account
        // for a change in what the dialog shows.
        cx.update(|window, cx| field.set_text(["new"; GROWING_MAX_ROWS].join("\n"), window, cx));
        redraw(cx);
        assert_eq!(cx.update(|_, cx| field.selected_range(cx)), 0..0);
        assert_eq!(draft_bounds(cx, &field), manual);
        keys(cx, "x");
        assert!(cx.update(|_, cx| field.text(cx).starts_with("xnew")));
        let edited = draft_bounds(cx, &field);
        assert!(
            edited.top() > manual.top() && (edited.top() - body.top()).abs() < row,
            "{edited:?} in {body:?}"
        );
    });
}

// ---- The content area -----------------------------------------------------------------------------------------------

/// Why this matters: on Linux the window holds GPUI Kit's frame and the window's own title bar, and a dialog capped
/// against the whole window covered the bar at its height limit and cast its shadow into the frame (templates measured
/// the launcher with Save as template's panel open on 2026-11-15: 24 pixels from the surface's edges). The old app
/// capped its dialogs against its page, which is the content area here. Where the layer manager centers the frame is
/// not checked here: no test window reports client decorations.
///
/// Specification, for the 1642 by 1076 window templates measured, with client decorations and the bar drawn (content
/// area 1600 by 1000): a frame with the launcher's flat margin is at most 1000 - 2 * 24 = 952 tall and 480 wide, so at
/// its limit it leaves 24 pixels of the content area above and below it; one without the flat margin keeps 5% of the
/// content area's height, 50 pixels, and is at most 900 tall.
#[test]
fn a_dialog_at_its_height_limit_fits_the_linux_content_area() {
    let area = linux_content_area();
    assert_eq!(area.size, size(px(1600.), px(1000.)), "the premise");
    let limits = frame_limits(area.size, None, true);
    assert_eq!(limits, size(px(480.), px(952.)));
    assert_eq!((area.size.height - limits.height) / 2., px(24.));
    assert_eq!(frame_limits(area.size, None, false).height, px(900.));
}

/// Why this matters: under a compositor's decorations and on macOS the content area is the whole window, so the
/// frame's caps must be exactly what they were when they were measured against the window.
///
/// Specification: in a 1000 by 800 window, the ordinary frame is at most 800 - 2 * 40 = 720 tall (5% of the height
/// above and below) and 480 wide; one asking for its own 1200-pixel width is held 20 pixels inside each side, at 960;
/// the launcher's flat margin gives 800 - 2 * 24 = 752.
#[test]
fn without_a_frame_the_dialog_limits_are_the_windows() {
    let window = size(px(1000.), px(800.));
    assert_eq!(frame_limits(window, None, false), size(px(480.), px(720.)));
    assert_eq!(frame_limits(window, Some(px(1200.)), false).width, px(960.));
    assert_eq!(frame_limits(window, None, true).height, px(752.));
}

/// An empty answers row under a lone notice would leave the footer taller below the notice than above it.
///
/// Specified: a frame with notices and no answers, note or lead draws its footer with the same space above the notices
/// as below them.
#[gpui::test]
fn a_footer_of_notices_alone_has_no_empty_answers_row(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        DialogFrame::new("bare", "Notices only", div().child("Body"), Vec::new())
            .notices(div().child(Button::new(
                "own-answer",
                "Own answer",
                HoverHelp::tooltip("The notices' own answer"),
                Role::Button,
            )))
            .into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(600.)));
    cx.run_until_parked();
    check(cx);

    let footer = bounds(cx, "bare-answers");
    let notices = bounds(cx, "bare-notices");
    // The footer's one-pixel rule along its top edge sits inside its bounds, above the padding.
    assert_eq!(
        notices.top() - footer.top() - px(1.),
        footer.bottom() - notices.bottom(),
        "the footer's padding is even around the notices: {notices:?} in {footer:?}"
    );
}

/// A frame with a body, one notice and one answer, its notices below the row when `below`: the bounds of its notices,
/// its answer and its body.
fn notices_layout(cx: &mut TestAppContext, below: bool) -> [gpui::Bounds<gpui::Pixels>; 3] {
    let cx = open(cx, move |_, _| {
        let frame = DialogFrame::new(
            "frame",
            "A dialog",
            div().child("Body"),
            vec![Button::new(
                "ok",
                "Continue",
                HoverHelp::tooltip("Go on"),
                Role::Button,
            )],
        )
        .notices(div().child("A refusal"));
        if below { frame.notices_below() } else { frame }.into_any_element()
    });
    [
        bounds(cx, "frame-notices"),
        bounds(cx, "ok"),
        bounds(cx, "frame-body"),
    ]
}

/// Reaching an answer can hide the start of its question. The warning between the
/// actions and the question must stay put even then.
#[gpui::test]
fn the_footer_band_stays_between_the_actions_and_the_scrolling_question(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        trash_question(40, true, Rc::default())
            .notices_below()
            .footer_band(
                div().debug_selector(|| "warning".into()).child("Warning"),
                false,
            )
            .into_any_element()
    });
    cx.simulate_resize(size(px(720.), px(400.)));
    redraw(cx);
    let band = bounds(cx, "warning");
    assert!(bounds(cx, "close").bottom() <= band.top());
    assert!(band.bottom() <= bounds(cx, "trash-notices").top());
    let start = bounds(cx, "line-0").top();
    keys(cx, "tab tab tab tab");
    assert_eq!(focused_id(cx).as_deref(), Some("q-submit"));
    assert!(bounds(cx, "line-0").top() < start, "the question scrolled");
    assert_eq!(bounds(cx, "warning"), band);
}

/// Settings pins the recipe editor's messages above its actions. Without `notices_below` the notices region sits above the
/// answers' row, and the body above both.
#[gpui::test]
fn notices_sit_above_the_answers_by_default(cx: &mut TestAppContext) {
    let [notices, answer, body] = notices_layout(cx, false);
    assert!(
        notices.bottom() <= answer.top(),
        "above the row: {notices:?} {answer:?}"
    );
    assert!(
        body.bottom() <= notices.top(),
        "the body stays above the footer"
    );
}

/// Why this matters: the old launcher kept what a press of its main action had to say (a refusal, the Replace warning,
/// the YOLO question) under its pinned actions row, and the frame drew it above the row until a side-by-side check
/// against the old app's pictures caught it. Specified: with `notices_below` the notices region sits under the answers'
/// row, still inside the pinned footer, with the body above both.
#[gpui::test]
fn notices_below_sit_under_the_answers(cx: &mut TestAppContext) {
    let [notices, answer, body] = notices_layout(cx, true);
    assert!(
        notices.top() >= answer.bottom(),
        "under the row: {notices:?} {answer:?}"
    );
    assert!(
        body.bottom() <= answer.top(),
        "the body stays above the footer"
    );
}
