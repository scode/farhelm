# A group change chosen from a menu can show no result until the pointer leaves the list

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user right-clicks a session near the left end of its row and files it into a group, or right-clicks a group's name and
chooses Ungroup. If the pointer is still over the list when the menu closes, nothing seems to happen. The session stays
in its old place, or the heading and its sessions stay exactly as they were, and no message appears. The change shows
only when the pointer leaves the list or has rested for five seconds, and moving the pointer to look for the session
starts the five seconds again. After Ungroup the leftover heading also stops folding and has no menu, so it looks
broken. Dragging the same session into the same group shows the result at once.

## Details

The list holds its order while the pointer is over it, so that rows do not move on their way to a click
(`crates/gui/farhelm-gui/src/session_list/hold.rs`, module docs). `Hold::crossed` (`hold.rs:200`) moves a held row into
its new area, but only a drag calls it: `send_crossing` in `pin_drag.rs`, and `MarkedMoves::advance` in `groups.rs` only
when `dropped_in` is set. A menu choice goes through `move_member` or `move_marked` with no list to update, and Ungroup
goes through `menu.rs:1326`. `display` (`hold.rs:380`) then keeps drawing the held rows and groups, including a stored
copy of a group the helm has removed.

The leftover heading is drawn with `live` false (`groups.rs`, `Frame::new` and `draw_header`): its toggle is disabled
but keeps the help "Collapse group", it has no menu button, and it takes no right press or Shift+F10.

Reach: this needs the pointer over the list when the menu closes (`after_menus`, `hold.rs:361`). A menu opened from the
three-dot button stands beside the sidebar, so a choice there usually ends the hold at once and the result shows. A
right-click menu opens at the pointer. With the default widths (sidebar 396 pixels, menu 246), an item of the first menu
lies over the list for most right-clicks on a group's name, and the Move to group submenu does so only for a right-click
near the row's left end, or in a widened sidebar. These positions are computed from constants, not observed. A keyboard
user whose pointer rests where the menu was waits the five seconds too.

Verify with a right-click on a group's name, Ungroup, and no pointer movement afterwards.

A fix applies this window's own accepted menu moves and Ungroup to the hold at once, as an accepted drag already is, or
ends the hold when such a request succeeds.

Confidence: confirmed from source for the hold and the dead heading; how often the pointer is over the list is likely,
not observed. Suggested bucket: `other`, because it corrects itself within seconds and the most common route is not
affected.

Possible cover: R-4M6RN (`CONTRACT/session-list.md`) specifies that membership changes other than this window's own drag
wait for the hold, without a reason. R-N3XYY's reason, keeping a row from moving out from under the pointer on its way
to a click, does not cover a change the user just asked for. R-3ZX81 gives drags the immediate result.

This comes from the whole-product user-experience review.
