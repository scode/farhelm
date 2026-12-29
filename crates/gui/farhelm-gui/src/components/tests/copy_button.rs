//! Copy writes once and confirms in place, even when the same button later copies different text.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AppContext as _, Context, HeadlessAppContext, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div, px, size,
};
use gpui_component::Root;

use super::{painted_under, role_and_name};
use crate::components::{COPIED, HoverHelp, clipboard_writes, copy_button, copy_button_then};
use crate::test_support::{advance, click, frame, keys, open, redraw};
use crate::{assets, bootstrap, root, test_support};

/// Check both channels. An approval card gives its Copy button a longer accessible name that would
/// otherwise mask the visible confirmation for screen readers.
fn shows(cx: &mut VisualTestContext, text: &str, name: &str) {
    assert_eq!(painted_under(&frame(cx), "copy").0, [text]);
    assert_eq!(role_and_name(cx, "copy").1.as_deref(), Some(name));
}

/// A second click needs its own full 1.5 seconds. The first deadline must leave both the visible
/// confirmation and the accessible name alone, and expiry must restore the caller's longer name.
#[gpui::test]
fn each_click_confirms_for_a_full_second_and_a_half(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        copy_button("copy", "Copy", HoverHelp::tooltip("Copy the ID"), "id")
            .accessible_name("Copy from session ID")
            .into_any_element()
    });
    shows(cx, "Copy", "Copy from session ID");
    click(cx, "copy");
    shows(cx, COPIED, COPIED);
    advance(cx, Duration::from_secs(1));
    shows(cx, COPIED, COPIED);
    click(cx, "copy");
    advance(cx, Duration::from_millis(1499));
    shows(cx, COPIED, COPIED);
    advance(cx, Duration::from_millis(1));
    shows(cx, "Copy", "Copy from session ID");
}

/// A host retry can replace a connection error under the same id. The replacement must say Copy
/// immediately, and the next click must copy and confirm that error.
#[gpui::test]
fn a_new_value_under_the_same_id_is_not_confirmed(cx: &mut TestAppContext) {
    let error = Rc::new(Cell::new("first"));
    let current = error.clone();
    let cx = open(cx, move |_, _| {
        copy_button(
            "copy",
            "Copy",
            HoverHelp::tooltip("Copy error"),
            current.get(),
        )
        .into_any_element()
    });
    click(cx, "copy");
    shows(cx, COPIED, COPIED);
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("first")
    );
    error.set("second");
    redraw(cx);
    shows(cx, "Copy", "Copy");
    click(cx, "copy");
    shows(cx, COPIED, COPIED);
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("second")
    );
}

/// A button whose owner draws a confirmation line must keep its own label. Otherwise a single click
/// gives two confirmations in Settings and the session bell.
#[gpui::test]
fn a_button_with_its_own_confirmation_line_keeps_its_label(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        copy_button_then(
            "copy",
            "Copy",
            HoverHelp::tooltip("Copy text"),
            "text",
            |_| {},
        )
        .into_any_element()
    });
    let before = cx.update(|_, cx| clipboard_writes(cx));
    click(cx, "copy");
    assert_eq!(cx.update(|_, cx| clipboard_writes(cx)), before + 1);
    shows(cx, "Copy", "Copy");
}

/// A row in the real text system, where "✓ Copied" and "Copy plan" have different glyph advances.
/// Leave room for every button so flex shrinking cannot hide a sizing error.
struct CopyRow(root::Attachment);

impl Render for CopyRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = |id, label| copy_button(id, label, HoverHelp::tooltip("Copy text"), "text");
        root::wrap(
            div()
                .flex()
                .items_start()
                .child(button("short", "Copy"))
                .child(button("long", "Copy draft"))
                .child(button("compact", "Copy plan").compact())
                .child(button("compact-short", "Copy").compact()),
            &self.0,
            window,
            cx,
        )
    }
}

