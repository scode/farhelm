//! Plain text the user can select and copy: the one place outside the text fields that touches GPUI Kit's text
//! selection (R-SEXFD).
//!
//! The selection belongs to the window, not to the text or to whatever holds focus, so it can outlive a move of focus
//! into a layer above the text. Kit's own `Root` then copies it with a clipboard write nobody counts. The root view
//! ([`crate::root::wrap`]) therefore handles Kit's Copy with [`copy_selected_text`] below every layer, and a surface
//! that also wants the Mac's Edit menu to copy handles that menu's action with it too.

use gpui::{
    App, ClipboardItem, ElementId, IntoElement, RenderOnce, SharedString, Subscription, Window,
};
use gpui_base::{SelectableText, TextSelectionEvent, TextSelectionHandle};

use super::write_clipboard;

/// `text` with a selection of its own, kept under `id` between frames. Selecting it moves no focus.
pub(crate) fn selectable_text(id: impl Into<ElementId>, text: SharedString) -> impl IntoElement {
    Paragraph {
        id: id.into(),
        text,
    }
}

/// Kit can start a drag in the margin and bring it into this paragraph. Observe selection
/// itself so that drag counts and a click that selects nothing leaves the editor alone.
#[derive(IntoElement)]
struct Paragraph {
    id: ElementId,
    text: SharedString,
}

/// The subscription lives exactly as long as the paragraph. Its words can change in place
/// when the helm pushes a new value while the dialog is open.
struct Selection {
    handle: TextSelectionHandle,
    text: SharedString,
    _changes: Subscription,
}

impl RenderOnce for Paragraph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selection = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let handle = TextSelectionHandle::new(self.text.clone(), cx);
            let window = window.window_handle();
            let mut selected = false;
            let changes = handle.subscribe(
                move |event, cx| {
                    if let TextSelectionEvent::SelectionChanged(snapshot) = event {
                        let joined = !selected && snapshot.is_some();
                        selected = snapshot.is_some();
                        let _ = window.update(cx, |_, window, cx| {
                            // Supplying the handle also makes us responsible for Kit's usual redraw.
                            // Only a new selection supersedes a field's. A later Select All in the
                            // field must survive redraws of a still-highlighted paragraph.
                            window.refresh();
                            if joined {
                                window.dispatch_action(
                                    Box::new(crate::actions::UnselectFieldText),
                                    cx,
                                );
                            }
                        });
                    }
                },
                cx,
            );
            Selection {
                handle,
                text: self.text.clone(),
                _changes: changes,
            }
        });
        let handle = selection.update(cx, |selection, cx| {
            if selection.text != self.text {
                selection.text = self.text.clone();
                selection
                    .handle
                    .set_fallback_copy_text(self.text.clone(), cx);
            }
            selection.handle.clone()
        });
        SelectableText::with_handle(self.id, handle, self.text).in_paint_order()
    }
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
