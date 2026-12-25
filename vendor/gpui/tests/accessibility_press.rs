// Modified for Farhelm: changed or added by the patch layers in vendor/patches/gpui/ (vendor/README.md, "GPUI").
//! What a screen reader's press reaches. GPUI turns the request into a mouse press at the middle of the control, so
//! without a check it would press whatever is drawn there.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role,
    StatefulInteractiveElement as _, Styled as _, TestAppContext, Window, div, px,
};

/// What is drawn over, or around, the button `Under`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Over {
    Nothing,
    /// A surface that takes every mouse event, as a dialog's does.
    Blocking,
    /// A surface that lets only scrolling through.
    ScrollThrough,
    /// A surface with no say about the mouse, such as a decoration.
    PassThrough,
    /// A list too short for the button, whose middle is therefore below the visible part, where another button is, as a
    /// dialog's answers are below its scrolling text.
    ScrolledAway,
}

/// A button `Under` with an ordinary child over its middle, and what [`Over`] says. A covering surface is itself a
/// button, `Cover`, so that a press that lands on it instead is seen.
struct Scene {
    over: Over,
    pressed: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for Scene {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let button = |name: &'static str| {
            let pressed = self.pressed.clone();
            div()
                .id(name)
                .role(Role::Button)
                .aria_label(name)
                .on_click(move |_, _, _| pressed.borrow_mut().push(name))
        };
        let under = button("Under")
            .flex_none()
            .w(px(100.))
            .h(px(40.))
            .child(div().size_full().child("Words"));
        let cover = button("Cover").absolute().inset_0();
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("list")
                    .flex()
                    .flex_col()
                    .w(px(200.))
                    .h(px(60.))
                    .overflow_y_scroll()
                    .children(
                        (self.over == Over::ScrolledAway)
                            .then(|| div().flex_none().h(px(200.)).w_full()),
                    )
                    .child(under),
            )
            .children(match self.over {
                Over::Nothing => None,
                Over::ScrolledAway => Some(cover.top(px(60.)).into_any_element()),
                Over::Blocking => Some(cover.occlude().into_any_element()),
                Over::ScrollThrough => Some(cover.block_mouse_except_scroll().into_any_element()),
                Over::PassThrough => Some(div().absolute().inset_0().into_any_element()),
            })
    }
}

/// Why this matters: a screen reader lists every control in the tree, also those behind a dialog and those scrolled out
/// of view, and its press on one of them used to press what was drawn at that spot, which can be the dialog's Delete.
///
/// Specified: a press asked of a button clicks it when nothing covers it, though an ordinary child is drawn over its
/// middle, and when what covers it lets the mouse through. Behind a surface that takes every mouse event, behind one
/// that lets only scrolling through, and scrolled out of its list, the press clicks neither the button nor what is on
/// top. A press asked of the covering surface itself clicks that.
#[gpui::test]
fn a_screen_readers_press_reaches_only_the_control_it_was_asked_of(cx: &mut TestAppContext) {
    let pressed = Rc::new(RefCell::new(Vec::new()));
    let (view, cx) = cx.add_window_view(|_, _| Scene {
        over: Over::Nothing,
        pressed: pressed.clone(),
    });
    cx.simulate_accessibility_activation();
    for (over, expected) in [
        (Over::Nothing, vec!["Under"]),
        (Over::PassThrough, vec!["Under"]),
        (Over::Blocking, vec![]),
        (Over::ScrollThrough, vec![]),
        (Over::ScrolledAway, vec![]),
    ] {
        view.update(cx, |scene, cx| {
            scene.over = over;
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_accessibility_press("Under");
        assert_eq!(pressed.take(), expected, "{over:?}");
        if matches!(
            over,
            Over::Blocking | Over::ScrollThrough | Over::ScrolledAway
        ) {
            cx.simulate_accessibility_press("Cover");
            assert_eq!(
                pressed.take(),
                ["Cover"],
                "premise: {over:?} takes a press of its own"
            );
        }
    }
}
