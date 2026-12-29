//! Behavior tests for the layer manager, on GPUI's simulated platform: the modal dialog (its veil, its empty-space
//! rule, its main action and its dismissal hook), the refusal to open a layer once the user has moved on, subjects
//! and anchors, popovers and menus, the pill and the approval region drawn above every layer without being one (and a
//! layer raised above the region), and that the layer stack redraws only the root. How a tooltip lays out help in
//! paragraphs is tested beside the tooltip, in `layers/tooltip_tests.rs`.
//!
//! Each test opens its window through the shared harness ([`crate::test_support::open`]: GPUI Kit's `Root` around a
//! root view wired as the app's), drives it through simulated keys and clicks, so key bindings resolve as they do in
//! the app, and runs the harness's invariant checks after every step. The test of a session as a subject also serves
//! the helm client's fake, so the listings that do or do not prove the session gone are the ones the test pushes. The
//! rules come from `CONTRACT/keyboard-focus.md` and `crates/gui/farhelm-gui/src/layers/CONTRACT.md`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, Keystroke, Modifiers, MouseButton, ParentElement, Pixels, Render,
    StatefulInteractiveElement as _, Styled, TestAppContext, VisualTestContext, Window, div, point,
    prelude::FluentBuilder as _, px,
};

use crate::cache::{self, Cached};
use crate::components::{Button, HoverHelp, MenuItem, Role, TextInput, TextInputState, Tier};
use crate::focus::{self, Mark};
use crate::layers::{
    self, Anchor, Dialog, DialogPlacement, Dismissal, LayerId, Pill, PillId, PillPlacement,
    Popover, Subject,
};
use crate::prompt;
use crate::render_count;
use crate::test_support::{
    Panel, Thing, anchor_element, bounds, button, center, check, click, focused, focused_id,
    follow, frame, handle, is_open, keys, linux_content_area, linux_window, open, open_dialog,
    open_menu, question, rect, redraw, request_focus, settle,
};

// ---- Layers: a dialog is modal --------------------------------------------------------------------------------------

