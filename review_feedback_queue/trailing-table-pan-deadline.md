# At exactly the pan timeout, columns are released while the next swipe still belongs to the old table

Reviewed commit: e53c5b11c08aff30e3e0a36b32a9efc28c56871c

## TLDR

Columns can move at the precise instant a continued gesture is still routed to the previous table.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/f5` at `crates/gui/farhelm-gui/src/direct_agent/pan.rs:118`.

crates/gui/farhelm-gui/src/direct_agent/pan.rs:110-119 filters out zero remaining duration, but wheel at lines 148-153
accepts elapsed <= PAUSE. The new a_pan_lasts_until_a_pause at 240-263 claims identical lifetimes yet only queries
panning at the boundary. Use one exclusive timeout for both and check routing at equality as well.

Suggested bucket: other, exact boundary only.

Confidence: confirmed source discrepancy, no observed timing effect.

Possible cover: R-PW8TS

Proposed drop: none
