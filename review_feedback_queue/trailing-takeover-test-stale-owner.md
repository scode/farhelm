# Interrupted take-over test checks a stale client view to infer the supervisor still has its old owner

Reviewed commit: da85be032568e5f4e79ceea0965985ac3d1d6746

## TLDR

The test can pass even if the first connection takes over before recording cleanup. This weakens regression coverage
without establishing a runtime defect.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-2/f2` at `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs:6217`.

crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs:6213-6222 samples the old manager’s Connected state as
proof no takeover was sent. crates/farhelm-supervisor/src/service/agent_relay.rs:597-614 commits ownership before
retiring old links, without waiting for the other manager to process disconnection. If a hello precedes the lock wait,
the old manager can still show Connected. Retry at :6225-6243 could connect as the same owner without an approval, and a
later stamp reset could restore the token. Check the supervisor’s stored owner and revision at the lock wait or count
takeover-bearing hellos at the transport boundary, then assert which dial carried the approval. The separate refusal
test exercises a different interleaving.

Suggested bucket: other, test evidence only.

Confidence: confirmed by source ordering, no execution.

Possible cover: none

Proposed drop: none
