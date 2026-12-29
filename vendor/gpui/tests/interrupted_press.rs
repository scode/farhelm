// Modified for Farhelm: changed or added by the patch layers in vendor/patches/gpui/ (vendor/README.md, "GPUI").
//! What happens to a mouse press when the control stops taking clicks for a frame.

use std::{cell::Cell, rc::Rc};

use gpui::{
    Context, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, TestAppContext, Window, div, point, px,
};

/// Keep the same element id throughout. Only the click listener gives this button a hitbox,
/// so on the unavailable frame it has no mouse-up handler to cancel a pending press.
struct Scene {
    available: bool,
    clicks: Rc<Cell<usize>>,
}

impl Render for Scene {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut button = div().id("button").w(px(100.)).h(px(40.));
        if self.available {
            let clicks = self.clicks.clone();
            button = button.on_click(move |_, _, _| clicks.set(clicks.get() + 1));
        }
        div().size_full().child(button)
    }
}

/// Both sequences end with a release on an available button. Only the first starts a
/// second press, and that one belongs to the empty space beside the button.
fn interrupt(cx: &mut TestAppContext, release_while_unavailable: bool) {
    let clicks = Rc::new(Cell::new(0));
    let (view, cx) = cx.add_window_view(|_, _| Scene {
        available: true,
        clicks: clicks.clone(),
    });
    cx.update(|window, _| window.set_driver_enabled(true));
    let inside = point(px(50.), px(20.));
    let outside = point(px(150.), px(20.));
    // Check the drawn frame before sending input. Changing the model alone, without a
    // frame showing the button unavailable, is supposed to leave a press intact.
    let draw = |cx: &mut gpui::VisualTestContext, available| {
        view.update(cx, |scene, cx| {
            scene.available = available;
            cx.notify();
        });
        cx.run_until_parked();
        cx.update(|window, _| {
            let button = window
                .driver_nodes()
                .iter()
                .find(|node| node.element_id.as_deref() == Some("button"))
                .expect("the same button stays on screen");
            assert_eq!(button.flags.click, available);
            assert!(button.visible_bounds.contains(&inside));
            assert!(!button.visible_bounds.contains(&outside));
        });
    };

    draw(cx, true);
    cx.simulate_mouse_move(inside, None, Default::default());
    cx.simulate_mouse_down(inside, MouseButton::Left, Default::default());
    draw(cx, false);
    if release_while_unavailable {
        cx.simulate_mouse_up(inside, MouseButton::Left, Default::default());
    }
    draw(cx, true);
    if release_while_unavailable {
        cx.simulate_mouse_move(outside, None, Default::default());
        cx.simulate_mouse_down(outside, MouseButton::Left, Default::default());
        cx.simulate_mouse_move(inside, MouseButton::Left, Default::default());
    }
    cx.simulate_mouse_up(inside, MouseButton::Left, Default::default());
    assert_eq!(clicks.get(), 0);
    cx.simulate_click(inside, Default::default());
    assert_eq!(clicks.get(), 1, "a fresh click must still work");
}

/// A button that missed the release must ignore the end of a different press. Otherwise
/// dragging onto a button after it comes back can fire it.
#[gpui::test]
fn releasing_while_unavailable_cannot_arm_a_later_release(cx: &mut TestAppContext) {
    interrupt(cx, true);
}

/// Clearing the press on mouse-up alone would miss this case. Even if the user holds
/// the button down until the control works again, it takes a fresh click to fire it.
#[gpui::test]
fn a_press_held_through_an_unavailable_frame_ends_there(cx: &mut TestAppContext) {
    interrupt(cx, false);
}
