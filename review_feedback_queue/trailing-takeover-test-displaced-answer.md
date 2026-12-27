# Takeover test can pass without checking a displaced answer against a still-waiting form

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A regression that lets the previous viewer answer after takeover can escape this test if the new viewer's answer reaches
the supervisor first.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-3/l17` at `crates/farhelm/tests/e2e/direct_agents.rs:2454`.

crates/farhelm/tests/e2e/direct_agents.rs:2439-2462 waits for detachment, writes Coffee on one connection and
immediately writes Tea on another. direct_viewer.rs:25-35,119-134 awaits only the local write. The reads and routing in
crates/farhelm-supervisor/src/service/connection.rs:460-489 can handle Tea first. Even if direct_stream.rs:396-407
wrongly admitted the stale route, acp.rs:4491-4496 would then reject Coffee because the form already settled. The
expected Tea and one accept at direct_agents.rs:2478-2490 still pass. Further check: the disjoint channel numbers 3 and
4 also mean a comparison of channel number alone at direct_stream.rs:403 would pass deterministically even without
comparing the connection. Exercise equal channel numbers on the two distinct peers as well, with distinct leases
(direct_viewer.rs:70 derives leases from channel numbers). Require a round trip on the displaced connection ordered
after its data frame before the winner answers, or directly check the stale route against an outstanding form under
controlled ordering.

Suggested bucket: other, test coverage only. No production ownership failure established.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
