# Session rows show a drag handle even when no drag can do anything

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A new user with a few sessions and no groups points at a row, sees a dotted handle and drags it to put the sessions in
the order they like. The row lifts and the pointer becomes a closed hand, but no line or outline appears anywhere, and
letting go changes nothing. The handle's help says "Drag to move this session into or out of a group", yet there are no
groups, and nothing says that Move to group in the row's menu creates one. A single pinned session and a single group
have the same useless handle.

## Details

`Frame::add_rows` (`crates/gui/farhelm-gui/src/session_list/groups.rs:926-931`) makes every unpinned row draggable
without asking whether a destination exists. `PinDrag::target` (`crates/gui/farhelm-gui/src/session_list/pin_drag.rs`,
about 403-450) skips the row's own area for a single drag, and without groups the ungrouped area is the only one, so
there is never a target. A lone pin or group gets a handle on purpose: `ordered_neighbors`
(`crates/gui/farhelm-gui/src/session_list/pins.rs`, about 137) says that "a lone item still has an entry for its grip".
The help texts are fixed (`pin_drag.rs`, `grip`).

Verify with a list that has no groups: drag any unpinned row.

A fix draws a handle only when some drop could change something, or says while the row is lifted that a group is needed
and how to create one.

Confidence: confirmed from source. Suggested bucket: `other`; confusing on a first encounter, and nothing is lost.

Possible cover: R-1VJTC (`CONTRACT/session-list.md`) reveals a handle on "an eligible row" without saying that a row
with no destination is eligible, and R-ZVYM2 says that a row's own group does not accept its drop. Neither accepts a
handle that can do nothing.

This comes from the whole-product user-experience review.
