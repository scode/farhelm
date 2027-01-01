# Timeout documentation omits the connection-loss condition for queued links and notifications

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Protocol readers get conflicting guidance about which failure to expect when an alert or link request goes unanswered.
No runtime behavior changed.

## Details

Review report cli-1/f1 on 7c4c2817121756df9a6c40eac745679aa0a7e594

Synthesis narrows this to the newly added qualification in crates/farhelm-proto/src/lib.rs:615-620, “links and notify
still return Unavailable after queueing”. This holds for a disconnect
(crates/farhelm-supervisor/src/service/agent_relay.rs:478-485,560-563), but expiry on a live link produces Timeout even
for those verbs (351-354,521-546,857-909). The AgentRequest comment at crates/farhelm-proto/src/lib.rs:5984-5992 gives
the missing context. Specify link loss or refer to crates/SHARED/agent-relay.md R-8K281, R-56C4C and R-66SF7. The
“specific to this exchange” wording predates the commit and is not a separate regression. Source only.

Suggested bucket: other, developer guidance. Confidence: confirmed.

Possible cover: none

Proposed drop: none
