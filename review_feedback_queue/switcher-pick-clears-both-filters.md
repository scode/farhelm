# Opening a session hidden by one filter from the quick switcher clears both filters

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user working on one machine has chosen it on the host rail, and Idle beside it. In the quick switcher they open a
running session on the same machine. Only the status filter hid it, but the sidebar goes back to every session on every
machine. No message says so, and nothing restores the choice, so both filters have to be set again.

## Details

`picked_from_switcher` (`crates/gui/farhelm-gui/src/session_list/filters.rs:377-390`) sends the empty query whenever
`pick_hidden` says that the session is hidden. `pick_hidden` (504-531) answers yes or no and does not say which filter
hides it, although the row's host and status are at hand. The test
`a_pick_the_filters_hide_resets_both_and_a_shown_pick_keeps_them` (`quick_switcher/tests.rs:1209`) pins this, including
a session on the chosen host that only its status hides.

Verify with that test's second case.

A fix clears only the filter that hides the session.

Confidence: confirmed from source, not run. Suggested bucket: `other`; two clicks restore the choice, but it comes back
for anyone who works with a host filter.

Possible cover: R-N0X7F (`CONTRACT/desktop-chrome-and-ui.md`) says that opening a session hidden by the host choice or
status filter "resets both to All". It specifies this without a reason, so a fix changes the rule.

This comes from the whole-product user-experience review.