/// A dialog is modal: a click on the page behind it does nothing, because the veil takes it. And in a dialog R-K8WN2
/// lists as keeping focus (the launcher, the Stop, Restart, Replace and Delete questions), a click on its empty space
/// keeps focus on the control in use. So does a right press there: GPUI's own focus-on-press takes a press of any mouse
/// button, and once focused the dialog's container on a right press.
#[gpui::test]
fn the_page_behind_a_dialog_takes_no_clicks_and_empty_space_keeps_focus(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let counted = clicks.clone();
    let cx = open(cx, move |_, _| {
        let counted = counted.clone();
        Button::new(
            "behind",
            "Behind",
            HoverHelp::tooltip("A page control"),
            Role::Button,
        )
        .on_click(move |_, _, _| counted.set(counted.get() + 1))
        .into_any_element()
    });
    let behind = center(cx, "behind");
    let only = handle(cx);
    open_dialog(cx, vec![("only", only.clone())], &only);

    cx.simulate_click(behind, Modifiers::none());
    check(cx);
    assert_eq!(
        clicks.get(),
        0,
        "the click behind the dialog reached nothing"
    );

    let panel = match cx.debug_bounds("panel") {
        Some(bounds) => bounds,
        None => panic!("the dialog's panel was not drawn"),
    };
    cx.simulate_click(
        point(panel.left() + px(4.), panel.top() + px(4.)),
        Modifiers::none(),
    );
    check(cx);
    assert!(
        focused(cx, &only),
        "a click on the dialog's empty space kept focus on its control"
    );

    let empty = point(panel.left() + px(4.), panel.top() + px(4.));
    cx.simulate_mouse_down(empty, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(empty, MouseButton::Right, Modifiers::none());
    check(cx);
    assert!(
        focused(cx, &only),
        "a right press on the dialog's empty space kept focus on its control"
    );
}

/// A dialog R-K8WN2 does not list as keeping focus on an empty-space click (Rename, say) moves focus to the dialog
/// itself on such a click, as a click on a web dialog's background did, and Enter then presses its main action
/// (R-JM7S7, label text counts as empty space even when selectable). The rule is per
/// dialog: the test above covers a dialog that keeps focus, this one a dialog that does not.
#[gpui::test]
fn a_dialog_without_the_rule_takes_focus_on_an_empty_space_click(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let only = handle(cx);
    let container = handle(cx);
    let pressed = Rc::new(Cell::new(0));
    let (start, kept, record) = (only.clone(), container.clone(), pressed.clone());
    let opened = cx.update(move |window, cx| {
        let view = cx.new(|_| Panel {
            controls: vec![("only", start.clone())],
            shown: Rc::new(Cell::new(true)),
        });
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container: kept,
                start,
                subject: None,
                main_action: Some(Rc::new(move |_, _| record.set(record.get() + 1))),
                keeps_focus_on_empty_click: false,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    cx.run_until_parked();
    check(cx);
    assert!(opened.is_some(), "the premise: the dialog opened");
    assert!(focused(cx, &only), "the premise: its control has focus");

    let panel = match cx.debug_bounds("panel") {
        Some(bounds) => bounds,
        None => panic!("the dialog's panel was not drawn"),
    };
    cx.simulate_click(
        point(panel.left() + px(4.), panel.top() + px(4.)),
        Modifiers::none(),
    );
    check(cx);
    assert!(
        focused(cx, &container),
        "a click on the empty space of a dialog without the rule focused the dialog itself"
    );
    keys(cx, "enter");
    assert_eq!(
        pressed.get(),
        1,
        "Enter on the focused dialog pressed its main action"
    );
}

/// Why this matters: an editor whose save is in flight must not be dismissed, or the draft and the helm's refusal are
/// lost (the Rename editor: while a save is in flight, Escape does nothing). The editor's own view sees Escape only
/// while focus is inside it, not while the dialog itself holds focus after a click on its empty space, so the hook
/// belongs to the layer manager, which handles Escape there.
///
/// Specification: while a dialog's dismissal hook answers Stay, Escape leaves it open and focus where it was, both from
/// a control inside it and from the dialog itself holding focus, and the layer manager reports Escape as taken, so it
/// is not passed on; once the hook answers Close, Escape closes it.
#[gpui::test]
fn a_dialog_that_may_not_be_dismissed_ignores_escape(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let busy = Rc::new(Cell::new(true));
    let (only, container) = (handle(cx), handle(cx));
    let (start, kept, guard) = (only.clone(), container.clone(), busy.clone());
    let opened = cx.update(move |window, cx| {
        let view = cx.new(|_| Panel {
            controls: vec![("only", start.clone())],
            shown: Rc::new(Cell::new(true)),
        });
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container: kept,
                start,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: false,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: Some(Rc::new(move |_, _| {
                    if guard.get() {
                        Dismissal::Stay
                    } else {
                        Dismissal::Close
                    }
                })),
                placement: DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    cx.run_until_parked();
    check(cx);
    let Some(dialog) = opened else {
        panic!("the premise: the dialog opened");
    };
    assert!(focused(cx, &only), "the premise: its control has focus");
    keys(cx, "escape");
    assert!(is_open(cx, dialog), "Escape from its control left it open");
    assert!(focused(cx, &only), "and focus where it was");

    let panel = bounds(cx, "panel");
    cx.simulate_click(
        point(panel.left() + px(4.), panel.top() + px(4.)),
        Modifiers::none(),
    );
    check(cx);
    assert!(
        focused(cx, &container),
        "the premise: the dialog itself holds focus"
    );
    keys(cx, "escape");
    assert!(
        is_open(cx, dialog),
        "Escape from the dialog itself left it open"
    );
    assert!(
        cx.update(layers::dismiss_top),
        "the guarded dialog took Escape, so it goes on to nothing behind it"
    );

    busy.set(false);
    keys(cx, "escape");
    assert!(
        !is_open(cx, dialog),
        "once it may be dismissed, Escape closed it"
    );
}

/// Enter while the dialog itself, rather than one of its controls, has focus presses its enabled main action (R-JM7S7);
/// a held Enter does not.
#[gpui::test]
fn enter_on_the_dialog_itself_presses_its_main_action(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let pressed = Rc::new(Cell::new(0));
    let record = pressed.clone();
    let container = handle(cx);
    let kept = container.clone();
    cx.update(move |window, cx| {
        let view = cx.new(|_| Panel {
            controls: Vec::new(),
            shown: Rc::new(Cell::new(true)),
        });
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container: kept.clone(),
                start: kept,
                subject: None,
                main_action: Some(Rc::new(move |_, _| record.set(record.get() + 1))),
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    cx.run_until_parked();
    check(cx);
    assert!(
        focused(cx, &container),
        "the premise: the dialog itself has focus"
    );
    cx.simulate_event(KeyDownEvent {
        native_key: None,
        keystroke: Keystroke::parse("enter").unwrap(),
        is_held: true,
        prefer_character_input: false,
    });
    assert_eq!(pressed.get(), 0, "a held Enter did not press it");
    keys(cx, "enter");
    assert_eq!(pressed.get(), 1, "Enter pressed the main action");
}

// ---- Accessibility focus and input before recovery -----------------------------------------------------------------

/// Exercise the platform handler while the frame that registered it is still current. The input method can
/// commit without a key or take a key itself, in which case Farhelm must see the press for input accounting
/// but its keystroke interceptor never runs. The mark distinguishes those two paths.
fn commit_text(window: &mut Window, cx: &mut App, consumed_key: bool) -> bool {
    let before = Mark::take(cx);
    if consumed_key {
        window.dispatch_event(
            gpui::PlatformInput::ImeConsumedKey(gpui::ImeConsumedKeyEvent { is_held: false }),
            cx,
        );
    }
    let delivered = window.driver_insert_text(if consumed_key { "語" } else { "日本" }, cx);
    assert_eq!(Mark::take(cx) != before, consumed_key);
    delivered
}

/// The covered field stays in the accessibility tree. Keep its state across redraws so the test can
/// inspect the field that received the original request even after the layer closes.
fn page_editor(
    field: &RefCell<Option<TextInputState>>,
    window: &mut Window,
    cx: &mut App,
) -> TextInput {
    let mut field = field.borrow_mut();
    let state = field.get_or_insert_with(|| TextInputState::new(window, cx));
    TextInput::new(
        "page-field",
        state,
        "Page",
        HoverHelp::tooltip("Page field"),
    )
}

/// A real Kit editor installs the platform input handler only in the frame where it has focus.
struct EditingDialog(TextInputState);

impl Render for EditingDialog {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(300.)).child(TextInput::new(
            "dialog-field",
            &self.0,
            "Draft",
            HoverHelp::tooltip("Dialog field"),
        ))
    }
}

/// A request for the page during composition must leave the marked text in the dialog intact. Both
/// keyless and key-driven commits must still edit the draft. Waiting for recovery before sending text
/// would miss the frame where GPUI used to install the covered editor's input handler.
#[gpui::test]
fn a_rejected_focus_keeps_composition_in_the_dialog(cx: &mut TestAppContext) {
    let field = Rc::new(RefCell::new(None));
    let drawn = field.clone();
    let cx = open(cx, move |window, cx| {
        page_editor(&drawn, window, cx).into_any_element()
    });
    cx.simulate_accessibility_activation();
    let page = field.borrow().clone().unwrap();
    let draft = cx.update(TextInputState::new);
    let dialog = cx
        .update(|window, cx| {
            let view = cx.new(|_| EditingDialog(draft.clone()));
            layers::open_dialog(
                Dialog {
                    view: view.into(),
                    container: cx.focus_handle(),
                    start: draft.focus_handle(cx),
                    subject: None,
                    main_action: None,
                    keeps_focus_on_empty_click: true,
                    returns_to: focus::ReturnTo::Opener,
                    on_dismiss: None,
                    placement: DialogPlacement::Centered,
                    dismiss_on_outside_press: false,
                },
                &Mark::take(cx),
                window,
                cx,
            )
        })
        .unwrap();
    settle(cx);
    for consumed in [false, true] {
        cx.update(|window, cx| {
            assert!(draft.focus_handle(cx).is_focused(window));
            draft.compose_for_test(Some("仮"), window, cx);
            assert!(draft.is_composing(window, cx));
            window.simulate_accessibility_focus("Page", cx);
            assert!(draft.is_composing(window, cx), "before redraw");
            // Register the input handler for the resulting focus without letting deferred recovery run.
            window.draw(cx).clear(cx);
            assert!(draft.is_composing(window, cx));
            assert!(commit_text(window, cx, consumed));
            assert_eq!(
                draft.text(cx).as_ref(),
                if consumed { "日本語" } else { "日本" }
            );
            assert!(page.text(cx).is_empty());
        });
        settle(cx);
    }
    cx.update(|window, cx| {
        layers::close(dialog, window, cx);
        window.simulate_accessibility_focus("Page", cx);
        assert!(page.focus_handle(cx).is_focused(window));
    });
    settle(cx);
    cx.update(|window, cx| {
        assert!(page.focus_handle(cx).is_focused(window));
        assert!(commit_text(window, cx, false));
        assert!(commit_text(window, cx, true));
        assert_eq!(page.text(cx).as_ref(), "日本語");
    });
    settle(cx);
}

/// On Linux the opener takes focus on mouse down, and so can its enclosing row. Neither may do so
/// while its menu or anchored question stays up. Exercise both ways text can arrive before release,
/// when even a momentary escape could route it to the page. Release toggles only the menu.
#[gpui::test]
fn a_menu_and_a_question_keep_input_off_the_page_until_release(cx: &mut TestAppContext) {
    let field = Rc::new(RefCell::new(None));
    let anchor = Rc::new(RefCell::new(None));
    let menu = Rc::new(Cell::new(None));
    let opener = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let row = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let (drawn, out, toggle, button_focus) =
        (field.clone(), anchor.clone(), menu.clone(), opener.clone());
    let cx = open(cx, move |window, cx| {
        let at = Anchor::for_element("opener-anchor", window, cx);
        out.replace(Some(at.clone()));
        let toggle = toggle.clone();
        let control = button("opener", &button_focus).on_click(move |_, window, cx| {
            if let Some(id) = toggle.take() {
                layers::close(id, window, cx);
            }
        });
        div()
            .flex()
            .flex_col()
            .w(px(260.))
            .child(page_editor(&drawn, window, cx))
            .child(focus::track(
                div().relative().child(control).child(at.track()),
                &row,
                focus::OnPress::Focus,
            ))
            .into_any_element()
    });
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    cx.simulate_accessibility_activation();
    redraw(cx);
    let page = field.borrow().clone().unwrap();
    let anchor = anchor.borrow().clone().unwrap();
    let position = center(cx, "opener");
    cx.simulate_mouse_move(position, None, Modifiers::none());
    click(cx, "opener");
    assert!(
        focused(cx, &opener),
        "an ordinary Linux press focuses the opener"
    );
    for question_open in [false, true] {
        assert!(focused(cx, &opener));
        let id = if question_open {
            let id = cx
                .update(|window, cx| {
                    prompt::ask_anchored(
                        question("alpha"),
                        anchor.clone(),
                        None,
                        &Mark::take(cx),
                        |_, _, _| panic!("deleted"),
                        window,
                        cx,
                    )
                })
                .unwrap();
            settle(cx);
            assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
            id
        } else {
            let item = handle(cx);
            let id = open_menu(cx, anchor.clone(), vec![("item", item.clone())]);
            assert!(focused(cx, &item));
            menu.set(Some(id));
            id
        };
        let inside = crate::test_support::focused_handle(cx);
        assert_eq!(center(cx, "opener"), position);
        let [down, up] = crate::test_support::click_at(position);
        cx.update(|window, cx| {
            assert!(window.dispatch_event(down, cx).default_prevented);
            assert!(layers::is_open(id, window, cx) && inside.is_focused(window));
            for consumed in [false, true] {
                window.simulate_accessibility_focus("Page", cx);
                assert!(inside.is_focused(window), "before redraw");
                window.draw(cx).clear(cx);
                assert!(!commit_text(window, cx, consumed));
                assert!(page.text(cx).is_empty());
                assert!(inside.is_focused(window));
            }
        });
        settle(cx);
        assert!(is_open(cx, id) && focused(cx, &inside));
        cx.update(|window, cx| {
            window.dispatch_event(up, cx);
        });
        settle(cx);
        assert_eq!(is_open(cx, id), question_open);
        if question_open {
            assert!(focused(cx, &inside));
            keys(cx, "escape");
        }
        assert!(focused(cx, &opener));
    }
}

/// The parent stays part of the menu when the child takes focus. A check against only the top
/// container would reject a screen reader's return to the trigger along with requests for the page.
#[gpui::test]
fn a_screen_reader_can_move_between_a_submenu_and_its_parent(cx: &mut TestAppContext) {
    let (cx, _, _, anchor) = card_over_page(cx);
    cx.simulate_accessibility_activation();
    // Reuse the pill's anchored button as the trigger inside the parent popover.
    let controls = PillPage {
        before: handle(cx),
        pill: handle(cx),
        after: handle(cx),
        anchor: Rc::default(),
    };
    let parent = cx
        .update(|window, cx| {
            let view = cx.new(|_| PillDialog {
                page: controls.clone(),
            });
            layers::open_popover(
                Popover::menu(view, cx.focus_handle(), anchor, controls.pill.clone()),
                &Mark::take(cx),
                window,
                cx,
            )
        })
        .unwrap();
    settle(cx);
    assert!(focused(cx, &controls.pill));
    let item = handle(cx);
    let trigger = controls.anchor.borrow().clone().unwrap();
    let child = open_menu(cx, trigger.submenu(), vec![("child", item.clone())]);
    assert!(focused(cx, &item));
    cx.update(|window, cx| {
        window.simulate_accessibility_focus("pill", cx);
        assert!(controls.pill.is_focused(window));
        window.simulate_accessibility_focus("page", cx);
        assert!(controls.pill.is_focused(window));
        window.simulate_accessibility_focus("child", cx);
        assert!(item.is_focused(window));
    });
    settle(cx);
    assert!(is_open(cx, parent) && is_open(cx, child));
}

/// A rejected request and Enter can arrive together. Neither the requested command nor the question's
/// destructive default was chosen. A later deliberate Enter must still work, as must the page command
/// once the question has closed.
#[gpui::test]
fn a_rejected_focus_does_not_activate_either_button(cx: &mut TestAppContext) {
    let page = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let presses = Rc::new(Cell::new(0));
    let (drawn, count) = (page.clone(), presses.clone());
    let cx = open(cx, move |_, _| {
        let count = count.clone();
        button("page", &drawn)
            .on_click(move |_, _, _| count.set(count.get() + 1))
            .into_any_element()
    });
    cx.simulate_accessibility_activation();
    let confirmations = Rc::new(Cell::new(0));
    let count = confirmations.clone();
    let dialog = cx
        .update(|window, cx| {
            prompt::ask(
                question("alpha"),
                None,
                &Mark::take(cx),
                move |_, _, _| count.set(count.get() + 1),
                window,
                cx,
            )
        })
        .unwrap();
    // Arm the answer first so its own first-frame guard cannot account for the refusal.
    crate::test_support::show_next_frame(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let answer = crate::test_support::focused_handle(cx);
    let request_and_enter =
        |expected: &FocusHandle, again: Option<&str>, window: &mut Window, cx: &mut App| {
            window.simulate_accessibility_focus("page", cx);
            if let Some(label) = again {
                window.simulate_accessibility_focus(label, cx);
            }
            assert!(expected.is_focused(window));
            // Test mode draws dirty windows as soon as effects drain. Queue the next window update
            // ahead of that draw to model separate native callbacks arriving before one frame.
            window.defer(cx, |window, cx| {
                window.dispatch_keystroke(Keystroke::parse("enter").unwrap(), cx);
            });
        };
    // An accepted request for the already focused button is a no-op. It must not
    // expose that same destructive answer to Enter.
    for again in [None, Some("Delete")] {
        cx.update(|window, cx| request_and_enter(&answer, again, window, cx));
        held(cx, "enter");
        crate::test_support::release(cx, "enter");
        assert_eq!((presses.get(), confirmations.get()), (0, 0));
        assert!(is_open(cx, dialog) && focused(cx, &answer));
    }
    // A refusal without a racing key must expire on its own.
    cx.update(|window, cx| window.simulate_accessibility_focus("page", cx));
    settle(cx);
    keys(cx, "enter");
    assert_eq!(confirmations.get(), 1);
    assert!(!is_open(cx, dialog));
    cx.update(|window, cx| request_and_enter(&page, None, window, cx));
    crate::test_support::release(cx, "enter");
    assert_eq!(presses.get(), 1);
}

/// A real handoff to Cancel, unlike a repeated request for the current answer, must
/// let the user activate the new control even before the next frame settles.
#[gpui::test]
fn moving_to_cancel_after_rejection_allows_enter(cx: &mut TestAppContext) {
    let (cx, _, _, _) = card_over_page(cx);
    cx.simulate_accessibility_activation();
    // Returning to Cancel also counts. Comparing only the final handle would swallow Enter.
    for (round_trip, key) in [(false, "enter"), (true, "enter"), (true, "escape")] {
        let id = ask_delete(cx, question("alpha"));
        crate::test_support::show_next_frame(cx);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        if round_trip {
            cx.update(|window, cx| window.simulate_accessibility_focus("Cancel", cx));
            settle(cx);
            assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        }
        cx.update(|window, cx| {
            let before = window.focused(cx).unwrap();
            window.simulate_accessibility_focus("page", cx);
            assert!(before.is_focused(window));
            if round_trip {
                window.simulate_accessibility_focus("Delete", cx);
                assert!(!before.is_focused(window));
            }
            window.simulate_accessibility_focus("Cancel", cx);
            assert_eq!(before.is_focused(window), round_trip);
            window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
        });
        crate::test_support::release(cx, key);
        assert!(!is_open(cx, id));
    }
}

// ---- "The user moved on" ---------------------------------------------------------------------------------------------

/// Things the user did not start never open over what they are doing: a layer asked for with a mark the user has moved
/// on from does not open.
#[gpui::test]
fn a_layer_does_not_open_once_the_user_moved_on(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let mark = cx.update(|_, cx| Mark::take(cx));
    keys(cx, "x");
    let start = handle(cx);
    let opened = cx.update(|window, cx| {
        let view = cx.new(|_| Panel {
            controls: Vec::new(),
            shown: Rc::new(Cell::new(true)),
        });
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container: start.clone(),
                start,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    assert_eq!(opened, None, "the user moved on, so nothing opened");
    assert!(!cx.update(|window, cx| layers::any_open(window, cx)));
}

// ---- Layers: subjects, anchors, popovers -----------------------------------------------------------------------------

/// A dialog closes when the thing it is about is gone, even though nobody closed it (R-2805S: nothing closes it "except
/// when the thing it is about is gone"), and focus leaves with it.
#[gpui::test]
fn a_dialog_closes_when_its_subject_is_gone(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    let thing = cx.update(|_, cx| {
        cx.new(|_| Thing {
            name: "alpha".into(),
        })
    });
    let start = handle(cx);
    let subject = Subject::of(&thing);
    let id = cx.update(|window, cx| {
        let view = cx.new(|_| Panel {
            controls: vec![("only", start.clone())],
            shown: Rc::new(Cell::new(true)),
        });
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container: cx.focus_handle(),
                start,
                subject: Some(subject),
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    cx.run_until_parked();
    check(cx);
    let Some(id) = id else {
        panic!("the dialog did not open")
    };

    drop(thing);
    cx.run_until_parked();
    check(cx);
    assert!(!is_open(cx, id), "the dialog closed with its subject");
}

/// A popover is anchored to an element, not to coordinates: when the element moves, the popover is drawn below it in
/// the same frame; when the element is no longer drawn, the popover closes (R-MRDFC). A press outside
/// closes it, but a press on its own anchor is left to the anchor, so a toggle cannot close and reopen it in one click.
#[gpui::test]
fn a_popover_follows_its_anchor_and_closes_when_the_anchor_is_gone(cx: &mut TestAppContext) {
    let pushed_down = Rc::new(Cell::new(false));
    let anchor_shown = Rc::new(Cell::new(true));
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let (down, shown, out) = (
        pushed_down.clone(),
        anchor_shown.clone(),
        anchor_out.clone(),
    );
    let cx = open(cx, move |window, cx| {
        let mut column = div().flex().flex_col();
        // Above the anchor, so the menu below the anchor never covers it.
        column = column.child(div().debug_selector(|| "elsewhere".into()).size(px(40.)));
        if down.get() {
            column = column.child(div().h(px(60.)));
        }
        if shown.get() {
            let anchor = Anchor::for_element("opener-anchor", window, cx);
            out.replace(Some(anchor.clone()));
            // The anchor has content before its tracker, as a real one does (a button), so a tracker that is not
            // pinned to the anchor's corner would record the wrong place.
            column = column.child(
                div()
                    .relative()
                    .debug_selector(|| "opener".into())
                    .w(px(80.))
                    .child(div().h(px(24.)))
                    .child(anchor.track()),
            );
        }
        column.into_any_element()
    });
    let item = handle(cx);
    let anchor = || anchor_out.borrow().clone().unwrap();
    let id = open_menu(cx, anchor(), vec![("item", item.clone())]);
    let first = cx.debug_bounds("menu").unwrap();
    let opener = cx.debug_bounds("opener").unwrap();
    assert_eq!(
        (first.top(), first.left()),
        (opener.bottom() + px(4.), opener.left()),
        "the menu sits just below its anchor, aligned with it: {first:?} under {opener:?}"
    );

    pushed_down.set(true);
    redraw(cx);
    let moved = cx.debug_bounds("menu").unwrap();
    let opener = cx.debug_bounds("opener").unwrap();
    assert!(is_open(cx, id), "moving the anchor does not close the menu");
    assert_eq!(
        moved.top() - first.top(),
        px(60.),
        "the menu moved with its anchor in the same frame"
    );
    assert!(moved.top() >= opener.bottom());

    click(cx, "opener");
    assert!(
        is_open(cx, id),
        "a press on the anchor itself is left to the anchor"
    );
    click(cx, "elsewhere");
    assert!(!is_open(cx, id), "a press outside closed the menu");

    let id = open_menu(cx, anchor(), vec![("item", item.clone())]);
    anchor_shown.set(false);
    redraw(cx);
    assert!(
        !is_open(cx, id),
        "the menu closed when its anchor was no longer drawn"
    );
}

/// Why this matters: a session's menu stays open while its row scrolls out of the list, and the row's button is still
/// drawn there, unseen, under the controls next to the list. The press exemption that lets the button toggle its own
/// menu covered that hidden part too, so a click on such a control ran it and left the menu open over the page.
///
/// What: a menu button in a clipped box, with another control right under the box. With the button in view, a click on
/// it closes its menu and does not reopen it. With its lower half scrolled out under the control, a click on the half
/// in view still does, and a click on the control over the other half runs the control and closes the menu. So does a
/// click there once the button is scrolled out whole.
#[gpui::test]
fn a_press_on_a_control_over_the_anchors_hidden_part_closes_the_menu(cx: &mut TestAppContext) {
    // The box is 60 high, so the 24-high button is in view at 20, half out at 48 and gone at 60.
    let top = Rc::new(Cell::new(20.));
    let menu = Rc::new(Cell::new(None::<LayerId>));
    let opened = Rc::new(Cell::new(0));
    let presses = Rc::new(Cell::new(0));
    let (scrolled, shown, opens, ran) =
        (top.clone(), menu.clone(), opened.clone(), presses.clone());
    let cx = open(cx, move |window, cx| {
        let drawn = Rc::new(RefCell::new(None));
        let button = anchor_element("menu-button", &drawn, window, cx);
        let anchor = drawn.take().expect("the element made its anchor");
        let (shown, opens, ran) = (shown.clone(), opens.clone(), ran.clone());
        let button = button
            .id("menu-button")
            .absolute()
            .top(px(scrolled.get()))
            .on_click(move |_, window, cx| {
                if let Some(id) = shown.get().filter(|id| layers::is_open(*id, window, cx)) {
                    return layers::close(id, window, cx);
                }
                opens.set(opens.get() + 1);
                let start = cx.focus_handle();
                let view = cx.new(|_| Panel {
                    controls: vec![("item", start.clone())],
                    shown: Rc::new(Cell::new(true)),
                });
                let popover = Popover::menu(view, cx.focus_handle(), anchor.clone(), start);
                let mark = Mark::take(cx);
                shown.set(layers::open_popover(popover, &mark, window, cx));
            });
        div()
            .child(
                div()
                    .relative()
                    .w(px(80.))
                    .h(px(60.))
                    .overflow_hidden()
                    .child(button),
            )
            .child(
                div()
                    .id("neighbor")
                    .debug_selector(|| "neighbor".into())
                    .size(px(24.))
                    .on_click(move |_, _, _| ran.set(ran.get() + 1)),
            )
            .into_any_element()
    });
    // Open the menu with the button in view, then scroll the button to `to`. The menu follows it and stays open.
    let open_then_scroll = |cx: &mut VisualTestContext, to: f32| {
        top.set(20.);
        redraw(cx);
        click(cx, "menu-button");
        let id = menu.get().expect("the click opened the menu");
        assert!(is_open(cx, id), "the premise: the click opened the menu");
        top.set(to);
        redraw(cx);
        assert!(
            is_open(cx, id),
            "the menu stays open while its button moves"
        );
        id
    };

    for in_view in [20., 48.] {
        let id = open_then_scroll(cx, in_view);
        let before = opened.get();
        let (button, neighbor) = (bounds(cx, "menu-button"), bounds(cx, "neighbor"));
        let at = button.origin + point(px(10.), px(6.));
        assert!(
            button.contains(&at) && at.y < neighbor.top(),
            "the premise: the click is on the button's part in view, {button:?} above {neighbor:?}"
        );
        cx.simulate_click(at, Modifiers::none());
        settle(cx);
        assert!(!is_open(cx, id), "the button closed its menu, at {in_view}");
        assert_eq!(opened.get(), before, "the same click did not reopen it");
    }

    for hidden in [48., 60.] {
        let id = open_then_scroll(cx, hidden);
        let (button, neighbor) = (bounds(cx, "menu-button"), bounds(cx, "neighbor"));
        let at = point(neighbor.left() + px(10.), neighbor.top() + px(6.));
        assert!(
            button.contains(&at) && neighbor.contains(&at),
            "the premise: the click is over the button's hidden part, {button:?} under {neighbor:?}"
        );
        let before = (presses.get(), opened.get());
        cx.simulate_click(at, Modifiers::none());
        settle(cx);
        assert_eq!(presses.get(), before.0 + 1, "the control ran, at {hidden}");
        assert_eq!(opened.get(), before.1, "the hidden button did not");
        assert!(!is_open(cx, id), "and the menu closed, at {hidden}");
    }
}

/// Escape closes only the topmost layer: a menu open over a dialog closes, and the dialog stays.
#[gpui::test]
fn escape_closes_a_menu_over_a_dialog_and_leaves_the_dialog(cx: &mut TestAppContext) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let out = anchor_out.clone();
    let cx = open(cx, move |window, cx| {
        anchor_element("opener", &out, window, cx).into_any_element()
    });
    let only = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    let item = handle(cx);
    let anchor = anchor_out.borrow().clone().unwrap();
    let menu = open_menu(cx, anchor, vec![("item", item)]);
    keys(cx, "escape");
    assert!(!is_open(cx, menu), "Escape closed the menu");
    assert!(is_open(cx, dialog), "and left the dialog under it");
    assert!(focused(cx, &only), "focus went back into the dialog");
}

/// R-KR9GC: "Inside a dialog or menu focus stays inside." With a menu open over the page, Tab and Shift+Tab move
/// between the menu's items and never out to the page behind it, which would leave the menu open with nothing of it
/// focused.
#[gpui::test]
fn tab_stays_inside_an_open_menu(cx: &mut TestAppContext) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let page = Rc::new(RefCell::new(None::<FocusHandle>));
    let (out, drawn) = (anchor_out.clone(), page.clone());
    let cx = open(cx, move |window, cx| {
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(drawn.borrow().clone().map(|focus| button("page", &focus)))
            .child(anchor_element("opener", &out, window, cx))
            .into_any_element()
    });
    let behind = handle(cx);
    page.replace(Some(behind.clone()));
    redraw(cx);
    let (first, second) = (handle(cx), handle(cx));
    let anchor = anchor_out.borrow().clone().unwrap();
    open_menu(
        cx,
        anchor,
        vec![("first", first.clone()), ("second", second.clone())],
    );
    assert!(
        focused(cx, &first),
        "the premise: the menu starts on its first item"
    );

    for _ in 0..3 {
        keys(cx, "tab");
        assert!(
            !focused(cx, &behind),
            "Tab never reaches the page behind the menu"
        );
    }
    assert!(
        focused(cx, &second),
        "three Tabs over two items land on the second"
    );
    keys(cx, "shift-tab");
    assert!(focused(cx, &first), "Shift+Tab moves back inside the menu");
}

/// The input a cached view draws: a stand-in for a store entry.
struct Source(String);

/// Opening and closing a layer redraws the root that draws the overlay, never a cached view under it: the layer stack
/// notifies only the root (R-KDK16). A cached view on the page is the witness: a
/// whole-window refresh would re-render it.
///
/// A focus move refreshes the whole window in GPUI whatever the layer manager does (R-J71VR), so the dialog here starts
/// on a control that already has focus: opening and closing it then moves no focus, and any redraw of the cached view
/// could only come from the layer stack. That control is on an approval card, the one place outside an open dialog
/// where focus may stay (R-XBPQ5); from the page it would be moved into the dialog.
#[gpui::test]
fn opening_and_closing_a_layer_redraws_only_the_root(cx: &mut TestAppContext) {
    type Row = Cached<Source, String>;
    let row: Rc<RefCell<Option<Entity<Row>>>> = Rc::new(RefCell::new(None));
    let drawn_row = row.clone();
    let cx = open(cx, move |_, _| {
        let mut size = gpui::StyleRefinement::default();
        size.size.width = Some(px(200.).into());
        size.size.height = Some(px(20.).into());
        div()
            .children(
                drawn_row
                    .borrow()
                    .as_ref()
                    .map(|row| cache::element(row, size)),
            )
            .into_any_element()
    });
    let made = cx.update(|_, cx| {
        let source = cx.new(|_| Source("a row".into()));
        cx.new(|cx| {
            Cached::new(
                "row",
                source,
                |source: &Source| source.0.clone(),
                |text, _, _| div().child(text.clone()).into_any_element(),
                cx,
            )
        })
    });
    row.replace(Some(made));
    let on_card = install_card(cx, top_right()).allow;
    request_focus(cx, &on_card);
    assert!(
        focused(cx, &on_card),
        "the premise: the card's button has focus"
    );

    cx.update(|_, cx| render_count::reset(cx));
    let start = on_card.clone();
    let id = cx.update(move |window, cx| {
        let view = cx.new(|_| Panel {
            controls: Vec::new(),
            shown: Rc::new(Cell::new(true)),
        });
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view: view.into(),
                container: cx.focus_handle(),
                start,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: layers::DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
    });
    settle(cx);
    let Some(id) = id else {
        panic!("the dialog did not open")
    };
    assert!(focused(cx, &on_card), "the premise: opening moved no focus");
    assert!(
        cx.update(|_, cx| render_count::count("scene", cx)) > 0,
        "the premise: the root redrew to draw the dialog"
    );
    cx.update(|window, cx| layers::close(id, window, cx));
    cx.run_until_parked();
    check(cx);
    assert!(!is_open(cx, id));
    assert!(focused(cx, &on_card), "the premise: closing moved no focus");
    assert_eq!(
        cx.update(|_, cx| render_count::count("row", cx)),
        0,
        "opening and closing the dialog redrew no cached view"
    );
}

// ---- Layers: a dialog's placement and an outside press ---------------------------------------------------------------

/// A dialog's content taller than the window that, like a dialog with a scrolling list, can shrink to the room it is
/// given (`flex_1` and `min_h_0`): what the top placement's height cap is for.
struct TallPanel {
    control: FocusHandle,
}

impl Render for TallPanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "panel".into())
            .w(px(300.))
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(button("only", &self.control))
            .child(div().flex_none().h(px(4000.)))
    }
}

/// What a test of a dialog's options holds on to: the window, the dialog's layer, the page opener's and the dialog
/// control's focus handles, how many presses the page's corner button got, and an anchor on the page for a menu.
struct OptionDialog<'a> {
    cx: &'a mut VisualTestContext,
    dialog: LayerId,
    opener: FocusHandle,
    only: FocusHandle,
    corner_presses: Rc<Cell<usize>>,
    menu_anchor: Anchor,
}

/// Which content a test dialog draws.
#[derive(Clone, Copy)]
enum Tall {
    /// One control.
    No,
    /// Taller than the window, but able to shrink to the room it gets ([`TallPanel`]).
    Shrinking,
}

/// A dialog's placement and whether an outside press dismisses it ([`Dialog::placement`] and
/// [`Dialog::dismiss_on_outside_press`]), as a test opens it.
type Options = (DialogPlacement, bool);

/// Every dialog's ordinary form: centered, and an outside press does nothing.
const ORDINARY: Options = (DialogPlacement::Centered, false);

/// The quick switcher's form: near the top, and an outside press dismisses it.
const SWITCHER: Options = (DialogPlacement::Top, true);

/// Open a dialog over a page whose opener button holds focus, with `options`, its one control `only` starting focused,
/// and `guard` as its dismissal hook; `tall` makes its content taller than the window. The page also has a button in its
/// bottom-left corner that counts presses (`page-corner`) and an anchor for a menu at its top left.
fn open_option_dialog(
    cx: &mut TestAppContext,
    options: Options,
    guard: Option<layers::DismissHook>,
    tall: Tall,
) -> OptionDialog<'_> {
    let page: Rc<RefCell<Option<FocusHandle>>> = Rc::new(RefCell::new(None));
    let presses = Rc::new(Cell::new(0));
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let (drawn, counted, out) = (page.clone(), presses.clone(), anchor_out.clone());
    let cx = open(cx, move |window, cx| {
        let counted = counted.clone();
        div()
            .size_full()
            .child(anchor_element("menu-anchor", &out, window, cx))
            .children(drawn.borrow().clone().map(|focus| button("opener", &focus)))
            .child(
                div().absolute().bottom_0().left_0().child(
                    Button::new(
                        "page-corner",
                        "Corner",
                        HoverHelp::tooltip("A page control"),
                        Role::Button,
                    )
                    .on_click(move |_, _, _| counted.set(counted.get() + 1)),
                ),
            )
            .into_any_element()
    });
    let opener = handle(cx);
    page.replace(Some(opener.clone()));
    redraw(cx);
    keys(cx, "tab");
    assert!(focused(cx, &opener), "the premise: the opener holds focus");
    let (only, container) = (handle(cx), handle(cx));
    let (start, kept) = (only.clone(), container.clone());
    let opened = cx.update(move |window, cx| {
        let view: gpui::AnyView = match tall {
            Tall::Shrinking => cx
                .new(|_| TallPanel {
                    control: start.clone(),
                })
                .into(),
            Tall::No => cx
                .new(|_| Panel {
                    controls: vec![("only", start.clone())],
                    shown: Rc::new(Cell::new(true)),
                })
                .into(),
        };
        let mark = Mark::take(cx);
        layers::open_dialog(
            Dialog {
                view,
                container: kept,
                start,
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: false,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: guard,
                placement: options.0,
                dismiss_on_outside_press: options.1,
            },
            &mark,
            window,
            cx,
        )
    });
    cx.run_until_parked();
    check(cx);
    let Some(dialog) = opened else {
        panic!("the premise: the dialog opened");
    };
    let menu_anchor = anchor_out
        .borrow()
        .clone()
        .expect("the page drew its menu anchor");
    OptionDialog {
        cx,
        dialog,
        opener,
        only,
        corner_presses: presses,
        menu_anchor,
    }
}

/// The old quick switcher sat near the top of the window rather than centered, so it did not jump as its result list
/// grew, and never grew past three quarters of the window (`.quick-switcher-backdrop` at the reference commit).
/// Specified: a dialog opened with the top placement is centered across, its top `min(12% of the window height, 80 px)`
/// from the window's top (80 px in a tall window, 12% in a short one), and a content taller than the window is held to
/// 75% of the window's height.
#[gpui::test]
fn a_dialog_placed_at_the_top_sits_near_the_top_and_is_capped(cx: &mut TestAppContext) {
    let cx = open_option_dialog(cx, SWITCHER, None, Tall::Shrinking).cx;
    let viewport = cx.update(|window, _| window.viewport_size());
    let panel = bounds(cx, "panel");
    assert!(
        viewport.height * 0.12 > px(80.),
        "the premise: a tall window, where the 80 px bound applies"
    );
    assert_eq!(panel.top(), px(80.), "its top: {panel:?} in {viewport:?}");
    assert_eq!(
        panel.left(),
        viewport.width - panel.right(),
        "centered across: {panel:?}"
    );
    assert!(
        panel.size.height <= viewport.height * 0.75 && panel.size.height > px(100.),
        "its height is held to 75% of the window's: {panel:?} in {viewport:?}"
    );
    cx.simulate_resize(gpui::size(px(800.), px(400.)));
    crate::test_support::settle(cx);
    let panel = bounds(cx, "panel");
    assert_eq!(
        panel.top(),
        px(48.),
        "in a 400 px window, 12% of its height: {panel:?}"
    );
    assert!(
        panel.size.height <= px(300.),
        "and still at most 75% of it: {panel:?}"
    );
}

/// The same dialog centered, for contrast: the default placement is unchanged. Specified: its top and bottom margins
/// are equal.
#[gpui::test]
fn a_dialog_placed_by_default_is_centered(cx: &mut TestAppContext) {
    let cx = open_option_dialog(cx, ORDINARY, None, Tall::No).cx;
    let viewport = cx.update(|window, _| window.viewport_size());
    let panel = bounds(cx, "panel");
    assert_eq!(
        panel.top(),
        viewport.height - panel.bottom(),
        "centered top to bottom: {panel:?}"
    );
}

/// The old quick switcher closed on a press outside it. Specified: with the option, a press on the veil outside the
/// dialog closes it, as Escape would, returning focus to its opener, and the page control under the press never sees
/// it (the veil takes it); a press inside the dialog leaves it open.
#[gpui::test]
fn a_press_outside_a_dialog_that_asks_for_it_dismisses_it(cx: &mut TestAppContext) {
    let OptionDialog {
        cx,
        dialog,
        opener,
        only,
        corner_presses,
        ..
    } = open_option_dialog(cx, SWITCHER, None, Tall::No);
    assert!(
        focused(cx, &only),
        "the premise: focus starts in the dialog"
    );
    click(cx, "panel");
    assert!(
        is_open(cx, dialog),
        "a press inside the dialog left it open"
    );
    click(cx, "page-corner");
    assert!(!is_open(cx, dialog), "a press outside closed it");
    assert!(
        focused(cx, &opener),
        "focus went back to the opener, as for Escape"
    );
    assert_eq!(
        corner_presses.get(),
        0,
        "the page control under the press never saw it"
    );
}

/// A press inside a menu opened over such a dialog is outside the dialog too, but it is the menu's: dismissing from
/// the dialog's handler would close the top layer, the menu, before its item could take the press. Specified: with a
/// menu open over a dialog that closes on an outside press, a press on the menu's item, drawn outside the dialog,
/// leaves both open.
#[gpui::test]
fn a_press_in_a_menu_over_the_dialog_is_the_menus(cx: &mut TestAppContext) {
    let OptionDialog {
        cx,
        dialog,
        menu_anchor,
        ..
    } = open_option_dialog(cx, SWITCHER, None, Tall::No);
    let item = handle(cx);
    let menu = open_menu(cx, menu_anchor, vec![("item", item)]);
    let (item_box, panel) = (bounds(cx, "item"), bounds(cx, "panel"));
    assert!(
        !panel.intersects(&item_box),
        "the premise: the item is drawn outside the dialog"
    );
    click(cx, "item");
    assert!(is_open(cx, menu), "the menu stayed open");
    assert!(is_open(cx, dialog), "and so did the dialog");
}

/// The switcher's outside press is one its veil takes, read in the bubble phase, after a menu opened over it has already
/// closed itself in the capture phase on the same press; whether the switcher was the top layer is therefore noted when
/// the press began. Specified: with a menu open over a dialog that closes on an outside press, a press on the veil
/// beside both closes the menu and leaves the dialog open.
#[gpui::test]
fn a_press_on_the_veil_beside_a_menu_over_the_dialog_closes_only_the_menu(cx: &mut TestAppContext) {
    let OptionDialog {
        cx,
        dialog,
        menu_anchor,
        ..
    } = open_option_dialog(cx, SWITCHER, None, Tall::No);
    let item = handle(cx);
    let menu = open_menu(cx, menu_anchor, vec![("item", item)]);
    assert!(
        !bounds(cx, "panel").intersects(&bounds(cx, "page-corner")),
        "the premise: the press lands on the veil, outside the switcher"
    );
    click(cx, "page-corner");
    assert!(!is_open(cx, menu), "the press closed the menu");
    assert!(is_open(cx, dialog), "and only the menu");
}

/// Without the option nothing changes: an outside press is the veil's, and the dialog stays.
#[gpui::test]
fn a_press_outside_an_ordinary_dialog_leaves_it_open(cx: &mut TestAppContext) {
    let OptionDialog {
        cx,
        dialog,
        corner_presses,
        ..
    } = open_option_dialog(cx, ORDINARY, None, Tall::No);
    click(cx, "page-corner");
    assert!(is_open(cx, dialog), "the dialog stayed open");
    assert_eq!(corner_presses.get(), 0, "and the veil took the press");
}

/// An outside press dismisses through Escape's path, so a dialog that may not be dismissed now (an editor whose save is
/// in flight) refuses it as it refuses Escape. Specified: while its hook answers Stay, an outside press leaves the
/// dialog open and focus inside it; once the hook answers Close, the next outside press closes it.
#[gpui::test]
fn a_guarded_dialog_refuses_an_outside_press(cx: &mut TestAppContext) {
    let busy = Rc::new(Cell::new(true));
    let held = busy.clone();
    let guard: layers::DismissHook = Rc::new(move |_, _| {
        if held.get() {
            Dismissal::Stay
        } else {
            Dismissal::Close
        }
    });
    let OptionDialog {
        cx, dialog, only, ..
    } = open_option_dialog(cx, SWITCHER, Some(guard), Tall::No);
    click(cx, "page-corner");
    assert!(is_open(cx, dialog), "the guarded dialog stayed open");
    assert!(focused(cx, &only), "and focus stayed in it");
    busy.set(false);
    click(cx, "page-corner");
    assert!(
        !is_open(cx, dialog),
        "once allowed, the outside press closed it"
    );
}

/// R-W310D asks a question when the user leaves an editor with an edited draft ("Leaving the editor asks Keep editing,
/// Discard or Save", and "focus starts on Save"), so a dismissal must be able to keep the editor open
/// and ask, then leave the closing to the answer. A yes-or-no guard cannot say that, and an editor asking from its own
/// key handler would miss Escape while the dialog itself holds focus.
///
/// Specified, for a dialog whose hook asks a three-answer question and answers Stay: Escape, and a dismissal the way a
/// header Close makes it ([`layers::dismiss`]), leave the dialog open under the open question; then Keep editing
/// (Escape on the question) closes only the question and focus is back in the dialog, Discard closes both without
/// saving and focus goes back to the page, and Save (Enter, where the question starts) saves once and closes both.
#[gpui::test]
fn a_dialog_can_ask_before_it_closes_and_each_answer_does_its_part(cx: &mut TestAppContext) {
    for (answer, by_close, keystrokes, stays, saves) in [
        ("Keep editing", false, "escape", true, 0),
        ("Discard", false, "shift-tab enter", false, 0),
        ("Save", false, "enter", false, 1),
        ("Save, after Close", true, "enter", false, 1),
    ] {
        let saved = Rc::new(Cell::new(0));
        let own: Rc<Cell<Option<LayerId>>> = Rc::new(Cell::new(None));
        let asked: Rc<Cell<Option<LayerId>>> = Rc::new(Cell::new(None));
        let (counted, closes, opened) = (saved.clone(), own.clone(), asked.clone());
        let hook: layers::DismissHook = Rc::new(move |window, cx| {
            let (counted, discards, saves) = (counted.clone(), closes.clone(), closes.clone());
            let leave = prompt::Question::new(
                "Save these changes before leaving?",
                prompt::Answer::new(
                    "Save",
                    HoverHelp::tooltip("Save the draft, then leave"),
                    Tier::Primary,
                ),
                (),
            )
            .cancel_answer(prompt::Answer::new(
                "Keep editing",
                HoverHelp::tooltip("Go back to the draft"),
                Tier::Neutral,
            ))
            .alternative(
                prompt::Answer::new(
                    "Discard",
                    HoverHelp::tooltip("Leave without saving"),
                    Tier::Neutral,
                ),
                move |(), window, cx| {
                    if let Some(id) = discards.get() {
                        layers::close(id, window, cx);
                    }
                },
            );
            let mark = Mark::take(cx);
            let question = prompt::ask(
                leave,
                None,
                &mark,
                move |(), window, cx| {
                    counted.set(counted.get() + 1);
                    if let Some(id) = saves.get() {
                        layers::close(id, window, cx);
                    }
                },
                window,
                cx,
            );
            opened.set(question);
            Dismissal::Stay
        });
        let OptionDialog {
            cx,
            dialog,
            opener,
            only,
            ..
        } = open_option_dialog(cx, ORDINARY, Some(hook), Tall::No);
        own.set(Some(dialog));
        if by_close {
            // What a dialog's header Close does: dismiss its own layer.
            cx.update(|window, cx| layers::dismiss(dialog, window, cx));
            cx.run_until_parked();
            check(cx);
        } else {
            keys(cx, "escape");
        }
        assert!(
            is_open(cx, dialog),
            "{answer}: the dismissal left the dialog open"
        );
        let Some(question) = asked.get() else {
            panic!("{answer}: the dismissal asked the question");
        };
        assert!(
            is_open(cx, question) && !focused(cx, &only),
            "{answer}: the question is open over the dialog and has focus"
        );
        keys(cx, keystrokes);
        assert_eq!(saved.get(), saves, "{answer}: what was saved");
        assert_eq!(
            is_open(cx, dialog),
            stays,
            "{answer}: whether the dialog stayed"
        );
        let home = if stays { &only } else { &opener };
        assert!(focused(cx, home), "{answer}: where focus went");
    }
}

// ---- Layers: a popover's presets -------------------------------------------------------------------------------------

/// Why this matters: openers build popovers through the presets rather than struct literals, so a preset's defaults
/// are what every menu and floating list gets, and a field added later takes its value there instead of in every
/// opener's file. What each default does is shown by tests that open through the presets: a menu starting on its item
/// and keeping Tab inside ([`tab_stays_inside_an_open_menu`]), a floating list leaving focus and Tab with the field
/// ([`a_popover_that_never_takes_focus_leaves_focus_and_tab_with_the_field`]), and the tunnel list's tests for the two
/// builders. This one pins the values, so a preset that drifts fails under its own name.
///
/// What: [`Popover::menu`] starts on the handle it was given, returns focus to its opener and traps Tab;
/// [`Popover::floating`] has no start; neither lets the pointer through; [`Popover::returns_to`] changes only where
/// focus returns, [`Popover::tab_through`] only turns the trap off, and [`Popover::passes_pointer`] only lets the
/// pointer through.
#[gpui::test]
fn the_popover_presets_carry_their_documented_defaults(cx: &mut TestAppContext) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let out = anchor_out.clone();
    let cx = open(cx, move |window, cx| {
        anchor_element("opener", &out, window, cx).into_any_element()
    });
    let anchor = anchor_out
        .borrow()
        .clone()
        .expect("the premise: the anchor drew");
    let (start, toggle) = (handle(cx), handle(cx));
    cx.update(|_, cx| {
        let view = cx.new(|_| FloatingList);
        let menu = Popover::menu(
            view.clone(),
            cx.focus_handle(),
            anchor.clone(),
            start.clone(),
        );
        assert!(
            menu.start.as_ref() == Some(&start),
            "a menu starts on the handle it was given"
        );
        assert_eq!(
            menu.returns_to,
            focus::ReturnTo::Opener,
            "a menu returns focus to its opener"
        );
        assert!(menu.traps_tab, "a menu keeps Tab inside it");
        assert!(!menu.passes_pointer, "a menu takes the pointer");

        let named = menu.returns_to(focus::ReturnTo::Control(toggle.clone()));
        assert_eq!(
            named.returns_to,
            focus::ReturnTo::Control(toggle.clone()),
            "returns_to names where focus returns"
        );
        assert!(
            named.traps_tab && named.start.as_ref() == Some(&start),
            "returns_to leaves the trap and the start alone"
        );

        let through = named.tab_through();
        assert!(!through.traps_tab, "tab_through turns the trap off");
        assert!(
            through.returns_to == focus::ReturnTo::Control(toggle.clone())
                && through.start.as_ref() == Some(&start),
            "tab_through leaves where focus starts and returns alone"
        );

        let floating = Popover::floating(view, cx.focus_handle(), anchor.clone());
        assert!(
            floating.start.is_none(),
            "a floating list never takes focus"
        );
        assert!(
            !floating.passes_pointer,
            "a floating list takes the pointer"
        );
        let passing = floating.passes_pointer();
        assert!(
            passing.passes_pointer && passing.start.is_none(),
            "passes_pointer lets the pointer through and leaves the start alone"
        );
    });
}

// ---- Layers: a popover placed beside its anchor ----------------------------------------------------------------------

/// Open a window whose only content is an anchor element under the selector `opener`, placed by `place` (a div that
/// positions its child), and return the anchor's handle once it has been drawn.
fn open_placed_anchor(
    cx: &mut TestAppContext,
    place: fn(gpui::Div) -> gpui::Div,
) -> (&mut VisualTestContext, Rc<RefCell<Option<Anchor>>>) {
    let out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let drawn = out.clone();
    let cx = open(cx, move |window, cx| {
        place(div().size_full().relative())
            .child(anchor_element("opener", &drawn, window, cx))
            .into_any_element()
    });
    (cx, out)
}

/// The old session row menu flew out beside the sidebar rather than below its button (`session_menu_placement_style`
/// at the reference commit: left at the toggle's right edge plus 10, top at its top minus 4). Specified: a popover
/// opened on [`Anchor::beside`] sits at exactly that offset from its anchor, and the overlay invariants hold.
#[gpui::test]
fn a_popover_beside_its_anchor_sits_right_of_it_and_a_little_above(cx: &mut TestAppContext) {
    let (cx, out) = open_placed_anchor(cx, |place| place.pt(px(100.)).pl(px(40.)));
    let item = handle(cx);
    let anchor = out.borrow().clone().unwrap();
    open_menu(cx, anchor.beside(), vec![("item", item)]);
    let menu = cx.debug_bounds("menu").unwrap();
    let opener = cx.debug_bounds("opener").unwrap();
    let viewport = cx.update(|window, _| window.viewport_size());
    assert!(
        menu.right() < viewport.width && menu.bottom() < viewport.height,
        "the premise: the window has room, so no clamp moved the menu ({menu:?} in {viewport:?})"
    );
    assert_eq!(
        (menu.left(), menu.top()),
        (opener.right() + px(10.), opener.top() - px(4.)),
        "the menu starts 10 px right of its anchor and 4 px above it: {menu:?} beside {opener:?}"
    );
}

/// Port, not redesign: like the old flyout, the beside placement never moves to the other side of its anchor when the
/// window is too narrow; it is only shifted back inside the window's content area, as every popover is. On the test
/// platform that area is the whole window; the Linux area apart from it is tested on the pure placement below.
/// Specified: near the right and bottom edges the popover's right and bottom edges sit on the window's, it is not
/// flipped to the anchor's left, and the overlay invariants still hold (checked as it opens).
#[gpui::test]
fn a_popover_beside_an_anchor_near_the_edges_is_kept_inside_and_never_flips(
    cx: &mut TestAppContext,
) {
    let (cx, out) = open_placed_anchor(cx, |place| place.flex().justify_end().items_end());
    // Three items, so the menu is taller than the room below its anchor's top.
    let items = vec![
        ("first", handle(cx)),
        ("second", handle(cx)),
        ("third", handle(cx)),
    ];
    let anchor = out.borrow().clone().unwrap();
    open_menu(cx, anchor.beside(), items);
    let menu = cx.debug_bounds("menu").unwrap();
    let opener = cx.debug_bounds("opener").unwrap();
    let viewport = cx.update(|window, _| window.viewport_size());
    assert!(
        opener.right() + px(10.) + menu.size.width > viewport.width
            && opener.top() - px(4.) + menu.size.height > viewport.height,
        "the premise: unclamped, the menu would run past the right and bottom edges ({opener:?}, {viewport:?})"
    );
    assert_eq!(
        (menu.right(), menu.bottom()),
        (viewport.width, viewport.height),
        "the menu is shifted back inside the window: {menu:?} in {viewport:?}"
    );
    assert!(
        menu.left() > opener.left() - menu.size.width,
        "the menu was not flipped to the anchor's left: {menu:?} beside {opener:?}"
    );
}

// ---- Layers: a popover inside the Linux window's frame --------------------------------------------------------------
//
// These call the placement as a pure function ([`layers::popover_origin`]) with the Linux content area from the shared
// helpers, since no test window reports client decorations: on the test platform the content area is the whole
// window, which the window tests above cannot tell from it.

/// Why this matters: R-7RPY1 accepts a click on a terminal link only while its destination display is wholly inside
/// the page. A wide display near the right edge, clamped to the whole window, ended about 21 pixels into the frame GPUI
/// Kit draws around a Linux window, outside the page, so R-7RPY1 has its click refused; the click check measured
/// against the window and let it through. The layer manager's owner decided on 2026-11-16 that every popover is kept
/// inside the window's content area, as dialogs and tooltips already were.
///
/// Specification, in [`linux_content_area`] (right edge 1621, bottom edge 1055): a 360 by 200 popover on an anchor at
/// 1500, 300, 100 by 24 ends at the area's right edge (left 1261), not the window's (1282), whether placed below the
/// anchor (top 328, 4 below it), beside it (top 296, 4 above its top), or by an owner's rule that answers a point 50
/// pixels past the area's bottom-right corner, which is also pulled up to end at the area's bottom (top 855).
#[test]
fn a_popover_overflowing_the_right_edge_ends_at_the_content_areas_edge_not_the_windows() {
    let area = linux_content_area();
    let anchor = rect(1500., 300., 100., 24.);
    let past_the_corner: layers::PlaceBy =
        Rc::new(|_, _, area| point(area.right() + px(50.), area.bottom() + px(50.)));
    let cases = [
        (
            "below",
            layers::Placement::Below,
            point(px(1261.), px(328.)),
        ),
        (
            "beside",
            layers::Placement::Beside,
            point(px(1261.), px(296.)),
        ),
        (
            "by a rule",
            layers::Placement::By(past_the_corner),
            point(px(1261.), px(855.)),
        ),
    ];
    for (name, placement, expected) in cases {
        assert_eq!(
            layers::popover_origin(
                Some(anchor),
                &placement,
                gpui::size(px(360.), px(200.)),
                area
            ),
            expected,
            "placed {name}, the popover ends at the content area's right edge, inside the page"
        );
    }
}

/// Why this matters: a menu below an anchor near the bottom of the page goes above it when it would run past the
/// page's bottom. Measured against the whole window, it stayed below and ran 3 pixels into Kit's frame under the page;
/// and were only the clamp moved to the area, it would be pushed up over its own anchor.
///
/// Specification, in [`linux_content_area`] (top 55, bottom edge 1055, window 1076 tall): a 200 by 130 popover below
/// an anchor at 200, 900, 100 by 24 would end at 1058, past the area's bottom but inside the window, so it goes above
/// the anchor with the 4-pixel gap, at top 766.
#[test]
fn a_popover_below_an_anchor_near_the_content_areas_bottom_flips_above_it() {
    let anchor = rect(200., 900., 100., 24.);
    let below_bottom = anchor.bottom() + px(4.) + px(130.);
    assert!(
        below_bottom > linux_content_area().bottom() && below_bottom <= linux_window().height,
        "the premise: below the anchor it runs past the content area but would still fit in the window"
    );
    let size = gpui::size(px(200.), px(130.));
    assert_eq!(
        layers::popover_origin(
            Some(anchor),
            &layers::Placement::Below,
            size,
            linux_content_area()
        ),
        point(px(200.), px(766.)),
        "the popover went above its anchor, 4 pixels clear of it"
    );
}

/// Why this matters: a menu beside a row starts 4 pixels above the row's top, so on the first row of the page, right
/// under the Linux window's own title bar, it rose 4 pixels into the bar, which the window draws and the page does not
/// own. The clamp holds it at the content area's top instead.
///
/// Specification, in [`linux_content_area`] (top 55, under the 34-pixel bar): a 246 by 300 menu beside a row at 21, 55,
/// 380 by 40 sits 10 pixels past the row's right edge, at left 411, and at the area's top, 55, not at 51.
#[test]
fn a_popover_beside_a_row_under_the_title_bar_stays_below_the_bar() {
    let row = rect(21., 55., 380., 40.);
    let size = gpui::size(px(246.), px(300.));
    assert_eq!(
        layers::popover_origin(
            Some(row),
            &layers::Placement::Beside,
            size,
            linux_content_area()
        ),
        point(px(411.), px(55.)),
        "the menu is held at the content area's top, below the bar, rather than 4 pixels above the row"
    );
}

/// Why this matters: a directly integrated agent's slash-command menu floats over its prompt editor, which sits at the
/// bottom of the pane with the ask bar right above it. Placed below, even a one-row menu would open under the editor,
/// and with an ask bar it would be pushed back over the request's options; above is the menu's own side, and it goes
/// below only where it cannot fit above, as a menu below goes above only where it cannot fit below.
///
/// Specification, in [`linux_content_area`] (top 55, bottom edge 1055): a 300 by 30 popover (one row) above an anchor
/// at 200, 900, 400 by 60 sits 4 pixels over the anchor's top, left edges aligned, at 200, 866, although there is room
/// below it; a 300 by 200 one above an anchor at 200, 100 would start at -104, past the area's top, so it goes 4 pixels
/// below the anchor, at 200, 164.
#[test]
fn a_popover_above_its_anchor_stays_above_and_flips_below_only_when_it_cannot_fit() {
    let place = |anchor, height: f32| {
        layers::popover_origin(
            Some(anchor),
            &layers::Placement::Above,
            gpui::size(px(300.), px(height)),
            linux_content_area(),
        )
    };
    let low = rect(200., 900., 400., 60.);
    assert!(
        low.bottom() + px(4.) + px(30.) <= linux_content_area().bottom(),
        "the premise: a one-row popover would also fit below the anchor"
    );
    assert_eq!(
        place(low, 30.),
        point(px(200.), px(866.)),
        "above the anchor, 4 pixels clear of its top"
    );
    let high = rect(200., 100., 400., 60.);
    assert_eq!(
        place(high, 200.),
        point(px(200.), px(164.)),
        "below the anchor, since above it would run past the content area's top"
    );
}

/// A child menu may open on the left. Clamping it from the right would
/// cover the parent and make its other controls hard to reach.
#[test]
fn a_submenu_near_the_right_edge_opens_to_the_left_of_its_trigger() {
    assert_eq!(
        layers::popover_origin(
            Some(rect(1500., 300., 100., 24.)),
            &layers::Placement::Submenu,
            gpui::size(px(360.), px(200.)),
            linux_content_area()
        ),
        point(px(1130.), px(296.)),
    );
}

/// Why this matters: a context menu opened by a right press opens where the user pressed, whatever its anchor (the
/// row's ⋯ button, which only decides when it closes), and a press near the page's right or bottom edge must still
/// leave the whole menu inside the page (R-0R196: "at the pointer, inside the window").
///
/// Specification, in [`linux_content_area`] (right edge 1621, bottom edge 1055): a 246 by 300 menu at a press at
/// 300, 400 has its top-left corner there, far from its anchor at 1500, 300; at a press at 1500, 1000 it is shifted
/// back to end at the area's right and bottom edges, at 1375, 755.
#[test]
fn a_menu_at_a_press_opens_there_and_stays_inside_the_content_area() {
    let anchor = rect(1500., 300., 100., 24.);
    let size = gpui::size(px(246.), px(300.));
    let at = |x: f32, y: f32| {
        layers::popover_origin(
            Some(anchor),
            &layers::Placement::AtPoint(point(px(x), px(y))),
            size,
            linux_content_area(),
        )
    };
    assert_eq!(at(300., 400.), point(px(300.), px(400.)), "at the press");
    assert_eq!(
        at(1500., 1000.),
        point(px(1375.), px(755.)),
        "shifted back inside the content area"
    );
}

/// Where a popover `size` long at `offset` past `base` starts and ends once GPUI has put it on the device-pixel grid
/// (`Window::layout_bounds`), added up the way the link click check adds it (`terminal::disclosure`'s `fits`).
fn drawn_span(offset: Pixels, base: Pixels, size: Pixels, scale: f32) -> (Pixels, Pixels) {
    let device = f32::from(offset) * scale;
    let start = base + px((device.abs() - 0.5).ceil().copysign(device) / scale);
    (start, start + size)
}

/// Where the root view starts inside Kit's Linux frame at `scale`: past a 20-pixel shadow and a 1-pixel border, which
/// GPUI rounds to device pixels one by one (a half toward zero).
fn frame_corner(scale: f32) -> Pixels {
    px(((20. * scale).round() + (scale - 0.5).ceil()) / scale)
}

/// Why this matters: R-7RPY1 refuses a click on a link whose display runs past the page, and rounding alone pushed a
/// display in plain view past it by a fraction of a pixel on a scaled Linux desktop. The user was told to enlarge the
/// window (`fractional-scaling-refuses-links-at-edge`).
///
/// Specification, the finding's own case: at 125% scaling, in a page that ends at 1179, a display 401.6 wide laid out at
/// 20.8 is wanted ending at 1179. Its offset rounded to a whole logical pixel ends it at 1179.2; the offset it now gets
/// ends it at or before 1179, less than one device pixel short.
#[test]
fn a_popover_at_a_fractional_scale_ends_inside_the_content_area() {
    let (base, width, right, scale) = (px(20.8), px(401.6), px(1179.), 1.25);
    let wanted = right - width - base;
    let (_, rounded_end) = drawn_span(wanted.round(), base, width, scale);
    assert!(
        rounded_end > right,
        "the premise: rounded alone it ends past the edge, at {rounded_end:?}"
    );
    let offset = layers::offset_inside(wanted, base, width, px(21.)..right, scale);
    let (_, end) = drawn_span(offset, base, width, scale);
    assert!(
        end <= right && end > right - px(1. / scale),
        "it ends at the last device pixel inside the edge, at {end:?}"
    );
}

/// Why this matters: the case above is one width. Every link display has its own size, and each has to end inside the
/// page, or its link cannot be opened near the window's edge (R-7RPY1, R-E8249).
///
/// Specification: popovers of 200 consecutive device-pixel lengths, wanted ending at the page's end or starting at its
/// start, all lie inside it and less than two device pixels from that edge, across and down, at 100%, 120%, 125%, 150%,
/// 175% and 200%. The page is once inside Kit's Linux frame and title bar, where its edges can fall between device
/// pixels, and once flush with the window, as when it is maximized.
#[test]
fn a_popover_of_any_size_pushed_back_from_an_edge_ends_inside_at_every_scale() {
    let framed = linux_content_area();
    let window = linux_window();
    for scale in [1., 1.2, 1.25, 1.5, 1.75, 2.] {
        let pixel = px(1. / scale);
        // Where GPUI lays a popover out: the corner of the root view, which is inside the frame but above the title
        // bar.
        let corner = frame_corner(scale);
        let areas = [
            (
                "across a framed page",
                corner,
                framed.left()..framed.right(),
            ),
            ("down a framed page", corner, framed.top()..framed.bottom()),
            ("across a flush page", px(0.), px(0.)..window.width),
            ("down a flush page", px(0.), px(0.)..window.height),
        ];
        for (name, base, area) in areas {
            for pixels in 300..500 {
                let size = px(pixels as f32 / scale);
                let span = |wanted: Pixels| {
                    let offset = layers::offset_inside(wanted, base, size, area.clone(), scale);
                    drawn_span(offset, base, size, scale)
                };
                for (edge, (start, end)) in [
                    ("end", span(area.end - size - base)),
                    ("start", span(area.start - base)),
                ] {
                    let near = match edge {
                        "end" => end > area.end - pixel * 2.,
                        _ => start < area.start + pixel * 2.,
                    };
                    assert!(
                        start >= area.start && end <= area.end && near,
                        "{name} at {scale}, at its {edge}: {pixels} device pixels run from {start:?} to {end:?} in \
                         {area:?}"
                    );
                }
            }
        }
    }
}

/// Why this matters: the click check adds up a popover's place in logical pixels, and where the page's edge is a device
/// pixel exactly, that sum can come out a hair outside the page although the popover is drawn inside. A click on its
/// link would still be refused (R-7RPY1).
///
/// Specification, in Kit's Linux frame: at 125% in a page that ends at 1208, a popover 162.4 long, and at 120% in one
/// that starts at 55, any popover. Drawn on the edge's own device pixel, the sum is past the edge. The place it gets is
/// one device pixel further in, and inside by that same sum.
#[test]
fn a_popover_whose_edge_adds_up_a_hair_outside_moves_one_device_pixel_in() {
    let (scale, base, size, end) = (1.25, frame_corner(1.25), px(162.4), px(1208.));
    let wanted = end - size - base;
    let flush = px((f32::from(wanted) * scale).round() / scale);
    let (_, sum) = drawn_span(flush, base, size, scale);
    assert!(sum > end, "the premise: flush, it adds up to {sum:?}");
    let offset = layers::offset_inside(wanted, base, size, px(21.)..end, scale);
    let (_, sum) = drawn_span(offset, base, size, scale);
    assert!(
        sum <= end && sum > end - px(1.5 / scale),
        "it ends one device pixel in, at {sum:?}"
    );

    let (scale, base, start) = (1.2, frame_corner(1.2), px(55.));
    let wanted = start - base;
    let flush = px((f32::from(wanted) * scale).round() / scale);
    let (sum, _) = drawn_span(flush, base, size, scale);
    assert!(sum < start, "the premise: flush, it adds up to {sum:?}");
    let offset = layers::offset_inside(wanted, base, size, start..px(1055.), scale);
    let (sum, _) = drawn_span(offset, base, size, scale);
    assert!(
        sum >= start && sum < start + px(1.5 / scale),
        "it starts one device pixel in, at {sum:?}"
    );
}

/// A popover's content that is half a logical pixel wider than 100, as a link display's height can be on a Retina
/// screen.
struct HalfPixelList;

impl Render for HalfPixelList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        layers::surface(cx)
            .debug_selector(|| "list".into())
            .w(px(100.5))
            .h(px(40.))
    }
}

