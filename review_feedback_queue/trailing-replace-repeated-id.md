# An unkeyed Replace that gets the original ID back advises retry and skips the uncertainty notice

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

An unusable launch reply can tell the agent nothing started and to retry, even though a second session might exist. The
user gets no warning.

## Details

crates/farhelm-helm/src/sessions.rs:6434-41 always sends no key.
crates/farhelm-supervisor/src/service/handlers.rs:434-449 forbids one. In crates/farhelm-helm/src/client.rs:3498-3517
the repeated source ID is rejected as a sent, unusable reply only for AgentReplacementRetained. SessionCreated with the
same otherwise valid ID passes to sessions.rs:2565-66,6811,6844-59 after mark_unanswered_create at 2437. The shared app
replay veto returns Conflict and says to retry without a key. At 6462-66 this bypasses both the uncertainty remedy and
the bell. R-MBTTZ in crates/SHARED/agent-relay.md requires Timeout for a refused success payload. Apply the same
sent-invalid classification to SessionCreated for this agent path, before acceptance. Extend the existing retained-ID
cases in sessions_tests.rs to cover the successful tag too. No ordinary correct supervisor is expected to generate this
reply.

Suggested bucket: other, incorrect recovery from a broken reply. No ordinary duplicate or loss established. Confidence:
confirmed by source and contracts. No runtime observation.

Possible cover: none

Introduced in 225ab31000b74494938d419b7c2ada867d1b1373.

Trailing review helm/l4.
