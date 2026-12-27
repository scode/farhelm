# Both refusal tests change the conditions before the spawned refusal can poll on the single-threaded runtime

Reviewed commit: 009b4d8bcffd113fdb0324b5c9a4a97c4ee47617

## TLDR

A regression that drops the host under a full send queue could pass the new test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tunnels-1/f2` at `crates/farhelm-helm/src/client/tcp_relays.rs:863-871`.

crates/farhelm-helm/src/client/tcp_relays.rs:863-870 calls deliver_tcp_tunnel, checks synchronously acquired state, and
releases all writer slots without any await. Lines 233-259 and 65-68 acquire the permit now and spawn the actual refusal
for later. A nonblocking send inside that task could succeed on the newly empty queue even if it would retire the host
on a full one. The saturation test :904-913 likewise retires before requiring a task to poll. The default is
definitively CurrentThread (crates/farhelm-testtrace-macros/src/lib.rs:29-34,185-188,249-253 and
crates/farhelm-testtrace/src/lib.rs:1132). Therefore no spawned refusal runs before capacity is returned in the first
test or retirement begins in the second. A cancellation regression affecting only already-parked tasks would escape the
second test. Synchronize on the refusal enqueue polling pending while slots are held, then assert liveness before
releasing capacity. This is separate from testing a synchronous demux failure, which the test does catch.

Suggested bucket: other, regression coverage.

Confidence: confirmed from source, no test execution.

Possible cover: none

Proposed drop: none
