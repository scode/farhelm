//! Plain text the user can select and copy: the one place outside the text fields that touches GPUI Kit's text
//! selection (R-SEXFD).
//!
//! The selection belongs to the window, not to the text or to whatever holds focus, so it can outlive a move of focus
//! into a layer above the text. Kit's own `Root` then copies it with a clipboard write nobody counts. The root view
//! ([`crate::root::wrap`]) therefore handles Kit's Copy with [`copy_selected_text`] below every layer, and a surface
//! that also wants the Mac's Edit menu to copy handles that menu's action with it too.

use gpui::{App, ClipboardItem, ElementId, IntoElement, SharedString, Window};

use super::write_clipboard;

/// `text` with a selection of its own, kept under `id` between frames. Selecting it moves no focus.
pub(crate) fn selectable_text(id: impl Into<ElementId>, text: SharedString) -> impl IntoElement {
    gpui_base::SelectableText::new(id, text).in_paint_order()
}

/// Copy the window's selected text, trimmed, as a counted write, so a slower file copy started earlier can't land over
/// it (R-KB6F9, R-1JGRX). With nothing selected it writes nothing and lets the action go on.
pub(crate) fn copy_selected_text(window: &mut Window, cx: &mut App) {
    let text = gpui_base::TextSelection::selected_text(window, cx);
    let text = text.trim();
    if text.is_empty() {
        cx.propagate();
    } else {
        write_clipboard(ClipboardItem::new_string(text.to_owned()), cx);
    }
}
