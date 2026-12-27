# The refusal test can pass even if a definite refusal schedules another check

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

The refusal test can pass even if a definite refusal schedules another check.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/f5` at `crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs:414`.

In crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs:382-420 a definite refusal expects one check,
already satisfied by setup. If the return at environment/podman_probe.rs:1677-1679 were lost, the spawned task at :1681
could still be waiting on its row read in refresh (:1747) when settled returns and the count is asserted. The positive
255 branch does wait for two. Verify scheduling synchronously via the decision to request refresh or a deterministic
barrier after all scheduled refresh admissions before asserting absence.

Suggested bucket: other, false negative in regression coverage.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
