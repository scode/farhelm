# The Replace cleanup test can pass with another session busy instead of the replacement

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test could miss a regression that hides the cleanup notice while the replacement itself is stopping.

## Details

Review report trash-2/f1 on 55aedd66c9d16792f35e9ea776e30bb1766c2032 extends this test to cover the source label and
Copy path. The weak request check predates it.

CONTRACT/sessions-delete.md:184–198 (R-74JV4) requires the notice to remain visible. In
crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs:2218–2237 the stated boundary is a Stop pending on n, with b
also listed. The helper at :64–83 collects any Stop or Replace. The test discards its path and keeps only its ID. Trace
a Stop routed to b instead. The Replace reply can still select n and show a's label and path, and after the unrelated
command gets a success, n can still have no outcome line (:2238–2266). No assertion establishes work on n before
measuring the band. Assert the exact n Stop route before replying to a's Replace, and preferably check n's pending
operation in the GUI. This is a fixture-premise gap under the supplied test checklist, not evidence of actual
misrouting.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source inspection of the accepted request set and assertions. No execution.

Possible cover: none

Proposed drop: none
