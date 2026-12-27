# A queued refusal can still count as waiting when the supervisor reuses its slot, disconnecting a compliant host

Reviewed commit: 009b4d8bcffd113fdb0324b5c9a4a97c4ee47617

## TLDR

In a narrow scheduling race during heavy tunnel churn the host connection, including terminal views, can still drop.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tunnels-1/l1` at `crates/farhelm-helm/src/client/tcp_relays.rs:65-68`.

crates/farhelm-supervisor/src/service/tcp_relays.rs:421-429 releases slots after queuing Ended while the helm can still
be draining local writes (crates/farhelm-helm/src/client/tcp_relays.rs:489-505) or awaiting cleanup (:108-121). Thus
every helm admission may be occupied while the supervisor legitimately fills all 256 new slots. Demux takes refusal
permits synchronously (:233-259, :276-292). If one rejection task is descheduled after publishing to writer_tx
(:211-218) before dropping its permit (:65-68), other workers can write that rejection and read a replacement acceptance
(client.rs:1966,2354, embedded runtime lib.rs:1514). Supervisor service/connection.rs:675 frees a slot on receipt, and
service/tcp_relays.rs:149-188 can accept again. With the other 255 rejection tasks still pending and admission still
full, :249 retires the host although no supervisor limit was exceeded. Tests :845-917 check saturation and eventual
permit return separately. Synthesis clarification: crates/farhelm-proto/src/tcp_relay.rs:74-89,174-208 drains buffered
bytes on success and wakes the parked write's failure branch only on error. Thus successful supervisor completion need
not free helm admission before a replacement. The other 255 acceptances can be in transit when the first refusal is
published, acquiring their refusal permits while that first task remains descheduled. Verify the missing ordering by
tracing publication before drop. Reserve writer capacity first, then return the refusal permit immediately before
synchronous publication through that reservation.

Suggested bucket: other, very narrow timing and transient reconnect.

Confidence: confirmed by source ordering, frequency unknown, no execution.

Possible cover: R-8GDN4 allows retirement for excess waiting refusals, but this one already left the queue.

Proposed drop: none
