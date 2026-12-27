# Native dispatch can start a checkpoint after inference loss during update selection or lock waits

Reviewed commit: 45da46ec34a362cc554d05d95200ab63dc531072

## TLDR

The native tester can start more work on a pair already known to have lost its inference connection.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `brick-1/f4` at `releasing/mac-vm-test/brick_test.py:1285`.

In releasing/mac-vm-test/brick_test.py:1238 the lease is checked before the potentially blocking /latest download at
1259-1260. At 1284-1286 the tester runs after another lock acquisition without checking again. The retry path at 1324
also checks before a download. inference.py:53-72 can release the lease independently during either wait. In particular
Linux SSH loss leaves Mac inference working, so the turn can still act. BRICK-TEST.md:583 requires stopping dispatch.
Check the lease inside the pair lock immediately before invoking the tester on every attempt and preserve stopped state
on refusal. Cover loss during selection or lock acquisition in addition to backoff. Synthesis extension:
guest_workflow.py:597-610 then stages the helper files via Tart before starting the guest tester. Loss during staging is
a second window, unlike the two-sided checks at skydive.py:393,407 and trial.py:372,380. Carry a readiness check to the
launch boundary too. A refused, never-launched claim should be marked stopped so brick_test.py:1420-1423 does not
incorrectly require reconciliation.

Suggested bucket: other, maintainer workflow reliability.

Confidence: confirmed by control flow, no execution.

Possible cover: none

Proposed drop: none
