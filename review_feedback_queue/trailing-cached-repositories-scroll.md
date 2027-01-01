# A late post-clone command read can push Cached repositories back below the fold after search

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

On the first visit, Settings can scroll to Cached repositories and then leave the user looking at the controls above it
when a long saved command loads.

## Details

Review report settings-1/l3 on 3fe3319407c96678b57c187d801050567ab09086

Under crates/gui/farhelm-gui/src, settings.rs:1357-1372 starts independent reads. The command precedes the cache group
at 2158-2165. Lines 1558-1561,1592-1596,2553-2574 consume the group reveal once, even before the read answers.
focus.rs:2264-2277 aligns a fitting group near the bottom. settings/checkout_field.rs:57,196,394-408 reloads a growing
field from four up to twelve lines (components/text_input.rs:498,836-843), moving the group down with no second reveal.
The search_reveals_empty_lists test in settings/search/tests.rs starts with Checkouts loaded. Check the same target
across the initial reply with a multiline saved command. Retain the target through initial layout changes while the user
waits, yielding to navigation or manual scrolling.

Suggested bucket: other, lost scroll position. Confidence: likely. Exact clipping depends on body height and how much
the field grows, not measured in this source-only pass.

Possible cover: R-2KR14 calls for revealing the group.

Proposed drop: none
