# A stopped container that has since been paused can be unpaused automatically

Reviewed commit: 5713b1333b9fcc1eef9cc8df0b5700f47e6f565c

## TLDR

A container started and then paused elsewhere while Farhelm is processing an older stopped result can resume without the
user requesting it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l4` at `crates/farhelm-helm/src/manager.rs:5432`.

Commit `5713b1333b9fcc1eef9cc8df0b5700f47e6f565c` (extends an existing race to disconnected place supervisors)

crates/farhelm-helm/src/environment/podman.rs:1778-1790 reports Stopped from the first inspect. manager.rs:5401-5438 now
schedules generic Resume even when the place supervisor is down. environment/lifecycle.rs:71-88 takes the lock later and
allows the change unconditionally. If the same container is running and paused by the second inspect,
environment/podman.rs:951-974,1946-1951 explicitly selects and runs unpause, violating R-JXX48. Verify by comparing
those two status reads. Carry automatic-start intent to the provider and decline a paused state, leaving manual Resume
unchanged.

Suggested bucket: other, rare unwanted continuation with no established loss.

Confidence: confirmed by source assuming external lifecycle changes between inspections.

Possible cover: R-JXX48 says a Suspended environment never resumes automatically.

Proposed drop: none
