# The test for record failures in a bulk trash delete gets its report from a test-only helper

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. One safety test for emptying the trash would keep passing if Farhelm stopped telling
the user that a folder's record could not be cleared, because the test's own helper writes that message.

## Details

Bucket: `other`. A test gap; the shipped branches read as correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `checkouts-2/f7`. Source and contract analysis only, unless the text says
otherwise.

bookkeeping_failure_is_reported_without_losing_batch_results (checkout_trash.rs:1969-2001) is the only batch test cited
by R-VE242 (checkouts/trash/CONTRACT.md): 'per-record bookkeeping failures stay in the batch's issues instead of hiding
earlier results'. It calls delete_with, which is #[cfg(test)] (:624-645). In shipped code the batch only moves folders
aside; recursive removal and the record drop happen later in remove_retired, with no batch to report to. The helper runs
that second phase itself, takes the id out of removed and pushes the issue the test counts (:634-643). The matched text
'record could not be dropped' does come from shipped remove_retired_with (:998-1000), but its arrival in the batch does
not. The other issue, for the unknown id, is produced in the first phase before the injected failure, so the test also
does not show that later selections continue after one. The shipped branches the rule describes, a failed
session-reference check (:690-713) and a failed forget_retired (:751-764, :768-786), are reached by no failing case in
this module. The helper's doc comment, 'Keep result bookkeeping on the real delete path while tests inject only the
removal boundary', is no longer true since removal moved to the background.

Verify: read the two phases. Replacing the issue push at :778-783 with nothing leaves this test passing.

Fix: make forget_retired or member_count fail for one selected record in delete_timed, with a good record after it, and
assert both outcomes; test remove_retired's record failure through the remover's failure state.

Confidence: confirmed from source for this module; tests in other modules were not searched exhaustively.

Possible cover: none known.