/// Why this matters: the tests above ask [`layers::offset_inside`] alone. This one has the layer manager place a real
/// popover, so that going back to rounding there, or passing the wrong place or axis, is noticed. 200% scaling is the
/// case a test window can show, since none reports the Linux frame.
///
/// Specification: at 200%, a popover 100.5 wide below an anchor at the window's right edge ends exactly at that edge.
#[gpui::test]
fn a_popover_with_half_a_pixel_of_width_ends_at_the_windows_edge(cx: &mut TestAppContext) {
    let (cx, out) = open_placed_anchor(cx, |place| place.flex().justify_end().items_start());
    cx.simulate_scale_factor_change(2.);
    redraw(cx);
    let anchor = out.borrow().clone().unwrap();
    cx.update(|window, cx| {
        let view = cx.new(|_| HalfPixelList);
        let mark = Mark::take(cx);
        let list = Popover::floating(view, cx.focus_handle(), anchor);
        layers::open_popover(list, &mark, window, cx)
    })
    .expect("the premise: the popover opened");
    cx.run_until_parked();
    check(cx);
    let (list, opener) = (bounds(cx, "list"), bounds(cx, "opener"));
    let right = cx.update(|window, _| window.viewport_size().width);
    assert_eq!(list.size.width, px(100.5), "the premise: half a pixel");
    assert!(
        opener.left() + list.size.width > right,
        "the premise: at its anchor's left it would run past the edge"
    );
    assert_eq!(list.right(), right, "{list:?}");
}

/// Why this matters: only a popover at an edge needs moving. One in the open keeps the place it always had, so menus do
/// not shift against their buttons.
///
/// Specification: with room on both sides, the offset is the wanted one rounded to a whole logical pixel, at 100%, and
/// that moved to the nearest device pixel (a half toward zero) at 125%: 100.4 becomes 100 at both, and 102.3 becomes
/// 102 and 101.6. One longer than the page starts at the page's start.
#[test]
fn a_popover_away_from_the_edges_keeps_its_place() {
    let place = |wanted: f32, scale: f32| {
        layers::offset_inside(px(wanted), px(0.), px(200.), px(0.)..px(1000.), scale)
    };
    assert_eq!((place(100.4, 1.), place(102.3, 1.)), (px(100.), px(102.)));
    assert_eq!(
        (place(100.4, 1.25), place(102.3, 1.25)),
        (px(100.), px(101.6))
    );
    assert_eq!(
        layers::offset_inside(px(-300.), px(0.), px(1300.), px(0.)..px(1000.), 1.25),
        px(0.),
        "a popover longer than the page starts at its start"
    );
}

// ---- Layers: a popover as wide as its anchor, and one that never takes focus -----------------------------------------

/// A floating list's content: a surface with a height but no width of its own, so it is as wide as its layer makes it,
/// and with nothing in it that takes focus, as a list that leaves focus in its field must be.
struct FloatingList;

impl Render for FloatingList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        layers::surface(cx)
            .debug_selector(|| "list".into())
            .h(px(40.))
    }
}

/// Open a [`FloatingList`] on `anchor` as a popover that never takes focus, for a mark taken now, and check.
fn open_floating_list(cx: &mut VisualTestContext, anchor: Anchor) -> LayerId {
    let id = cx.update(move |window, cx| {
        let view = cx.new(|_| FloatingList);
        let mark = Mark::take(cx);
        let list = Popover::floating(view, cx.focus_handle(), anchor);
        layers::open_popover(list, &mark, window, cx)
    });
    cx.run_until_parked();
    check(cx);
    match id {
        Some(id) => id,
        None => panic!("the premise: the list opened"),
    }
}

/// Why this matters: a select's list lines up with its control, and the old launcher's folder picker and composer
/// search floated at exactly their field's width (`left: 0; right: 0` under the field at the reference commit), however
/// long their entries. The width has to be the anchor's in this frame: the window's layout runs before the anchor
/// records where it is drawn, so a width taken then lags a resize, and stays wrong if no other frame follows.
///
/// Specified: a popover opened on [`Anchor::matching_width`] is exactly as wide as its anchor element, left edges
/// aligned, just below it; after the anchor's width changes, the frame that draws the new width draws the popover at
/// it.
#[gpui::test]
fn a_popover_matching_its_anchor_is_as_wide_as_it_in_the_same_frame(cx: &mut TestAppContext) {
    let width = Rc::new(Cell::new(px(200.)));
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let (drawn_width, out) = (width.clone(), anchor_out.clone());
    let cx = open(cx, move |window, cx| {
        let anchor = Anchor::for_element("field-anchor", window, cx);
        out.replace(Some(anchor.clone()));
        div()
            .relative()
            .debug_selector(|| "field".into())
            .w(drawn_width.get())
            .h(px(24.))
            .child(anchor.track())
            .into_any_element()
    });
    let anchor = anchor_out.borrow().clone().unwrap();
    open_floating_list(cx, anchor.matching_width());
    for expected in [px(200.), px(260.)] {
        width.set(expected);
        redraw(cx);
        let (list, field) = (bounds(cx, "list"), bounds(cx, "field"));
        assert_eq!(
            field.size.width, expected,
            "the premise: the field is drawn at its width"
        );
        assert_eq!(
            (list.left(), list.top(), list.size.width),
            (field.left(), field.bottom() + px(4.), expected),
            "the list sits under the field at exactly its width: {list:?} under {field:?}"
        );
    }
}

/// Why this matters: [`Anchor::above`] promises to fall back below its anchor where the layer does not fit above, and
/// a review found that a height cap applied to every Above layer had taken that away (the cap made every layer fit).
/// The cap is now the slash menu's opt-in ([`Anchor::capped_to_room_above`]); a plain Above layer must still fall back,
/// through the layer manager and not only in the placement function.
///
/// Specified: a 40 px list opened on [`Anchor::above`] of a field 10 px below the top of the page (too little room
/// above, room enough below) is drawn 4 px below the field, at its full 40 px.
#[gpui::test]
fn a_popover_above_an_anchor_without_room_falls_back_below_it(cx: &mut TestAppContext) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let out = anchor_out.clone();
    let cx = open(cx, move |window, cx| {
        let anchor = Anchor::for_element("high-anchor", window, cx);
        out.replace(Some(anchor.clone()));
        div()
            .pt(px(10.))
            .child(
                div()
                    .relative()
                    .debug_selector(|| "field".into())
                    .w(px(200.))
                    .h(px(24.))
                    .child(anchor.track()),
            )
            .into_any_element()
    });
    let anchor = anchor_out.borrow().clone().unwrap();
    open_floating_list(cx, anchor.clone().above());
    redraw(cx);
    let (list, field) = (bounds(cx, "list"), bounds(cx, "field"));
    let room = cx.update(|window, _| anchor.room_above(window)).unwrap();
    assert!(
        room < px(40.),
        "the premise: the 40 px list does not fit in the {room:?} above the field"
    );
    assert_eq!(
        (list.top(), list.size.height),
        (field.bottom() + px(4.), px(40.)),
        "the list fell back below the field at its own height: {list:?} under {field:?}"
    );
}

/// Why this matters: an owner that caps its layer to the room above its anchor keeps what is below the anchor clear
/// (the direct agent's slash-command menu over a waiting request), so where not even its least useful height fits it
/// must be drawn not at all rather than squeezed or flipped below. The layer manager decides that as it draws, against
/// the anchor's bounds in that frame, so the owner needs no frame of its own to notice the anchor moving (a GUI lint
/// bans owners scheduling one, R-6ZC3N); and the owner asks the same question for its keys.
///
/// Hidden, the layer is still open, so an outside press must still close it (R-RWZ0K): a review found that with no
/// surface painted GPUI installed no outside-press listener, so a press while it was hidden left it open and it came
/// back once room returned.
///
/// Specified: a list opened on [`Anchor::capped_to_room_above`] with a least room of 30 px, over a field 10 px below
/// the top of the page, is not drawn and the anchor reports that it lacks room; with the field 100 px down it is drawn
/// above the field and the anchor reports room. With the field back at 10 px, a press on the field (the anchor) leaves
/// the hidden list open and a press beside it closes it, both presses reaching the page under the hidden list, so
/// moving the field down again draws nothing.
#[gpui::test]
fn a_capped_popover_without_its_least_room_is_not_drawn(cx: &mut TestAppContext) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let top = Rc::new(Cell::new(10.));
    // Presses the page itself receives: the hidden layer paints no hit area, so it must take none of them.
    let presses = Rc::new(Cell::new(0));
    let (out, drawn_top, pressed) = (anchor_out.clone(), top.clone(), presses.clone());
    let cx = open(cx, move |window, cx| {
        let anchor = Anchor::for_element("capped-anchor", window, cx).capped_to_room_above(px(30.));
        out.replace(Some(anchor.clone()));
        let pressed = pressed.clone();
        div()
            .size_full()
            .on_mouse_down(MouseButton::Left, move |_, _, _| {
                pressed.set(pressed.get() + 1);
            })
            .pt(px(drawn_top.get()))
            .child(
                div()
                    .relative()
                    .debug_selector(|| "field".into())
                    .w(px(200.))
                    .h(px(24.))
                    .child(anchor.track()),
            )
            .into_any_element()
    });
    let anchor = anchor_out.borrow().clone().unwrap();
    let id = open_floating_list(cx, anchor.clone());
    redraw(cx);
    assert!(
        !crate::test_support::drawn(cx, "list"),
        "no room: nothing drawn"
    );
    assert!(cx.update(|window, _| anchor.lacks_room_above(window)));
    top.set(100.);
    redraw(cx);
    let (list, field) = (bounds(cx, "list"), bounds(cx, "field"));
    assert_eq!(
        list.bottom() + px(4.),
        field.top(),
        "with room the list {list:?} is drawn above the field {field:?}"
    );
    assert!(!cx.update(|window, _| anchor.lacks_room_above(window)));

    // Hidden again: a press on the anchor is the anchor's to handle, a press anywhere else closes the layer.
    top.set(10.);
    redraw(cx);
    assert!(
        !crate::test_support::drawn(cx, "list"),
        "the premise: hidden again for lack of room"
    );
    assert!(
        is_open(cx, id),
        "the premise: hidden, the list is still open"
    );
    let field = bounds(cx, "field");
    cx.simulate_click(field.center(), Modifiers::none());
    check(cx);
    assert!(
        is_open(cx, id),
        "a press on the anchor left the hidden list open"
    );
    assert_eq!(presses.get(), 1, "the press on the field reached the page");
    cx.simulate_click(
        point(field.right() + px(40.), field.center().y),
        Modifiers::none(),
    );
    check(cx);
    assert!(!is_open(cx, id), "a press outside closed the hidden list");
    assert_eq!(
        presses.get(),
        2,
        "both presses reached the page: the hidden list took neither"
    );
    top.set(100.);
    redraw(cx);
    assert!(
        !crate::test_support::drawn(cx, "list"),
        "with room again nothing comes back: the list was closed"
    );
}

/// Why this matters: the old launcher's floating lists kept focus in the field the user was typing in (their options at
/// `tabindex: -1`, a press on the list prevented), and the terminal's overlays on a zero-size anchor must not take the
/// keys from the terminal. A popover that took focus on opening, trapped Tab or took focus from a press on it would
/// leave the user typing into nothing.
///
/// Specified: a popover opened without a start while a text field holds focus leaves focus in the field; a press on
/// the popover leaves focus in the field and the popover open; Escape in the field closes it, as the topmost layer,
/// with focus still in the field; reopened, Tab goes on from the field to the next control on the page, as with nothing
/// open, and the popover stays open. The harness's invariants, including that such a popover never holds focus, are
/// checked after every step. This popover also leaves the focus history alone, so a pending startup dialog sees
/// the same history it read before the popover opened.
#[gpui::test]
fn a_popover_that_never_takes_focus_leaves_focus_and_tab_with_the_field(cx: &mut TestAppContext) {
    let field: Rc<RefCell<Option<TextInputState>>> = Rc::new(RefCell::new(None));
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let next = Rc::new(RefCell::new(None::<FocusHandle>));
    let (kept, out, drawn_next) = (field.clone(), anchor_out.clone(), next.clone());
    let cx = open(cx, move |window, cx| {
        let state = kept
            .borrow_mut()
            .get_or_insert_with(|| TextInputState::new(window, cx))
            .clone();
        let anchor = Anchor::for_element("field-anchor", window, cx);
        out.replace(Some(anchor.clone()));
        let help = HoverHelp::tooltip("A test field");
        div()
            .flex()
            .flex_col()
            .gap(px(80.))
            .child(
                div()
                    .relative()
                    .debug_selector(|| "field-box".into())
                    .w(px(160.))
                    .child(TextInput::new("field", &state, "Folder", help))
                    .child(anchor.track()),
            )
            .children(
                drawn_next
                    .borrow()
                    .clone()
                    .map(|focus| button("next", &focus)),
            )
            .into_any_element()
    });
    let after = handle(cx);
    next.replace(Some(after.clone()));
    redraw(cx);
    let state = field.borrow().clone().unwrap();
    let in_field = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| state.focus_handle(cx).is_focused(window))
    };
    let anchor = || anchor_out.borrow().clone().unwrap().matching_width();
    click(cx, "field-box");
    assert!(in_field(cx), "the premise: the field holds focus");

    let last_focus_layer = cx.update(|window, cx| layers::last_focus_layer(window, cx));
    let list = open_floating_list(cx, anchor());
    assert!(in_field(cx), "opening the list left focus in the field");
    assert_eq!(
        cx.update(|window, cx| layers::last_focus_layer(window, cx)),
        last_focus_layer,
        "opening a focusless list must not invalidate a pending focus move"
    );
    click(cx, "list");
    assert!(is_open(cx, list), "a press on the list is not outside it");
    assert!(in_field(cx), "a press on the list left focus in the field");
    keys(cx, "escape");
    assert!(!is_open(cx, list), "Escape closed the list");
    assert!(in_field(cx), "and focus stayed in the field");

    let list = open_floating_list(cx, anchor());
    keys(cx, "tab");
    assert!(
        focused(cx, &after),
        "Tab went on from the field to the next control, not into the list"
    );
    assert!(is_open(cx, list), "Tab does not close the list");
}

/// Why this matters: a direct agent's slash-command menu gives up its picked command only on Escape, and learns of
/// Escape from this hook alone (R-51AQN). A press outside starts every click that leaves for another session or a shell
/// tab, so a hook that ran there, or on any other close the user did not aim at the menu, would let a later Enter run
/// Farhelm's `/clear` in place of the command picked (R-KB711).
///
/// Specified, for a popover that never takes focus opened with [`Popover::on_dismiss`]: Escape asks the hook; answered
/// [`Dismissal::Stay`] it is taken and the popover stays open, answered [`Dismissal::Close`] the popover closes. A press
/// outside it, its opener's [`layers::close`], a reset ([`layers::close_all`]) and its anchor going each close it
/// without asking, even with the hook answering `Stay`. Leaving by focus or Tab does not arise for such a popover.
#[gpui::test]
fn a_popovers_dismissal_hook_is_asked_by_escape_and_by_no_other_close(cx: &mut TestAppContext) {
    let (cx, page) = open_passing_page(cx);
    let asked = Rc::new(Cell::new(0));
    let answer = Rc::new(Cell::new(Dismissal::Stay));
    let open_hooked = |cx: &mut VisualTestContext| {
        let (count, answer, anchor) = (asked.clone(), answer.clone(), page.anchor());
        let id = cx.update(move |window, cx| {
            let view = cx.new(|_| FloatingList);
            let mark = Mark::take(cx);
            let list = Popover::floating(view, cx.focus_handle(), anchor).on_dismiss(Rc::new(
                move |_, _| {
                    count.set(count.get() + 1);
                    answer.get()
                },
            ));
            layers::open_popover(list, &mark, window, cx)
        });
        settle(cx);
        id.expect("the premise: the popover opened")
    };

    let id = open_hooked(cx);
    let taken = cx.update(layers::dismiss_top);
    settle(cx);
    assert!(taken, "Escape was taken by the popover that stayed");
    assert!(is_open(cx, id), "the hook kept it open");
    assert_eq!(asked.get(), 1);
    answer.set(Dismissal::Close);
    cx.update(layers::dismiss_top);
    settle(cx);
    assert!(!is_open(cx, id), "the hook let Escape close it");
    assert_eq!(asked.get(), 2);

    // From here a hook that is asked would also keep the popover open.
    answer.set(Dismissal::Stay);
    let id = open_hooked(cx);
    let list = bounds(cx, "list");
    let outside = bounds(cx, "covered").bottom_right() - point(px(4.), px(4.));
    assert!(
        !list.contains(&outside),
        "the premise: {outside:?} is outside {list:?}"
    );
    cx.simulate_mouse_down(outside, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert!(!is_open(cx, id), "a press outside closed it");
    cx.simulate_mouse_up(outside, MouseButton::Left, Modifiers::none());
    settle(cx);

    let id = open_hooked(cx);
    cx.update(|window, cx| layers::close(id, window, cx));
    settle(cx);
    assert!(!is_open(cx, id), "its opener closed it");

    let id = open_hooked(cx);
    // Deferred to after this update: `close_all` updates each window, which its own update forbids.
    cx.update(|_, cx| cx.defer(layers::close_all));
    settle(cx);
    assert!(!is_open(cx, id), "a reset closed it");

    let id = open_hooked(cx);
    page.anchor_shown.set(false);
    redraw(cx);
    assert!(!is_open(cx, id), "its anchor going closed it");
    assert_eq!(asked.get(), 2, "only Escape asked the hook");
}

/// Why this matters: the focus coordinator's moves made on the user's behalf (`focus::focus_control`) hold back while
/// a dialog or menu is open, because focus never leaves the topmost layer for the page behind it. A popover that never
/// takes focus is not such a layer: focus is on the page already, so holding back under it would freeze those moves for
/// as long as a floating list shows.
///
/// Specified: with only a popover that never takes focus open, a move to another page control, for a mark taken now,
/// takes focus there and leaves the popover open; with a menu open (a popover that holds focus), the same move does
/// nothing and focus stays in the menu.
#[gpui::test]
fn focus_moves_go_on_under_a_popover_that_never_takes_focus(cx: &mut TestAppContext) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let controls = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let (out, drawn) = (anchor_out.clone(), controls.clone());
    let cx = open(cx, move |window, cx| {
        let anchor = Anchor::for_element("first-anchor", window, cx);
        out.replace(Some(anchor.clone()));
        let page = div().flex().flex_col().gap(px(80.));
        match drawn.borrow().clone() {
            Some((first, second)) => page
                .child(
                    div()
                        .relative()
                        .w(px(160.))
                        .child(button("first", &first))
                        .child(anchor.track()),
                )
                .child(button("second", &second)),
            None => page,
        }
        .into_any_element()
    });
    let (first, second) = (handle(cx), handle(cx));
    controls.replace(Some((first.clone(), second.clone())));
    redraw(cx);
    let anchor = anchor_out.borrow().clone().unwrap();
    let move_to = |target: &FocusHandle, cx: &mut VisualTestContext| {
        let target = target.clone();
        cx.update(move |window, cx| {
            let mark = Mark::take(cx);
            focus::focus_control(&target, &mark, window, cx)
        });
        cx.run_until_parked();
        check(cx);
    };
    click(cx, "first");
    assert!(
        focused(cx, &first),
        "the premise: the first control holds focus"
    );

    let list = open_floating_list(cx, anchor.clone());
    move_to(&second, cx);
    assert!(
        focused(cx, &second),
        "under the floating list, the move took focus"
    );
    assert!(is_open(cx, list), "and the list stayed open");

    let item = handle(cx);
    let menu = open_menu(cx, anchor, vec![("item", item.clone())]);
    assert!(focused(cx, &item), "the premise: the menu took focus");
    move_to(&first, cx);
    assert!(focused(cx, &item), "under a menu, the move did nothing");
    assert!(is_open(cx, menu), "and the menu stayed open");
}

// ---- Layers: a popover that lets the pointer through -----------------------------------------------------------------

/// A display-only card for a popover that lets the pointer through, shaped like the drag-copy notice: a body that asks
/// for no pointer input, and one control at its right end that occludes itself and counts the primary presses it takes.
struct PassingCard {
    presses: Rc<Cell<usize>>,
}

impl Render for PassingCard {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let presses = self.presses.clone();
        div()
            .debug_selector(|| "passing-card".into())
            .w(px(200.))
            .h(px(60.))
            .flex()
            .justify_end()
            .items_center()
            .child(
                div()
                    .id("passing-control")
                    .debug_selector(|| "passing-control".into())
                    .size(px(24.))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, move |_, _, _| {
                        presses.set(presses.get() + 1)
                    }),
            )
    }
}

/// What reached the page element a [`PassingPage`] draws under its popover: clicks, wheel turns, and whether the
/// pointer is over it now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Reached {
    clicks: usize,
    wheels: usize,
    hovered: bool,
}

/// A page for a popover that lets the pointer through: an anchor at the top left (`opener`) and right below it a
/// 400-pixel element (`covered`) that takes focus on a press, as the terminal does, and counts what reaches it. A
/// popover opened below the anchor lies over that element.
struct PassingPage {
    anchor: Rc<RefCell<Option<Anchor>>>,
    /// Whether the page draws the anchor; turned off to take the anchor away.
    anchor_shown: Rc<Cell<bool>>,
    covered: FocusHandle,
    reached: Rc<Cell<Reached>>,
    /// The presses the popover's own control took ([`PassingCard`]).
    presses: Rc<Cell<usize>>,
}

impl PassingPage {
    /// The anchor as the page last drew it.
    fn anchor(&self) -> Anchor {
        self.anchor
            .borrow()
            .clone()
            .expect("the page drew its anchor")
    }
}

/// Open a [`PassingPage`] and draw it once with its element's focus handle.
fn open_passing_page(cx: &mut TestAppContext) -> (&mut VisualTestContext, PassingPage) {
    let anchor: Rc<RefCell<Option<Anchor>>> = Rc::default();
    let anchor_shown = Rc::new(Cell::new(true));
    let reached = Rc::new(Cell::new(Reached::default()));
    let covered: Rc<RefCell<Option<FocusHandle>>> = Rc::default();
    let (out, shown, seen, drawn) = (
        anchor.clone(),
        anchor_shown.clone(),
        reached.clone(),
        covered.clone(),
    );
    let cx = open(cx, move |window, cx| {
        let Some(focus) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        let opener = if shown.get() {
            anchor_element("opener", &out, window, cx)
        } else {
            div().h(px(24.))
        };
        let (clicked, scrolled, hovered) = (seen.clone(), seen.clone(), seen.clone());
        let covered = focus::track(
            div()
                .id("covered")
                .debug_selector(|| "covered".into())
                .size(px(400.))
                .on_click(move |_, _, _| {
                    let now = clicked.get();
                    clicked.set(Reached {
                        clicks: now.clicks + 1,
                        ..now
                    });
                })
                .on_scroll(move |_, _, _| {
                    let now = scrolled.get();
                    scrolled.set(Reached {
                        wheels: now.wheels + 1,
                        ..now
                    });
                })
                .on_hover(move |over: &bool, _, _| {
                    hovered.set(Reached {
                        hovered: *over,
                        ..hovered.get()
                    });
                }),
            &focus,
            focus::OnPress::Focus,
        );
        div()
            .flex()
            .flex_col()
            .child(opener)
            .child(covered)
            .into_any_element()
    });
    let focus = handle(cx);
    covered.replace(Some(focus.clone()));
    redraw(cx);
    let page = PassingPage {
        anchor,
        anchor_shown,
        covered: focus,
        reached,
        presses: Rc::new(Cell::new(0)),
    };
    (cx, page)
}

/// Open a [`PassingCard`] counting into `presses` as a floating popover on `anchor` that lets the pointer through, for
/// a mark taken now, and check.
fn open_passing(cx: &mut VisualTestContext, anchor: Anchor, presses: &Rc<Cell<usize>>) -> LayerId {
    let presses = presses.clone();
    let id = cx.update(move |window, cx| {
        let view = cx.new(|_| PassingCard { presses });
        let mark = Mark::take(cx);
        let popover = Popover::floating(view, cx.focus_handle(), anchor).passes_pointer();
        layers::open_popover(popover, &mark, window, cx)
    });
    cx.run_until_parked();
    check(cx);
    match id {
        Some(id) => id,
        None => panic!("the premise: the popover that lets the pointer through opened"),
    }
}

/// Why this matters: R-CVZHA has the drag-copy notice pointer-transparent apart from its ×, so a press on its words is
/// the terminal's next press. An ordinary popover's card takes the pointer from what it covers and closes on a press
/// outside it; a notice that did either would block the program under it for 30 seconds, or go on presses R-CVZHA
/// does not list. Its × must still be its own, or dismissing it would also click the program.
///
/// Spec: with a popover that lets the pointer through drawn over a page element that takes focus on a press, a hover,
/// a click and a wheel turn on the popover's card reach that element as if the popover were not drawn, the click
/// focusing it; a press elsewhere on the page leaves the popover open; and a press on the occluding control inside the
/// popover is that control's alone, with the element under it seeing nothing.
#[gpui::test]
fn a_popover_that_lets_the_pointer_through_hands_press_hover_and_wheel_to_the_page(
    cx: &mut TestAppContext,
) {
    let (cx, page) = open_passing_page(cx);
    let id = open_passing(cx, page.anchor(), &page.presses);
    let (card, covered, control) = (
        bounds(cx, "passing-card"),
        bounds(cx, "covered"),
        bounds(cx, "passing-control"),
    );
    assert!(
        covered.contains(&card.center())
            && covered.contains(&control.center())
            && !control.contains(&card.center()),
        "the premise: the card's middle and its control both lie over the page element ({card:?}, {control:?} over \
         {covered:?})"
    );
    // The window's corner is inside the scene's padding, where nothing is drawn.
    cx.simulate_mouse_move(point(px(4.), px(4.)), None, Modifiers::none());
    check(cx);
    assert!(
        !page.reached.get().hovered,
        "the premise: the pointer starts off the page element"
    );

    cx.simulate_mouse_move(card.center(), None, Modifiers::none());
    check(cx);
    assert!(
        page.reached.get().hovered,
        "the pointer over the card is over the element under it"
    );
    assert!(
        !focused(cx, &page.covered),
        "the premise: the page element does not hold focus before the click"
    );
    cx.simulate_click(card.center(), Modifiers::none());
    check(cx);
    assert_eq!(
        page.reached.get().clicks,
        1,
        "the click on the card clicked the element under it"
    );
    assert!(
        focused(cx, &page.covered),
        "and focused it, as without the popover"
    );
    cx.simulate_event(gpui::ScrollEvent {
        position: card.center(),
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-40.))),
        ..Default::default()
    });
    check(cx);
    assert_eq!(
        page.reached.get().wheels,
        1,
        "the wheel turned over the card reached the element under it"
    );
    assert!(is_open(cx, id), "none of that closed the popover");

    let elsewhere = point(covered.right() - px(10.), covered.bottom() - px(10.));
    assert!(
        !card.contains(&elsewhere),
        "the premise: the second press lands outside the popover"
    );
    cx.simulate_click(elsewhere, Modifiers::none());
    check(cx);
    assert_eq!(
        page.reached.get().clicks,
        2,
        "the premise: the press outside reached the page"
    );
    assert!(
        is_open(cx, id),
        "a press outside the popover leaves it open"
    );

    cx.simulate_click(control.center(), Modifiers::none());
    check(cx);
    assert_eq!(page.presses.get(), 1, "the control inside took the press");
    assert_eq!(
        page.reached.get().clicks,
        2,
        "and the element under the control saw nothing of it"
    );
}

/// Why this matters: a popover that lets the pointer through is an ordinary layer in stack order, not a slot above the
/// dialogs as the pill is, so a dialog opened while it shows (Settings from a shortcut during the drag-copy notice's 30
/// seconds) covers it: a press on it then belongs to that dialog's veil, and never reaches through to the popover or
/// the page. The reverse order is not tested: its only caller never opens it while a layer that holds focus is open.
///
/// Spec: with a popover that lets the pointer through open on the page, a press on its control is the control's; once a
/// dialog opens over it, a press at the same place reaches neither the control nor the page, and both stay open.
#[gpui::test]
fn a_dialog_opened_over_a_popover_that_lets_the_pointer_through_covers_it(cx: &mut TestAppContext) {
    let (cx, page) = open_passing_page(cx);
    let id = open_passing(cx, page.anchor(), &page.presses);
    let control = bounds(cx, "passing-control");
    cx.simulate_click(control.center(), Modifiers::none());
    check(cx);
    assert_eq!(
        page.presses.get(),
        1,
        "the premise: with nothing over it, the popover's control takes a press"
    );

    let only = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    assert!(
        !bounds(cx, "panel").contains(&control.center()),
        "the premise: the press lands on the dialog's veil, beside the dialog"
    );
    let reached = page.reached.get();
    cx.simulate_click(control.center(), Modifiers::none());
    check(cx);
    assert_eq!(
        page.presses.get(),
        1,
        "under the dialog, a press on the popover's control is the veil's"
    );
    assert_eq!(
        page.reached.get(),
        reached,
        "and reaches nothing on the page"
    );
    assert!(is_open(cx, dialog) && is_open(cx, id), "and nothing closed");
}

/// Why this matters: R-CVZHA lists exactly what closes the drag-copy notice (its time, its ×, the next press in its
/// terminal), and Escape is not on it. Escape goes to the topmost layer the user answers; counted as that layer, a
/// popover that lets the pointer through would close on an Escape meant for something else, and take it from whatever
/// should have had it.
///
/// Spec: with only a popover that lets the pointer through open, Escape from a page control leaves it open, and the
/// layer manager's dismissal answers that it took no Escape.
#[gpui::test]
fn escape_passes_over_a_popover_that_lets_the_pointer_through(cx: &mut TestAppContext) {
    let (cx, page) = open_passing_page(cx);
    let covered = center(cx, "covered");
    cx.simulate_click(point(covered.x, covered.y + px(150.)), Modifiers::none());
    check(cx);
    assert!(
        focused(cx, &page.covered),
        "the premise: a page control holds focus"
    );
    let id = open_passing(cx, page.anchor(), &page.presses);
    keys(cx, "escape");
    assert!(is_open(cx, id), "Escape left the popover open");
    assert!(
        !cx.update(layers::dismiss_top),
        "with nothing else open, Escape is not taken"
    );
    assert!(is_open(cx, id), "and still open");
}

