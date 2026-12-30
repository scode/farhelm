//! Keys that open a menu. Once it opens, [`crate::layers::panel`] handles navigation (R-D7J94).
//!
//! [`toggle_arrow_keys`] goes on the closed toggle's `on_key_down`. It ignores repeats so a key still held
//! when the menu closes doesn't open it again.
//!
//! [`is_context_menu_key`] is the keyboard's way to a context menu, Shift+F10, for the controls that open one without
//! being its toggle: a host rail avatar, and a session row or group header.

use gpui::{App, KeyDownEvent, Window};

/// Which item a menu opened from its toggle starts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuStart {
    /// The first item: a click, Enter, Space, or Down on the closed toggle.
    First,
    /// The last item: Up on the closed toggle.
    Last,
}

/// A key handler for a closed menu's toggle: Down calls `open` with [`MenuStart::First`] and Up with
/// [`MenuStart::Last`], and both stop there; any other key, or one with a modifier, goes on. An open menu holds focus,
/// so these never reach the toggle while it is open.
pub fn toggle_arrow_keys(
    open: impl Fn(MenuStart, &mut Window, &mut App) + 'static,
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        let start = match event.keystroke.key.as_str() {
            "down" => MenuStart::First,
            "up" => MenuStart::Last,
            _ => return,
        };
        if event.keystroke.modifiers.modified() {
            return;
        }
        cx.stop_propagation();
        if event.is_held {
            return;
        }
        open(start, window, cx);
    }
}

/// Whether `event` is Shift+F10, the keyboard's way to open a context menu, as the old app's avatars and the
/// platforms' own lists take it. Any other modifier held with it makes it some other chord's, and a held key does not
/// count, so a key still held after the menu closed does not open it again. The caller stops the event's propagation
/// when it opens a menu for it.
pub fn is_context_menu_key(event: &KeyDownEvent) -> bool {
    let keystroke = &event.keystroke;
    let modifiers = &keystroke.modifiers;
    keystroke.key == "f10"
        && modifiers.shift
        && !(modifiers.control || modifiers.alt || modifiers.platform || modifiers.function)
        && !event.is_held
}
