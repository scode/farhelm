# The task overflow test can pass after replacing a running child

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can miss losing track of a running child when the task list fills up.

## Details

Review report children-1/f4 on 81c6f57af400e74f5420835b4aa11a1d601ca12b

R-PS4ZX in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:1416-1419 requires keeping ongoing tasks on overflow.
In claude/tasks.rs:957-1005 bounded_task_activity fills the table, marks one task failed and admits three more starts.
The assertions check the aggregate count, incomplete flag, one warning and validity. Replacing a running entry with each
excess start while warning would leave all four observations unchanged. Check that the failed entry alone is replaced by
the first new start and compare the retained task IDs and keys before and after the two excess starts. The production
branch at :354-365 currently refuses overflow when no entry qualifies.

Suggested bucket: other — regression coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