/// Why this matters: with Escape and outside presses passed over, what is left must still close a popover that lets
/// the pointer through, or a notice could outlive what it was about: a reset of the connection closes every layer
/// without asking, and a popover whose anchor element is no longer drawn has nowhere to be.
///
/// Spec: a popover that lets the pointer through closes on a reset ([`layers::close_all`]), and closes when its anchor
/// element is no longer drawn.
#[gpui::test]
fn a_reset_or_its_anchor_going_closes_a_popover_that_lets_the_pointer_through(
    cx: &mut TestAppContext,
) {
    let (cx, page) = open_passing_page(cx);
    let id = open_passing(cx, page.anchor(), &page.presses);
    // Deferred to after this update, as the reset runs from the channel's events: `close_all` updates each window to
    // close its layers, and a window cannot be updated from inside its own update.
    cx.update(|_, cx| cx.defer(layers::close_all));
    settle(cx);
    assert!(!is_open(cx, id), "a reset closed it");

    let id = open_passing(cx, page.anchor(), &page.presses);
    page.anchor_shown.set(false);
    redraw(cx);
    assert!(!is_open(cx, id), "its anchor going closed it");
}

/// Why this matters: a popover that takes focus and lets the pointer through would open with a container no element
/// tracks, so Tab's trap would hold nothing, focus recovery could not find it and closing it would return no focus,
/// and it would lose the outside-press close a menu depends on. Nothing in the types stops the pairing, so a debug
/// build stops at the open that asks for it.
///
/// Spec: opening a menu (a popover with a start) built with [`Popover::passes_pointer`] panics in a debug build.
#[cfg(debug_assertions)]
#[gpui::test]
#[should_panic(expected = "a popover that lets the pointer through never takes focus")]
fn a_menu_that_asks_to_let_the_pointer_through_panics_in_a_debug_build(cx: &mut TestAppContext) {
    let (cx, page) = open_passing_page(cx);
    let start = handle(cx);
    let anchor = page.anchor();
    cx.update(move |window, cx| {
        let view = cx.new(|_| PassingCard {
            presses: Rc::new(Cell::new(0)),
        });
        let mark = Mark::take(cx);
        let menu = Popover::menu(view, cx.focus_handle(), anchor, start).passes_pointer();
        layers::open_popover(menu, &mark, window, cx)
    });
}

/// Why this matters: a press through a popover that lets the pointer through must do to focus what it would do with
/// no popover there, not only reach the press listeners under it. The drag-copy notice is kept inside the window's
/// content area, not its terminal's pane, so part of it can lie over the sidebar or other page space. Tracking the
/// popover's wrapper for focus, as every other layer's is, would add a press handler that prevents the default before
/// any handler under it runs: a press on page space no control takes would no longer send focus to its resting place,
/// and an element under it that GPUI focuses on its own would not be focused.
///
/// Spec: with a page control focused, a press on a popover that lets the pointer through, where it lies over page
/// space no control takes, leaves focus where the same press at the same point leaves it with no popover open, which
/// is off that control.
#[gpui::test]
fn a_press_through_a_popover_that_lets_the_pointer_through_moves_focus_as_without_it(
    cx: &mut TestAppContext,
) {
    let anchor: Rc<RefCell<Option<Anchor>>> = Rc::default();
    let control: Rc<RefCell<Option<FocusHandle>>> = Rc::default();
    let (out, drawn) = (anchor.clone(), control.clone());
    let cx = open(cx, move |window, cx| {
        let Some(focus) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        div()
            .flex()
            .flex_col()
            .child(anchor_element("opener", &out, window, cx))
            // Plain page space under the popover: no listener, so nothing on the page takes a press there.
            .child(
                div()
                    .debug_selector(|| "plain-space".into())
                    .w(px(300.))
                    .h(px(120.)),
            )
            .child(focus::track(
                div()
                    .id("page-control")
                    .debug_selector(|| "page-control".into())
                    .size(px(40.)),
                &focus,
                focus::OnPress::Focus,
            ))
            .into_any_element()
    });
    let page_control = handle(cx);
    control.replace(Some(page_control.clone()));
    redraw(cx);
    let anchor = anchor
        .borrow()
        .clone()
        .expect("the premise: the page drew its anchor");

    // The focus a press at `at` leaves behind, the page control having held focus just before it.
    let focus_after_press = |cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>| {
        click(cx, "page-control");
        assert!(
            focused(cx, &page_control),
            "the premise: the page control holds focus"
        );
        cx.simulate_click(at, Modifiers::none());
        check(cx);
        cx.update(|window, cx| window.focused(cx))
    };

    let id = open_passing(cx, anchor, &Rc::new(Cell::new(0)));
    let (card, plain) = (bounds(cx, "passing-card"), bounds(cx, "plain-space"));
    let at = point(card.left() + px(20.), card.center().y);
    assert!(
        plain.contains(&at)
            && !bounds(cx, "passing-control").contains(&at)
            && !bounds(cx, "page-control").intersects(&card),
        "the premise: the press lands on the card's body over plain page space ({card:?} over {plain:?})"
    );
    let through = focus_after_press(cx, at);
    assert!(is_open(cx, id), "the premise: the popover is still open");
    cx.update(|window, cx| layers::close(id, window, cx));
    settle(cx);

    let without = focus_after_press(cx, at);
    assert!(
        without.as_ref() != Some(&page_control),
        "the premise: without the popover, the press on plain page space takes focus off the page control"
    );
    assert!(
        through == without,
        "the press through the popover left focus where the same press without it does (through the popover the page \
         control kept it: {})",
        through.as_ref() == Some(&page_control)
    );
}

/// Why this matters: the drag-copy notice places itself by a rule of its own (three terminal rows from the release),
/// asked by the layer manager as each frame is laid out. It must get this frame's anchor bounds and its own measured
/// size, so it follows a moved anchor in the frame that moves it, as every popover does, and the area the window's
/// content is laid out in, which it keeps inside. The shared clamp after it still keeps a rule that answers past the
/// area's edges inside the area.
///
/// The test platform draws no client-side decorations, so there the content area is the whole window: this test
/// cannot tell the two apart and does not pin that the rule gets, or the clamp keeps to, the content area rather than
/// the window. The notice's own rule is tested against an area apart from the window (`drag_notice::place`, in the
/// terminal's tests), and the clamp in
/// `a_popover_overflowing_the_right_edge_ends_at_the_content_areas_edge_not_the_windows`.
///
/// Spec: a rule that places the popover 50 pixels right of and below its anchor's bottom-right corner is handed the
/// anchor's drawn bounds, the popover's drawn size and the window's content area (the whole window on the test
/// platform), and the popover is drawn where it said; after the anchor moves down 60 pixels, the one redraw that moves
/// it draws the popover 60 pixels lower; and a rule that answers a point past the window's right and bottom edges has
/// the popover drawn flush inside them.
#[gpui::test]
fn a_popover_placed_by_its_owners_rule_follows_it_each_frame_and_is_kept_inside(
    cx: &mut TestAppContext,
) {
    let pushed_down = Rc::new(Cell::new(false));
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::default();
    let (down, out) = (pushed_down.clone(), anchor_out.clone());
    let cx = open(cx, move |window, cx| {
        div()
            .flex()
            .flex_col()
            .when(down.get(), |column| column.child(div().h(px(60.))))
            .child(anchor_element("opener", &out, window, cx))
            .into_any_element()
    });
    type Asked = Option<(
        gpui::Bounds<gpui::Pixels>,
        gpui::Size<gpui::Pixels>,
        gpui::Bounds<gpui::Pixels>,
    )>;
    let asked: Rc<Cell<Asked>> = Rc::default();
    let past_the_edge = Rc::new(Cell::new(false));
    let (noted, past) = (asked.clone(), past_the_edge.clone());
    let anchor = anchor_out
        .borrow()
        .clone()
        .expect("the premise: the anchor drew")
        .placed_by(move |anchor, size, area| {
            noted.set(Some((anchor, size, area)));
            if past.get() {
                point(area.right() + px(50.), area.bottom() + px(50.))
            } else {
                point(anchor.right() + px(50.), anchor.bottom() + px(50.))
            }
        });
    let id = cx.update(move |window, cx| {
        let view = cx.new(|_| PassingCard {
            presses: Rc::new(Cell::new(0)),
        });
        let mark = Mark::take(cx);
        layers::open_popover(
            Popover::floating(view, cx.focus_handle(), anchor),
            &mark,
            window,
            cx,
        )
    });
    settle(cx);
    assert!(
        id.is_some_and(|id| is_open(cx, id)),
        "the premise: the popover opened"
    );
    let (opener, card) = (bounds(cx, "opener"), bounds(cx, "passing-card"));
    let viewport = cx.update(|window, _| window.viewport_size());
    assert_eq!(
        asked.get(),
        Some((
            opener,
            card.size,
            gpui::Bounds::new(point(px(0.), px(0.)), viewport)
        )),
        "the rule got the anchor's bounds, the popover's size and the window's content area, which is the whole \
         window on the test platform"
    );
    assert_eq!(
        card.origin,
        point(opener.right() + px(50.), opener.bottom() + px(50.)),
        "the popover is where the rule said"
    );

    pushed_down.set(true);
    redraw(cx);
    let moved = bounds(cx, "passing-card");
    assert_eq!(
        bounds(cx, "opener").top() - opener.top(),
        px(60.),
        "the premise: the anchor moved down"
    );
    assert_eq!(
        moved.origin,
        point(card.left(), card.top() + px(60.)),
        "the rule was asked again in the frame that moved the anchor"
    );

    past_the_edge.set(true);
    redraw(cx);
    let clamped = bounds(cx, "passing-card");
    assert_eq!(
        (clamped.right(), clamped.bottom()),
        (viewport.width, viewport.height),
        "a point past the window's edges is clamped flush inside them: {clamped:?} in {viewport:?}"
    );
}

/// Why this matters: a layer opening puts the tooltip away, and makes the next one wait the full delay, because it
/// covers whatever the tooltip was about. A popover that lets the pointer through covers nothing the user is pointing
/// at (the drag-copy notice appears a second and a half after the release), so taking the tooltip down would only
/// cost the user the help they were reading. The pill leaves the tooltip alone for the same reason.
///
/// Spec: a tooltip showing when a popover that lets the pointer through opens is still showing after it opens; one
/// showing when an ordinary floating popover opens is put away.
#[gpui::test]
fn opening_a_popover_that_lets_the_pointer_through_leaves_the_tooltip_up(cx: &mut TestAppContext) {
    let (cx, page) = open_passing_page(cx);
    let tooltip_shown = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| layers::shown_tooltip(window, cx).is_some())
    };
    let owner = cx.update(|_, cx| cx.new(|_| layers::TooltipOwner::default()));
    let at = center(cx, "covered");
    cx.update(|window, cx| layers::show_tooltip_at(&owner, "Probe help".into(), at, window, cx));
    settle(cx);
    assert!(tooltip_shown(cx), "the premise: the tooltip shows");
    open_passing(cx, page.anchor(), &page.presses);
    assert!(tooltip_shown(cx), "opening the popover left the tooltip up");
    open_floating_list(cx, page.anchor());
    assert!(
        !tooltip_shown(cx),
        "the premise: an ordinary popover opening puts it away"
    );
}

// ---- Layers: a popover that lets Tab through -------------------------------------------------------------------------

/// The controls the Tab-through tests draw, as the terminal's top row draws the tunnel pill: a control before the
/// pill, the pill (a button that is also the list's anchor), room for the list to open into, and a control after the
/// pill unless the scene ends at it ([`PillScene`]).
fn pill_controls(page: &PillPage, with_after: bool, pill_anchor: &Anchor) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(button("before", &page.before))
        .child(
            div()
                .relative()
                .w(px(80.))
                .child(button("pill", &page.pill))
                .child(pill_anchor.track()),
        )
        // Room for the list under the pill, so it covers nothing a test clicks.
        .child(div().h(px(120.)))
        .when(with_after, |column| {
            column.child(button("after", &page.after))
        })
}

/// Where the Tab-through tests draw the pill and its neighbours.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PillScene {
    /// On the page, with a control after the pill.
    Page,
    /// On the page, the pill its last control, so a walk out of the list forward has to wrap past the page's end.
    PageEndingAtPill,
    /// Inside a dialog on the page, as a list opened from a dialog's control would be: the dialog is then the trap
    /// below the list.
    Dialog,
}

/// The dialog of [`PillScene::Dialog`]: the pill's controls, in a dialog of their own.
struct PillDialog {
    page: PillPage,
}

impl Render for PillDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pill_anchor = Anchor::for_element("pill-anchor", window, cx);
        self.page.anchor.replace(Some(pill_anchor.clone()));
        div()
            .debug_selector(|| "pill-dialog".into())
            .w(px(300.))
            .p(px(20.))
            .child(pill_controls(&self.page, true, &pill_anchor))
    }
}

/// What the Tab-through tests hold of their scene: the controls before, at and after the pill, and the pill's anchor
/// as last drawn. Clones share the anchor.
#[derive(Clone)]
struct PillPage {
    before: FocusHandle,
    pill: FocusHandle,
    after: FocusHandle,
    anchor: Rc<RefCell<Option<Anchor>>>,
}

impl PillPage {
    /// Open the page of [`PillScene::Page`].
    fn open(cx: &mut TestAppContext) -> (&mut VisualTestContext, PillPage) {
        PillPage::open_scene(cx, PillScene::Page)
    }

    /// Open a window drawing `scene`, and a spot of empty page under "elsewhere". Nothing holds focus but the root
    /// until a test moves it, except in [`PillScene::Dialog`], whose dialog starts on the control before the pill.
    fn open_scene(cx: &mut TestAppContext, scene: PillScene) -> (&mut VisualTestContext, PillPage) {
        let drawn: Rc<RefCell<Option<PillPage>>> = Rc::new(RefCell::new(None));
        let on_page = drawn.clone();
        let cx = open(cx, move |window, cx| {
            let mut column = div().flex().flex_col();
            if scene != PillScene::Dialog
                && let Some(page) = on_page.borrow().clone()
            {
                let pill_anchor = Anchor::for_element("pill-anchor", window, cx);
                page.anchor.replace(Some(pill_anchor.clone()));
                column = column.child(pill_controls(&page, scene == PillScene::Page, &pill_anchor));
            }
            column
                .child(div().debug_selector(|| "elsewhere".into()).size(px(40.)))
                .into_any_element()
        });
        let page = PillPage {
            before: handle(cx),
            pill: handle(cx),
            after: handle(cx),
            anchor: Rc::new(RefCell::new(None)),
        };
        drawn.replace(Some(page.clone()));
        redraw(cx);
        if scene == PillScene::Dialog {
            let (in_dialog, start, container) = (page.clone(), page.before.clone(), handle(cx));
            let id = cx.update(move |window, cx| {
                let view = cx.new(|_| PillDialog { page: in_dialog });
                let mark = Mark::take(cx);
                layers::open_dialog(
                    Dialog {
                        view: view.into(),
                        container,
                        start,
                        subject: None,
                        main_action: None,
                        keeps_focus_on_empty_click: true,
                        returns_to: focus::ReturnTo::Opener,
                        on_dismiss: None,
                        placement: DialogPlacement::Centered,
                        dismiss_on_outside_press: false,
                    },
                    &mark,
                    window,
                    cx,
                )
            });
            settle(cx);
            assert!(id.is_some(), "the premise: the pill's dialog opened");
        }
        (cx, page)
    }

    /// Open the tunnel list's stand-in below the pill, starting on the first of `controls`, letting Tab through and
    /// returning focus to the pill, for a mark taken now. Returns its id and the switch that takes its last control
    /// away ([`Panel`]).
    fn open_list(
        &self,
        cx: &mut VisualTestContext,
        controls: Vec<(&'static str, FocusHandle)>,
    ) -> (LayerId, Rc<Cell<bool>>) {
        let start = controls[0].1.clone();
        let anchor = self.anchor.borrow().clone().unwrap();
        let pill = self.pill.clone();
        let shown = Rc::new(Cell::new(true));
        let panel_shown = shown.clone();
        let id = cx.update(move |window, cx| {
            let view = cx.new(|_| Panel {
                controls,
                shown: panel_shown,
            });
            let mark = Mark::take(cx);
            layers::open_popover(
                Popover::menu(view, cx.focus_handle(), anchor, start)
                    .returns_to(focus::ReturnTo::Control(pill))
                    .tab_through(),
                &mark,
                window,
                cx,
            )
        });
        settle(cx);
        match id {
            Some(id) => (id, shown),
            None => panic!("the premise: the list opened"),
        }
    }
}

/// Why this matters: R-Z7T07's tunnel list ("Tab moves through its controls, and leaving the list closes it without
/// reclaiming focus") is a list of ordinary controls in the page's Tab order, not a menu that keeps Tab in. GPUI orders
/// Tab by paint order and paints every overlay after the page, so without the coordinator's splice Tab from the list's
/// last control would wrap to the window's first control and Shift+Tab from its first would land on the page's last,
/// nowhere near the pill. And a trap would leave the controls after the pill unreachable while the list is open.
///
/// Specified: the list takes focus on its first control when it opens, holds the keyboard (`focus_layer_open`) and
/// traps nothing (`trap`). Tab walks its controls, and from the last goes to the control after the pill, closing the
/// list. Shift+Tab from its first control reaches the pill, which leaves the list open (the pill is not outside it, as
/// in the old app, where the list lived inside the pill's element); Tab from the pill enters the list's first control;
/// Shift+Tab from the pill reaches the control before it and closes the list.
#[gpui::test]
fn tab_and_shift_tab_walk_a_list_that_lets_tab_through_in_page_order(cx: &mut TestAppContext) {
    let (cx, page) = PillPage::open(cx);
    let (one, two) = (handle(cx), handle(cx));
    let items = vec![("one", one.clone()), ("two", two.clone())];

    let (list, _) = page.open_list(cx, items.clone());
    assert!(
        focused(cx, &one),
        "the premise: the list starts on its first control"
    );
    assert!(
        cx.update(
            |window, cx| layers::focus_layer_open(window, cx) && layers::trap(window, cx).is_none()
        ),
        "the list holds the keyboard but traps no Tab"
    );
    keys(cx, "tab");
    assert!(focused(cx, &two), "Tab walks the list's controls");
    keys(cx, "tab");
    settle(cx);
    assert!(
        focused(cx, &page.after),
        "Tab from the list's last control goes on to the control after the pill"
    );
    assert!(!is_open(cx, list), "and focus leaving the list closed it");

    let (list, _) = page.open_list(cx, items.clone());
    keys(cx, "shift-tab");
    settle(cx);
    assert!(
        focused(cx, &page.pill),
        "Shift+Tab from the list's first control reaches the pill"
    );
    assert!(
        is_open(cx, list),
        "focus on the pill does not close the list"
    );
    keys(cx, "tab");
    assert!(
        focused(cx, &one),
        "Tab from the pill enters the list, which follows it in Tab order"
    );
    keys(cx, "shift-tab shift-tab");
    settle(cx);
    assert!(
        focused(cx, &page.before),
        "Shift+Tab from the pill reaches the control before it"
    );
    assert!(!is_open(cx, list), "and focus leaving the list closed it");
}

/// Why this matters: R-Z7T07, Escape closes the tunnel list and returns focus as R-DK175 says, to where it was before
/// the list opened: the pill only if it held focus then. On macOS a click on the pill leaves it unfocused, so the pill
/// the list names (its place in Tab order) must not take focus by that name alone. Focus can also rest on the pill
/// itself while the list is open (Shift+Tab from the list's first control), and Escape there must leave it on the
/// pill rather than send it back to whatever held focus before. This also keeps the close that returns no focus (focus
/// leaving the list) from taking Escape's return with it.
///
/// Specified: with the pill holding focus as the list opens, Escape from a control of the list closes it with focus on
/// the pill. With the control before the pill holding focus as the list opens (as after a macOS click on the pill),
/// Escape returns focus to that control. With focus moved from the list to the pill by Shift+Tab, Escape closes the
/// list and focus stays on the pill.
#[gpui::test]
fn escape_closes_a_list_that_lets_tab_through_and_returns_focus_where_it_was(
    cx: &mut TestAppContext,
) {
    let (cx, page) = PillPage::open(cx);
    let (one, two) = (handle(cx), handle(cx));
    let items = vec![("one", one.clone()), ("two", two.clone())];
    keys(cx, "tab tab");
    assert!(
        focused(cx, &page.pill),
        "the premise: Tab put focus on the pill"
    );
    let (list, _) = page.open_list(cx, items.clone());
    keys(cx, "tab");
    assert!(focused(cx, &two), "the premise: focus is inside the list");
    keys(cx, "escape");
    assert!(!is_open(cx, list), "Escape closed the list");
    assert!(
        focused(cx, &page.pill),
        "and returned focus to the pill, which held it as the list opened"
    );

    keys(cx, "shift-tab");
    assert!(
        focused(cx, &page.before),
        "the premise: focus is on the control before the pill"
    );
    let (list, _) = page.open_list(cx, items.clone());
    keys(cx, "escape");
    assert!(!is_open(cx, list), "Escape closed the list");
    assert!(
        focused(cx, &page.before),
        "and returned focus to the control that held it as the list opened, not to the pill"
    );

    let (list, _) = page.open_list(cx, items);
    keys(cx, "shift-tab");
    assert!(
        focused(cx, &page.pill) && is_open(cx, list),
        "the premise: Shift+Tab from the list's first control reached the pill with the list still open"
    );
    keys(cx, "escape");
    assert!(!is_open(cx, list), "Escape on the pill closed the list");
    assert!(focused(cx, &page.pill), "and focus stayed on the pill");
}

/// Why this matters: R-Z7T07's "leaving the list closes it without reclaiming focus" covers the pointer too. A menu
/// closed by an outside press returns focus to its opener; this list must not, or a click on another control (or, on
/// macOS, where a click focuses no button, a click anywhere) would put focus back on the pill instead of where the user
/// went.
///
/// Specified: a press on the page's empty space, or on a control after the pill (with either platform's click rule),
/// closes the list and leaves focus off the pill: on the control where a click focuses it, and home where the press
/// focuses nothing (the empty page, or a button where clicks focus none). A press on the pill itself, which is the
/// list's anchor, leaves it open for the pill's own toggle to decide, and the pill taking focus from it (Linux) is not
/// leaving.
#[gpui::test]
fn a_press_elsewhere_closes_a_list_that_lets_tab_through_without_reclaiming_focus(
    cx: &mut TestAppContext,
) {
    let (cx, page) = PillPage::open(cx);
    let one = handle(cx);
    let items = vec![("one", one.clone())];
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    // A home other than the pill, standing in for the terminal, so a press that focuses nothing shows where focus
    // rests after it.
    let home = page.before.clone();
    cx.update(move |window, cx| focus::set_home(Some(&home), window, cx));
    settle(cx);

    let (list, _) = page.open_list(cx, items.clone());
    click(cx, "elsewhere");
    settle(cx);
    assert!(
        !is_open(cx, list),
        "a press on the empty page closed the list"
    );
    assert!(
        focused(cx, &page.before),
        "and focus went home, not back to the pill"
    );

    let (list, _) = page.open_list(cx, items.clone());
    click(cx, "after");
    settle(cx);
    assert!(
        !is_open(cx, list),
        "a press on another control closed the list"
    );
    assert!(
        focused(cx, &page.after),
        "and focus is on that control, where a click focuses controls"
    );

    let (list, _) = page.open_list(cx, items.clone());
    click(cx, "pill");
    settle(cx);
    assert!(
        focused(cx, &page.pill),
        "the premise: the press focused the pill"
    );
    assert!(
        is_open(cx, list),
        "a press on the pill is the pill's, and focus there is not leaving"
    );
    keys(cx, "escape");
    assert!(!is_open(cx, list), "the premise: Escape closed the list");

    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    let (list, _) = page.open_list(cx, items);
    click(cx, "after");
    settle(cx);
    assert!(
        !is_open(cx, list),
        "a press on another control closed the list where clicks focus no button"
    );
    assert!(
        focused(cx, &page.before),
        "and focus, left on a control no longer drawn, recovered home rather than going back to the pill"
    );
}

/// Why this matters: closing one tunnel takes its row, and the close button that held focus, out of the list. R-KR9GC:
/// "When the focused control goes away, focus moves to the closest remaining control". The focus coordinator's recovery
/// does that for any layer that holds focus, but GPUI reports the lost focus as focus leaving the list, so the rule that
/// closes the list on leaving must see where recovery put focus rather than the report.
///
/// Specified: when the focused control of a list that lets Tab through goes away, focus moves to the list's remaining
/// control and the list stays open.
#[gpui::test]
fn a_list_that_lets_tab_through_keeps_focus_when_its_focused_control_goes(cx: &mut TestAppContext) {
    let (cx, page) = PillPage::open(cx);
    let (one, two) = (handle(cx), handle(cx));
    let (list, last_shown) = page.open_list(cx, vec![("one", one.clone()), ("two", two.clone())]);
    keys(cx, "tab");
    assert!(
        focused(cx, &two),
        "the premise: the last control holds focus"
    );
    last_shown.set(false);
    redraw(cx);
    settle(cx);
    assert!(
        focused(cx, &one),
        "focus moved to the list's remaining control"
    );
    assert!(is_open(cx, list), "and the list stayed open");
}

/// Why this matters: a list opened from a control inside a dialog has the dialog as the trap below it, and the layer
/// manager draws each layer apart, so the dialog's container never contains the list's controls. A walk that let only
/// stops inside the trap qualify would pass over every control of the list and leave it, so Tab could never reach the
/// list and it would close at once.
///
/// Specified: with the pill inside a dialog, Tab walks the list's controls and from the last reaches the dialog's
/// control after the pill, closing the list and leaving the dialog open; Shift+Tab from the list's first control
/// reaches the pill, and Tab from the pill enters the list.
#[gpui::test]
fn tab_walks_a_list_that_lets_tab_through_inside_a_dialog(cx: &mut TestAppContext) {
    let (cx, page) = PillPage::open_scene(cx, PillScene::Dialog);
    cx.simulate_accessibility_activation();
    assert!(
        focused(cx, &page.before),
        "the premise: the dialog starts on the control before the pill"
    );
    let (one, two) = (handle(cx), handle(cx));
    let items = vec![("one", one.clone()), ("two", two.clone())];

    let (list, _) = page.open_list(cx, items.clone());
    // The dialog still traps Tab. Its higher list remains reachable to a screen reader even
    // though the controls in it aren't descendants of the dialog in the dispatch tree.
    cx.update(|window, cx| {
        assert!(one.is_focused(window));
        window.simulate_accessibility_focus("two", cx);
        assert!(two.is_focused(window));
        window.simulate_accessibility_focus("one", cx);
        assert!(one.is_focused(window));
    });
    settle(cx);
    keys(cx, "tab");
    assert!(focused(cx, &two), "Tab walks the list's controls");
    keys(cx, "tab");
    settle(cx);
    assert!(
        focused(cx, &page.after),
        "Tab from the list's last control reaches the dialog's control after the pill"
    );
    assert!(!is_open(cx, list), "and focus leaving the list closed it");
    assert!(
        cx.update(|window, cx| layers::trap(window, cx).is_some()),
        "while the dialog stays open, holding Tab"
    );

    let (list, _) = page.open_list(cx, items);
    keys(cx, "shift-tab");
    settle(cx);
    assert!(
        focused(cx, &page.pill),
        "Shift+Tab from the list's first control reaches the pill in the dialog"
    );
    keys(cx, "tab");
    assert!(focused(cx, &one), "Tab from the pill enters the list");
    assert!(is_open(cx, list), "and the list stayed open throughout");
}

/// Send an auto-repeat of `key`, held down since its last press (a key-down with `is_held` set), and check.
fn held(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = match Keystroke::parse(key) {
        Ok(keystroke) => keystroke.with_simulated_ime(),
        Err(error) => panic!("{key} is not a keystroke: {error}"),
    };
    cx.simulate_event(KeyDownEvent {
        native_key: None,
        keystroke,
        is_held: true,
        prefer_character_input: false,
    });
    check(cx);
}

/// Why this matters: a held Escape closes one layer and then reaches nothing (the focus coordinator swallows the
/// repeats of a dismissal). With focus on the pill while its list is open, focus is outside the layer Escape closes, a
/// state no other layer has; unless that dismissal is noted like one from inside the list, the repeats go on to close
/// the dialog the pill sits in.
///
/// Specified: with the pill inside a dialog and focus on it while its list is open, Escape closes the list and leaves
/// focus on the pill, and a held repeat of that Escape leaves the dialog open with focus still on the pill.
#[gpui::test]
fn a_held_escape_on_the_pill_closes_only_its_list(cx: &mut TestAppContext) {
    let (cx, page) = PillPage::open_scene(cx, PillScene::Dialog);
    let one = handle(cx);
    let (list, _) = page.open_list(cx, vec![("one", one.clone())]);
    keys(cx, "shift-tab");
    settle(cx);
    assert!(
        focused(cx, &page.pill) && is_open(cx, list),
        "the premise: focus is on the pill, with the list open"
    );
    keys(cx, "escape");
    settle(cx);
    assert!(!is_open(cx, list), "Escape on the pill closed the list");
    assert!(focused(cx, &page.pill), "and left focus on the pill");
    held(cx, "escape");
    settle(cx);
    assert!(
        cx.update(|window, cx| layers::trap(window, cx).is_some()),
        "the held repeat left the pill's dialog open"
    );
    assert!(focused(cx, &page.pill), "with focus still on the pill");
}

/// Why this matters: Escape on the pill counts the pill as inside its list so that the dismissal is noted (the test
/// above), but only Escape may: the pill's own toggle closes its list with an ordinary close while focus is on the
/// pill, and if that close were noted too, the same key pressed again within the repeat interval, a deliberate press
/// to reopen the list, would be swallowed.
///
/// Specified: with focus on the pill while its list is open, a key press followed by an ordinary close of the list
/// returns no focus; once focus has moved elsewhere without a key press, a fresh press of the same key still counts as
/// the user moving on.
#[gpui::test]
fn an_ordinary_close_from_the_pill_keeps_a_fresh_press(cx: &mut TestAppContext) {
    let (cx, page) = PillPage::open(cx);
    let one = handle(cx);
    let (list, _) = page.open_list(cx, vec![("one", one.clone())]);
    keys(cx, "shift-tab");
    settle(cx);
    assert!(
        focused(cx, &page.pill) && is_open(cx, list),
        "the premise: the pill holds focus with its list open"
    );
    keys(cx, "x");
    cx.update(|window, cx| layers::close(list, window, cx));
    settle(cx);
    assert!(
        !is_open(cx, list),
        "the premise: the ordinary close closed the list"
    );
    let before = page.before.clone();
    cx.update(move |window, cx| {
        let mark = Mark::take(cx);
        focus::focus_control(&before, &mark, window, cx)
    });
    settle(cx);
    assert!(
        focused(cx, &page.before),
        "the premise: focus moved elsewhere without a key press"
    );
    let mark = cx.update(|_, cx| Mark::take(cx));
    keys(cx, "x");
    assert!(
        cx.update(|_, cx| focus::has_moved_on(&mark, cx)),
        "a fresh press of the key pressed before the ordinary close still counts"
    );
}

/// Why this matters: GPUI orders the list's controls after the whole page, so a walk out of the list that has to wrap
/// past the page's end passes them again on its way round. Counted as stops already seen, they would end the walk as if
/// it had come full circle, and focus would stay in the list.
///
/// Specified: with the pill the page's last control, Tab from the list's last control wraps to the page's first
/// control and closes the list.
#[gpui::test]
fn tab_out_of_a_list_that_lets_tab_through_wraps_past_the_pages_end(cx: &mut TestAppContext) {
    let (cx, page) = PillPage::open_scene(cx, PillScene::PageEndingAtPill);
    let (one, two) = (handle(cx), handle(cx));
    let (list, _) = page.open_list(cx, vec![("one", one.clone()), ("two", two.clone())]);
    keys(cx, "tab");
    assert!(
        focused(cx, &two),
        "the premise: the list's last control holds focus"
    );
    keys(cx, "tab");
    settle(cx);
    assert!(
        focused(cx, &page.before),
        "Tab wrapped past the pill, the page's last control, to its first"
    );
    assert!(!is_open(cx, list), "and focus leaving the list closed it");
}

/// Why this matters: a control of the list may ask something in a layer of its own, which takes focus out of the list
/// without the user leaving it. Closing the list then would also close the question opened from it, as a layer that
/// takes focus closes the layers opened from it.
///
/// Specified: a dialog opened from a control of a list that lets Tab through takes focus and leaves the list open;
/// when the dialog is dismissed, focus is back on that control and the list is still open.
#[gpui::test]
fn a_layer_opened_above_a_list_that_lets_tab_through_leaves_it_open(cx: &mut TestAppContext) {
    let (cx, page) = PillPage::open(cx);
    let one = handle(cx);
    let (list, _) = page.open_list(cx, vec![("one", one.clone())]);
    assert!(
        focused(cx, &one),
        "the premise: focus is on the list's control"
    );
    let asked = handle(cx);
    let (question, _, _) = open_dialog(cx, vec![("asked", asked.clone())], &asked);
    settle(cx);
    assert!(focused(cx, &asked), "the premise: the dialog took focus");
    assert!(
        is_open(cx, list),
        "focus in a layer above the list is not leaving it"
    );
    keys(cx, "escape");
    settle(cx);
    assert!(
        !is_open(cx, question),
        "the premise: Escape closed the dialog"
    );
    assert!(
        focused(cx, &one) && is_open(cx, list),
        "focus went back to the list's control, and the list is still open"
    );
}

/// Why this matters: GPUI reports focus leaving every focused element when the window stops being active, though no
/// focus moved. The old list stayed open when the user switched apps (the browser's active element did not change),
/// and closing it then would lose the user's place.
///
/// Specified: with focus in a list that lets Tab through, the window going inactive leaves the list open and focus
/// where it was.
#[gpui::test]
fn switching_apps_leaves_a_list_that_lets_tab_through_open(cx: &mut TestAppContext) {
    let (cx, page) = PillPage::open(cx);
    let (one, two) = (handle(cx), handle(cx));
    let (list, _) = page.open_list(cx, vec![("one", one.clone()), ("two", two.clone())]);
    keys(cx, "tab");
    assert!(focused(cx, &two), "the premise: focus is inside the list");
    cx.deactivate_window();
    settle(cx);
    assert!(
        cx.update(|window, _| !window.is_window_active()),
        "the premise: the window is inactive"
    );
    assert!(
        is_open(cx, list),
        "the window going inactive left the list open"
    );
    assert!(focused(cx, &two), "and focus where it was");
    cx.update(|window, _| window.activate_window());
    settle(cx);
    assert!(is_open(cx, list), "and coming back left it open too");
}

// ---- Layers: what a close takes with it ------------------------------------------------------------------------------

/// What the close tests hold of their scene: the page control the user is in when something opens (the terminal, or a
/// field), the anchor element a popover sits on, and the switch that stops the anchor being drawn.
struct CloseScene {
    page: FocusHandle,
    anchor: Rc<RefCell<Option<Anchor>>>,
    anchor_shown: Rc<Cell<bool>>,
}

impl CloseScene {
    /// Open a window drawing a page control above an anchor element, with focus on the page control.
    fn open(cx: &mut TestAppContext) -> (&mut VisualTestContext, CloseScene) {
        let anchor: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
        let anchor_shown = Rc::new(Cell::new(true));
        let page = Rc::new(RefCell::new(None::<FocusHandle>));
        let (out, shown, drawn_page) = (anchor.clone(), anchor_shown.clone(), page.clone());
        let cx = open(cx, move |window, cx| {
            let column = div().flex().flex_col().gap(px(8.)).children(
                drawn_page
                    .borrow()
                    .clone()
                    .map(|focus| button("page", &focus)),
            );
            if shown.get() {
                column.child(anchor_element("field", &out, window, cx))
            } else {
                column
            }
            .into_any_element()
        });
        let focus = handle(cx);
        page.replace(Some(focus.clone()));
        redraw(cx);
        click(cx, "page");
        assert!(
            focused(cx, &focus),
            "the premise: the page control holds focus"
        );
        let scene = CloseScene {
            page: focus,
            anchor,
            anchor_shown,
        };
        (cx, scene)
    }

