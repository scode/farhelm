# Restart summary omits set-aside history

Reviewed commit: 081adca6cee4c577c7158bba9b04144be1dd42cd

## TLDR

Following the summary could restore only the beginning of a long chat if Restart interrupts a reload.

## Details

Later change names earlier failed attempts' warnings in the summary. R-TK73X still does not tell a summary reader to use
set-aside history instead of the partial replay. See `CONTRACT/sessions-restart.md` (Summary).

### Evidence at the reviewed revision

Later change names earlier failed attempts' warnings in the summary. R-TK73X still does not tell a summary reader to use
set-aside history instead of the partial replay. See `CONTRACT/sessions-restart.md` (Summary).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `history-1/f2` at `CONTRACT/sessions-restart.md:48`.

R-TK73X at CONTRACT/sessions-restart.md:48–51 says to keep the old transcript or replace it with a replay. At 284–289 it
specifically requires the set-aside history and carrying the interrupted run’s warnings below the separator. The visible
transcript can then be just one message, as in crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:1556–1578.
Keeping that transcript above the separator on a subsequent resume, or putting the warnings there before a new load,
satisfies the summary but loses history or warnings. runtime.rs:2421–2435 correctly distinguishes these cases. Name the
interrupted-load exception in the summary and point to its detail.

Suggested bucket: other, spec only.

Confidence: confirmed by comparison, no observed runtime loss.

Possible cover: R-765KA allows compression, but these two histories are distinct and the summary gives no indication
which to use during a load.

Proposed drop: none.
