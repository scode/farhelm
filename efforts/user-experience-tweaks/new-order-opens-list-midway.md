# Choosing another order or filter leaves the list scrolled to the same row number

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with forty sessions has scrolled to about the twentieth. They choose Recently active to see what is going on now.
The list is sorted again, but the view still starts at row twenty, so the active sessions they asked for are above the
top edge. Nothing on screen says so, because the list draws no scrollbar. They can take the first visible row for the
most recent one, or think that a running session is missing. The same happens when they choose another host with a long
list.

## Details

`sync_rows` (`crates/gui/farhelm-gui/src/session_list.rs:685-712`) runs whenever the rows or their order change. It
reads the scroll position, replaces all rows and scrolls back to the same row number and offset. No other code scrolls
when a filter or the order changes. Keeping the position is right when the helm pushes a change to the same list, and
`a_change_to_the_listing_keeps_the_scroll_position` pins that.

Verify by scrolling a long list and choosing another order.

A fix scrolls to the top when the list on screen answers another filter or order. The order hold already compares
exactly this (`ListId` in `crates/gui/farhelm-gui/src/session_list/hold.rs`).

Confidence: confirmed from source, not run. Suggested bucket: `other`; it needs a list longer than the window that was
scrolled.

Possible cover: none found. R-3E27M (`CONTRACT/session-list.md`) says that changing the host, filter or order is "asking
for a different list", which argues for starting at its top.

This comes from the whole-product user-experience review.
