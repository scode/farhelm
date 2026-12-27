# The stalled SSH test can hang on teardown when its client fails to start

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

A broken SSH test fixture can stall the test process instead of returning its assertion failure.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l5` at `crates/farhelm-helm/src/provisioning/tests/new_address.rs:602`.

Source only. crates/farhelm-helm/src/provisioning/tests/new_address.rs:599–616 starts an unbounded blocking accept. The
only connector is the Python fixture at 360–374. If process creation fails at
crates/farhelm-helm/src/ssh_sign_in.rs:432–434 or the script exits before connecting, assert_refused at 333 fails but
dropping the join handle cannot interrupt a running blocking accept. crates/farhelm-testtrace/src/lib.rs:1007–1012 drops
the owned runtime before reporting the panic, waiting on that worker. Trace the spawn-error path to verify. Bound
listener readiness with a real-time poll in the blocking task or guarantee an unwind wakeup.

Suggested bucket: other. Test reliability only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