    /// The anchor as last drawn. Panics if it was never drawn, since every caller opens a layer on it.
    fn anchor(&self) -> Anchor {
        match self.anchor.borrow().clone() {
            Some(anchor) => anchor.matching_width(),
            None => panic!("the premise: the anchor was drawn"),
        }
    }

    /// A floating list on the anchor (a popover that never takes focus, standing in for the terminal's link
    /// disclosure), then a dialog over it, opened from the page control as a shortcut opens Rename there. Checks that
    /// both are open and focus is on the dialog's control.
    fn list_under_dialog(&self, cx: &mut VisualTestContext) -> (LayerId, LayerId, FocusHandle) {
        let list = open_floating_list(cx, self.anchor());
        assert!(
            focused(cx, &self.page),
            "the premise: the list left focus on the page"
        );
        let only = handle(cx);
        let (dialog, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
        assert!(
            is_open(cx, list) && is_open(cx, dialog),
            "the premise: the list and the dialog over it are open"
        );
        assert!(focused(cx, &only), "the premise: focus is in the dialog");
        (list, dialog, only)
    }
}

/// Why this matters: a popover that never takes focus (the terminal's link destination display, a floating list) shows
/// while the user keeps typing or pointing on the page, so a dialog the user opens then (the quick switcher, Rename,
/// Delete) lands above it. The popover goes on its own schedule: its owner closes it when the pointer leaves the link,
/// a press outside it closes it, and so does its anchor no longer being drawn. Had that close taken every layer above
/// the popover with it, as a menu's close does, the dialog the user is working in would vanish under them.
///
/// Specified: with a dialog opened over such a popover, closing the popover by its id, by its anchor going and by a
/// press outside it (on the dialog's own control) each close the popover only: the dialog stays open and focus stays on
/// its control. The dialog's own close still returns focus to the page control it was opened from.
#[gpui::test]
fn a_dialog_over_a_popover_that_never_takes_focus_outlives_its_close(cx: &mut TestAppContext) {
    let (cx, scene) = CloseScene::open(cx);

    let (list, dialog, only) = scene.list_under_dialog(cx);
    cx.update(|window, cx| layers::close(list, window, cx));
    settle(cx);
    assert!(!is_open(cx, list), "closing the list closed it");
    assert!(is_open(cx, dialog), "and left the dialog over it open");
    assert!(focused(cx, &only), "with focus still in the dialog");
    keys(cx, "escape");
    assert!(
        !is_open(cx, dialog),
        "the premise: Escape closed the dialog"
    );
    assert!(
        focused(cx, &scene.page),
        "the dialog's close returned focus to the page control it was opened from"
    );

    let (list, dialog, only) = scene.list_under_dialog(cx);
    scene.anchor_shown.set(false);
    redraw(cx);
    assert!(
        !is_open(cx, list),
        "the list closed when its anchor was no longer drawn"
    );
    assert!(is_open(cx, dialog), "and left the dialog over it open");
    assert!(focused(cx, &only), "with focus still in the dialog");
    keys(cx, "escape");
    assert!(
        !is_open(cx, dialog),
        "the premise: Escape closed the dialog"
    );
    scene.anchor_shown.set(true);
    redraw(cx);

    let (list, dialog, only) = scene.list_under_dialog(cx);
    click(cx, "only");
    assert!(!is_open(cx, list), "a press outside the list closed it");
    assert!(
        is_open(cx, dialog),
        "and left the dialog the press was in open"
    );
    assert!(focused(cx, &only), "with focus still in the dialog");
}

/// Why this matters: a layer that takes focus owns what was opened from it, and since focus stays inside the topmost
/// such layer, whatever opens over it from the page or a control is opened from there. A dialog opened from a menu's
/// item must go with the menu, or it would be left over a page whose menu is gone. The popover that never takes focus
/// owns nothing (the test above), and a layer opened from an approval card belongs to no layer (the tests at the end of
/// this file).
///
/// Specified: closing a menu with a dialog opened over it closes the dialog too, and focus returns to the page control
/// that held it when the menu opened.
#[gpui::test]
fn closing_a_layer_that_takes_focus_closes_what_was_opened_over_it(cx: &mut TestAppContext) {
    let (cx, scene) = CloseScene::open(cx);
    let item = handle(cx);
    let menu = open_menu(cx, scene.anchor(), vec![("item", item.clone())]);
    assert!(focused(cx, &item), "the premise: the menu took focus");
    let only = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    assert!(focused(cx, &only), "the premise: focus is in the dialog");

    cx.update(|window, cx| layers::close(menu, window, cx));
    settle(cx);
    assert!(!is_open(cx, menu), "closing the menu closed it");
    assert!(!is_open(cx, dialog), "and the dialog opened over it");
    assert!(
        focused(cx, &scene.page),
        "focus returned to the page control that held it when the menu opened"
    );
}

/// Why this matters: a reset of the connection to the helm closes every layer (R-KD04V), and a dialog left behind would
/// keep its veil over the inert window. The reset must not reach the layers through a close of the bottom one: when
/// that is a popover that never takes focus, it closes alone.
///
/// Specified: a reset with a dialog open over a popover that never takes focus closes both, and focus returns to the
/// page control the dialog was opened from.
#[gpui::test]
fn a_reset_closes_a_dialog_over_a_popover_that_never_takes_focus(cx: &mut TestAppContext) {
    let (cx, scene) = CloseScene::open(cx);
    let (list, dialog, _) = scene.list_under_dialog(cx);
    // Deferred to after this update, as the reset runs from the channel's events: `close_all` updates each window to
    // close its layers, and a window cannot be updated from inside its own update.
    cx.update(|_, cx| cx.defer(layers::close_all));
    settle(cx);
    assert!(
        !is_open(cx, list) && !is_open(cx, dialog),
        "the reset closed the list and the dialog over it"
    );
    assert!(
        focused(cx, &scene.page),
        "focus returned to the page control the dialog was opened from"
    );
}

// ---- Layers: a session as a subject ----------------------------------------------------------------------------------

/// Why this matters: a Delete question about a session must close when that session is deleted from the command line or
/// by an agent (R-2805S: a layer closes "when the thing it is about is gone"), but a session missing from one pushed
/// listing is not always gone: the helm cuts long lists at its cap, a filter hides rows, and a failed read lists
/// nothing. A question that closed on those would vanish under the user's pointer on a passing read error. The rule is
/// the one the selected session's survivor uses, so the two can never disagree about the same session.
///
/// Specification: a question with `Subject::session("b")` stays open while another session goes, and while listings
/// that are truncated, filtered or unavailable lack `b`; it closes once a complete, available, unfiltered listing lacks
/// it. A question about a session such a listing already lacks closes as soon as it opens.
#[gpui::test]
fn a_question_about_a_session_closes_only_when_a_complete_listing_proves_it_gone(
    cx: &mut TestAppContext,
) {
    use farhelm_helm_client::fake::FakeHelm;
    use farhelm_proto::ui_channel::{
        Availability, Collection, CollectionChanges, CollectionMeta, ListCounts, SessionRow,
    };

    use crate::test_support::{meta, sessions};

    let cx = open(cx, |_, _| div().into_any_element());
    let (mut fake, handle, events) = FakeHelm::new();
    let _connection = cx.update(|_, cx| crate::session::start(handle, events, None, cx));
    fake.connect(vec![sessions(&["a", "b"])]);
    cx.run_until_parked();
    let listed = cx.update(|_, cx| {
        crate::session::current_store(cx).map(|store| {
            let collections = store.read(cx).collections();
            ["a", "b"].map(|key| collections.get::<SessionRow>(key).is_some())
        })
    });
    assert_eq!(
        listed,
        Some([true, true]),
        "the premise: the store holds both sessions"
    );
    /// Ask about `key`, with the session as the question's subject; `None` if nothing opened.
    fn ask(cx: &mut VisualTestContext, key: &'static str) -> Option<LayerId> {
        let layer = cx.update(|window, cx| {
            let mark = Mark::take(cx);
            let Some(subject) = Subject::session(key, cx) else {
                panic!("the premise: a UI session is live, so a session subject can be made")
            };
            prompt::ask(
                question(key),
                Some(subject),
                &mark,
                |_, _, _| {},
                window,
                cx,
            )
        });
        cx.run_until_parked();
        check(cx);
        layer
    }
    fn push(
        fake: &mut FakeHelm,
        cx: &mut VisualTestContext,
        meta: CollectionMeta,
        remove: &[&str],
    ) {
        fake.push(CollectionChanges {
            collection: Collection::Sessions,
            meta,
            upsert: vec![],
            remove: remove.iter().map(|key| key.to_string()).collect(),
        });
        cx.run_until_parked();
        check(cx);
    }
    fn counts(truncated: bool, matching: Option<u64>) -> Option<ListCounts> {
        Some(ListCounts {
            total: 2,
            matching,
            truncated,
        })
    }

    let Some(layer) = ask(cx, "b") else {
        panic!("the premise: the question about b opened")
    };
    push(&mut fake, cx, meta(&["b"]), &["a"]);
    assert!(is_open(cx, layer), "another session going leaves it open");
    let mut truncated = meta(&[]);
    truncated.counts = counts(true, None);
    push(&mut fake, cx, truncated, &["b"]);
    assert!(is_open(cx, layer), "a truncated listing proves nothing");
    let mut filtered = meta(&[]);
    filtered.counts = counts(false, Some(0));
    push(&mut fake, cx, filtered, &[]);
    assert!(is_open(cx, layer), "a filtered listing proves nothing");
    let mut unavailable = meta(&[]);
    unavailable.availability = Availability::Unavailable {
        error: "the session store could not be read".into(),
    };
    push(&mut fake, cx, unavailable, &[]);
    assert!(is_open(cx, layer), "an unavailable listing proves nothing");
    push(&mut fake, cx, meta(&[]), &[]);
    assert!(
        !is_open(cx, layer),
        "a complete listing without b closed it"
    );

    let Some(gone) = ask(cx, "b") else {
        panic!("the premise: a question about a session already proven gone still opens")
    };
    assert!(!is_open(cx, gone), "and closes at once");
}

// ---- Menus: arrows and the pointer -----------------------------------------------------------------------------------

/// A menu whose items take the highlight when the pointer enters them, as the session row's menu items will.
struct HoverMenu {
    items: Vec<(&'static str, FocusHandle)>,
}

impl Render for HoverMenu {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        layers::panel(cx)
            .debug_selector(|| "menu".into())
            .w(px(160.))
            .children(self.items.iter().map(|(id, focus)| hover_item(id, focus)))
    }
}

/// `button(id, focus)`, taking the highlight when the pointer enters it.
fn hover_item(id: &'static str, focus: &FocusHandle) -> impl IntoElement + use<> {
    let highlight = focus.clone();
    div()
        .id(gpui::ElementId::Name(format!("{id}-hover").into()))
        .on_hover(move |hovered, window, cx| {
            if *hovered {
                focus::highlight(&highlight, window, cx);
            }
        })
        .child(button(id, focus))
}

/// Why this matters: R-W4PPP has menus use their own arrow keys and R-9GM3R says "A dropdown or context menu has one
/// highlight, set by whichever moved last (pointer or keys)". The old menus walked every item with the arrows and
/// wrapped at both ends (`sidebar.spec.ts` at reference commit `24bc0580`). Tab is no substitute: on a Mac with
/// Keyboard navigation off it skips buttons, and every menu item is one.
///
/// Specification: with Tab reaching text fields only, Down and Up in a menu move through every item and wrap at both
/// ends, never reaching the page behind. Moving the pointer onto an item moves the highlight there, and the arrows go
/// on from it. The pointer over the page behind an open menu takes nothing out of the menu.
#[gpui::test]
fn arrows_walk_every_menu_item_and_wrap_and_the_pointer_moves_the_same_highlight(
    cx: &mut TestAppContext,
) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let page = Rc::new(RefCell::new(None::<FocusHandle>));
    let (out, drawn) = (anchor_out.clone(), page.clone());
    let cx = open(cx, move |window, cx| {
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(
                drawn
                    .borrow()
                    .clone()
                    .map(|focus| hover_item("page", &focus)),
            )
            .child(anchor_element("opener", &out, window, cx))
            .into_any_element()
    });
    let reach = Rc::new(Cell::new(focus::TabReach::TextFieldsAndPopups));
    follow(cx, &reach);
    let behind = handle(cx);
    page.replace(Some(behind.clone()));
    redraw(cx);
    let items = [handle(cx), handle(cx), handle(cx)];
    let anchor = anchor_out.borrow().clone().unwrap();
    let start = items[0].clone();
    let view_items = vec![
        ("first", items[0].clone()),
        ("second", items[1].clone()),
        ("third", items[2].clone()),
    ];
    let id = cx.update(move |window, cx| {
        let view = cx.new(|_| HoverMenu { items: view_items });
        let mark = Mark::take(cx);
        layers::open_popover(
            Popover::menu(view, cx.focus_handle(), anchor, start),
            &mark,
            window,
            cx,
        )
    });
    cx.run_until_parked();
    check(cx);
    assert!(id.is_some(), "the premise: the menu opened");
    let at = |cx: &mut VisualTestContext| items.iter().position(|item| focused(cx, item));
    assert_eq!(
        at(cx),
        Some(0),
        "the premise: the menu starts on its first item"
    );

    for expected in [1, 2, 0] {
        keys(cx, "down");
        assert_eq!(at(cx), Some(expected), "Down reaches every item and wraps");
    }
    for expected in [2, 1, 0, 2] {
        keys(cx, "up");
        assert_eq!(at(cx), Some(expected), "Up reaches every item and wraps");
    }

    let second = center(cx, "second");
    cx.simulate_mouse_move(second, None, Modifiers::none());
    check(cx);
    assert_eq!(
        at(cx),
        Some(1),
        "the pointer moved the highlight to the item under it"
    );
    keys(cx, "down");
    assert_eq!(
        at(cx),
        Some(2),
        "the keys go on from where the pointer left it"
    );

    let page_button = center(cx, "page");
    cx.simulate_mouse_move(page_button, None, Modifiers::none());
    check(cx);
    assert!(
        !focused(cx, &behind),
        "the page behind the menu took nothing"
    );
    assert_eq!(at(cx), Some(2), "the highlight stayed in the menu");
}

// ---- The pill --------------------------------------------------------------------------------------------------------

/// A pill's content: a fixed-size box under its own selector, with nothing in it that asks for the pointer or focus, as
/// [`layers::Pill`] requires of its view. The whole box is visible, so it marks itself as covering link displays under
/// it ([`layers::display_only_part`]), as the sequence pill's capsule does.
struct PillBox {
    selector: &'static str,
}

impl Render for PillBox {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let selector = self.selector;
        div()
            .debug_selector(move || selector.into())
            .w(px(120.))
            .h(px(30.))
            .relative()
            .child(layers::display_only_part(px(0.)))
    }
}

/// Show `view` as a pill on `anchor`, placed as `placement` says, and settle. Returns what [`layers::show_pill`]
/// returned: the pill's id, or `None` when it does not show.
fn show_pill_view(
    cx: &mut VisualTestContext,
    view: gpui::AnyView,
    anchor: Anchor,
    placement: PillPlacement,
) -> Option<PillId> {
    let id = cx.update(move |window, cx| {
        let pill = Pill {
            view,
            anchor,
            placement,
        };
        layers::show_pill(pill, window, cx)
    });
    settle(cx);
    id
}

/// Show a [`PillBox`] drawn under `selector` on `anchor`; see [`show_pill_view`].
fn show_pill(
    cx: &mut VisualTestContext,
    anchor: Anchor,
    selector: &'static str,
    placement: PillPlacement,
) -> Option<PillId> {
    let view = cx.update(|_, cx| cx.new(|_| PillBox { selector }));
    show_pill_view(cx, view.into(), anchor, placement)
}

/// [`show_pill`], for a step whose premise is that the pill shows: panics when it does not.
fn shown(
    cx: &mut VisualTestContext,
    anchor: Anchor,
    selector: &'static str,
    placement: PillPlacement,
) -> PillId {
    match show_pill(cx, anchor, selector, placement) {
        Some(id) => id,
        None => panic!("the premise: the pill {selector} shows"),
    }
}

/// Whether the pill `id` shows in the test's window.
fn pill_shown(cx: &mut VisualTestContext, id: PillId) -> bool {
    cx.update(|window, cx| layers::pill_shown(id, window, cx))
}

/// Why this matters: R-CST41 puts the quick-launch sequence pill centered over its area, and at the bottom of the main
/// area while the launcher is open, so it does not cover the launcher. The feature moves it between the two by showing
/// it again, so showing must replace rather than add a second pill. The area it sits over resizes with the sidebar
/// and the window, and the pill must stay centered in the frame that draws the new size, not a frame later. And like a
/// popover it must not outlive the element it is placed over, where it would be pinned to a place that is gone.
///
/// Specified: a pill shown [`PillPlacement::Centered`] on an anchor element has the element's center, and has it again
/// in the one redraw after the element changes size; one then shown [`PillPlacement::Bottom`] replaces it, centered
/// across the element with its bottom edge on the element's; once the element is no longer drawn the pill goes, and a
/// pill shown on that gone element does not show.
#[gpui::test]
fn the_pill_sits_centered_over_its_anchor_or_on_its_bottom_edge(cx: &mut TestAppContext) {
    let area_shown = Rc::new(Cell::new(true));
    let area_size = Rc::new(Cell::new(gpui::size(px(400.), px(240.))));
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let (shown_cell, size, out) = (area_shown.clone(), area_size.clone(), anchor_out.clone());
    let cx = open(cx, move |window, cx| {
        // Away from the window's corner on both axes, so a pill placed against the window rather than the element is
        // caught.
        let page = div().pl(px(30.)).pt(px(10.));
        if !shown_cell.get() {
            return page.into_any_element();
        }
        let anchor = Anchor::for_element("area-anchor", window, cx);
        out.replace(Some(anchor.clone()));
        page.child(
            div()
                .relative()
                .debug_selector(|| "area".into())
                .w(size.get().width)
                .h(size.get().height)
                .child(anchor.track()),
        )
        .into_any_element()
    });
    let anchor = || anchor_out.borrow().clone().unwrap();

    let first = shown(cx, anchor(), "pill-a", PillPlacement::Centered);
    let (pill, area) = (bounds(cx, "pill-a"), bounds(cx, "area"));
    assert_eq!(
        pill.size,
        gpui::size(px(120.), px(30.)),
        "the premise: the pill is drawn at its own size"
    );
    assert_eq!(
        pill.center(),
        area.center(),
        "the pill is centered over its anchor: {pill:?} over {area:?}"
    );

    area_size.set(gpui::size(px(300.), px(180.)));
    redraw(cx);
    let (pill, area) = (bounds(cx, "pill-a"), bounds(cx, "area"));
    assert_eq!(
        area.size,
        gpui::size(px(300.), px(180.)),
        "the premise: the anchor is drawn at its new size"
    );
    assert_eq!(
        pill.center(),
        area.center(),
        "in the frame that resized its anchor, the pill is centered over the new size: {pill:?} over {area:?}"
    );

    let second = shown(cx, anchor(), "pill-b", PillPlacement::Bottom);
    assert!(
        cx.debug_bounds("pill-a").is_none() && !pill_shown(cx, first),
        "showing a pill replaced the one showing"
    );
    let (pill, area) = (bounds(cx, "pill-b"), bounds(cx, "area"));
    assert_eq!(
        (pill.center().x, pill.bottom()),
        (area.center().x, area.bottom()),
        "the pill is centered across its anchor, on its bottom edge: {pill:?} over {area:?}"
    );

    // One redraw is enough: the frame that no longer draws the anchor releases its state as it ends, and the pill's
    // removal notifies the stack, whose next frame the same settle draws.
    let gone = anchor();
    area_shown.set(false);
    redraw(cx);
    assert!(!pill_shown(cx, second), "the pill went with its anchor");
    assert!(
        cx.debug_bounds("pill-b").is_none(),
        "and is no longer drawn"
    );
    assert!(
        show_pill(cx, gone, "pill-c", PillPlacement::Centered).is_none(),
        "a pill on an anchor that is gone does not show"
    );
}

/// Why this matters: R-CST41 says neither the sequence pill nor its list takes focus or pointer input, and the old pill
/// was `pointer-events: none` over the terminal: a click on it must reach the terminal or control under it (where the
/// sequence's own rules cancel it), and the keys must stay where the user is. A pill that counted as a layer would
/// also stop the shortcuts that refuse while anything is open, trap Tab, or swallow Escape.
///
/// Specified: showing a pill moves no focus, and it is not an open layer (`any_open`, `focus_layer_open` and `trap`
/// all say nothing is open); a press on it clicks the control under it, which takes focus as it would without the
/// pill; Escape leaves the pill showing. With a dialog opened over the page, the pill still shows, a press on it is the
/// veil's (the page control gets nothing and the dialog stays), and Escape closes the dialog, not the pill, with focus
/// back on its opener. The harness's focus and overlay invariants are checked after every step.
#[gpui::test]
fn a_press_on_the_pill_reaches_what_it_covers_and_the_pill_is_not_a_layer(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let controls = Rc::new(RefCell::new(None::<(FocusHandle, FocusHandle)>));
    let (counted, out, drawn) = (clicks.clone(), anchor_out.clone(), controls.clone());
    let cx = open(cx, move |window, cx| {
        let anchor = Anchor::for_element("under-anchor", window, cx);
        out.replace(Some(anchor.clone()));
        let Some((page, under)) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        let counted = counted.clone();
        div()
            .flex()
            .flex_col()
            .gap(px(40.))
            .child(button("page", &page))
            // The control the pill is placed over, big enough that the pill lies inside it.
            .child(
                div()
                    .relative()
                    .debug_selector(|| "under-box".into())
                    .w(px(200.))
                    .h(px(80.))
                    .flex()
                    .justify_center()
                    .child(
                        button("under", &under)
                            .on_click(move |_, _, _| counted.set(counted.get() + 1)),
                    )
                    .child(anchor.track()),
            )
            .into_any_element()
    });
    let (page, under) = (handle(cx), handle(cx));
    controls.replace(Some((page.clone(), under.clone())));
    redraw(cx);
    let nothing_open = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            !layers::any_open(window, cx)
                && !layers::focus_layer_open(window, cx)
                && layers::trap(window, cx).is_none()
        })
    };
    click(cx, "page");
    assert!(
        focused(cx, &page),
        "the premise: the page control holds focus"
    );

    let anchor = anchor_out.borrow().clone().unwrap();
    let id = shown(cx, anchor, "pill", PillPlacement::Centered);
    assert!(focused(cx, &page), "showing the pill moved no focus");
    assert!(nothing_open(cx), "the pill is not an open layer");
    let (pill, control) = (bounds(cx, "pill"), bounds(cx, "under"));
    assert!(
        control.contains(&pill.center()),
        "the premise: the pill covers the control ({pill:?} over {control:?})"
    );

    cx.simulate_click(pill.center(), Modifiers::none());
    check(cx);
    assert_eq!(
        clicks.get(),
        1,
        "the press on the pill clicked the control under it"
    );
    assert!(
        focused(cx, &under),
        "and that control took focus, as without the pill"
    );
    keys(cx, "escape");
    assert!(
        pill_shown(cx, id),
        "Escape takes no pill down: it is not a layer"
    );

    let only = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    assert!(focused(cx, &only), "the premise: the dialog took focus");
    assert_eq!(
        bounds(cx, "pill"),
        pill,
        "the pill still shows, in its place, with a dialog open"
    );
    cx.simulate_click(pill.center(), Modifiers::none());
    check(cx);
    assert_eq!(
        clicks.get(),
        1,
        "under a dialog, a press on the pill is the veil's"
    );
    assert!(is_open(cx, dialog), "and the dialog stays");
    keys(cx, "escape");
    assert!(!is_open(cx, dialog), "Escape closed the dialog");
    assert!(pill_shown(cx, id), "and not the pill");
    assert!(
        focused(cx, &under),
        "focus went back to the dialog's opener"
    );
    assert!(nothing_open(cx));
}

/// A pill that breaks the [`layers::Pill`] rule on purpose: it blocks and counts every press on it, so a test can tell
/// whether it is drawn above what it covers. A rule-abiding pill takes no press, so its draw order cannot be seen by
/// pressing it.
///
/// `id` is both its element id and its selector, so a test can tell two probes apart, in the frame and by place.
struct ProbePill {
    presses: Rc<Cell<u32>>,
    id: &'static str,
}

impl Render for ProbePill {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (presses, id) = (self.presses.clone(), self.id);
        div()
            .id(id)
            .debug_selector(move || id.into())
            .w(px(120.))
            .h(px(30.))
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, move |_, _, _| {
                presses.set(presses.get() + 1)
            })
    }
}

/// Why this matters: the pill exists so the sequence pill stays in view above the launcher's veil (the old one at
/// z-index 50 over the launcher's backdrop at 40); drawn under the veil it would be dimmed and, for R-CST41, missing.
/// The approval cards sit under it, as the old ones did at z-index 45, and the launch pill under them, as the old launch
/// pills sat at 40 over the launcher's backdrop (the old z-index ladder at `.header-confirm`): drawn under a dialog's
/// veil the progress pill would vanish, over the cards it would cover a waiting agent's answer buttons, and over the
/// sequence pill it would cover what the user is typing. The tooltip goes above the pill, as in the old app: the two
/// were level at z-index 50 and the tooltip's card came later in the page (rung 8 of the layer manager's z-order
/// ladder). A rule-abiding pill shows no order to a press, so this test uses probes that take presses, and reads the
/// order the frame drew in for the tooltip, whose card takes no press either.
///
/// Specified: with a dialog open, a press on a probe pill over the page, and one on a probe launch pill, each reaches
/// its probe, not the dialog's veil; and in the drawn frame the dialog's layer comes before the launch pill, the launch
/// pill before an approval card, the card before the pill, and the pill before a tooltip shown over it.
#[gpui::test]
fn the_pills_are_drawn_above_every_layer_in_the_old_order_and_under_the_tooltip(
    cx: &mut TestAppContext,
) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let out = anchor_out.clone();
    let cx = open(cx, move |window, cx| {
        anchor_element("area", &out, window, cx).into_any_element()
    });
    let only = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("only", only.clone())], &only);
    install_card(cx, top_right());
    let probe = |cx: &mut VisualTestContext, id: &'static str| {
        let presses = Rc::new(Cell::new(0));
        let counted = presses.clone();
        let view = cx.update(move |_, cx| {
            cx.new(|_| ProbePill {
                presses: counted,
                id,
            })
        });
        (presses, gpui::AnyView::from(view))
    };
    let (presses, pill) = probe(cx, "probe-pill");
    let (launch_presses, launch) = probe(cx, "launch-probe");
    let anchor = anchor_out.borrow().clone().unwrap();
    show_pill_view(cx, pill, anchor, PillPlacement::Centered)
        .expect("the premise: the probe pill shows");
    show_launch_view(cx, launch).expect("the premise: the probe launch pill shows");

    let at = center(cx, "probe-pill");
    cx.simulate_click(at, Modifiers::none());
    check(cx);
    assert_eq!(
        presses.get(),
        1,
        "the press reached the probe pill, drawn above the dialog's veil"
    );
    let launch_at = center(cx, "launch-probe");
    cx.simulate_click(launch_at, Modifiers::none());
    check(cx);
    assert_eq!(
        launch_presses.get(),
        1,
        "the press reached the probe launch pill, drawn above the dialog's veil"
    );
    assert!(is_open(cx, dialog), "the premise: the dialog is still open");

    // The tooltip shows after the dialog opened, since a layer opening puts it away.
    let owner = cx.update(|_, cx| cx.new(|_| layers::TooltipOwner::default()));
    cx.update(|window, cx| layers::show_tooltip_at(&owner, "Probe help".into(), at, window, cx));
    settle(cx);
    // The driver record is filled as elements are prepared, and GPUI prepares deferred draws in priority order, the
    // same order it paints and hit-tests them, so a lower index is drawn under a higher one.
    let nodes = frame(cx);
    let position = |what: &str, found: &dyn Fn(&gpui::DriverNode) -> bool| match nodes
        .iter()
        .position(found)
    {
        Some(index) => index,
        None => panic!("the premise: the frame draws {what}"),
    };
    let element =
        |id: &'static str| move |node: &gpui::DriverNode| node.element_id.as_deref() == Some(id);
    let layer = position("the dialog's layer", &element("layer-0"));
    let launch = position("the probe launch pill", &element("launch-probe"));
    let card = position("the approval card", &element("card"));
    let pill = position("the probe pill", &element("probe-pill"));
    let tooltip = position("the tooltip's text", &|node| {
        node.texts
            .iter()
            .any(|text| text.text.as_ref() == "Probe help")
    });
    assert!(
        layer < launch && launch < card && card < pill && pill < tooltip,
        "drawn bottom to top: the dialog ({layer}), the launch pill ({launch}), the card ({card}), the pill ({pill}), \
         the tooltip ({tooltip})"
    );
}

/// Why this matters: the pill's feature takes it down when the sequence ends, and a reset retires the UI session that
/// feature lives in, so nothing would be left to take it down: R-KD04V has everything from before a reset start over,
/// and a pill left over the inert window would show a sequence that no longer exists. And a feature hiding its own
/// pill must not take down a pill shown after it, as no opener closes a layer it did not open.
///
/// Specified: [`layers::hide_pill`] takes its pill down, and does nothing to a pill shown after it; so does
/// [`layers::close_all`], which the UI-session owner calls on every reset (its own tests check that call), with or
/// without a dialog open.
#[gpui::test]
fn hiding_the_pill_or_a_reset_takes_it_down(cx: &mut TestAppContext) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let out = anchor_out.clone();
    let cx = open(cx, move |window, cx| {
        anchor_element("area", &out, window, cx).into_any_element()
    });
    let anchor = || anchor_out.borrow().clone().unwrap();
    let hide = |cx: &mut VisualTestContext, id: PillId| {
        cx.update(move |window, cx| layers::hide_pill(id, window, cx));
        settle(cx);
    };

    let first = shown(cx, anchor(), "pill", PillPlacement::Centered);
    hide(cx, first);
    assert!(!pill_shown(cx, first), "hiding took the pill down");
    assert!(
        cx.debug_bounds("pill").is_none(),
        "and it is no longer drawn"
    );

    let replaced = shown(cx, anchor(), "pill-old", PillPlacement::Centered);
    let current = shown(cx, anchor(), "pill", PillPlacement::Centered);
    hide(cx, replaced);
    assert!(
        pill_shown(cx, current),
        "hiding a replaced pill left the pill shown after it"
    );
    hide(cx, current);

    for with_dialog in [false, true] {
        let id = shown(cx, anchor(), "pill", PillPlacement::Centered);
        let dialog = with_dialog.then(|| {
            let only = handle(cx);
            open_dialog(cx, vec![("only", only.clone())], &only).0
        });
        assert!(
            pill_shown(cx, id),
            "the premise: the pill shows (with_dialog: {with_dialog})"
        );
        // Deferred to after this update, as the reset runs from the channel's events: `close_all` updates each
        // window to close its layers, and a window cannot be updated from inside its own update.
        cx.update(|_, cx| cx.defer(layers::close_all));
        settle(cx);
        assert!(!pill_shown(cx, id), "a reset took the pill down");
        assert!(
            cx.debug_bounds("pill").is_none(),
            "and it is no longer drawn"
        );
        if let Some(dialog) = dialog {
            assert!(
                !is_open(cx, dialog),
                "the premise: the reset closed the dialog too"
            );
        }
    }
}

// ---- The launch pill -------------------------------------------------------------------------------------------------

/// Show `view` as the window's launch pill and settle. Returns what [`layers::show_launch_pill`] returned.
fn show_launch_view(cx: &mut VisualTestContext, view: gpui::AnyView) -> Option<PillId> {
    let id = cx.update(move |window, cx| layers::show_launch_pill(view, window, cx));
    settle(cx);
    id
}

