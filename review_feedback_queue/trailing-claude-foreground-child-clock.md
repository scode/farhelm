# Moving a running child to the foreground can restart its clock even during a pending approval

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The time beside a subagent can jump back to zero, or appear for work whose start time was unknown.

## Details

Review report children-1/f1 on 81c6f57af400e74f5420835b4aa11a1d601ca12b

crates/farhelm-supervisor/src/direct_agent/claude/tasks.rs:427-433 sets Removed on disappearance from the background
list. Lines 238-249 expressly recognize the same run can have moved to foreground. Trace a foreground patch for that
same run with is_backgrounded false and no pause or terminal status. Lines 202-229 classify Removed as first and
overwrite started, even when a permission is still pending (494-496).
crates/gui/farhelm-gui/src/direct_agent/view/subagents.rs:68-76 displays the overwritten clock for both states. This
contradicts CONTRACT/direct-agents.md:556-561 and R-ZE9PQ's clock across waits. Preserve the interval for a same-run
move, withholding the clock on uncertain continuity. Check both dated and replayed starts through that handoff.

Suggested bucket: other — Incorrect duration on a specific transition.

Confidence: confirmed by source for removal preceding foreground patch. SDK frequency unknown.

Possible cover: R-3WY57, R-ZE9PQ

Proposed drop: none
