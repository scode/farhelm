# A group cannot be dragged below the last group's sessions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with two open groups drags the first one's handle below the last session of the second group, to put it last. No
line appears and letting go does nothing. A line appears only over the lower half of the second group's name, directly
under the name and above its sessions, as if the dragged group would go inside. Dropped there, the group does land last,
below those sessions.

## Details

The band in which a group can be dropped holds only the headings
(`crates/gui/farhelm-gui/src/session_list/groups.rs:858-863`), and the recorded bounds are those of the heading strip.
`drop_in_band` (`crates/gui/farhelm-gui/src/session_list/pin_drag.rs`, about 541) accepts the pointer only between the
first heading's top and the last heading's bottom, so everything below the last heading, its sessions included, is
outside. `target` returns nothing else for a group. The line for "after" is drawn at the heading's bottom edge
(`drop_line`).

Between two open groups the same rule names the next heading, which reads correctly. Only the last place is affected,
and only when the last group is open.

Verify by dragging group A of A and B, with B open, over B's last session.

A fix extends the band to the bottom of the last group's last drawn row and draws the line there.

Confidence: confirmed from source. Suggested bucket: `other`; Move down in the group's menu does the same.

Possible cover: R-9F2H5 ("A group header's grip moves the group among groups") and R-58WSP do not describe or accept
this. The test `a_group_drag_names_the_header_neighbor` does not cover an open last group.

This comes from the whole-product user-experience review.
