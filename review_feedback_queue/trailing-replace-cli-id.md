# CLI accepts a replacement success with an unusable session ID despite the independent ingress rule

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

A malformed success response can make the command print an unusable new ID and exit successfully instead of telling the
agent to stop and inspect the sessions.

## Details

crates/farhelm-proto/CONTRACT.md:906-909 (R-CHFBM) expressly requires admission at every peer ingress independently.
crates/SHARED/agent-relay.md R-MBTTZ applies the unknown-outcome rule to right-shape unusable replies at every hop.
AgentSession.id is a String (crates/farhelm-proto/src/lib.rs:3845-3848). After checking the reply tag the CLI checks
only HostAddAccepted, then crates/farhelm/src/main.rs:3003-3007 prints the ID. Validate the full reference before
returning Replaced and use lost_reply with the captured remedy on failure. Compare the wrong-tag case in
crates/farhelm/tests/agent_cli.rs:1873-1901, which cannot detect this omission.

Suggested bucket: other, a contract gap for a broken peer. The regular helm producer validates at
agent_requests.rs:6268, so no ordinary malformed producer or loss of work is established. Confidence: confirmed by
source.

Possible cover: R-WT3JB concerns representation sanity checks, but R-CHFBM explicitly specifies peer ingress.

Introduced in 225ab31000b74494938d419b7c2ada867d1b1373.

Trailing review request/l1.
