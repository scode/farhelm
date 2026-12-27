# On Tailscale the optional account check can spend ten seconds preparing SSH before its five-second command limit applies

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

On Tailscale the optional account check can spend ten seconds preparing SSH before its five-second command limit
applies.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l8` at `crates/farhelm-helm/src/environment/podman_probe.rs:861`.

Closing the lead because production preparation has its own slower wait. In crates/farhelm-helm/src/,
environment/podman_probe.rs:717-735,831-861,925 prepares the route before child capture applies the timeout from
:2166,2181-2193. Follow access.rs:93-102,271-278,306-308 into ssh.rs:245-255 and ssh/tailscale.rs:107-139,27,420-439.
Each preparation asks the daemon for peer information with a 10-second timeout. Even a stalled status lookup alone can
thus consume twice the expected additional wait. The fake uses the default timeout around run at
environment/podman_probe.rs:460, so podman_probe/lingering_tests.rs:281-301 misses the difference. Include preparation
in the optional observation deadline and pass the remaining time to child capture, keeping cleanup intact.

Suggested bucket: other, extra delay and reduced remaining launch time on this route.

Confidence: confirmed by source, no execution.

Possible cover: Related to l2 (overall wait) and f7 (test bound).

Proposed drop: none
