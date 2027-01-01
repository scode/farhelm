# A switcher pick can leave its row clipped when the list changes height in the same frame

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A session near the bottom can stay partly hidden after switching to it if a row above grows just as the switcher closes.

## Details

Review report sessions-1/l5 on 046a95f1f7691d5d6b9c0a2be14875d100ee8eb6

In crates/gui/farhelm-gui/src/session_list.rs:1305-1309,1339 the same keys keep measurements. Lines 821-836 wait for
width changes only, 864-890 spend the reveal before layout. vendor/gpui/src/elements/list.rs:699-724 uses the last
layout and previous measured heights. Consider creation order, no hold, a fully visible target just above the lower edge
and a noncompact row above switching from live to a wrapping failure in the same frame as the pick. The keys stay fixed
and old bounds say no scroll. Reflow then puts the target below the edge. R-F5QE5 calls for full visibility. Judge on
the first layout containing the pick, including height changes, with one deferred pass as on return from Hosts. Verify
via the geometry assertions in list_tests.rs with a same-frame height change.

Synthesis: filters.rs:293-300,329-335 confirms the query naming a different selection without changing filters leaves
listing_view ready. It does not force a fresh layout. list_tests.rs:127-181 exercises a changed filter and :321-340 a
return from Hosts, each with a separate frame, so neither would catch this case.

Suggested bucket: other, rare visual miss. Confidence: likely, assumes the two updates coalesce before layout and the
target fits on its own.

Possible cover: none.

Proposed drop: none
