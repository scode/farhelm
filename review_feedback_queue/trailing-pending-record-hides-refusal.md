# Failure to clear the pending sandbox record hides Tensorlake’s reason for refusing creation

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

If Tensorlake refuses the sandbox and the helm cannot save that fact, the user sees only the database problem and misses
the reason creation failed.

## Details

The independent check found that the outstanding create can still appear unresolved after the failure. This can affect
setup and deletion for up to 15 minutes in addition to obscuring the original refusal.

### Evidence at the reviewed revision

The reviewer traced this behavior to an earlier change, 56659839785691f76da3af5d8f51b511cff4ba8b. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The independent check found that the outstanding create can still appear unresolved after the failure. This can affect
setup and deletion for up to 15 minutes in addition to obscuring the original refusal.

### Evidence at the reviewed revision

The reviewer traced this behavior to an earlier change, 56659839785691f76da3af5d8f51b511cff4ba8b. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l23` at `crates/farhelm-helm/src/tensorlake/hosts.rs:572`.

Commit `56659839785691f76da3af5d8f51b511cff4ba8b`, pre-existing in the setup failure path reviewed at
d1417f5e9f5f75e0baf4bda63b385aba37953380.

Source only. tensorlake/build.rs:2075-2082 classifies explicit refusals including account errors.
tensorlake/hosts.rs:572-578 propagates the store.rs:8646-8653 write error before returning the provider error.
provisioning/tensorlake_add.rs:1969-1982,1282-1294 displays only the replacement error and a rerun instruction. Session
launch at :750,1379-1404 also lacks the original reason. Trace a refused create followed by a failed marker clear.
Preserve both causes in the top-level error and explain the unsettled marker without claiming it cleared.

Suggested bucket: other, simultaneous failures obscure diagnosis.

Confidence: confirmed by source conditional on a failed database write.

Possible cover: containers-1/l19 concerns a separate Podman write. The shared launch formatter receives neither original
provider reason in these cases.

Proposed drop: none
