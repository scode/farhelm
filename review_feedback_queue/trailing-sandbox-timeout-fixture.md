# The sandbox timeout test now injects an ordinary failure and bypasses launch timeout handling

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The sandbox test can pass even if a timed-out launch directs the user to a host menu that no longer exists.

## Details

Review report provision-1/l8 on 300461a4756f61758ffb2e21a7a6bed1b3aa5bd8

Clarifying which path differs. #7374 simulated expiry by supplying timeout wording. #7409 changed the discriminator. In
crates/farhelm-helm/src/provisioning/e2e.rs:254-255,586-591 the scripted diagnosis uses BackendFailure::new, setting
timed_out false (backend.rs:431). The test therefore skips tensorlake_add.rs:876-888 and demands the old words at
tensorlake_add_tests.rs:5452. Prepared Add still passes through the ordinary error at tensorlake_add.rs:1974. Select
Attach::ExpireImmediately for both cases and separately check the plain Add and launch-specific sandbox messages and
absence of Re-run.

Suggested bucket: other, regression coverage only.

Confidence: confirmed by source inspection only.

Possible cover: none

Proposed drop: none
