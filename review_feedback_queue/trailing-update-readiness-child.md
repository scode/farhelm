# The readiness test can leave a sleeping child holding stderr after failure in either case

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A test regression can leave an extra process and keep test output open for up to a minute.

## Details

Review report update-1/l3 on 18be4a05ac2729f6fdea84378b6280b89f98d738

Source confirms that crates/farhelm-desktop/src/lib.rs:2823 evaluates the full array before even the no-child case.
Lines 3606-3622 redirect stdin and stdout only. The ordinary Child at 1515-1523 has no test cleanup guard. Failure at
2833-2836 or even 2847 in the first iteration unwinds before end at 2839 can kill and wait (3652-3655). Create the
fixture only for its case and guard cleanup on unwind, redirecting unused stderr. Verify by tracing each assertion's
exit path.

Synthesis: Extend the cleanup fix to the changed managed-supervisor deadline test at lib.rs:4314-4369. Its updated
exact-message assertions also run while the same sleeping fixture is unguarded. This second case inherits the cleanup
gap. The paused clock controls probes only, not the real child.

Suggested bucket: other because bounded test-only cleanup failure. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
