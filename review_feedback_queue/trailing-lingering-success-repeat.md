# After a successful press the warning and active Keep sessions running button can still invite a second request

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

After a successful press the warning and active Keep sessions running button can still invite a second request.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l5` at `crates/farhelm-helm/src/environment/podman_probe.rs:1681`.

Confirmed for timely success. crates/farhelm-helm/src/hosts.rs:2287-2291 returns 204 after
podman_probe.rs:1656,1680-1701 merely spawns a check, potentially behind another full check.
crates/gui/farhelm-gui/src/operations.rs:1185-1202 clears busy and
settings/containers/lingering.rs:70-84,109-110,170-174 has no success state. The old command remains actionable.
settings/containers_tests.rs:1225-1231 explicitly expects this stale warning, while CONTRACT/helm-connection.md:29-30
R-E2H8W and crates/farhelm-helm/src/ui_channel/CONTRACT.md:202-206 promise the result by reply. R-A7P8K specifies
delayed visibility for late results only. Verify by following a successful reply with a held older probe and inspecting
pressability before the next push. Publish success for the proven place and fence earlier observations before returning
204, then refresh asynchronously.

Suggested bucket: other, misleading transient status and repeatable redundant work.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
