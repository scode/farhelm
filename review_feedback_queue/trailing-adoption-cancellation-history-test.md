# The old-run test checks cancellation history only before the second adoption

Reviewed commit: 5cb9c30e4b9f32f09d09b26278f0acb6c5ce2940

## TLDR

A lost or duplicated tool cancellation on the next supervisor restart could go unnoticed by the regression test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-1/f3` at `crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:3819`.

crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:3765-3774 promises the same cancelled edit without finish
time after the next adoption. Lines 3812-3824 assert finishes only on first. The loop checks the request, turn and
unseen call, independently of the saved finish event. Check finishes in the loop before sending the next request so both
snapshots must contain exactly one cancellation.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
