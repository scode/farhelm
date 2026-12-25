# Pin to top on a grouped session promises the top of the list but pins only inside the group

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user wants one session always at the top of the sidebar, opens its menu and chooses "Pin to top: keep this session
above unpinned ones". If the session is in a group, it gets a pin mark but stays in that group, under every session of
the groups above it, and it disappears when the group is collapsed. The menu gives no hint that a second step, moving it
out of the group, is needed to get what the item said.

## Details

`pin_label`, `pin_description` and `pin_help` (`crates/gui/farhelm-gui/src/session_list/pins.rs:190-214`) return fixed
text that depends only on whether the session is pinned. The function that builds the menu reads the row's group a few
lines later (`pins.rs:322-324`), so the information is at hand. `Band::served`
(`crates/gui/farhelm-gui/src/session_list/groups.rs`, about line 658) places a pinned group member in its group's area.

Verify by opening the menu of an unpinned session in the second group of a list and comparing the text with where the
row goes.

A fix words the item for a grouped session, for example "Pin in group: keep this session at the top of its group", with
matching text for Unpin if needed.

Confidence: confirmed from source. Suggested bucket: `other`, since only the words mislead and nothing is lost.

Possible cover: R-D1N9C (`CONTRACT/session-list.md`) says that Pin to top appends to the group's pins. It specifies the
placement and says nothing about the misleading text. The user documentation does explain it ("or at the top of its
group").

This comes from the whole-product user-experience review.
