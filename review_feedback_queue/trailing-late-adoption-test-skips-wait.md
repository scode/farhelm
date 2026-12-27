# The late adoption test can pass without exercising the rollback wait

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

## TLDR

The regression test can miss a change that leaves an agent running after creation fails.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l5` at `crates/farhelm-supervisor/src/service/core/tests/failed_creates.rs:155`.

In that file lines 143–155 and 219 release adoption on a timer before the confirmation write. If the write or scheduling
takes over 500 ms, adoption can finish before rollback starts. Lines 707–710 explicitly acknowledge this. Compare the
gate to child_to_sweep in service/core/direct_agents.rs:1606. Signal the waiting test from rollback after observing
Connecting and assert that handshake before checking cleanup.

Suggested bucket: other, test coverage only

Confidence: confirmed by source inspection

Possible cover: none

Proposed drop: none
