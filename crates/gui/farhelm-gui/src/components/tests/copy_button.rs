//! Tests of the copy button: it copies the text it was given and keeps focus, and its copy counts as one of the app's
//! clipboard writes.

use gpui::{IntoElement, ParentElement as _, TestAppContext, div};

use crate::components::{HoverHelp, clipboard_writes, copy_button};
use crate::test_support::{click, keys, open};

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
