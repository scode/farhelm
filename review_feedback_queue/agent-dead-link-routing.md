# The host manager can change the dead-link guarantee for agent requests without routing that rule

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A future change to which SSH connections accept agent requests could skip review of how long agents wait for a vanished
helm.

## Details

### Source from `host-status/l5`

Change under review: f6995163e3ae864d40f9cdf8c1bad102a835fed6

Location: `crates/farhelm-helm/src/manager/CONTRACT.md:5`

Confirmed direct responsibility. manager.rs:6478-6495 sets both answers_agent_requests and the heartbeat choice. Letting
a version-only fallback claim requests would put them on a link without the two-minute deadline in
CONTRACT/agent-cli-core.md:413-421. Check lines 5-6 of the manager manifest against that rule. Participation in
crates/SHARED/agent-relay.md:2-3 does not declare implementation. Pin R-5910C in implements_rules per
.agents/spec-compliance-review.md, Manifest honesty.

Suggested bucket: other, review coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
