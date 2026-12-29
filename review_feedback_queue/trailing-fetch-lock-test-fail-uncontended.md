# The fetch-lock test can fail on an uncontended lock if the test thread is descheduled for 50 ms

Reviewed commit: 9b0a07a504707ce05dbde48df6494da40ee01b80

## TLDR

A busy worker can report a locking regression even when the first attempt acquired a free lock.

## Details

Review agent-5/f2 at 9b0a07a504707ce05dbde48df6494da40ee01b80

xtask/src/records/clone.rs:1549-1556 gives the free acquisition 50 ms and asserts positive remaining patience.
lock_within at :1341-1369 subtracts all elapsed time including on immediate success. A scheduling pause after the timer
starts or after try_lock succeeds consumes that budget without contention. Give the uncontended acquisition a separate
generous budget and start the short budget with the held lock, or charge elapsed time only after seeing contention if a
free lock should cost nothing.

Suggested bucket: other, test reliability. Confidence: confirmed by source as a possible false failure. No failure
observed.

Possible coverage: none.
