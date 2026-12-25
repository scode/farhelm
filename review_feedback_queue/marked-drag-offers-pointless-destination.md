# Dragging several marked sessions highlights places where the drop changes nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user marks two pinned sessions of a group, or still has them marked from an earlier drag, and drags one by the handle
whose help says "Drag to reorder pinned sessions". Instead of the usual line between rows, the whole group is outlined
as a destination. They let go and the order is unchanged, with no message. With marked sessions that are in no group and
no other ungrouped session in the list, a strip even appears that says "Drop here to remove from group", and dropping
there does nothing either.

## Details

`PinDrag::target` (`crates/gui/farhelm-gui/src/session_list/pin_drag.rs`, about 403-450) looks for a position between
rows only when nothing accompanies the dragged row, and it excludes the row's own area only then too. So with several
marked rows the area they are already in counts as a destination and is highlighted. The same happens to several marked
ungrouped rows: the ungrouped part of the list lights up. `wants_ungroup_strip` (391-402) is true for any lifted drag of
several sessions, without asking whether one of them has a group.

On release `drop_marked` (about 1318) hands the rows to `groups::move_marked`, where `eligible_member`
(`crates/gui/farhelm-gui/src/session_list/groups.rs`, about 627) skips every row that is already there. Nothing is sent
and nothing is reported. The handle's help depends only on the area (`grip`), so it keeps promising a reorder.

Verify by marking two pins of one group and dragging one over the other.

A fix does not highlight an area, or draw the strip, when every carried session is already there, and says in the help
that marked sessions move between groups only. Moving the marked pins as a block would be the fuller answer.

Confidence: confirmed from source, not run. Suggested bucket: `other`; clearing the marks brings reordering back and
nothing is lost.

Possible cover: R-135W9 (`CONTRACT/session-list.md`) limits a drag of several sessions to a group or the ungrouped part,
and R-TFVJE says that it skips sessions already there. Neither gives a reason or accepts a highlighted destination that
does nothing.

This comes from the whole-product user-experience review.