/// Show a [`PillBox`] drawn under `selector` as the launch pill, for a step whose premise is that it shows.
fn shown_launch(cx: &mut VisualTestContext, selector: &'static str) -> PillId {
    let view = cx.update(|_, cx| cx.new(|_| PillBox { selector }));
    match show_launch_view(cx, view.into()) {
        Some(id) => id,
        None => panic!("the premise: the launch pill {selector} shows"),
    }
}

/// Why this matters: R-E733N's launch progress pill (and R-KYPFG's "Started" report after it) and the quick-launch
/// sequence pill can be up at the same time, and each feature takes down only its own. With one slot, a sequence armed
/// while a launch pill shows (the "Started" report, say) would wipe it.
///
/// Specified: a launch pill and a pill show together; showing a launch pill again replaces only the launch pill, and
/// showing a pill again replaces only the pill; hiding either leaves the other drawn, and hiding a replaced launch
/// pill's id does nothing; a reset takes both down.
#[gpui::test]
fn the_launch_pill_shows_beside_the_pill_and_each_hides_alone(cx: &mut TestAppContext) {
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let out = anchor_out.clone();
    let cx = open(cx, move |window, cx| {
        anchor_element("area", &out, window, cx).into_any_element()
    });
    let anchor = || anchor_out.borrow().clone().unwrap();
    let hide = |cx: &mut VisualTestContext, id: PillId| {
        cx.update(move |window, cx| layers::hide_pill(id, window, cx));
        settle(cx);
    };
    let drawn =
        |cx: &mut VisualTestContext, selector: &'static str| cx.debug_bounds(selector).is_some();

    let pill = shown(cx, anchor(), "pill", PillPlacement::Centered);
    let launch = shown_launch(cx, "launch");
    assert!(
        pill_shown(cx, pill) && pill_shown(cx, launch),
        "both pills show"
    );
    assert!(
        drawn(cx, "pill") && drawn(cx, "launch"),
        "and both are drawn"
    );

    let launch_b = shown_launch(cx, "launch-b");
    assert!(
        !pill_shown(cx, launch) && !drawn(cx, "launch"),
        "showing a launch pill replaced the launch pill"
    );
    assert!(
        pill_shown(cx, pill) && drawn(cx, "pill"),
        "and left the pill showing"
    );

    let pill_b = shown(cx, anchor(), "pill-b", PillPlacement::Centered);
    assert!(
        !pill_shown(cx, pill) && !drawn(cx, "pill"),
        "showing a pill replaced the pill"
    );
    assert!(
        pill_shown(cx, launch_b) && drawn(cx, "launch-b"),
        "and left the launch pill showing"
    );

    hide(cx, launch);
    assert!(
        pill_shown(cx, launch_b),
        "hiding a replaced launch pill left the one shown after it"
    );
    hide(cx, launch_b);
    assert!(
        !pill_shown(cx, launch_b) && !drawn(cx, "launch-b"),
        "hiding took the launch pill down"
    );
    assert!(
        pill_shown(cx, pill_b) && drawn(cx, "pill-b"),
        "and left the pill drawn"
    );

    let launch_c = shown_launch(cx, "launch-c");
    hide(cx, pill_b);
    assert!(
        !pill_shown(cx, pill_b) && !drawn(cx, "pill-b"),
        "hiding took the pill down"
    );
    assert!(
        pill_shown(cx, launch_c) && drawn(cx, "launch-c"),
        "and left the launch pill drawn"
    );

    let pill_c = shown(cx, anchor(), "pill-c", PillPlacement::Centered);
    // Deferred, as the reset runs from the channel's events (see `hiding_the_pill_or_a_reset_takes_it_down`).
    cx.update(|_, cx| cx.defer(layers::close_all));
    settle(cx);
    assert!(
        !pill_shown(cx, launch_c) && !pill_shown(cx, pill_c),
        "a reset took both pills down"
    );
    assert!(
        !drawn(cx, "launch-c") && !drawn(cx, "pill-c"),
        "and neither is drawn"
    );
}

/// Why this matters: the old launch progress pill was fixed to the window, `bottom: 20px` and centered across it with
/// `max-width: calc(100vw - 40px)`, and `pointer-events: none`: the user goes on working while a launch is pending, so
/// a press on the pill must reach what it covers, and the pill must neither take focus nor count as a layer (which
/// would stop the shortcuts that refuse while one is open, trap Tab or swallow Escape).
///
/// Specified: a launch pill is centered across the window with its bottom edge 20 pixels above the window's; a view
/// wider than the window keeps 20 pixels clear at each side; showing it moves no focus and opens no layer; a press on it
/// reaches the element under it.
#[gpui::test]
fn the_launch_pill_sits_at_the_windows_bottom_and_a_press_passes_through(cx: &mut TestAppContext) {
    let presses = Rc::new(Cell::new(0));
    let page = Rc::new(RefCell::new(None::<FocusHandle>));
    let (counted, drawn) = (presses.clone(), page.clone());
    let cx = open(cx, move |window, _| {
        let Some(page) = drawn.borrow().clone() else {
            return div().into_any_element();
        };
        let counted = counted.clone();
        // A floor under the whole window, so whatever the pill covers is the floor.
        div()
            .relative()
            .w(window.viewport_size().width)
            .h(window.viewport_size().height)
            .child(button("page", &page))
            .child(
                div()
                    .id("floor")
                    .absolute()
                    .top(px(40.))
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .on_mouse_down(MouseButton::Left, move |_, _, _| {
                        counted.set(counted.get() + 1)
                    }),
            )
            .into_any_element()
    });
    let focus = handle(cx);
    page.replace(Some(focus.clone()));
    redraw(cx);
    click(cx, "page");
    assert!(
        focused(cx, &focus),
        "the premise: the page control holds focus"
    );

    shown_launch(cx, "launch");
    let viewport = cx.update(|window, _| window.viewport_size());
    let pill = bounds(cx, "launch");
    assert_eq!(
        pill.size,
        gpui::size(px(120.), px(30.)),
        "the premise: the launch pill is drawn at its own size"
    );
    assert_eq!(
        (pill.center().x, pill.bottom()),
        (viewport.width / 2., viewport.height - px(20.)),
        "the launch pill is centered across the window, 20 pixels above its bottom: {pill:?} in {viewport:?}"
    );
    assert!(
        focused(cx, &focus),
        "showing the launch pill moved no focus"
    );
    assert!(
        cx.update(|window, cx| !layers::any_open(window, cx)
            && !layers::focus_layer_open(window, cx)
            && layers::trap(window, cx).is_none()),
        "the launch pill is not an open layer"
    );

    cx.simulate_click(pill.center(), Modifiers::none());
    check(cx);
    assert_eq!(
        presses.get(),
        1,
        "the press on the launch pill reached the floor under it"
    );

    // A wrapped line far wider than the window: the cap holds it inside the side insets.
    let wide = cx.update(|_, cx| cx.new(|_| WideText));
    show_launch_view(cx, wide.into()).expect("the premise: the wide launch pill shows");
    let wide = bounds(cx, "wide");
    assert!(
        wide.left() >= px(20.) && wide.right() <= viewport.width - px(20.),
        "a wide launch pill keeps 20 pixels clear at each side: {wide:?} in {viewport:?}"
    );
}

/// A launch pill's content far wider than any test window, as one wrapping line: [`layers::show_launch_pill`]'s cap
/// must hold it inside the window's side insets.
struct WideText;

impl Render for WideText {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "wide".into())
            .child("Launching a session with a long name ".repeat(40))
    }
}

// ---- The link-cover check and the display-only surfaces --------------------------------------------------------------

/// Where a [`witnessed_box`] was drawn in the last frame: the hitbox it inserted and its bounds, as a link display's
/// witness records them (`terminal::disclosure::witnessed`), for [`layers::pointer_covers`].
type Witness = Rc<Cell<Option<(gpui::HitboxId, gpui::Bounds<gpui::Pixels>)>>>;

/// A stand-in for a link's destination display, 400 by 80 under `selector`: a box with a hitbox that takes nothing,
/// inserted after the box, which is what the cover check asks GPUI about, as a real display's witness does. A test of
/// the check needs no terminal: the check only reads the frame.
fn witnessed_box(selector: &'static str, witness: &Witness) -> gpui::Div {
    let witness = witness.clone();
    div()
        .relative()
        .debug_selector(move || selector.into())
        .w(px(400.))
        .h(px(80.))
        .child(
            gpui::canvas(
                |bounds, window, _| {
                    window
                        .insert_hitbox(bounds, gpui::HitboxBehavior::Normal)
                        .id
                },
                move |bounds, hitbox, _, _| witness.set(Some((hitbox, bounds))),
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
}

/// The window [`cover_scene`] draws and what its tests place surfaces with.
struct CoverScene {
    /// The page's stand-in link display, `cover-panel`, 40 pixels from the window's top left.
    panel: Witness,
    /// A second display, `cover-floor`, the window's full width across its bottom 80 pixels, where the launch pill
    /// sits.
    floor: Witness,
    /// An anchor on the panel itself, so a pill centered on it lies over the panel.
    on: Anchor,
    /// An anchor 400 by 80 starting 40 pixels below the panel (`cover-beside`), so a pill centered on it misses the
    /// panel.
    beside: Anchor,
    /// An anchor 400 by 100 directly above the panel (`cover-above`), whose centered pill sits clear of the panel
    /// while anything hanging below the pill reaches into it.
    above: Anchor,
}

/// Open a window drawing the [`CoverScene`]: from the top left, `cover-above`, the panel and `cover-beside` in a
/// column, and the floor across the bottom.
fn cover_scene(cx: &mut TestAppContext) -> (&mut VisualTestContext, CoverScene) {
    let (panel, floor) = (Witness::default(), Witness::default());
    let anchors: Rc<RefCell<Option<[Anchor; 3]>>> = Rc::new(RefCell::new(None));
    let (drawn_panel, drawn_floor, out) = (panel.clone(), floor.clone(), anchors.clone());
    let cx = open(cx, move |window, cx| {
        let on = Anchor::for_element("cover-on-anchor", window, cx);
        let beside = Anchor::for_element("cover-beside-anchor", window, cx);
        let above = Anchor::for_element("cover-above-anchor", window, cx);
        out.replace(Some([on.clone(), beside.clone(), above.clone()]));
        div()
            .size_full()
            .relative()
            .child(
                div()
                    .absolute()
                    .top(px(40.))
                    .left(px(40.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .relative()
                            .debug_selector(|| "cover-above".into())
                            .w(px(400.))
                            .h(px(100.))
                            .child(above.track()),
                    )
                    .child(witnessed_box("cover-panel", &drawn_panel).child(on.track()))
                    .child(div().h(px(40.)))
                    .child(
                        div()
                            .relative()
                            .debug_selector(|| "cover-beside".into())
                            .w(px(400.))
                            .h(px(80.))
                            .child(beside.track()),
                    ),
            )
            .child(
                witnessed_box("cover-floor", &drawn_floor)
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .w_full(),
            )
            .into_any_element()
    });
    let [on, beside, above] = anchors.borrow().clone().expect("the scene was drawn");
    (
        cx,
        CoverScene {
            panel,
            floor,
            on,
            beside,
            above,
        },
    )
}

/// What a press would learn about the display `witness` stands in for, from the last frame drawn: whether another
/// surface covers it ([`layers::pointer_covers`]), and `None` when its witness is not in that frame.
fn covered(cx: &mut VisualTestContext, witness: &Witness) -> Option<bool> {
    let (hitbox, bounds) = witness.get().expect("the display was drawn");
    cx.update(|window, cx| layers::pointer_covers(hitbox, bounds, window, cx))
}

/// Why this matters: R-7RPY1 and R-M5XPE refuse a link click while another Farhelm surface covers the link's display,
/// since the display is the user's only view of where the click goes. The quick-launch sequence pill, the launch pill
/// and the tooltip paint over the popovers (the z-order ladder's rungs 3, 8 and 9) yet take no pointer input
/// (R-FQ0R9), so GPUI's hit test, which finds every other cover, cannot see them; until this check counted them, a
/// click went through while any of them hid part of the display (R-PKRA3).
///
/// Specified: with nothing over them, neither stand-in display is covered. A sequence pill centered on the panel covers
/// it and one centered beside it does not; the launch pill, at the window's bottom, covers the display across the
/// bottom and not the panel; a tooltip shown at the panel's center covers it and one shown beside it does not. Each
/// time the overlap, or its absence, is checked on the drawn bounds first.
#[gpui::test]
fn display_only_surfaces_over_a_link_display_cover_it(cx: &mut TestAppContext) {
    let (cx, scene) = cover_scene(cx);
    let panel = bounds(cx, "cover-panel");
    assert_eq!(
        covered(cx, &scene.panel),
        Some(false),
        "the premise: nothing covers the panel"
    );
    assert_eq!(covered(cx, &scene.floor), Some(false), "nor the floor");

    for (anchor, over) in [(scene.on.clone(), true), (scene.beside.clone(), false)] {
        let id = shown(cx, anchor, "cover-pill", PillPlacement::Centered);
        let pill = bounds(cx, "cover-pill");
        assert_eq!(
            pill.intersects(&panel),
            over,
            "the premise: the pill {pill:?} over the panel {panel:?}: {over}"
        );
        assert_eq!(
            covered(cx, &scene.panel),
            Some(over),
            "a sequence pill over the panel covers it"
        );
        cx.update(|window, cx| layers::hide_pill(id, window, cx));
        settle(cx);
    }

    let launch = shown_launch(cx, "cover-launch");
    let (pill, floor) = (bounds(cx, "cover-launch"), bounds(cx, "cover-floor"));
    assert!(
        pill.intersects(&floor) && !pill.intersects(&panel),
        "the premise: the launch pill {pill:?} lies over the floor {floor:?} only"
    );
    assert_eq!(
        covered(cx, &scene.floor),
        Some(true),
        "the launch pill covers the floor"
    );
    assert_eq!(covered(cx, &scene.panel), Some(false), "and not the panel");
    cx.update(|window, cx| layers::hide_pill(launch, window, cx));
    settle(cx);

    let beside = bounds(cx, "cover-beside");
    for (at, over) in [(panel.center(), true), (beside.center(), false)] {
        let owner = cx.update(|_, cx| cx.new(|_| layers::TooltipOwner::default()));
        cx.update(|window, cx| {
            layers::show_tooltip_at(&owner, "Cover help".into(), at, window, cx)
        });
        settle(cx);
        let card = bounds(cx, "tooltip-card");
        assert_eq!(
            card.intersects(&panel),
            over,
            "the premise: the tooltip {card:?} over the panel {panel:?}: {over}"
        );
        assert_eq!(
            covered(cx, &scene.panel),
            Some(over),
            "a tooltip over the panel covers it"
        );
        cx.update(layers::dismiss_top);
        settle(cx);
    }
}

/// Why this matters: a press anywhere ends an armed quick-launch sequence, and the sequence's window-wide capture
/// listener hides its pill before a terminal's or transcript's own capture listener asks whether the link's display was
/// covered (R-APRGK, R-5MHWF). The user pressed in a frame that showed the pill over the display; a check that read the
/// pill's slot rather than that frame would find nothing over it and admit the click.
///
/// Specified: with a sequence pill drawn over the panel, hiding the pill and asking in the same update, before any
/// frame is drawn, still finds the panel covered; once a frame is drawn without the pill, it is not.
#[gpui::test]
fn a_pill_hidden_by_the_press_still_covers_in_the_frame_the_user_pressed_in(
    cx: &mut TestAppContext,
) {
    let (cx, scene) = cover_scene(cx);
    let id = shown(cx, scene.on.clone(), "cover-pill", PillPlacement::Centered);
    assert!(
        bounds(cx, "cover-pill").intersects(&bounds(cx, "cover-panel")),
        "the premise: the pill is drawn over the panel"
    );
    let (hitbox, at) = scene.panel.get().expect("the panel was drawn");
    let at_press = cx.update(|window, cx| {
        layers::hide_pill(id, window, cx);
        assert!(
            !layers::pill_shown(id, window, cx),
            "the premise: the pill is hidden"
        );
        layers::pointer_covers(hitbox, at, window, cx)
    });
    assert_eq!(
        at_press,
        Some(true),
        "the frame the press saw had the pill over the panel"
    );
    settle(cx);
    assert!(
        cx.debug_bounds("cover-pill").is_none(),
        "the premise: a frame drew no pill"
    );
    assert_eq!(
        covered(cx, &scene.panel),
        Some(false),
        "and that frame has nothing over the panel"
    );
}

/// A stand-in for the raised refusal line, 120 by 30 under `cover-refusal`: like the real line, it marks nothing as
/// covering a link display, so whatever the check finds over the panel comes from the refusal's slot.
struct RefusalBox;

impl Render for RefusalBox {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "cover-refusal".into())
            .w(px(120.))
            .h(px(30.))
    }
}

/// Why this matters: R-2B4KQ keeps a terminal's or transcript's raised refusal line off the link display instead of
/// counting it as a cover: the line is raised only while the display is held back, and a raised line that counted
/// would refuse the next click on the link it explains. Of the display-only slots it alone must stay out of the check.
///
/// Specified: a raised link refusal drawn exactly over the panel ([`layers::show_terminal_refusal`] on the panel's own
/// anchor) leaves the panel uncovered.
#[gpui::test]
fn the_raised_link_refusal_does_not_cover_a_link_display(cx: &mut TestAppContext) {
    let (cx, scene) = cover_scene(cx);
    let view = cx.update(|_, cx| cx.new(|_| RefusalBox));
    let on = scene.on.clone();
    let id = cx.update(|window, cx| layers::show_terminal_refusal(view.into(), on, window, cx));
    settle(cx);
    assert!(id.is_some(), "the premise: the refusal shows");
    assert!(
        bounds(cx, "cover-refusal").intersects(&bounds(cx, "cover-panel")),
        "the premise: the refusal is drawn over the panel"
    );
    assert_eq!(covered(cx, &scene.panel), Some(false));
}

/// The real sequence pill with two candidates, for [`the_sequence_pills_hanging_candidates_cover_a_link_display`].
struct CandidatesPill;

impl Render for CandidatesPill {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        crate::components::SequencePill::new("Launch sequence: ", "Esc cancel")
            .word(crate::host_text::HostText::from_host("we"))
            .candidates([
                crate::host_text::HostText::from_host("web"),
                crate::host_text::HostText::from_host("webbuilder"),
            ])
    }
}

/// Why this matters: R-00MG6's pill slot shows the sequence pill with its candidate list, and on the page the list
/// hangs below the pill, outside the view's own bounds, which are all the layer manager can see of it. A display under
/// the list alone would go uncounted, and a click on its link would be admitted while the names hid part of it.
///
/// Specified: with the real sequence pill, a word and two candidates centered on the area directly above the panel,
/// the capsule lies clear of the panel and the candidate list reaches into it; the panel is covered.
#[gpui::test]
fn the_sequence_pills_hanging_candidates_cover_a_link_display(cx: &mut TestAppContext) {
    let (cx, scene) = cover_scene(cx);
    let view = cx.update(|_, cx| cx.new(|_| CandidatesPill));
    show_pill_view(
        cx,
        view.into(),
        scene.above.clone(),
        PillPlacement::Centered,
    )
    .expect("the premise: the pill shows");
    let panel = bounds(cx, "cover-panel");
    let (capsule, names) = (
        bounds(cx, "sequence-capsule"),
        bounds(cx, "sequence-candidates"),
    );
    assert!(
        !capsule.intersects(&panel) && names.intersects(&panel),
        "the premise: only the candidates {names:?} reach the panel {panel:?}, not the capsule {capsule:?}"
    );
    assert_eq!(covered(cx, &scene.panel), Some(true));
}

/// The real sequence pill as a Mac main view shows it, its center lowered by 9 pixels (an 18-pixel transparent band
/// above the capsule) beside the transparent side clearance every centered sequence pill has, for
/// [`the_clearance_around_the_sequence_pills_capsule_covers_nothing`].
struct LoweredPill;

impl Render for LoweredPill {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        crate::components::SequencePill::new("Launch sequence: ", "Esc cancel").lowered(px(9.))
    }
}

/// A stand-in link display drawn wherever `place` says when the frame is drawn, its hitbox recorded in `witness`: lets
/// a test put a display at a spot it works out from where a pill was drawn.
fn witnessed_at(
    place: &Rc<Cell<gpui::Bounds<gpui::Pixels>>>,
    witness: &Witness,
) -> gpui::AnyElement {
    let at = place.get();
    let witness = witness.clone();
    div()
        .absolute()
        .left(at.origin.x)
        .top(at.origin.y)
        .w(at.size.width)
        .h(at.size.height)
        .debug_selector(|| "cover-probe".into())
        .child(
            gpui::canvas(
                |bounds, window, _| {
                    window
                        .insert_hitbox(bounds, gpui::HitboxBehavior::Normal)
                        .id
                },
                move |bounds, hitbox, _, _| witness.set(Some((hitbox, bounds))),
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .into_any_element()
}

/// Why this matters: R-PKRA3 counts what a display-only surface visibly paints over a link's display. The sequence
/// pill's view pads its capsule with transparent clearance (14 pixels at each side, and on a Mac an 18-pixel band
/// above), and a check that counted the view's whole bounds would refuse a click on a link whose display sits in that
/// clearance in plain view.
///
/// Specified: with the real, lowered sequence pill centered on an anchor, a small display inside the view's bounds but
/// clear of the capsule (in the side clearance, and in the band above) is not covered, and the same display moved to
/// overlap the capsule's edge by 4 pixels is.
#[gpui::test]
fn the_clearance_around_the_sequence_pills_capsule_covers_nothing(cx: &mut TestAppContext) {
    let place = Rc::new(Cell::new(gpui::Bounds::new(
        point(px(0.), px(0.)),
        gpui::size(px(1.), px(1.)),
    )));
    let probe = Witness::default();
    let anchors: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let (drawn_at, drawn_probe, out) = (place.clone(), probe.clone(), anchors.clone());
    let cx = open(cx, move |window, cx| {
        let anchor = Anchor::for_element("clearance-anchor", window, cx);
        out.replace(Some(anchor.clone()));
        div()
            .debug_selector(|| "clearance-scene".into())
            .size_full()
            .relative()
            .child(
                div()
                    .absolute()
                    .top(px(200.))
                    .left(px(200.))
                    .w(px(400.))
                    .h(px(100.))
                    .child(anchor.track()),
            )
            .child(witnessed_at(&drawn_at, &drawn_probe))
            .into_any_element()
    });
    let anchor = anchors.borrow().clone().expect("the scene was drawn");
    let view = cx.update(|_, cx| cx.new(|_| LoweredPill));
    show_pill_view(cx, view.into(), anchor, PillPlacement::Centered)
        .expect("the premise: the pill shows");
    let (frame, capsule) = (bounds(cx, "sequence-pill"), bounds(cx, "sequence-capsule"));
    let middle = capsule.center().y - px(5.);
    let clear = [
        (
            "the side clearance",
            gpui::Bounds::new(
                point(capsule.right() + px(3.), middle),
                gpui::size(px(6.), px(10.)),
            ),
        ),
        (
            "the band above",
            gpui::Bounds::new(
                point(capsule.center().x, frame.top() + px(3.)),
                gpui::size(px(10.), capsule.top() - frame.top() - px(6.)),
            ),
        ),
        (
            "the capsule's edge",
            gpui::Bounds::new(
                point(capsule.right() - px(4.), middle),
                gpui::size(px(10.), px(10.)),
            ),
        ),
    ];
    // The display is placed inside the scene, which the window's root insets.
    let scene = bounds(cx, "clearance-scene").origin;
    for (where_, at) in clear {
        place.set(gpui::Bounds::new(at.origin - scene, at.size));
        redraw(cx);
        let drawn = bounds(cx, "cover-probe");
        let over = where_ == "the capsule's edge";
        assert!(
            frame.intersects(&drawn) && capsule.intersects(&drawn) == over,
            "the premise: the display {drawn:?} in {where_} is inside the pill's view {frame:?} and overlaps the \
             capsule {capsule:?}: {over}"
        );
        assert_eq!(
            covered(cx, &probe),
            Some(over),
            "a display in {where_} is covered: {over}"
        );
    }
}

// ---- The approval region ---------------------------------------------------------------------------------------------

/// Where a [`Card`] puts its top-left corner in the frame being drawn, or `None` for nowhere (the card draws nothing).
type Place = Rc<dyn Fn(&Window) -> Option<gpui::Point<gpui::Pixels>>>;

/// The approval region's stand-in for an agent approval card: one button, Allow, on a card placed where `place` says,
/// or nothing while `shown` is off. It keeps the region's rule ([`layers::install_approval_region`]): the card occludes,
/// and nothing with a size or a listener is drawn while it is hidden. A press on Allow, or Enter on it, counts an
/// answer; the card stays until the test hides it, as a real card goes once its answer is accepted.
///
/// Unlike a real card's buttons, which a press leaves unfocused (R-EN4P4), Allow follows the ordinary click rule. That
/// lets these tests force focus onto the card while a dialog is open, to check what the layers do with it there. On a
/// real card, the shortcut and accessibility requests can take focus there. Tab from the dialog stays in the dialog.
struct Card {
    allow: FocusHandle,
    shown: Rc<Cell<bool>>,
    answers: Rc<Cell<u32>>,
    place: Place,
}

impl Render for Card {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let Some(at) = (self.place)(window).filter(|_| self.shown.get()) else {
            return div().into_any_element();
        };
        let answers = self.answers.clone();
        div()
            .id("card")
            .debug_selector(|| "card".into())
            .absolute()
            .left(at.x)
            .top(at.y)
            .w(px(180.))
            .p(px(10.))
            .occlude()
            .child(
                button("card-allow", &self.allow)
                    .on_click(move |_, _, _| answers.set(answers.get() + 1)),
            )
            .into_any_element()
    }
}

/// What a test holds of the [`Card`] it installed: Allow's focus handle, the switch that hides the card, and its count
/// of answers.
pub(crate) struct Installed {
    allow: FocusHandle,
    pub(crate) shown: Rc<Cell<bool>>,
    pub(crate) answers: Rc<Cell<u32>>,
}

/// Install a shown [`Card`] placed by `place` as the window's approval region, as the approvals feature does at window
/// start, and settle.
pub(crate) fn install_card(cx: &mut VisualTestContext, place: Place) -> Installed {
    let (allow, shown, answers) = (handle(cx), Rc::new(Cell::new(true)), Rc::new(Cell::new(0)));
    let card = Card {
        allow: allow.clone(),
        shown: shown.clone(),
        answers: answers.clone(),
        place,
    };
    cx.update(move |window, cx| {
        let view = cx.new(|_| card);
        layers::install_approval_region(view.into(), window, cx);
    });
    settle(cx);
    Installed {
        allow,
        shown,
        answers,
    }
}

/// A card in the window's top right corner, clear of a centered or top-placed dialog and of the page's top-left
/// controls.
fn top_right() -> Place {
    Rc::new(|window: &Window| Some(point(window.viewport_size().width - px(200.), px(10.))))
}

// ---- Returning from a card over a destructive question (R-EN4P4) ---------------------------------------------------

/// Put Allow to the right of both answers. The page has a focusable control behind the question so a screen reader
/// can request it, and an anchor for a question or menu that opens beside a control.
fn card_over_page(
    cx: &mut TestAppContext,
) -> (&mut VisualTestContext, Installed, FocusHandle, Anchor) {
    let page = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let anchor = Rc::new(RefCell::new(None));
    let (drawn, out) = (page.clone(), anchor.clone());
    let cx = open(cx, move |window, cx| {
        div()
            .child(button("page", &drawn))
            .child(anchor_element("opener", &out, window, cx))
            .into_any_element()
    });
    cx.simulate_resize(gpui::size(px(1400.), px(900.)));
    let card = install_card(cx, top_right());
    let anchor = anchor.borrow().clone().expect("the opener was drawn");
    (cx, card, page, anchor)
}

/// A real confirmation with Delete as its initial focus. Check the geometry too, since a test that put Cancel
/// closest to the card could pass with ordinary nearest-control recovery.
fn ask_delete(cx: &mut VisualTestContext, question: prompt::Question<String>) -> LayerId {
    let id = cx
        .update(|window, cx| {
            let mark = Mark::take(cx);
            prompt::ask(
                question,
                None,
                &mark,
                |_, _, _| panic!("deleted"),
                window,
                cx,
            )
        })
        .expect("Delete opened");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let cancel = center(cx, "prompt-cancel");
    let delete = center(cx, "prompt-confirm");
    let allow = center(cx, "card-allow");
    assert!(
        cancel.y == delete.y && cancel.x < delete.x && delete.x < allow.x,
        "Delete must be closer to Allow than Cancel is: {delete:?}, {allow:?}, {cancel:?}"
    );
    id
}

impl Installed {
    /// A screen reader can reach Allow over a dialog even though the dialog's Tab walk never gets there.
    pub(crate) fn take_focus(&self, cx: &mut VisualTestContext) {
        request_focus(cx, &self.allow);
        assert!(focused(cx, &self.allow), "premise: Allow holds focus");
    }

    /// The test keeps Allow's handle alive. Its absence from the frame has to suffice for recovery.
    pub(crate) fn disappear(&self, cx: &mut VisualTestContext) {
        assert!(focused(cx, &self.allow), "premise: Allow still holds focus");
        self.shown.set(false);
        redraw(cx);
        assert!(cx.debug_bounds("card").is_none());
    }
}

// ---- Returning to an editor with unsaved writing ------------------------------------------------------------------

/// Enter on Cancel discards the draft. On Save or the container it submits the draft.
/// The editor can lose Copy while a card holds focus. Keep its handle alive so only the
/// drawn frame tells the coordinator whether it can still return to Copy.
///
/// The same layer also holds an outer editor, which registers its own resting place first. Every
/// return below must reach this draft's, not the outer one.
#[derive(Clone)]
struct Draft {
    outer: FocusHandle,
    copy: FocusHandle,
    copying_available: Rc<Cell<bool>>,
    saving_available: Rc<Cell<bool>>,
    cancel_discards: Rc<Cell<bool>>,
    cancel: FocusHandle,
    save: FocusHandle,
    rest: FocusHandle,
    discarded: Rc<Cell<bool>>,
}

impl Render for Draft {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let discarded = self.discarded.clone();
        if self.copying_available.get() {
            focus::card_replacement(&self.copy, window, cx);
        }
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(crate::components::return_stop(
                div().id("outer").w(px(20.)).h(px(28.)),
                "outer",
                &self.outer,
                Role::Region,
                "Outer editor".into(),
                Default::default(),
                window,
                cx,
            ))
            .child(crate::components::return_stop(
                div().id("draft").w(px(120.)).h(px(28.)).child("Draft"),
                "draft",
                &self.rest,
                Role::Region,
                "Draft".into(),
                Default::default(),
                window,
                cx,
            ))
            .when(self.copying_available.get(), |row| {
                row.child(button("copy", &self.copy))
            })
            .child(
                button("cancel", &self.cancel)
                    .discards(self.cancel_discards.get())
                    .on_click(move |_, _, _| discarded.set(true)),
            )
            .when(self.saving_available.get(), |row| {
                row.child(button("save", &self.save).on_click(|_, _, _| panic!("saved the draft")))
            })
    }
}

impl Draft {
    /// Copy is a safe prior control and the layer's original default. Only the current editor
    /// knows where to rest when Copy goes away.
    fn open(cx: &mut VisualTestContext) -> (LayerId, Self) {
        let draft = Self {
            outer: cx.update(|_, cx| cx.focus_handle()),
            copy: handle(cx),
            copying_available: Rc::new(Cell::new(true)),
            saving_available: Rc::new(Cell::new(true)),
            cancel_discards: Rc::new(Cell::new(true)),
            cancel: handle(cx),
            save: handle(cx),
            rest: cx.update(|_, cx| cx.focus_handle()),
            discarded: Rc::new(Cell::new(false)),
        };
        let id = cx.update(|window, cx| {
            let view = cx.new(|_| draft.clone());
            let mark = Mark::take(cx);
            layers::open_dialog(
                Dialog {
                    view: view.into(),
                    container: cx.focus_handle(),
                    start: draft.copy.clone(),
                    subject: None,
                    main_action: Some(Rc::new(|_, _| panic!("saved via the container"))),
                    keeps_focus_on_empty_click: false,
                    returns_to: focus::ReturnTo::Opener,
                    on_dismiss: None,
                    placement: DialogPlacement::Centered,
                    dismiss_on_outside_press: false,
                },
                &mark,
                window,
                cx,
            )
            .expect("the editor opened")
        });
        settle(cx);
        assert!(focused(cx, &draft.copy));
        (id, draft)
    }

    /// A fresh Enter must be harmless even after the frame showing the new focus.
    fn check_return(&self, cx: &mut VisualTestContext) {
        assert!(focused(cx, &self.rest), "got {:?}", focused_id(cx));
        redraw(cx);
        assert!(cx.debug_bounds("draft-ring").is_some());
        keys(cx, "enter");
        assert!(!self.discarded.get());
        assert!(focused(cx, &self.rest));
    }
}

/// With the opening control gone, Save is closest to the card. Both ways back must reach
/// the editor's neutral stop. It must never become an extra step in either Tab order.
#[gpui::test]
fn a_card_returns_to_the_current_editor_before_a_nearby_save(cx: &mut TestAppContext) {
    for escape in [true, false] {
        let mut app = cx.new_app();
        let (cx, card, _, _) = card_over_page(&mut app);
        cx.simulate_resize(gpui::size(px(1100.), px(280.)));
        follow(
            cx,
            &Rc::new(Cell::new(focus::TabReach::TextFieldsAndPopups)),
        );
        let (_, draft) = Draft::open(cx);
        keys(cx, "alt-tab");
        assert!(focused(cx, &draft.cancel));
        card.take_focus(cx);
        draft.copying_available.set(false);
        redraw(cx);
        assert!(cx.debug_bounds("copy").is_none());
        let cancel = center(cx, "cancel");
        let save = center(cx, "save");
        assert!(cancel.y == save.y && cancel.x < save.x && save.x < center(cx, "card-allow").x);
        keys(cx, "tab");
        assert!(focused(cx, &card.allow));
        if escape {
            keys(cx, "escape");
            assert!(cx.debug_bounds("card").is_some());
        } else {
            card.disappear(cx);
        }
        draft.check_return(cx);
        assert_eq!(card.answers.get(), 0);

        // With only ordinary buttons left, restricted Tab has nowhere to go. Option-Tab
        // must still wrap directly from Save to Cancel so the user can discard deliberately.
        keys(cx, "tab");
        assert!(focused(cx, &draft.rest));
        request_focus(cx, &draft.save);
        assert!(focused(cx, &draft.save));
        keys(cx, "shift-tab");
        assert!(focused(cx, &draft.save));
        keys(cx, "alt-tab");
        assert!(focused(cx, &draft.cancel));
        keys(cx, "enter");
        assert!(draft.discarded.get());
    }
}

