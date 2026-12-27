# The stuck-read test would accept a timeout as long as the entire launch budget

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

The stuck-read test would accept a timeout as long as the entire launch budget.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/f7` at `crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs:287`.

The test at crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs:281-301 promises a stuck read costs five
seconds and cannot consume the full launch wait. Its lower and upper bounds both use the production constant from
environment/podman_probe.rs:2166 and it calls probe directly, outside the 30-second wait at :1524. Changing that
constant to 30 seconds moves the expected time equally and the test still passes. Independently cap elapsed time at the
stated five seconds plus timer tolerance, or assert the timeout's relation to the launch budget. This also complements
the cumulative wait issue l2.

Suggested bucket: other, test does not protect its stated time budget.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
