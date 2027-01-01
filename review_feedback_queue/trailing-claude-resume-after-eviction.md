# Eviction before either receipt or notification lets a resumed task finish the original tool

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A background tool can display the outcome and time of a later run.

## Details

Review report children-1/l4 on 60ab02c1e984b311071c0c60fa244a4f9f522def

In crates/farhelm-supervisor/src/direct_agent/claude/tasks.rs:427-436 a membership change marks missing background tasks
Removed, then admits new entries. At 354-360 the first such entry is evictable even with an open tool if neither receipt
nor notification arrived (tools.rs:518-523). With a full roster, replacing one member is sufficient. Trace the removed
task's delayed receipt then a newer run with the same task and tool IDs. At tasks.rs:123-129,367-372 the recreated entry
has zero resumes, so record_notification at 105-118 stores the newer outcome for the original call. tools.rs:526 onward
settles it. This violates R-ZE9PQ. task_links_are_run_scoped supplies the receipt before eviction. Preserve a bounded
original-run association from task evidence while the root call is open, or disallow ambiguous matches after eviction.

Suggested bucket: other — Rare incorrect display.

Confidence: confirmed by source for this ordering, frequency unknown.

Possible cover: R-PS4ZX permits eviction of settled entries but R-ZE9PQ forbids later runs finishing a call.

Proposed drop: none
