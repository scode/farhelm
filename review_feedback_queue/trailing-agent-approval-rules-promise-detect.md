# Agent approval rules promise to detect intervening changes even when the original value is restored

Reviewed commit: fe51daaf91238671ac4a831a227f788724429b72

## TLDR

If someone changes a host address and then puts it back while an agent waits for approval, the approved removal can
still proceed. The revised rules say a retarget during that wait will cause a refusal.

## Details

Review hosts-3/l7 at fe51daaf91238671ac4a831a227f788724429b72

CONTRACT/agent-cli-launch.md:181-183 says “was retargeted while its card waited” and
crates/farhelm-helm/src/manager/CONTRACT.md:367-374 says “changed during the wait”. In
crates/farhelm-helm/src/agent_requests.rs:4202-4209,4281-4286 the comparisons are of current and original values only.
hosts.rs:2111-2115 takes the lock after approval, with no edit history. Compare the A→B case at agent_requests.rs:21831
with A→B→A on the same host. The latter passes. Specify a mismatch at the locked reread if this is the intended
guarantee. This wording issue survives the revision, which corrected which fields are compared. No wrong destination
inferred.

Suggested bucket: other, contract precision only. Confidence: confirmed by source.

Possible coverage: R-N4JZD gives the same rationale about the shown destination, without addressing restored values.
