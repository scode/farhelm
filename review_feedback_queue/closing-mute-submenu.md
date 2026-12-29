# A closing marked-session menu still accepts a mute duration through its submenu

Reviewed commit: 3f8dbf1e5091653ed38ab4d196f057b8d740fc37

## TLDR

A click while the marked menu is closing can still mute sessions and clear marks.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review pointer/l4 at `crates/gui/farhelm-gui/src/session_list/marking.rs:1728`.

Change 3f8dbf1e5091653ed38ab4d196f057b8d740fc37 (incomplete fix of existing behavior)

Under crates/gui/farhelm-gui/src/, session_list/marking.rs:858-880,1726-33 suppresses only the parent during the
pre-close draw. Consider an already open Mute submenu when Mark unread disappears as in context_menu_tests.rs's Pin
case, leaving both rows eligible for Mute. At marking.rs:1781-96 the duration choices pass a callback to a separate
layer. components/submenu.rs:63-93,135-175 keeps and draws its own items. layers.rs:1262-66 schedules closure on anchor
release and 3621 places the child with retained anchor bounds. Before deferred closure a click at
session_list/mute.rs:94-99 still calls marking.rs:1442-56,1497-1537, which checks individual eligibility but never
menu_closing. This violates CONTRACT/keyboard-focus.md R-2805S. Trace the same pre-defer input interval as
click_while_closing with the submenu open. Guard apply_metadata at entry or suppress child rendering with the parent.
Group destinations share this path. Synthesis strengthens the timing evidence. A press can already be down on the
duration when the list redraws. The child still paints with its listener and ID (components/submenu.rs:135-175,
components/menu_item.rs:440,618-621). layers.rs:1834-1879 spares child presses. Even if the deferred close has run,
layers.rs:1893-1900 removes layers and notifies without redrawing. Before the next draw a native release still hits the
rendered frame (vendor/gpui/src/window.rs:2629-2631,6965-68,7174-7199). div.rs:2711-18 does not clear the down because
the child listener remains. div.rs:3284-3320 invokes it. marking.rs:278-288,332 still admits unmuted rows.
context_menu_tests.rs:339-384 exercises parent items only. R-NX2GG concerns a changed target. Here the mute targets did
not change and R-2805S specifically bars selections during closure.

Reviewer priority — other, narrow timing and reversible metadata changes. Confidence: confirmed from source for the
pre-deferred-close interval used by the patch tests. No runtime observation.

Possible overlap — R-9B0KF covers closing descendants but only once closed.
