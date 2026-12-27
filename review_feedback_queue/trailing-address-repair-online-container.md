# Address repair can disconnect a container that just came back online

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

While saving a new address, a container can reconnect on its own and immediately lose that connection again.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l4` at `crates/farhelm-helm/src/hosts.rs:1483–1490`.

Source only. Under crates/farhelm-helm/src/, hosts.rs:1450–1451,1483–1490 samples disconnected and calls
retry_now_with_fresh_window. manager.rs:3806–3808,3875–3897 awaits a store write then checks only actor liveness. A
concurrent dial can publish Connected at 6689–6701 in between. The unconditional retry breaks that connection at
6734–6739 or 6914–6918, ending its tunnel lease (environment/INTERNALS.md R-6AJ10). This is unnecessary for a newly
healthy link. provisioning/tests/new_address.rs:626–647 deliberately cannot connect and misses that case. Verify by
tracing that interleaving. Use a distinct wake that the actor ignores once connected, preserving ordinary explicit retry
semantics.

Suggested bucket: other. Rare extra disconnect and tunnel interruption, no evidence of session loss.

Confidence: confirmed by source.

Possible cover: R-DG7E9 specifies fresh retries for unconnected containers. R-AGKEP requires reconnect for explicit user
retry only.

Proposed drop: none
