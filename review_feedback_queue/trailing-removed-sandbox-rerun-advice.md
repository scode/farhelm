# A session launch that times out starting its sandbox tells the user to rerun setup on a removed host

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

A failed session launch can direct users to run setup again even though cleanup has removed the host. They need to
launch again.

## Details

The reviewer traced this behavior to an earlier change, 56659839785691f76da3af5d8f51b511cff4ba8b. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, 56659839785691f76da3af5d8f51b511cff4ba8b. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l20` at `crates/farhelm-helm/src/tensorlake/hosts.rs:608`.

Commit `56659839785691f76da3af5d8f51b511cff4ba8b` (pre-existing), still present after
d16f03cba824d907b0d9ca0075ef92c3a0785a13 split setup and launch diagnostics.

Source only. Verified that provisioning/tensorlake_add.rs:595-637 awaits the provider without an earlier task deadline,
and tensorlake/hosts.rs:686-738 uses the saved ID for cleanup even when the sandbox already disappeared.
crates/farhelm-helm/src/tensorlake/hosts.rs:598-608 allows Pending, Snapshotting or Unknown until the 15-minute deadline
and adds “run setup again”. The same problem occurs for Terminated at :600 with “Delete this host”. Only suspension gets
launch-specific wording at :379-385. provisioning/tensorlake_add.rs:750 propagates the error, :1379-1405 removes the
fresh host per R-DS5H8 and publishes the unchanged advice even when removal succeeds. Use neutral provider causes and
append the appropriate remedy after cleanup. Check the resulting run message for both states with successful removal.

Suggested bucket: other, wrong recovery instructions.

Confidence: confirmed by source for these return paths.

Possible cover: Distinct from folders-1/l19. Both publish through tensorlake_add.rs:1379-1404. l20 originates at
provider startup before session create, whereas folders-1/l19 originates in checkout validation after setup succeeds.
Neither source-specific fix covers the other. containers-1/l7 addresses a different provider. This concerns session
launch, not setup rerun on a retained host.

Proposed drop: none
