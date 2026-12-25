# A pinned session cannot be dragged onto a collapsed group or out to the ungrouped sessions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps groups folded. Dragging an ordinary session onto a folded group's name highlights it and moves the session
in. Doing the same with a pinned session shows no highlight, and the drop does nothing. Dragging a pinned session out of
its group onto the loose sessions fails in the same silent way, and the strip that says "Drop here to remove from group"
never appears for it. If a second session is marked and carried along, the same pinned session is accepted in both
places.

## Details

For a single pinned row `PinDrag::target` (`crates/gui/farhelm-gui/src/session_list/pin_drag.rs`, about 425-450) accepts
only the rows listed in `append_pin`. That list is empty for a collapsed group
(`crates/gui/farhelm-gui/src/session_list/groups.rs`, about 830-838) and for the ungrouped rows and the strip (about
866-904). A collapsed group adds no place for a pin either, since its rows are not drawn. With several marked rows the
whole-group test applies, heading included.

The row's menu can do both moves (Move to group, and Global pins). The handle's help says only "Drag to reorder pinned
sessions", so it neither mentions moving between groups nor explains the refusal.

Verify by dragging a pinned and an unpinned session onto the same collapsed group.

A fix lets a single pin land on a collapsed group's name, appended to its pins as the menu does, and accepts the
ungrouped area as "leave the group and stay pinned". Otherwise the drag should say why not.

Confidence: confirmed from source. Suggested bucket: `other`; the menu offers the same moves.

Possible cover: R-RGZZS (`CONTRACT/session-list.md`) limits a single pin to its area, the global pins or an expanded
group's pins, and R-ENPXD adds an expanded group's unpinned rows. They state the limit and give no reason.

This comes from the whole-product user-experience review.
