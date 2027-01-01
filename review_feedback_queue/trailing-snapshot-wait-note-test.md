# Wait-note tests observe the last callback only after the job ends

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The checks can miss a message that comes too late to explain a long wait, and would reject a correct follow-up message
about cleanup.

## Details

Review report provision-2/f2 on 33d4dd79d463c78c8000cdfbb2b84495d5f077ac

In crates/farhelm-helm/src/tensorlake/, build_tests.rs:2165–2200 and prepared_tests.rs:1131–1168 overwrite one String
and inspect it only after ensure returns. A single callback just before returning the failure satisfies both, whereas
publishing cleanup after Starting would fail them. Neither ties receipt to a still-pending status poll. Observe progress
while the fake holds the ID check, assert the step and note there and allow later cleanup updates. See also l5 for the
separate live-state defect.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
