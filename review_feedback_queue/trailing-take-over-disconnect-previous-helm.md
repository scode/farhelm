# Take over can disconnect the previous helm after a second entry has claimed the host during connection setup

Reviewed commit: 1acc3dd8785e9983cd6f63d825e8851448961c12

## TLDR

While one host entry connects for Take over, adopting the same machine on another entry can leave the old helm
disconnected and the approved entry frozen as a duplicate.

## Details

Review lifecycle-2/l3 at 1acc3dd8785e9983cd6f63d825e8851448961c12

In crates/farhelm-helm/src/manager.rs:6747-6799 an unrecorded entry checks the approved identity before opening
transport. Another entry with an old recorded identity can already show a mismatch for this machine even on ownership
refusal (6894-6921). Adopt on that entry (3857-3898) can record the machine during the transport wait without changing
the supervisor's owner revision. The read after transport at 6836 passes None, skipping the claimant lookup in
store.rs:11109-11113. The hello at manager.rs:6845-6855 still asks for the ownership change. Only after the supervisor
acts can first contact report Collision (7124-7136). The original check was after transport. Check the approved identity
again in the existing post-transport lookup and refuse a newly observed duplicate before hello. The new test places its
twin before Retry, missing this order.

Suggested bucket: other, rare disruption to the two connections, no established loss of work. Confidence: confirmed by
source. The transport await holds no cross-entry adoption lock. The other entry's mismatch can arise via
crates/farhelm-supervisor/src/service/agent_relay.rs:590-594 (expected identity differs, return without ownership), then
manager.rs:7111-7123. With the approved identity and revision, agent_relay.rs:596-624 commits the change and drains the
previous links before the collision is returned. Source only.

Possible coverage: R-K156Q, R-JWFRY and R-VFXDK do not explicitly accept this ordering. Revised after verifying
supervisor admission and disconnect ordering.
