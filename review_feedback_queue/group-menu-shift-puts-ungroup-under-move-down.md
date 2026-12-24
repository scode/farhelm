# In an open group menu, Ungroup slides into Move down's place and dissolves the group without asking

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user opens a group's menu to move the group down. Just then the group below disappears, for example because an agent
deleted its last session. Move down vanishes and Ungroup takes its exact place. The click, or Enter from a keyboard user
who was on Move down, dissolves the group, and its name, position and membership are gone with no question and no undo.

## Details

Bucket: `highest`. The group's name, position and list of sessions are lost with no question and no undo. The reviewer
suggested other, because a small group is quickly rebuilt and no session is lost. A large group is not rebuilt in a
moment, so it is unclear whether this is user-owned work, and the higher bucket is taken.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-SPMA1 and R-HHT6W say an unavailable Move is hidden, not that it may vanish under the
pointer. R-KR9GC sends focus to the closest remaining control and does not address one that acts without asking.
(CONTRACT/session-list.md R-SPMA1; CONTRACT/session-status-row.md R-HHT6W; CONTRACT/keyboard-focus.md R-KR9GC)

Location: `crates/gui/farhelm-gui/src/session_list/menu.rs:1339`

`group_contents` (`menu.rs:1284-1346`) draws Rename, then `pins::group_move_items`, then Ungroup, with no separators.
`move_items` (`pins.rs:343-380`) omits a direction with no neighbor, reading the list's current neighbors on every draw.
Those neighbors are rebuilt each frame from the groups still in the helm's roster (`groups.rs`, `Frame::new`: only live
headers go into headers, then `ordered_neighbors`), so a removed group stops being a neighbor even while the open menu
holds the display order. Ungroup then moves up by one item, exactly into Move down's place (both have a one-line
description). Ungroup's handler (`menu.rs:1319-1325`) closes the menu and sends DELETE /api/session-groups/{id} at once,
without a shown-frame snapshot. Keyboard: when the focused Move down goes, focus recovery picks the control whose center
is closest to where it was (`focus.rs:1331-1352`, `closest_control`). That is Ungroup, now at the same position. Enter
runs it once a frame with that highlight has been shown (`components/menu_item.rs`, `key_handler` with
`focus::menu_highlight_shown`), so only a press before that frame is refused. A group disappears when its last member
moves out or is deleted (R-C17C9). The sessions and their pins survive (R-MRV4N).

Verify: open the group menu with two groups listed, push a listing whose roster lacks the second group, and compare the
bounds of Move down before with Ungroup after, and the focused control.

Fix: close the menu when its set of items changes, as the marked menu does; or ignore presses for a short settle time
after the items move (the same fix as for the session row menu, where Delete slides into Stop's place); or keep the
vanished item's slot while the menu is open.

Reviewer's suggested bucket: other. The user can rebuild a small group by hand, no session is lost, and the timing is
rare.

Confidence: confirmed from source, not observed in a running app.

Possible cover: R-SPMA1 and R-HHT6W say an unavailable Move is hidden, but not that it may vanish under the pointer.
R-KR9GC sends focus to the closest remaining control, but does not address one that acts without asking.
