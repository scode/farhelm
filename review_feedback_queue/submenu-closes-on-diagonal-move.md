# Moving diagonally towards a submenu's lower entries closes the submenu

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens a session's menu and rests on "Move to group", and the list of groups opens beside it. They aim for the
fourth group and move right and down in one motion. On the way the pointer passes over the item below "Move to group",
and the list of groups vanishes. If that item has a submenu of its own, that one opens instead. The user has to go back,
move sideways first and only then down. The same happens with Mute's durations and in the menu for several marked
sessions.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

Every menu item calls `prepare_menu_hover` when the pointer moves over it. When the item belongs to the parent of the
open submenu and is not the one that opened it, the function closes the submenu at once
(`crates/gui/farhelm-gui/src/layers.rs:1313-1336`). There is no delay and no allowance for a pointer that is heading
towards the open submenu. The affected menus are built in `crates/gui/farhelm-gui/src/session_list/menu.rs` (Mute),
`crates/gui/farhelm-gui/src/session_list/groups.rs` (Move to group) and
`crates/gui/farhelm-gui/src/session_list/marking.rs`. Desktop menus commonly keep a submenu open while the pointer moves
towards it.

To verify, open Move to group with several groups in a running app and move the pointer diagonally to the last one.

Fix: keep the submenu open while the pointer is moving inside the triangle between the trigger and the submenu's near
edge, or wait about a quarter of a second before another item takes over.

Confidence: confirmed from source that crossing another item closes the submenu. How often it happens depends on the
path the pointer takes, which was not measured.

Suggested bucket: `other`. It is an annoyance with an easy second attempt. `high` can be argued if these menus are used
often, as with many groups.

Possible cover: R-ZGVYP says that moving the pointer onto another item of the parent menu closes the open submenu, and
R-8Y6EZ specifies that there is no delay. Neither mentions or accepts the diagonal case. A fix changes both rules.
