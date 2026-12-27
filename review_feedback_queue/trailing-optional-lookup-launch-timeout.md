# The optional lookup can turn a slow but successful container launch check into a timeout

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

The optional lookup can turn a slow but successful container launch check into a timeout.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l2` at `crates/farhelm-helm/src/environment/podman_probe.rs:2300`.

Synthesis distinguishes the caller's failure from the cached probe result. In crates/farhelm-helm/src/environment/,
podman.rs:1461,1554 and podman/build.rs:366 propagate fresh failures. podman_probe.rs:1524-1537 limits that wait to 30
seconds. Lines 2216-2309 perform multiple serial operations including the extra 5 seconds at :2166,2181-2193. If
successful prerequisites take 26 seconds total within individual limits, a stuck read now fails this launch. The
background check itself can eventually publish usable, so R-7TNT4 holds. podman_probe/lingering_tests.rs:283-301 only
times probe with immediate prerequisites. Check the combined deadline at fresh and preserve the prior wait budget for
mandatory work.

Suggested bucket: other, retryable deadline regression only near the slow-host limit.

Confidence: confirmed by source, no execution.

Possible cover: CONTRACT/global.md:279-285 R-2N1JJ accepts delay on a slow host (“it may hold up that host's other work
meanwhile”), but does not explicitly accept losing the launch due to an optional check. R-8A4M7 speaks of host
usability, so the issue is caller behavior, not a proven violation of cached usability.

Proposed drop: none