/// A named control that doesn't lose or submit writing still precedes the fallback.
/// Simply ignoring every replacement would also pass the neighboring Save test.
#[gpui::test]
fn a_card_keeps_a_neutral_named_replacement(cx: &mut TestAppContext) {
    let (cx, card, _, _) = card_over_page(cx);
    let (editor, draft) = Draft::open(cx);
    keys(cx, "tab");
    assert!(focused(cx, &draft.cancel));
    card.take_focus(cx);
    let above = handle(cx);
    let (cover, _, _) = open_dialog(cx, vec![("above", above.clone())], &above);
    cx.update(|window, cx| layers::return_instead_to(editor, &draft.copy, window, cx));
    card.shown.set(false);
    redraw(cx);
    assert!(focused(cx, &above));
    cx.update(|window, cx| layers::close(cover, window, cx));
    settle(cx);
    assert!(focused(cx, &draft.copy));
    keys(cx, "enter");
    assert!(!draft.discarded.get());
}

/// A covering layer can name Save for a missing Copy. Even when that request survives the
/// close for one more frame, it must yield to the editor's fallback on a card return.
#[gpui::test]
fn a_card_skips_a_named_save_when_the_prior_control_vanishes(cx: &mut TestAppContext) {
    for already_undrawn in [true, false] {
        let mut app = cx.new_app();
        let (cx, card, _, _) = card_over_page(&mut app);
        let (editor, draft) = Draft::open(cx);
        card.take_focus(cx);
        keys(cx, "tab");
        assert!(focused(cx, &card.allow));
        let above = handle(cx);
        let (cover, _, _) = open_dialog(cx, vec![("above", above.clone())], &above);
        cx.update(|window, cx| layers::return_instead_to(editor, &draft.save, window, cx));
        draft.copying_available.set(false);
        card.shown.set(!already_undrawn);
        redraw(cx);
        assert!(cx.debug_bounds("copy").is_none() && focused(cx, &above));
        assert_eq!(cx.debug_bounds("card").is_none(), already_undrawn);
        // Keep the last frame intact through close. In one order the opener
        // disappears only when the window next draws.
        cx.update(|window, cx| {
            card.shown.set(false);
            layers::close(cover, window, cx);
        });
        settle(cx);
        assert!(!is_open(cx, cover) && is_open(cx, editor) && cx.debug_bounds("card").is_none());
        draft.check_return(cx);
        assert_eq!(card.answers.get(), 0);
    }
}

/// The real shortcut must preserve a safe prior control. After a trip from Cancel, the
/// editor gets focus only once the last request goes away, even with a fallback drawn.
#[gpui::test]
fn an_editor_waits_for_the_last_approval_card(cx: &mut TestAppContext) {
    use crate::actions::FOCUS_APPROVAL_CHORD;
    use crate::approvals::region_tests::{push, stop, waiting};
    let mut snapshot = crate::session_list::menu_tests::snapshot(&[], false);
    snapshot.push(waiting(&[]));
    let (mut helm, cx) = crate::session_list::tests::open_main(cx, snapshot);
    cx.simulate_resize(gpui::size(px(1400.), px(900.)));
    let (_, draft) = Draft::open(cx);
    push(&mut helm, &[stop("first", "box"), stop("last", "box")], &[]);
    settle(cx);
    assert!(focused(cx, &draft.copy));
    keys(cx, FOCUS_APPROVAL_CHORD);
    assert_eq!(focused_id(cx).as_deref(), Some("approval-first-from-copy"));
    keys(cx, "escape");
    assert!(focused(cx, &draft.copy));
    keys(cx, "alt-tab");
    assert!(focused(cx, &draft.cancel));
    keys(cx, FOCUS_APPROVAL_CHORD);
    assert_eq!(focused_id(cx).as_deref(), Some("approval-first-from-copy"));
    push(&mut helm, &[stop("last", "box")], &["first"]);
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("approval-last-from-copy"));
    push(&mut helm, &[], &["last"]);
    settle(cx);
    draft.check_return(cx);
    assert!(helm.commands().is_empty());
}

// ---- Returning from a card to a question or menu ------------------------------------------------------------------

/// Returning to Cancel unconditionally would lose the user's place too. After answering the card, the keyboard
/// goes back to the link the user reached in the question, even though Delete is closer.
#[gpui::test]
fn answering_a_card_returns_to_the_questions_prior_control(cx: &mut TestAppContext) {
    let (cx, card, _, _) = card_over_page(cx);
    let id = ask_delete(
        cx,
        question("alpha").link(
            "Details",
            "https://example.com/",
            HoverHelp::tooltip("Read the details"),
        ),
    );
    keys(cx, "shift-tab shift-tab");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-link"));
    card.take_focus(cx);
    keys(cx, "enter");
    assert_eq!(card.answers.get(), 1);
    card.disappear(cx);
    assert!(is_open(cx, id));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-link"));
}

/// Delete starts focused on purpose, but an expiry is no request to delete. A fresh Enter after the expiry must
/// cancel the question even though Delete was both the prior control and the closest one.
#[gpui::test]
fn a_card_expiring_over_delete_returns_to_cancel(cx: &mut TestAppContext) {
    let (cx, card, _, _) = card_over_page(cx);
    // A nearer harmless answer distinguishes the question's designated Cancel from a search that skips only Delete.
    let id = ask_delete(
        cx,
        question("alpha").alternative(
            prompt::Answer::new("Keep", HoverHelp::tooltip("Keep it"), Tier::Neutral),
            |_, _, _| panic!("chose Keep"),
        ),
    );
    let keep = center(cx, "prompt-alternative-0");
    let cancel = center(cx, "prompt-cancel");
    assert!(keep.y == cancel.y && keep.x > cancel.x && keep.x < center(cx, "prompt-confirm").x);
    card.take_focus(cx);
    card.disappear(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    keys(cx, "enter");
    assert!(!is_open(cx, id));
}

/// A body control can disappear while the user is on the card. Even with its handle still alive the question
/// must fall back to Cancel, since the user can no longer see or operate that control.
#[gpui::test]
fn a_card_expiring_after_the_prior_control_vanishes_returns_to_cancel(cx: &mut TestAppContext) {
    let (cx, card, _, _) = card_over_page(cx);
    let copy = handle(cx);
    let shown = Rc::new(Cell::new(true));
    let body = Panel {
        controls: vec![("copy", copy.clone())],
        shown: shown.clone(),
    };
    ask_delete(cx, question("alpha").body(move |_, _, cx| cx.new(|_| body)));
    request_focus(cx, &copy);
    assert!(focused(cx, &copy));
    card.take_focus(cx);
    shown.set(false);
    redraw(cx);
    assert!(cx.debug_bounds("copy").is_none());
    card.disappear(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
}

/// Dismiss the tunnel warning as if the user clicked Tunnel and open on a card. A click
/// leaves the keyboard where it was, so the caller can put focus on the control at risk
/// without needing a platform that offers the button. Leave the next Enter to the caller.
pub(crate) fn cancel_card_warning(cx: &mut VisualTestContext) {
    let warning = open_card_warning(cx);
    keys(cx, "escape");
    assert!(!is_open(cx, warning));
    // The uncovered form arms its answer guard on presentation. A later press
    // should reach that frame, not the retiring warning.
    crate::test_support::show_next_frame(cx);
}

/// Keep the real warning open so tests can change the controls underneath it.
pub(crate) fn open_card_warning(cx: &mut VisualTestContext) -> LayerId {
    let warning = cx.update(|window, cx| {
        let mark = Mark::take(cx);
        let id = crate::terminal::tunnels::ask_consent(&mark, window, cx)
            .expect("the tunnel warning opened");
        layers::opened_from_approval_card(id, window, cx);
        id
    });
    settle(cx);
    assert!(cx.update(|window, cx| layers::top_is_above_approval_region(window, cx)));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    warning
}

/// With Copy and Save gone, Cancel is the only remaining button. Preserve ordinary
/// recovery when it keeps the draft and use the neutral field when it would lose it.
#[gpui::test]
fn card_warning_checks_the_neighbor_of_a_lost_opener(cx: &mut TestAppContext) {
    for discards in [true, false] {
        let mut app = cx.new_app();
        let (cx, _card, _, _) = card_over_page(&mut app);
        let (_, draft) = Draft::open(cx);
        let warning = open_card_warning(cx);
        draft.copying_available.set(false);
        draft.saving_available.set(false);
        draft.cancel_discards.set(discards);
        redraw(cx);
        assert!(cx.debug_bounds("copy").is_none());
        keys(cx, "escape");
        assert!(!is_open(cx, warning));
        if discards {
            draft.check_return(cx);
        } else {
            assert!(focused(cx, &draft.cancel));
        }
        app.quit();
    }
}

/// A safe opener on the card takes precedence over the editor underneath. Only
/// leaving the card should need the editor's fallback for an unsafe Cancel.
#[gpui::test]
fn card_warning_keeps_a_focused_card_over_an_editor(cx: &mut TestAppContext) {
    let (cx, card, _, _) = card_over_page(cx);
    let (_, draft) = Draft::open(cx);
    request_focus(cx, &draft.cancel);
    assert!(focused(cx, &draft.cancel));
    card.take_focus(cx);
    cancel_card_warning(cx);
    assert!(focused(cx, &card.allow));
    keys(cx, "escape");
    draft.check_return(cx);
    assert_eq!(card.answers.get(), 0);
}

/// Report the same origin for a click that leaves focus underneath as for keyboard activation
/// from Allow. Keep the card drawn throughout. Its loss would hide a bad close behind another recovery.
fn open_card_dialog(cx: &mut VisualTestContext) -> LayerId {
    assert!(cx.debug_bounds("card").is_some());
    let id = cx.update(|window, cx| {
        let mark = Mark::take(cx);
        let id = prompt::ask(
            question("above").starts_on_cancel(),
            None,
            &mark,
            |_, _, _| panic!("confirmed the covering question"),
            window,
            cx,
        )
        .expect("the card's dialog opened");
        layers::opened_from_approval_card(id, window, cx);
        id
    });
    settle(cx);
    assert!(is_open(cx, id));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    id
}

/// The exit question can be open over a card's dialog when the card's request expires (R-9B0KF). It is then what stands
/// between the keyboard and the Delete question at the bottom, and the control it was opened from has gone with the
/// card's dialog. Recovery to the nearest control could focus Delete, so the card's safe return has to carry over
/// (R-EN4P4). Specified: a layer that outlives the card's dialog stays open when that closes, and closing it returns
/// focus to Cancel.
#[gpui::test]
fn a_layer_that_outlives_a_cards_dialog_returns_to_cancel(cx: &mut TestAppContext) {
    let (cx, _card, _, _) = card_over_page(cx);
    let delete = ask_delete(cx, question("alpha"));
    let confirm = center(cx, "prompt-confirm");
    let cover = open_card_dialog(cx);
    let start = handle(cx);
    // The wide control pushes the focused one to the right, over Delete.
    let wide = handle(cx);
    let (exit, _, _) = open_dialog(
        cx,
        vec![
            ("a wide control before the focused one", wide),
            ("exit", start.clone()),
        ],
        &start,
    );
    cx.update(|window, cx| layers::outlives_parent(exit, window, cx));
    cx.update(|window, cx| layers::close(cover, window, cx));
    settle(cx);
    assert!(!is_open(cx, cover) && is_open(cx, delete) && is_open(cx, exit));
    assert!(focused(cx, &start), "focus stays in the layer left open");
    assert!(
        (center(cx, "exit").x - confirm.x).abs()
            < (center(cx, "exit").x - center(cx, "prompt-cancel").x).abs(),
        "the premise: Delete is the nearer answer"
    );
    cx.update(|window, cx| layers::close(exit, window, cx));
    settle(cx);
    assert!(is_open(cx, delete) && !is_open(cx, exit));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
}

/// A harmless control can disappear as the card's dialog closes, before the window draws the change.
/// Recovery in that first frame must still avoid Delete. Losing the same control later, independently
/// of the return, goes to the nearest control as usual (R-EN4P4, R-KR9GC).
#[gpui::test]
fn a_card_dialog_returns_safely_when_the_prior_control_goes(cx: &mut TestAppContext) {
    /// Keep the row's height even without the button, so the closest answer stays the same.
    struct Body(FocusHandle, Rc<Cell<bool>>);
    impl Render for Body {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .justify_end()
                .h(px(40.))
                .when(self.1.get(), |row| row.child(button("copy", &self.0)))
        }
    }
    for (before_close, after_return) in [(true, false), (false, false), (false, true)] {
        let mut app = cx.new_app();
        let (cx, _card, _, _) = card_over_page(&mut app);
        let copy = handle(cx);
        let shown = Rc::new(Cell::new(true));
        let body = Body(copy.clone(), shown.clone());
        let delete = ask_delete(cx, question("alpha").body(move |_, _, cx| cx.new(|_| body)));
        request_focus(cx, &copy);
        assert!(focused(cx, &copy));
        let cancel = center(cx, "prompt-cancel");
        let confirm = center(cx, "prompt-confirm");
        assert!(
            center(cx, "copy").x > (confirm.x + cancel.x) / 2.,
            "Delete must be closest"
        );
        let cover = open_card_dialog(cx);
        if before_close {
            shown.set(false);
            redraw(cx);
        }
        assert_eq!(cx.debug_bounds("copy").is_none(), before_close);
        cx.update(|window, cx| {
            shown.set(after_return);
            layers::close(cover, window, cx);
        });
        settle(cx);
        assert!(!is_open(cx, cover) && is_open(cx, delete));
        if after_return {
            assert!(focused(cx, &copy));
            shown.set(false);
            redraw(cx);
            assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        } else {
            assert!(cx.debug_bounds("copy").is_none());
            assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
            keys(cx, "enter");
            assert!(!is_open(cx, delete));
        }
    }
}

/// Discard in Settings' unsaved-changes question looks neutral. A second Enter after closing a
/// card's dialog must choose Keep editing rather than throwing the draft away or saving it.
#[gpui::test]
fn a_card_dialog_skips_a_neutral_discard(cx: &mut TestAppContext) {
    let (cx, _card, _, _) = card_over_page(cx);
    let leave = prompt::Question::new(
        "Save changes?",
        prompt::Answer::new("Save", HoverHelp::tooltip("Save changes"), Tier::Primary),
        (),
    )
    .cancel_answer(prompt::Answer::new(
        "Keep editing",
        HoverHelp::tooltip("Keep the draft"),
        Tier::Neutral,
    ))
    .alternative(
        prompt::Answer::new(
            "Discard",
            HoverHelp::tooltip("Discard changes"),
            Tier::Neutral,
        )
        .discard(),
        |_, _, _| panic!("discarded the draft"),
    );
    let id = cx
        .update(|window, cx| {
            let mark = Mark::take(cx);
            prompt::ask(
                leave,
                None,
                &mark,
                |_, _, _| panic!("saved the draft"),
                window,
                cx,
            )
        })
        .expect("unsaved changes");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    keys(cx, "shift-tab");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-alternative-0"));
    let cover = open_card_dialog(cx);
    keys(cx, "escape");
    assert!(!is_open(cx, cover) && is_open(cx, id));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    keys(cx, "enter");
    assert!(!is_open(cx, id));
}

/// The interrupted session asks about replacing it on the page. Its destructive answer may still
/// have focus when the user clicks the card. Closing the card's dialog must send Enter home.
#[gpui::test]
fn a_card_dialog_over_inline_replace_returns_home(cx: &mut TestAppContext) {
    let home = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let entered = Rc::new(Cell::new(false));
    let slot: Rc<RefCell<Option<prompt::Inline<()>>>> = Rc::default();
    let (start, pressed, drawn) = (home.clone(), entered.clone(), slot.clone());
    let cx = open(cx, move |_, _| {
        let pressed = pressed.clone();
        div()
            .child(button("home", &start).on_click(move |_, _, _| pressed.set(true)))
            .children(drawn.borrow().clone())
            .into_any_element()
    });
    let _card = install_card(cx, top_right());
    cx.update(|window, cx| {
        focus::set_home(Some(&home), window, cx);
        let mark = Mark::take(cx);
        let replace = prompt::Question::new(
            "Replace interrupted session?",
            prompt::Answer::new(
                "Replace",
                HoverHelp::tooltip("Replace this session"),
                Tier::Danger,
            ),
            (),
        );
        slot.replace(Some(prompt::ask_inline(
            replace,
            &mark,
            |_, _, _| panic!("replaced"),
            window,
            cx,
        )));
    });
    redraw(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let cover = open_card_dialog(cx);
    keys(cx, "escape");
    assert!(!is_open(cx, cover));
    assert!(focused(cx, &home));
    assert!(cx.debug_bounds("prompt-confirm").is_some());
    keys(cx, "enter");
    assert!(entered.get());
}

/// An inline confirmation supplies no return target of its own. Its dialog's starting control
/// must win over the destructive answer and over the inline question's own Cancel (R-BTVHC).
#[gpui::test]
fn a_card_dialog_over_an_inline_question_uses_the_owners_safe_return(cx: &mut TestAppContext) {
    /// Edit starts with focus. Asking the question moves focus off it without replacing the dialog.
    struct Editor(FocusHandle, Option<prompt::Inline<String>>);
    impl Render for Editor {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(500.))
                .child(button("edit", &self.0))
                .children(self.1.clone())
        }
    }
    let (cx, _card, _, _) = card_over_page(cx);
    let edit = handle(cx);
    let (owner, editor) = cx.update(|window, cx| {
        let editor = cx.new(|_| Editor(edit.clone(), None));
        let mark = Mark::take(cx);
        let id = layers::open_dialog(
            Dialog {
                view: editor.clone().into(),
                container: cx.focus_handle(),
                start: edit.clone(),
                subject: None,
                main_action: None,
                keeps_focus_on_empty_click: true,
                returns_to: focus::ReturnTo::Opener,
                on_dismiss: None,
                placement: DialogPlacement::Centered,
                dismiss_on_outside_press: false,
            },
            &mark,
            window,
            cx,
        )
        .expect("the editor opened");
        (id, editor)
    });
    settle(cx);
    assert!(focused(cx, &edit));
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        let inline = prompt::ask_inline(
            question("alpha"),
            &mark,
            |_, _, _| panic!("deleted"),
            window,
            cx,
        );
        editor.update(cx, |editor, cx| {
            editor.1 = Some(inline);
            cx.notify();
        });
    });
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let cover = open_card_dialog(cx);
    keys(cx, "escape");
    assert!(!is_open(cx, cover) && is_open(cx, owner));
    assert!(focused(cx, &edit));
    assert!(cx.debug_bounds("prompt-confirm").is_some());
}

/// If the card has already left the frame when its dialog closes, no later loss of focus on Allow can rescue a
/// bad return. The close itself must pick Cancel over Delete, even with Allow's handle still alive.
#[gpui::test]
fn closing_a_layer_after_its_card_is_undrawn_returns_to_cancel(cx: &mut TestAppContext) {
    let (cx, card, _, _) = card_over_page(cx);
    let delete = ask_delete(cx, question("alpha"));
    card.take_focus(cx);
    let above = handle(cx);
    let (cover, _, _) = open_dialog(cx, vec![("above", above.clone())], &above);
    card.shown.set(false);
    redraw(cx);
    assert!(cx.debug_bounds("card").is_none() && focused(cx, &above));
    cx.update(|window, cx| layers::close(cover, window, cx));
    settle(cx);
    assert!(!is_open(cx, cover) && is_open(cx, delete));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
}

/// A covered dialog can name a replacement for a control lost to a background update (R-RW94D). A detour through
/// a card must preserve that choice when the control is gone and leave a surviving control alone. Exercise both
/// orders, since a close while Allow is still drawn has to carry the choice into the next frame.
#[gpui::test]
fn returning_from_a_card_uses_the_covered_dialogs_named_target(cx: &mut TestAppContext) {
    for already_undrawn in [true, false] {
        for prior_survives in [true, false] {
            let mut app = cx.new_app();
            let (cx, card, _, _) = card_over_page(&mut app);
            let (start, target, prior) = (handle(cx), handle(cx), handle(cx));
            let (covered, _, shown) = open_dialog(
                cx,
                vec![
                    ("start", start.clone()),
                    ("refresh", target.clone()),
                    ("row", prior.clone()),
                ],
                &start,
            );
            request_focus(cx, &prior);
            assert!(focused(cx, &prior));
            card.take_focus(cx);
            let above = handle(cx);
            let (cover, _, _) = open_dialog(cx, vec![("above", above.clone())], &above);
            cx.update(|window, cx| layers::return_instead_to(covered, &target, window, cx));
            shown.set(prior_survives);
            card.shown.set(!already_undrawn);
            redraw(cx);
            assert_eq!(cx.debug_bounds("row").is_some(), prior_survives);
            assert_eq!(cx.debug_bounds("card").is_none(), already_undrawn);
            assert!(focused(cx, &above));
            // In the second order the frame on screen still draws Allow when the layer closes.
            cx.update(|window, cx| {
                card.shown.set(false);
                layers::close(cover, window, cx);
            });
            settle(cx);
            assert!(cx.debug_bounds("card").is_none() && !is_open(cx, cover));
            let expected = if prior_survives { &prior } else { &target };
            assert!(
                focused(cx, expected),
                "already undrawn: {already_undrawn}, prior survives: {prior_survives}, got {:?}",
                focused_id(cx)
            );
        }
    }
}

/// A question whose subject goes away must leave the user on the card. After that card goes, only the surviving
/// dialog can supply a return target, even though the more recent question was on Delete.
#[gpui::test]
fn a_card_outlives_the_question_and_returns_to_the_dialog_below(cx: &mut TestAppContext) {
    let (cx, card, _, _) = card_over_page(cx);
    let save = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("save", save.clone())], &save);
    assert!(focused(cx, &save));
    let id = ask_delete(cx, question("alpha"));
    card.take_focus(cx);
    cx.update(|window, cx| layers::close(id, window, cx));
    settle(cx);
    assert!(!is_open(cx, id));
    card.disappear(cx);
    assert!(is_open(cx, dialog) && focused(cx, &save));
}

/// Tab close is an anchored question where pressing empty space focuses the container. Enter there would close
/// the shell, so the container must never replace the last answer as the return target.
#[gpui::test]
fn a_card_never_returns_to_a_destructive_questions_container(cx: &mut TestAppContext) {
    let (cx, card, _, anchor) = card_over_page(cx);
    let close = prompt::Question::new(
        "Close the tab?",
        prompt::Answer::new(
            "Confirm close",
            HoverHelp::tooltip("Stop the shell"),
            Tier::Danger,
        ),
        (),
    )
    .line("Stop the shell and its running processes.");
    let id = cx
        .update(|window, cx| {
            let mark = Mark::take(cx);
            prompt::ask_anchored(
                close,
                anchor,
                None,
                &mark,
                |_, _, _| panic!("closed the tab"),
                window,
                cx,
            )
        })
        .expect("tab close opened");
    settle(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let padding = bounds(cx, "prompt").origin + point(px(4.), px(4.));
    cx.simulate_click(padding, Modifiers::none());
    settle(cx);
    let container = cx
        .update(|window, cx| layers::trap(window, cx))
        .expect("the question");
    assert!(focused(cx, &container));
    card.take_focus(cx);
    card.disappear(cx);
    assert!(is_open(cx, id));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
}

/// Both the menu's starting item and its most recently focused one are destructive. The return has to skip that
/// item even when looking for the nearest remaining command.
#[gpui::test]
fn a_card_never_returns_to_a_danger_menu_item(cx: &mut TestAppContext) {
    check_menu_return(cx, true, Installed::disappear);
}

/// A menu can start on Delete even if Tab skips it. Returning from a card must still skip Delete.
#[gpui::test]
fn a_card_skips_a_danger_item_outside_the_tab_order(cx: &mut TestAppContext) {
    check_menu_return(cx, false, Installed::disappear);
}

/// The menu can stay open behind the warning. Dismissing it with the card still drawn must
/// return to the safe command, even though Allow, too, is still available.
#[gpui::test]
fn a_card_dialog_skips_delete_in_a_menu(cx: &mut TestAppContext) {
    check_menu_return(cx, true, |card, cx| {
        let cover = open_card_dialog(cx);
        keys(cx, "escape");
        assert!(!is_open(cx, cover) && cx.debug_bounds("card").is_some());
        assert!(!focused(cx, &card.allow));
    });
}

/// Keep Delete both the start and the last focused item, so neither fallback can bypass its danger mark.
fn check_menu_return(
    cx: &mut TestAppContext,
    tab_stop: bool,
    leave: impl FnOnce(&Installed, &mut VisualTestContext),
) {
    /// The first item also sits closer to the card. Only the second is safe.
    struct Menu(FocusHandle, FocusHandle, Rc<Cell<bool>>);
    impl Render for Menu {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let chosen = self.2.clone();
            layers::panel(cx)
                .w(px(180.))
                .child(
                    MenuItem::new(
                        "delete",
                        crate::assets::Icon::Trash,
                        "Delete",
                        HoverHelp::tooltip("Delete the session"),
                        Role::MenuItem,
                    )
                    .danger()
                    .on_click(|_, _, _| panic!("deleted"))
                    .focus(&self.0),
                )
                .child(button("details", &self.1).on_click(move |_, _, _| chosen.set(true)))
        }
    }
    let (cx, card, _, anchor) = card_over_page(cx);
    let delete = cx.update(|_, cx| cx.focus_handle().tab_stop(tab_stop));
    let details = handle(cx);
    let chosen = Rc::new(Cell::new(false));
    let id = cx
        .update(|window, cx| {
            let menu = cx.new(|_| Menu(delete.clone(), details.clone(), chosen.clone()));
            let mark = Mark::take(cx);
            layers::open_popover(
                Popover::menu(menu, cx.focus_handle(), anchor, delete.clone()),
                &mark,
                window,
                cx,
            )
        })
        .expect("menu opened");
    settle(cx);
    assert!(focused(cx, &delete));
    card.take_focus(cx);
    leave(&card, cx);
    assert!(is_open(cx, id) && focused(cx, &details));
    keys(cx, "enter");
    assert!(chosen.get());
}

/// A click away from a card is deliberate. It must send focus home even though the card is still drawn.
#[gpui::test]
fn empty_page_space_sends_focus_home_from_a_card(cx: &mut TestAppContext) {
    let (cx, card, page, _) = card_over_page(cx);
    cx.update(|window, cx| focus::set_home(Some(&page), window, cx));
    card.take_focus(cx);
    let at = point(px(5.), px(5.));
    assert!(!bounds(cx, "card").contains(&at) && !bounds(cx, "page").contains(&at));
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
    assert!(focused(cx, &page));
    assert!(cx.debug_bounds("card").is_some());
}

/// Force the escape that a real accessibility request can no longer cause. If Allow vanishes in the frame
/// that would have returned focus there, recovery has to follow the same safe return as a loss on the card.
#[gpui::test]
fn a_stray_request_as_the_card_vanishes_returns_to_cancel(cx: &mut TestAppContext) {
    let (cx, card, page, _) = card_over_page(cx);
    ask_delete(cx, question("alpha"));
    card.take_focus(cx);
    cx.update(|window, cx| {
        focus::force_focus(&page, window, cx);
        assert!(page.is_focused(window));
        card.shown.set(false);
        window.refresh();
    });
    settle(cx);
    assert!(cx.debug_bounds("card").is_none());
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
}

// ---- Presses and focus in the approval region -----------------------------------------------------------------------

/// Why this matters: an agent that asks while a dialog is open waits on the card, not the dialog, and the old app kept
/// the card answerable over the quick switcher, the one dialog that closes on a press outside it ("approval remains
/// answerable while the quick switcher is open"). A press on the card is outside the switcher by geometry, so the
/// switcher's close must come from its own veil instead.
///
/// Specified: with the switcher open and its control focused, a press on the card's Allow answers it and the switcher
/// stays open.
#[gpui::test]
fn a_press_on_an_approval_card_answers_it_and_leaves_the_quick_switcher_open(
    cx: &mut TestAppContext,
) {
    let OptionDialog {
        cx, dialog, only, ..
    } = open_option_dialog(cx, SWITCHER, None, Tall::No);
    let card = install_card(cx, top_right());
    assert!(
        focused(cx, &only),
        "the premise: the switcher's control has focus"
    );
    assert!(
        !bounds(cx, "card").intersects(&bounds(cx, "panel")),
        "the premise: the card is drawn outside the switcher"
    );
    click(cx, "card-allow");
    assert_eq!(card.answers.get(), 1, "the press answered the card");
    assert!(is_open(cx, dialog), "and the switcher stayed open");
}

/// Tab wraps separately in the dialog and on the card. Escape leaves the card for the dialog's prior control.
/// A repeat must do nothing, since closing the dialog behind the card could lose a draft. A fresh press closes it.
#[gpui::test]
fn an_approval_card_stays_usable_over_a_dialog(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| div().into_any_element());
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    let card = install_card(cx, top_right());
    let (save, close) = (handle(cx), handle(cx));
    let (dialog, _, _) = open_dialog(
        cx,
        vec![("save", save.clone()), ("close", close.clone())],
        &save,
    );
    assert!(focused(cx, &save), "the premise: the dialog starts on Save");
    keys(cx, "tab");
    assert!(focused(cx, &close));
    keys(cx, "tab");
    assert!(
        focused(cx, &save),
        "Tab wrapped through Close to Save, past the card"
    );

    click(cx, "card-allow");
    assert_eq!(card.answers.get(), 1, "the press answered the card");
    assert!(
        focused(cx, &card.allow),
        "and focused Allow, with the dialog open"
    );
    keys(cx, "enter");
    assert_eq!(card.answers.get(), 2, "Enter on Allow answered it");
    for key in ["tab", "shift-tab"] {
        keys(cx, key);
        assert!(
            focused(cx, &card.allow),
            "{key} wraps on the only card control"
        );
    }
    crate::test_support::press(cx, "escape", false);
    assert!(is_open(cx, dialog));
    assert!(focused(cx, &save));
    assert_eq!(card.answers.get(), 2, "Escape gave no answer");
    held(cx, "escape");
    assert!(is_open(cx, dialog));
    assert!(focused(cx, &save));
    crate::test_support::release(cx, "escape");
    keys(cx, "escape");
    assert!(!is_open(cx, dialog));
}

/// Even an escape that bypassed the accessibility guard must return to the card. A return straight to
/// the dialog could leave the next key acting on Save while the user was answering the card.
#[gpui::test]
fn a_forced_escape_from_a_card_returns_to_the_card(cx: &mut TestAppContext) {
    let (cx, card, page, _) = card_over_page(cx);
    let save = handle(cx);
    open_dialog(cx, vec![("save", save.clone())], &save);
    card.take_focus(cx);
    request_focus(cx, &page);
    assert!(focused(cx, &card.allow));
    card.disappear(cx);
    assert!(focused(cx, &save));
}

/// Why this matters: a screen reader can put focus on a card's button over a dialog, where Tab does not go, and focus
/// there is allowed (R-EN4P4). What it must not reach from there either is the page behind the dialog.
///
/// With Delete focused, a request for Allow must succeed. A request for the page from there leaves focus on
/// Allow even before a frame can repair it. When the card goes away the safe return is Cancel, even though
/// Delete was closer and had focus.
#[gpui::test]
fn a_focus_request_may_reach_a_card_over_a_dialog_but_not_the_page(cx: &mut TestAppContext) {
    let (cx, card, _, _) = card_over_page(cx);
    cx.simulate_accessibility_activation();
    let dialog = ask_delete(cx, question("alpha"));
    cx.update(|window, cx| {
        window.simulate_accessibility_focus("card-allow", cx);
        assert!(card.allow.is_focused(window));
    });
    settle(cx);
    cx.update(|window, cx| {
        assert!(card.allow.is_focused(window));
        window.simulate_accessibility_focus("page", cx);
        assert!(card.allow.is_focused(window));
    });
    card.disappear(cx);
    assert!(is_open(cx, dialog));
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(card.answers.get(), 0);
}

