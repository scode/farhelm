//! The copy control: a button that puts a fixed text on the clipboard.
//!
//! Copy plan, the Tensorlake key command and the uninstall notice copy text frozen when the button was drawn, so
//! the clipboard gets what the user was shown. The Tensorlake key command draws it through [`super::CommandWell`].
//!
//! Copy plan leaves its label unchanged. The Tensorlake key command draws "Command copied" under the command when
//! [`copy_button_then`] tells the settings section the clipboard was written. The details bar's
//! directory and command line confirm too, but they are a different control: a value drawn as itself rather than a
//! labelled button, which says "✓ Copied" for a moment after each click ([`super::CopyField`]). All of them write the
//! clipboard through [`write`], so they cannot drift apart on how.
//!
//! ## Counting Farhelm's clipboard writes
//!
//! This module also keeps the app's count of its own clipboard writes ([`clipboard_writes`]), for one reader: a file
//! contents copy, which reads for up to several seconds before it writes, and must not then replace whatever the user
//! copied meanwhile (R-1JGRX, "The newer copy wins"). The copy notes the count when it starts and writes only if the
//! count has not moved by the time its bytes arrive. So every place Farhelm writes the clipboard (R-KB6F9) either
//! writes through [`write_clipboard`], which counts, or calls [`note_clipboard_write`] beside a write it cannot route:
//! the copy controls here, the terminal's selection copy, Cmd+C and a program's OSC 52 write, the file contents copy
//! itself, and a text field's Copy and Cut, which GPUI Kit performs inside the field (`text_input.rs` notes those). A
//! write that bypasses both would let a slow contents copy land over it again. Copies made in other apps are not
//! counted: Farhelm cannot see them, and R-1JGRX leaves them out.

use gpui::{App, ClipboardItem, Global, SharedString};

use super::{Button, HoverHelp, Role, Tier};

/// A button labelled `label` with hover help `help` that copies `text` to the clipboard when activated, in the neutral
/// tier the old copy buttons used. It is an ordinary [`Button`], so the caller may restyle it (Copy plan is compact).
/// Its role is always [`Role::Button`], so the constructor does not take one: a copy control is a push button wherever
/// it sits, and none of the old ones was a menu item or a toggle.
pub fn copy_button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    help: HoverHelp,
    text: impl Into<SharedString>,
) -> Button {
    copy_button_then(id, label, help, text, |_| {})
}

/// [`copy_button`], also running `copied` after each copy, for the one old copy button that confirmed a click with a
/// line of its own (Settings → Tensorlake's "Command copied"); the owner draws and times the line. The text is written
/// first, so `copied` follows a copy the user can already paste.
pub fn copy_button_then(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    help: HoverHelp,
    text: impl Into<SharedString>,
    copied: impl Fn(&mut App) + 'static,
) -> Button {
    let text = text.into();
    Button::new(id, label, help, Role::Button)
        .tier(Tier::Neutral)
        .on_click(move |_, _, cx| {
            write(&text, cx);
            copied(cx);
        })
}

/// Put `text` on the system clipboard, byte for byte. Every copy control writes through here.
///
/// It never fails as far as the caller can tell: GPUI's write returns nothing, and R-0JFPE wants a failed clipboard
/// write to fail silently ("Clipboard writes use the system clipboard and fail silently"). So a control's confirmation
/// says the user clicked, never that the platform took the text, as the old app's `copy_to_clipboard` documented.
pub(super) fn write(text: &str, cx: &mut App) {
    write_clipboard(ClipboardItem::new_string(text.to_owned()), cx);
}

/// How many times Farhelm has written the system clipboard since the app started (the module docs, "Counting
/// Farhelm's clipboard writes"). Only whether it moved means anything; its value does not.
#[derive(Default)]
struct ClipboardWrites(u64);

impl Global for ClipboardWrites {}

/// The app's clipboard write count now, which a pending contents copy compares with the count it noted at its start.
/// Zero before the first write: the count is optional state, made on the first write rather than by the bootstrap
/// (R-CCZHS).
pub(crate) fn clipboard_writes(cx: &App) -> u64 {
    cx.try_global::<ClipboardWrites>()
        .map_or(0, |writes| writes.0)
}

/// Count a clipboard write Farhelm makes without [`write_clipboard`]: one GPUI Kit makes inside a text field, or the
/// start of a contents copy, which supersedes every copy still pending. Call it only for a write that happens (or for
/// that start): a count for a write that never comes would cancel a pending contents copy for nothing.
pub(crate) fn note_clipboard_write(cx: &mut App) {
    let writes = cx.default_global::<ClipboardWrites>();
    writes.0 = writes.0.wrapping_add(1);
}

/// Put `item` on the system clipboard and count the write. Every clipboard write Farhelm makes itself goes through here,
/// so a slow contents copy started earlier sees it and stands down (R-1JGRX). Best effort, as every clipboard write is
/// (R-3FK26): GPUI reports no failure.
pub(crate) fn write_clipboard(item: ClipboardItem, cx: &mut App) {
    note_clipboard_write(cx);
    cx.write_to_clipboard(item);
}
