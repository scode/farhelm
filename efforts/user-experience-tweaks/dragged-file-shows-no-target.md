# Dragging a file over Farhelm does not show where it will land, and a missed drop is ignored

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user drags a screenshot from the file manager toward a session. The terminal looks the same whether or not the file
is over it. If they let go over the session's row in the sidebar, which is a natural target when another session is
open, or over the tab strip, nothing happens: no upload and no message. They cannot tell whether they missed or whether
dropping files is broken.

## Details

Files are accepted by the terminal pane (`crates/gui/farhelm-gui/src/terminal/attached.rs:2632`), its veil (`:2666`),
the reconnect card (`crates/gui/farhelm-gui/src/terminal/chrome.rs:282`) and the chat surface
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:10141`). Nothing in the crate uses `drag_over` or `can_drop`, so
nothing changes during a drag. The module docs of `crates/gui/farhelm-gui/src/terminal/attachments.rs` say that a file
dropped anywhere else in the window opens nothing.

Fix: outline the pane and say "Drop to attach" while a file is over it. A drop on a session's row could open that
session and attach there, or say where to drop. To verify, read the four handlers and search for drag styling.

Confidence: confirmed from source that the app draws nothing; the pointer that the operating system shows was not
checked. Suggested bucket: `other`, since the user can drop again.

Possible cover: none found. R-EDBS2 (`CONTRACT/attachments.md`) says that an attachment must never disappear silently,
which a missed drop arguably breaks.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
