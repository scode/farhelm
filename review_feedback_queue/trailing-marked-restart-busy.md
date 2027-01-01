# Restart/Replace remains enabled when every marked session is busy deleting

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

On an ended session with Delete pending, Restart/Replace can still appear ready. Pressing it can clear the selection
without starting anything.

## Details

Review report sessions-1/l8 on fcc13f0ae1ae581ccd2d442a62291d2842b9a4eb

In crates/gui/farhelm-gui/src/session_list/bulk.rs:910-929 a resumable ended row qualifies. For a pending ordinary
Delete, 969-974 tests only Restart and Replace, so 1186-1190 enables the control despite no free row. The same busy row
is admitted at 1790 but refused at 1798-1802. Trace an ordinary marked ended session through a pending Delete before its
removal. R-T6SEX says disable when no session is free. Include other known session holds when computing availability,
retaining per-row refusal for mixed batches. This is a remaining gap in the fix, not newly enabled behavior.

Synthesis: separate from sessions-2/l2. Here the first operation can remain pending throughout, on one ordinary session,
and the wrong decision is enabling the control before dispatch. That record concerns preserving a distinct skip
explanation after an earlier environment read settles before redraw. Fixing bulk_environment.rs:397 cannot affect
DrawnStart::unavailable. Treat other non-start session holds refused at bulk.rs:1798 as the same root here, not separate
reports. R-QJK5S describes silent exclusions, distinct from the all-unavailable gate in R-T6SEX.

Additional source evidence: bulk_tests.rs:543-590 establishes that a first marked Delete holds both ended rows,
including the queued one, with unchanged marks. bulk.rs:2082-2106 still accepts a drawn Restart on such a resumable row.
With every hold refused, bulk.rs:1823,1845-1868,2039-2049 immediately finishes the empty batch and prunes its unchanged
marks. The mixed-busy test at bulk_start_tests.rs:1881-1900 has a free row and cannot catch this.

Suggested bucket: other, misleading availability and lost marks. Confidence: confirmed by source.

Possible cover: R-849X5 permits actions on other sessions, R-Q4DVY counts busy refusals as admitted, neither explicitly
authorizes an all-busy control.

Proposed drop: none
