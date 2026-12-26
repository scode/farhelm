# Opening a session from the quick switcher or by launching it does not scroll the list to its row

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has more sessions than fit in the sidebar and has scrolled down. They pick a session near the top in the quick
switcher, or start a new one. It opens in the main area, but the list stays where it was and shows an unrelated stretch
of rows, none of them highlighted. To see where the open session sits, or to reach its row's menu, they have to look for
it.

## Details

`select` (`crates/gui/farhelm-gui/src/session_list/selection.rs:444-449`) only sets and remembers the selection.
`picked_from_switcher` (`crates/gui/farhelm-gui/src/session_list/filters.rs:377-390`) leaves the Hosts panel and clears
a filter that hides the session, so it takes care that the row is listed, but does not bring it into view. The list
scrolls to a row only for keyboard focus, for a row's menu (`reveal_row`, called from
`crates/gui/farhelm-gui/src/session_list/menu.rs:476`) and for a question drawn in the row
(`crates/gui/farhelm-gui/src/session_list.rs:745-840`).

Verify with a list longer than the window: scroll to the end and pick the first session in the quick switcher.

A fix scrolls the selected row into view once when the selection changes other than by a click on a row, after the
listing that contains it has arrived, unless the pointer is holding the list still. For a folded group it reveals the
heading.

Confidence: confirmed from source, not run. Suggested bucket: `other`; a convenience that matters with many sessions.

Possible cover: R-7XZJY (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`) says that long lists do their own scrolling to
a focused row. It is about focus and does not accept an open session that is out of view.

This comes from the whole-product user-experience review. The finding that a filter hides a newly launched session is
recorded separately, and clearing the filter alone would not bring a distant row into view.