/// No click can change a button's box or move the next button, especially on an approval card where
/// a layout shift would disarm the answers. Exercise both directions of the width change (R-5AS7H).
#[test]
fn copy_confirmation_keeps_each_button_in_place() {
    let fonts = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
        assets::UI_FONT,
    ));
    let mut cx = HeadlessAppContext::with_platform(fonts, Arc::new(assets::Assets), || Ok(None));
    cx.update(bootstrap::install).unwrap();
    let handle = cx
        .open_window(size(px(800.), px(120.)), |window, cx| {
            let row = cx.new(|cx| CopyRow(root::attach(window, cx)));
            cx.new(|cx| Root::new(row, window, cx))
        })
        .unwrap();
    let draw = |cx: &mut HeadlessAppContext| {
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            window.set_driver_enabled(true);
            window.draw(cx).clear(cx);
            window.driver_nodes().to_vec()
        })
        .unwrap()
    };
    let ids = ["short", "long", "compact", "compact-short"];
    let boxes = |nodes: &[gpui::DriverNode]| {
        ids.map(|id| {
            nodes
                .iter()
                .find(|node| node.element_id.as_deref() == Some(id))
                .unwrap()
                .bounds
        })
    };
    let before = draw(&mut cx);
    let places = boxes(&before);
    for (id, place) in ids.into_iter().zip(places) {
        assert_ne!(painted_under(&before, id).0, [COPIED]);
        cx.update_window(handle.into(), |_, window, cx| {
            window.simulate_next_frame(cx);
            test_support::click_before_redraw(place.center(), window, cx);
        })
        .unwrap();
        let after = draw(&mut cx);
        assert_eq!(painted_under(&after, id).0, [COPIED]);
        assert_eq!(boxes(&after), places, "after clicking {id}");
    }
}

/// Copy leaves focus on the button so the keyboard user can continue from it. With the button focused by Tab,
/// clicking copies the supplied text exactly, including line breaks, and leaves the button focused.
#[gpui::test]
fn a_copy_button_copies_its_text_and_keeps_focus(cx: &mut TestAppContext) {
    let focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let handle = focus.clone();
    let cx = open(cx, move |_, _| {
        div()
            .child(
                copy_button(
                    "copy",
                    "Copy plan",
                    HoverHelp::tooltip("Copy the complete host plan"),
                    "first line\nsecond line\n",
                )
                .focus(&handle),
            )
            .into_any_element()
    });
    keys(cx, "tab");
    assert!(
        cx.update(|window, _| focus.is_focused(window)),
        "the premise: the button has focus"
    );
    assert_eq!(
        cx.read_from_clipboard(),
        None,
        "the premise: nothing copied yet"
    );
    click(cx, "copy");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("first line\nsecond line\n")
    );
    assert!(
        cx.update(|window, _| focus.is_focused(window)),
        "focus stayed on the button"
    );
}

/// A file contents copy still reading stands down for any later clipboard write in the app (R-1JGRX), and it learns of
/// one only from the app's write count. Every copy control writes through the copy button's one write point, so if that
/// stopped counting, a slow contents copy would land over a command the user had just copied with a button. Specified:
/// each click on a copy button moves the count by exactly one.
#[gpui::test]
fn a_copy_button_click_counts_as_a_clipboard_write(cx: &mut TestAppContext) {
    let cx = open(cx, move |_, _| {
        div()
            .child(copy_button(
                "copy",
                "Copy plan",
                HoverHelp::tooltip("Copy the complete host plan"),
                "the plan",
            ))
            .into_any_element()
    });
    let before = cx.update(|_, cx| clipboard_writes(cx));
    click(cx, "copy");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("the plan"),
        "the premise: the click copied"
    );
    assert_eq!(cx.update(|_, cx| clipboard_writes(cx)), before + 1);
    click(cx, "copy");
    assert_eq!(cx.update(|_, cx| clipboard_writes(cx)), before + 2);
}
