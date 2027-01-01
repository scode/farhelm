# Settings search omits the new Hosts panel directions

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Searching for “navigation rail” or “take over” does not find the new directions on the Hosts settings page.

## Details

Review report settings-1/l7 on c0fd483a9cecc470e4f15484109959e185e9382e

crates/gui/farhelm-gui/src/settings.rs:2070-2075 renders static help. In
crates/gui/farhelm-gui/src/settings/search.rs:137-150 matching requires all words in one indexed entry. Lines 200-205
and 287-317 supply only switch and idle-timeout entries for Hosts. Compare those fields against “navigation rail”. Share
the help string and add a top-of-page help result ahead of the switches, covered by a search assertion.

Suggested bucket: other, discoverability only. Confidence: confirmed by source.

Possible cover: R-JTDBW and R-2KR14 require help search and a top target.

Proposed drop: none
