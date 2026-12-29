# The ACP exit test fixes the warning order in its helper, so reversing production order still passes

Reviewed commit: bd48358c9cc993da752c4446f8fe9bd45ee588b6

## TLDR

The check that users see why messages disappeared before the queue empties cannot catch a reversal of those events.

## Details

Review messages-10/l7 at bd48358c9cc993da752c4446f8fe9bd45ee588b6

crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:154-170 constructs all warnings first and then appends all
events. Its test at 3325-3367 asserts that order, but the runtime decides it separately at
runtime.rs:2715-2730,2053-2088. Moving the runtime's queue emission ahead of report_losses would leave this test
unchanged. runtime/tests.rs:1144-1161 checks real warnings and additions without comparing their position to
QueueUpdated. Assert the relative indices of both named warnings and the sole empty update in that Core exit stream.
Retain the ACP checks for the handed-back messages and queue removal flag.

Suggested bucket: other, regression coverage only. The shipped runtime currently orders them correctly. Confidence:
confirmed by source, no execution.

Possible coverage: none