/// Why this matters: the old "host retirement releases before removal and preserves approval focus", "SSH command
/// arrival preserves an independent approval owner" and "held rename success preserves an unrelated focus
/// destination". A user answering a card must not have focus pulled off it by the dialog behind finishing on its own,
/// keeping focus there must answer nothing, and the answer the user then gives from the keyboard must go out once; and
/// a card going with no dialog open must leave focus where keys still work.
///
/// A dialog whose subject goes (the retired host's) or whose work finishes (the held rename's) closes through the same
/// close as one its opener closes, so the opener's close stands for all of them.
///
/// The old cases focused Allow without answering. Tab from a dialog stays inside the dialog and never reaches the
/// card, and the GUI crates' lints ban moving focus directly. So a press on Allow released off it focuses it, without the
/// click that answers. Only this stand-in lets a press do that; [`Card`] says how focus could get onto a real card.
///
/// Specified, where a click focuses controls: with focus put on Allow while a dialog is open, answering nothing, a late
/// move the dialog makes inside itself does nothing, and the dialog closing leaves focus on Allow, still with nothing
/// answered; Enter then answers Allow exactly once; with no dialog open, the card going sends focus home.
#[gpui::test]
fn focus_on_an_approval_card_outlives_the_dialog_and_goes_home_with_the_card(
    cx: &mut TestAppContext,
) {
    let home = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let drawn = home.clone();
    let cx = open(cx, move |_, _| button("home", &drawn).into_any_element());
    cx.update(|window, cx| focus::set_home(Some(&home), window, cx));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    let card = install_card(cx, top_right());
    assert!(focused(cx, &home), "the premise: focus is home");

    let save = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("save", save.clone())], &save);
    // Released on the card's own padding, clear of Allow: GPUI clicks only when the release lands on what was pressed.
    let off_allow = bounds(cx, "card").origin + point(px(2.), px(2.));
    assert!(
        !bounds(cx, "card-allow").contains(&off_allow),
        "the premise: the release point is off Allow"
    );
    let on_allow = center(cx, "card-allow");
    cx.simulate_mouse_down(on_allow, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(off_allow, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(off_allow, MouseButton::Left, Modifiers::none());
    settle(cx);
    assert!(
        focused(cx, &card.allow),
        "the premise: Allow has focus, with the dialog open"
    );
    assert_eq!(
        card.answers.get(),
        0,
        "the premise: the press released off Allow answered nothing"
    );
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        focus::focus_in_layer(&save, &mark, window, cx);
    });
    settle(cx);
    assert!(
        focused(cx, &card.allow),
        "the dialog's late move left focus on Allow"
    );
    cx.update(|window, cx| layers::close(dialog, window, cx));
    settle(cx);
    assert!(!is_open(cx, dialog), "the premise: the dialog closed");
    assert!(focused(cx, &card.allow), "and focus stayed on Allow");
    assert_eq!(
        card.answers.get(),
        0,
        "keeping focus on Allow answered nothing"
    );
    keys(cx, "enter");
    assert_eq!(card.answers.get(), 1, "Enter on Allow answered it once");

    card.shown.set(false);
    redraw(cx);
    assert!(
        focused(cx, &home),
        "with no dialog open, the card going sent focus home"
    );
}

/// Why this matters: the region is installed for the window's whole life and draws nothing most of the time. If the
/// empty region, or the box its view is laid out in, took presses, the page under the card's place would stop
/// working, and a press on the page's empty space would no longer send focus home. And a region counted as a layer
/// would stop every shortcut that refuses while something is open.
///
/// Specified, where a click focuses controls: with the card hidden, a press where it would be clicks the page control
/// drawn there, and a press on the page's empty space inside the card's place sends focus home; with the card shown, no
/// layer is open (`any_open`, `focus_layer_open` and `trap` all say so). And since the approvals feature installs the
/// region once, a reset ([`layers::close_all`]) must leave it: after one, the card is still drawn and still answers a
/// press.
#[gpui::test]
fn an_empty_approval_region_covers_nothing_and_no_region_is_a_layer(cx: &mut TestAppContext) {
    let presses = Rc::new(Cell::new(0));
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let (home, under) = (
        cx.update(|cx| cx.focus_handle().tab_stop(true)),
        cx.update(|cx| cx.focus_handle().tab_stop(true)),
    );
    let (counted, out, drawn_home, drawn_under) = (
        presses.clone(),
        anchor_out.clone(),
        home.clone(),
        under.clone(),
    );
    let cx = open(cx, move |window, cx| {
        let anchor = Anchor::for_element("under-anchor", window, cx);
        out.replace(Some(anchor.clone()));
        let counted = counted.clone();
        div()
            .child(button("home", &drawn_home))
            .child(
                div()
                    .relative()
                    .child(
                        button("under", &drawn_under)
                            .on_click(move |_, _, _| counted.set(counted.get() + 1)),
                    )
                    .child(anchor.track()),
            )
            .into_any_element()
    });
    cx.update(|window, cx| focus::set_home(Some(&home), window, cx));
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    // The card's place is the page control's top-left corner: it would cover the control and the space beside it.
    let anchor = anchor_out.borrow().clone();
    let card = install_card(
        cx,
        Rc::new(move |_: &Window| anchor.as_ref()?.drawn_bounds().map(|at| at.origin)),
    );
    let place = bounds(cx, "card");
    card.shown.set(false);
    redraw(cx);
    assert!(
        cx.debug_bounds("card").is_none(),
        "the premise: the hidden card draws nothing"
    );

    let control = bounds(cx, "under");
    assert!(
        place.contains(&control.center()),
        "the premise: the card's place covers the control"
    );
    click(cx, "under");
    assert_eq!(
        presses.get(),
        1,
        "a press where the card would be clicked the control"
    );
    assert!(focused(cx, &under), "and focused it");
    let beside = point(control.right() + px(20.), control.center().y);
    assert!(
        place.contains(&beside),
        "the premise: the card's place covers the space beside the control"
    );
    cx.simulate_click(beside, Modifiers::none());
    check(cx);
    assert!(
        focused(cx, &home),
        "a press on the empty space there sent focus home"
    );

    card.shown.set(true);
    redraw(cx);
    assert!(
        cx.debug_bounds("card").is_some(),
        "the premise: the card shows"
    );
    let open_layer = cx.update(|window, cx| {
        layers::any_open(window, cx)
            || layers::focus_layer_open(window, cx)
            || layers::trap(window, cx).is_some()
    });
    assert!(!open_layer, "the region is not an open layer");

    // Deferred to after this update, as the reset runs from the channel's events (see the pill's reset test).
    cx.update(|_, cx| cx.defer(layers::close_all));
    settle(cx);
    assert!(
        cx.debug_bounds("card").is_some(),
        "after a reset the card is still drawn"
    );
    click(cx, "card-allow");
    assert_eq!(card.answers.get(), 1, "and still answers a press");
}

/// Why this matters: the cards sit below the session's tabs, which move with the user-dragged sidebar width and the
/// bands above them, so the region's view places its card from where the session view draws an element. It must do so
/// in the frame that moves the element: a card a frame behind would stay misplaced after a single change (a session
/// opening) until something else redrew.
///
/// Specified: after a frame, an anchor's `drawn_bounds` is where its element was drawn, and a card placed at its
/// bottom-left corner sits there; after the element grows, one redraw has both at the new bounds; once the element is
/// no longer drawn, `drawn_bounds` is `None`.
#[gpui::test]
fn an_anchors_drawn_bounds_follow_its_element_in_the_frame_that_moves_it(cx: &mut TestAppContext) {
    let area_shown = Rc::new(Cell::new(true));
    let area_size = Rc::new(Cell::new(gpui::size(px(400.), px(60.))));
    let anchor_out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let (shown_cell, size, out) = (area_shown.clone(), area_size.clone(), anchor_out.clone());
    let cx = open(cx, move |window, cx| {
        let page = div().pl(px(30.)).pt(px(10.));
        if !shown_cell.get() {
            return page.into_any_element();
        }
        let anchor = Anchor::for_element("tabs-anchor", window, cx);
        out.replace(Some(anchor.clone()));
        page.child(
            div()
                .relative()
                .debug_selector(|| "tabs".into())
                .w(size.get().width)
                .h(size.get().height)
                .child(anchor.track()),
        )
        .into_any_element()
    });
    let anchor = anchor_out.borrow().clone().unwrap();
    let read = anchor.clone();
    install_card(
        cx,
        Rc::new(move |_: &Window| read.drawn_bounds().map(|at| at.bottom_left())),
    );
    let drawn = |cx: &mut VisualTestContext| cx.update(|_, _| anchor.drawn_bounds());

    let tabs = bounds(cx, "tabs");
    assert_eq!(
        drawn(cx),
        Some(tabs),
        "drawn_bounds is where the element was drawn"
    );
    assert_eq!(
        bounds(cx, "card").origin,
        tabs.bottom_left(),
        "and the card sits below it"
    );

    area_size.set(gpui::size(px(500.), px(140.)));
    redraw(cx);
    let tabs = bounds(cx, "tabs");
    assert_eq!(
        tabs.size,
        gpui::size(px(500.), px(140.)),
        "the premise: the element is drawn at its new size"
    );
    assert_eq!(drawn(cx), Some(tabs), "drawn_bounds followed the element");
    assert_eq!(
        bounds(cx, "card").origin,
        tabs.bottom_left(),
        "and in the frame that grew it, the card sits below its new bounds"
    );

    area_shown.set(false);
    redraw(cx);
    assert_eq!(drawn(cx), None, "an element no longer drawn has no bounds");
}

/// Open a dialog of Other and Save, starting on Other, and give back its id and Save's handle: two dialogs opened this
/// way draw Save at the same place, so a card placed over one's Save covers the other's.
fn other_and_save(cx: &mut VisualTestContext) -> (LayerId, FocusHandle) {
    let (other, save) = (handle(cx), handle(cx));
    let (id, _, _) = open_dialog(
        cx,
        vec![("other", other.clone()), ("save", save.clone())],
        &other,
    );
    (id, save)
}

/// Why this matters: R-NM54E's tunnel warning can be asked from an approval card (its Tunnel and open), and the old app
/// drew the warning above the cards whatever opened it (z-index 50 over their 45); drawn under them, the card that
/// asked can cover the warning answering it. Every other dialog stays under the cards, which "remain usable" over it,
/// and the raise must go with the layer that asked for it.
///
/// Specified, where a click focuses controls: with a card drawn over a dialog's Save, a click there answers the card;
/// with a dialog of the same controls raised above the approval region in its place, the same click answers nothing
/// and focuses Save, and the frame draws the card, then the raised dialog's box (the second layer opened: ids are not
/// reused), then a tooltip; once that dialog closes, the same click over a third, ordinary one answers the card again.
#[gpui::test]
fn a_raised_layers_box_is_drawn_above_the_cards_and_an_ordinary_dialog_under_them(
    cx: &mut TestAppContext,
) {
    let cx = open(cx, |_, _| div().into_any_element());
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    let (ordinary, _) = other_and_save(cx);
    let over = center(cx, "save");
    let card = install_card(
        cx,
        Rc::new(move |_: &Window| Some(over - point(px(10.), px(10.)))),
    );
    assert!(
        bounds(cx, "card").contains(&over),
        "the premise: the card covers Save"
    );
    cx.simulate_click(over, Modifiers::none());
    check(cx);
    assert_eq!(
        card.answers.get(),
        1,
        "over an ordinary dialog, the press on Save's place was the card's"
    );

    cx.update(|window, cx| layers::close(ordinary, window, cx));
    let (raised, save) = other_and_save(cx);
    cx.update(|window, cx| layers::above_approval_region(raised, window, cx));
    settle(cx);
    assert_eq!(
        center(cx, "save"),
        over,
        "the premise: the raised dialog's Save is where the first one's was"
    );
    cx.simulate_click(over, Modifiers::none());
    check(cx);
    assert_eq!(
        card.answers.get(),
        1,
        "over the raised dialog's box, the press answered no card"
    );
    assert!(focused(cx, &save), "and was Save's");

    let owner = cx.update(|_, cx| cx.new(|_| layers::TooltipOwner::default()));
    cx.update(|window, cx| layers::show_tooltip_at(&owner, "Probe help".into(), over, window, cx));
    settle(cx);
    let nodes = frame(cx);
    let at = |found: &dyn Fn(&gpui::DriverNode) -> bool| nodes.iter().position(found);
    let element =
        |id: &'static str| move |node: &gpui::DriverNode| node.element_id.as_deref() == Some(id);
    let (card_at, layer_at) = (at(&element("card")), at(&element("layer-1")));
    let tooltip_at = at(&|node| {
        node.texts
            .iter()
            .any(|text| text.text.as_ref() == "Probe help")
    });
    assert!(
        matches!((card_at, layer_at, tooltip_at), (Some(card), Some(layer), Some(tip)) if card < layer && layer < tip),
        "drawn bottom to top: the card ({card_at:?}), the raised dialog ({layer_at:?}), the tooltip ({tooltip_at:?})"
    );

    cx.update(|window, cx| layers::close(raised, window, cx));
    other_and_save(cx);
    cx.simulate_click(over, Modifiers::none());
    check(cx);
    assert_eq!(
        card.answers.get(),
        2,
        "over the next, ordinary dialog, the press was the card's again"
    );
}

/// Why this matters: R-1Q5TH has independent agent approval cards "stay usable" while any modal dialog is open, the
/// raised tunnel warning included (the foundations owner's decision of 2026-11-15, over the old warning's backdrop,
/// which blocked them). Only the warning's box goes above the cards; were its veil raised with it, every other agent's
/// card would wait on the warning. The veil is still drawn, on its own under the cards, and is all that keeps the page
/// behind the security warning from taking presses.
///
/// Specified, where a click focuses controls: with a dialog raised above the approval region, a press on a page button
/// clear of its box and of a card reaches nothing and leaves focus in the dialog; a press on the card's Allow, clear of
/// the box, answers the card and focuses Allow, and the dialog stays open. Tab in either direction from there
/// must reach the raised dialog so the keyboard cannot walk behind a consent warning.
#[gpui::test]
fn cards_beside_a_raised_dialog_stay_usable(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    let counted = clicks.clone();
    let cx = open(cx, move |_, _| {
        let counted = counted.clone();
        Button::new(
            "behind",
            "Behind",
            HoverHelp::tooltip("A page control"),
            Role::Button,
        )
        .on_click(move |_, _, _| counted.set(counted.get() + 1))
        .into_any_element()
    });
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    let behind = center(cx, "behind");
    let card = install_card(cx, top_right());
    let save = handle(cx);
    let (raised, _, _) = open_dialog(cx, vec![("save", save.clone())], &save);
    cx.update(|window, cx| layers::above_approval_region(raised, window, cx));
    settle(cx);
    assert!(
        !bounds(cx, "card").intersects(&bounds(cx, "layer-0")),
        "the premise: the card is clear of the dialog's box"
    );
    assert!(
        !bounds(cx, "layer-0").contains(&behind) && !bounds(cx, "card").contains(&behind),
        "the premise: the page button is clear of the dialog's box and the card"
    );
    cx.simulate_click(behind, Modifiers::none());
    check(cx);
    assert_eq!(
        clicks.get(),
        0,
        "the page behind the raised dialog took no press: its veil did"
    );
    assert!(focused(cx, &save), "and focus stayed in the dialog");
    click(cx, "card-allow");
    assert_eq!(
        card.answers.get(),
        1,
        "the press beside the raised dialog answered the card"
    );
    assert!(focused(cx, &card.allow), "and focused Allow");
    assert!(is_open(cx, raised), "with the dialog still open");
    for key in ["tab", "shift-tab"] {
        request_focus(cx, &card.allow);
        assert!(focused(cx, &card.allow));
        keys(cx, key);
        assert!(focused(cx, &save), "{key} moved into the raised dialog");
    }
}

/// Why this matters: a screen reader lists the page's controls while a dialog covers them, and GPUI carries out its press
/// as a mouse press at the middle of the control, which used to hit what the dialog has there (R-G9KB0). The page behind
/// a dialog must take no press this way either, while an approval card over the dialog takes its own (R-1Q5TH). The check
/// is in the vendored GPUI, whose own test covers the kinds of covering surface; this one covers Farhelm's.
///
/// Specified, where a click focuses controls, with a page button whose middle is under the second of a dialog's two
/// controls: a screen reader's press on the page button clicks nothing and leaves focus on the dialog's first control,
/// where a press that landed on the second would have focused that; one on a card's Allow answers the card. With the
/// dialog closed, the press on the page button clicks it.
#[gpui::test]
fn a_screen_readers_press_on_the_page_behind_a_dialog_does_nothing(cx: &mut TestAppContext) {
    let clicks = Rc::new(Cell::new(0));
    // Where the page button's middle goes; the dialog's control is measured first.
    let middle = Rc::new(Cell::new(point(px(200.), px(200.))));
    let (counted, at) = (clicks.clone(), middle.clone());
    let cx = open(cx, move |_, _| {
        let counted = counted.clone();
        div()
            .absolute()
            .left(at.get().x - px(50.))
            .top(at.get().y - px(20.))
            .w(px(100.))
            .h(px(40.))
            .flex()
            .items_center()
            .justify_center()
            .child(
                Button::new(
                    "behind",
                    "Behind",
                    HoverHelp::tooltip("A page control"),
                    Role::Button,
                )
                .on_click(move |_, _, _| counted.set(counted.get() + 1)),
            )
            .into_any_element()
    });
    cx.simulate_accessibility_activation();
    cx.update(|_, cx| focus::set_click_focuses_controls(true, cx));
    let card = install_card(cx, top_right());
    let (first, second) = (handle(cx), handle(cx));
    let (dialog, _, _) = open_dialog(
        cx,
        vec![("first", first.clone()), ("second", second)],
        &first,
    );
    settle(cx);
    middle.set(center(cx, "second"));
    cx.update(|window, _| window.refresh());
    settle(cx);
    let behind = center(cx, "behind");
    assert!(
        bounds(cx, "second").contains(&behind) && focused(cx, &first),
        "the premise: the dialog's second control is drawn over the page button's middle, and focus is on the first"
    );

    cx.simulate_accessibility_press("Behind");
    settle(cx);
    assert_eq!(clicks.get(), 0, "the covered button took no press");
    assert!(
        focused(cx, &first) && is_open(cx, dialog),
        "and nothing in the dialog did"
    );
    cx.simulate_accessibility_press("card-allow");
    settle(cx);
    assert_eq!(
        card.answers.get(),
        1,
        "the card's button, over the dialog, took its press"
    );

    cx.update(|window, cx| layers::close(dialog, window, cx));
    settle(cx);
    cx.simulate_accessibility_press("Behind");
    settle(cx);
    assert_eq!(
        clicks.get(),
        1,
        "uncovered, the page button takes the press"
    );
}

// ---- Layers: a close leaves another owner's layers -------------------------------------------------------------------

/// Open [`CloseScene`]'s page with a card in the window's top right corner, clear of every dialog, under the given
/// click rule: `true` as on Linux, where a press on the card's Allow focuses it, `false` as on macOS, where it does not.
fn card_scene(
    cx: &mut TestAppContext,
    click_focuses: bool,
) -> (&mut VisualTestContext, CloseScene, Installed) {
    let (cx, scene) = CloseScene::open(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(click_focuses, cx));
    let card = install_card(cx, top_right());
    (cx, scene, card)
}

/// Why this matters: R-2805S, "Nothing closes a dialog, menu, popup list or confirmation it did not open". A close
/// takes the layer's descendants, however deep (a question a dialog asked must not outlive the dialog), and nothing
/// else: what an approval card opened over the dialog (its tunnel warning) stays when the dialog's owner closes it on a
/// data change (the bulk Stop question once its targets are gone). The warning is raised above the approval region,
/// and which layers are raised is worked out from stack positions every frame, so once the layers under it are gone it
/// must still be drawn over the cards, with nothing restacked by hand.
///
/// Premises, under Linux's click rule: a dialog holds focus; a second dialog opened from its control (a question it
/// asks) takes focus; a press on the card's Allow puts focus there with both open; a dialog opened from Allow (standing
/// in for the warning, whose own tests over a dialog are the approvals feature's) is raised above the approval region;
/// a menu opened from that dialog's control takes focus; the frame draws the card, then the raised dialog, then the
/// menu.
/// (A menu cannot stand in for the question: the press that puts focus on the card is outside it, and closes it.)
/// Specified: closing the first dialog closes it and its question; the raised dialog and its menu stay open, focus stays
/// on the menu's item, and the frame still draws the card, then the raised dialog, then the menu; Escape closes the menu
/// alone and returns focus to the raised dialog's control, and Escape again returns it to Allow.
#[gpui::test]
fn closing_a_dialog_takes_its_descendants_and_leaves_the_cards_raised_layers(
    cx: &mut TestAppContext,
) {
    let (cx, scene, card) = card_scene(cx, true);
    let in_dialog = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("under", in_dialog.clone())], &in_dialog);
    assert!(
        focused(cx, &in_dialog),
        "the premise: the dialog took focus"
    );
    let in_question = handle(cx);
    let (question, _, _) = open_dialog(cx, vec![("question", in_question.clone())], &in_question);
    assert!(
        focused(cx, &in_question),
        "the premise: the question opened from the dialog took focus"
    );
    click(cx, "card-allow");
    assert!(
        focused(cx, &card.allow) && is_open(cx, question),
        "the premise: a press on the card put focus on Allow, with the dialog and its question open"
    );
    let in_warning = handle(cx);
    let (warning, _, _) = open_dialog(cx, vec![("warning", in_warning.clone())], &in_warning);
    cx.update(|window, cx| layers::above_approval_region(warning, window, cx));
    settle(cx);
    let item = handle(cx);
    let menu = open_menu(cx, scene.anchor(), vec![("item", item.clone())]);
    assert!(
        focused(cx, &item),
        "the premise: the menu opened from the raised dialog took focus"
    );

    // Layers are drawn under element ids `layer-<n>`, `n` counting the window's opens from 0 and never reused: the
    // raised dialog is the third layer opened and its menu the fourth.
    let drawn_order = |cx: &mut VisualTestContext| {
        let nodes = frame(cx);
        let at = |id: &str| {
            nodes
                .iter()
                .position(|node| node.element_id.as_deref() == Some(id))
        };
        (at("card"), at("layer-2"), at("layer-3"))
    };
    let in_order = |order: (Option<usize>, Option<usize>, Option<usize>)| matches!(order, (Some(card), Some(raised), Some(menu)) if card < raised && raised < menu);
    let before = drawn_order(cx);
    assert!(
        in_order(before),
        "the premise: drawn bottom to top, the card, the raised dialog and its menu: {before:?}"
    );

    cx.update(|window, cx| layers::close(dialog, window, cx));
    settle(cx);
    assert!(
        !is_open(cx, dialog) && !is_open(cx, question),
        "closing the dialog closed it and the question opened from it"
    );
    assert!(
        is_open(cx, warning) && is_open(cx, menu),
        "and left the raised dialog and its menu open"
    );
    assert!(focused(cx, &item), "with focus still on the menu's item");
    let after = drawn_order(cx);
    assert!(
        in_order(after),
        "the raised dialog and its menu are still drawn over the card: {after:?}"
    );

    keys(cx, "escape");
    assert!(
        !is_open(cx, menu) && is_open(cx, warning),
        "Escape closed the menu alone"
    );
    assert!(
        focused(cx, &in_warning),
        "and returned focus to the raised dialog's control"
    );
    keys(cx, "escape");
    assert!(
        !is_open(cx, warning) && focused(cx, &card.allow),
        "Escape on the raised dialog closed it and returned focus to Allow, which held it when it opened"
    );
}

/// Why this matters: a press on a card's button moves no focus (R-EN4P4), so a card pressed over a dialog leaves focus in
/// that dialog, and the layer the card opens would be taken for the dialog's own. Its opener says where it came from
/// instead ([`layers::opened_from_approval_card`]), and the dialog's owner closing the dialog must leave the card's layer
/// open.
///
/// Premises, under the macOS click rule, which makes the stand-in's Allow leave focus alone as a real card's does: a
/// dialog holds focus; a press on the card's Allow answers the card and leaves focus on the dialog's control; a second
/// dialog opened then takes focus, and its opener calls
/// `opened_from_approval_card`. Specified: closing the first dialog closes it alone; the second stays open with focus
/// on its control.
#[gpui::test]
fn a_layer_a_card_opened_outlives_the_dialog_under_it_where_a_press_moves_no_focus(
    cx: &mut TestAppContext,
) {
    let (cx, _scene, card) = card_scene(cx, false);
    let in_dialog = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("under", in_dialog.clone())], &in_dialog);
    click(cx, "card-allow");
    assert!(
        card.answers.get() == 1 && focused(cx, &in_dialog),
        "the premise: the press answered the card and left focus on the dialog's control"
    );
    let in_from_card = handle(cx);
    let (from_card, _, _) = open_dialog(cx, vec![("over", in_from_card.clone())], &in_from_card);
    cx.update(|window, cx| layers::opened_from_approval_card(from_card, window, cx));
    assert!(
        focused(cx, &in_from_card),
        "the premise: the layer opened from the card took focus"
    );

    cx.update(|window, cx| layers::close(dialog, window, cx));
    settle(cx);
    assert!(!is_open(cx, dialog), "the owner's close closed its dialog");
    assert!(
        is_open(cx, from_card),
        "and left the layer opened from the card open"
    );
    assert!(
        focused(cx, &in_from_card),
        "with focus still on its control"
    );
}

/// From focus on the scene's page control, open a dialog, press the card's Allow (which focuses it, under Linux's click
/// rule), and open a second dialog from there, standing in for the card's warning. Checks each premise on the way, and
/// gives back the first dialog and its control, then the second dialog and its container.
fn dialog_under_card_layer(
    cx: &mut VisualTestContext,
    scene: &CloseScene,
    card: &Installed,
) -> (LayerId, FocusHandle, LayerId, FocusHandle) {
    click(cx, "page");
    assert!(
        focused(cx, &scene.page),
        "the premise: the page control holds focus"
    );
    let in_dialog = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("under", in_dialog.clone())], &in_dialog);
    click(cx, "card-allow");
    assert!(
        focused(cx, &card.allow) && is_open(cx, dialog),
        "the premise: a press on the card put focus on Allow, with the dialog still open"
    );
    let in_from_card = handle(cx);
    let (from_card, container, _) =
        open_dialog(cx, vec![("over", in_from_card.clone())], &in_from_card);
    assert!(
        focused(cx, &in_from_card),
        "the premise: the layer opened from the card took focus"
    );
    (dialog, in_dialog, from_card, container)
}

/// Why this matters: a dialog's close returns focus to what held it when the dialog opened, and with a card's layer
/// left open above it, that control sits under the card layer's veil: focus there would be outside every open layer,
/// where keys reach the page behind a dialog. No user path leaves focus in a dialog another layer covers, or on
/// nothing, while that layer is open, but a close must not depend on that.
///
/// Premises: a dialog opened from the page control and a dialog opened from the card's Allow above it, which holds
/// focus; then focus is put on the first dialog's control (or on nothing: a handle that is dropped at once, which no
/// frame drew), by a move no user path makes, in the same update as the first dialog's close. Specified: the close
/// leaves focus inside the card's layer, not on the page control the first dialog was opened from, and the frame after
/// it keeps the focus rules; Escape then returns focus to Allow.
#[gpui::test]
fn a_close_under_another_owners_layer_leaves_focus_in_that_layer(cx: &mut TestAppContext) {
    let (cx, scene, card) = card_scene(cx, true);
    let in_card_layer = |cx: &mut VisualTestContext, container: &FocusHandle| {
        cx.update(|window, cx| container.contains_focused(window, cx))
    };

    let (dialog, in_dialog, from_card, container) = dialog_under_card_layer(cx, &scene, &card);
    cx.update(move |window, cx| {
        focus::force_focus(&in_dialog, window, cx);
        assert!(
            in_dialog.is_focused(window),
            "the premise: focus is on the covered dialog's control"
        );
        layers::close(dialog, window, cx);
    });
    settle(cx);
    assert!(
        !is_open(cx, dialog) && is_open(cx, from_card),
        "the premise: the close took the dialog and left the card's layer"
    );
    assert!(
        in_card_layer(cx, &container),
        "focus left in the closed dialog went into the card's layer, not to the page control"
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &card.allow),
        "Escape on the card's layer returned focus to Allow"
    );

    let (dialog, _, from_card, container) = dialog_under_card_layer(cx, &scene, &card);
    cx.update(move |window, cx| {
        let gone = cx.focus_handle();
        focus::force_focus(&gone, window, cx);
        drop(gone);
        assert!(
            window.focused(cx).is_none(),
            "the premise: nothing holds focus"
        );
        layers::close(dialog, window, cx);
    });
    settle(cx);
    assert!(
        !is_open(cx, dialog) && is_open(cx, from_card),
        "the premise: the close took the dialog and left the card's layer"
    );
    assert!(
        in_card_layer(cx, &container),
        "with focus on nothing, the close put it in the card's layer, not on the page control"
    );
    keys(cx, "escape");
    assert!(
        focused(cx, &card.allow),
        "Escape on the card's layer returned focus to Allow"
    );
}

/// A dialog of the one control `start`, under the selector `name`, as [`open_dialog`] opens one, for a test that opens
/// it inside an update of its own.
fn panel_dialog(name: &'static str, start: &FocusHandle, cx: &mut App) -> Dialog {
    let view = cx.new(|_| Panel {
        controls: vec![(name, start.clone())],
        shown: Rc::new(Cell::new(true)),
    });
    Dialog {
        view: view.into(),
        container: cx.focus_handle(),
        start: start.clone(),
        subject: None,
        main_action: None,
        keeps_focus_on_empty_click: true,
        returns_to: focus::ReturnTo::Opener,
        on_dismiss: None,
        placement: layers::DialogPlacement::Centered,
        dismiss_on_outside_press: false,
    }
}

/// Why this matters: a layer may open in the same update as the layer it is opened from (a dialog that asks something
/// as it opens), before any frame draws the first one. Focus is then on a control no frame has drawn, inside no drawn
/// layer, and the parent rule falls back to the topmost layer that holds focus, the one the user is in. Were the second
/// layer to belong to none, closing the first would leave it over the page.
///
/// Premises: focus is on the page control and no layer is open; a dialog and a question are opened in one update, each
/// taking focus on its start, and focus is on the question's control once a frame draws them. Specified: closing the
/// dialog closes the question too, and focus returns to the page control the dialog was opened from.
#[gpui::test]
fn a_layer_opened_before_the_one_under_it_is_drawn_belongs_to_it(cx: &mut TestAppContext) {
    let (cx, scene) = CloseScene::open(cx);
    let (in_dialog, in_question) = (handle(cx), handle(cx));
    let (dialog, question) = cx.update(|window, cx| {
        let mark = Mark::take(cx);
        let dialog = layers::open_dialog(panel_dialog("under", &in_dialog, cx), &mark, window, cx);
        let question = layers::open_dialog(
            panel_dialog("question", &in_question, cx),
            &mark,
            window,
            cx,
        );
        (dialog, question)
    });
    settle(cx);
    let (Some(dialog), Some(question)) = (dialog, question) else {
        panic!("the premise: both layers opened")
    };
    assert!(
        focused(cx, &in_question),
        "the premise: the question took focus"
    );

    cx.update(|window, cx| layers::close(dialog, window, cx));
    settle(cx);
    assert!(
        !is_open(cx, dialog) && !is_open(cx, question),
        "closing the dialog closed the question opened with it"
    );
    assert!(
        focused(cx, &scene.page),
        "and focus returned to the page control the dialog was opened from"
    );
}

// ---- The approval region: whether a raised layer is open ------------------------------------------------------------

/// Whether any layer raised above the approval region is open, for an approval card's Tunnel and open, which asks it so
/// that it never stacks a second tunnel warning (today the one raised layer) over one already up from any opener.
fn raised_open(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| layers::above_approval_region_open(window, cx))
}

/// Why this matters: a card's Tunnel and open asks the tunnel warning only while no raised layer is open, so the query
/// must see a raised layer while it is open, not mistake an ordinary dialog for one, and forget it once it closes, or
/// the card would stack warnings or refuse every later press.
///
/// The query is about the raised layer itself, wherever it sits, not about which layer is on top.
///
/// Specified: with nothing open the query is false; an ordinary dialog leaves it false; a second dialog raised above
/// the approval region makes it true; a menu opened from the raised dialog's control, which is not raised and now sits
/// on top, leaves it true; closing the raised dialog, which takes its menu, makes it false again, with the ordinary
/// dialog still open.
#[gpui::test]
fn whether_a_layer_raised_above_the_approval_region_is_open(cx: &mut TestAppContext) {
    let (cx, scene) = CloseScene::open(cx);
    assert!(!raised_open(cx), "nothing open");
    let in_dialog = handle(cx);
    let (dialog, _, _) = open_dialog(cx, vec![("ordinary", in_dialog.clone())], &in_dialog);
    assert!(!raised_open(cx), "an ordinary dialog is not raised");
    let in_raised = handle(cx);
    let (raised, _, _) = open_dialog(cx, vec![("raised", in_raised.clone())], &in_raised);
    cx.update(|window, cx| layers::above_approval_region(raised, window, cx));
    settle(cx);
    assert!(raised_open(cx), "a raised dialog is open");
    let item = handle(cx);
    open_menu(cx, scene.anchor(), vec![("item", item.clone())]);
    let top_raised = cx.update(|window, cx| layers::top_is_above_approval_region(window, cx));
    assert!(
        focused(cx, &item) && !top_raised,
        "premise: the unraised menu opened on top"
    );
    assert!(
        raised_open(cx),
        "the raised dialog under the menu still counts"
    );
    cx.update(|window, cx| layers::close(raised, window, cx));
    settle(cx);
    assert!(
        !is_open(cx, raised) && is_open(cx, dialog),
        "premise: the raised dialog closed, and only it"
    );
    assert!(!raised_open(cx), "no raised layer is left open");
}

/// Why: an owner capping a popover placed above its anchor to the room there (the direct agent's slash-command menu over
/// a waiting request) relies on that room being exactly what keeps the popover above the anchor and inside the
/// content area; one pixel more and the flip or the area's clamp would move it down over the anchor.
///
/// Spec: an anchor whose top is 300 px below the content area's top leaves 296 px (the 4 px gap taken off), and a popover
/// that tall placed above it starts at the area's top; an anchor above the area's top leaves none.
#[test]
fn the_room_above_an_anchor_is_what_keeps_a_popover_above_it() {
    let area = linux_content_area();
    let anchor = rect(200., f32::from(area.top()) + 300., 400., 60.);
    let room = layers::room_above_in(anchor, area);
    assert_eq!(room, px(296.));
    let origin = layers::popover_origin(
        Some(anchor),
        &layers::Placement::Above,
        gpui::size(px(300.), room),
        area,
    );
    assert_eq!(
        origin.y,
        area.top(),
        "a popover as tall as the room starts at the area's top"
    );
    let high = rect(200., f32::from(area.top()) - 10., 400., 60.);
    assert_eq!(layers::room_above_in(high, area), px(0.));
}
