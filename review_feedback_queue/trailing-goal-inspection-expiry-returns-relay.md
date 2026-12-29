# Goal inspection expiry returns the relay’s outcome-unknown kind before session dispatch

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

When only the preliminary goal check times out, the relay classifies it as a possibly completed change. The CLI names
the goal check and omits the classification.

## Details

Review codex-10/l4 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static trace. crates/farhelm-helm/src/sessions.rs:3968-3978 wraps the read with ReadOnlyPhase, but the 20-second local
expiry at 4848-4856 is a SupervisorError::helm(Timeout). crates/farhelm-helm/src/agent_requests.rs:1030-1036 first
requires a SupervisorTransportError to use that marker. Lines 946-953 instead apply
crates/farhelm-helm/src/lib.rs:1873-1875, forwarding Timeout unchanged. A slow target can hit this bound while the
requesting link stays live. Only the inspection has been sent (agent_requests.rs:2927-2935). Compare
crates/SHARED/agent-relay.md:211-222 and R-V6QWK. Map local inspection expiry on the agent path to Unavailable and say
that the create or restart was not dispatched, preserving HTTP status and post-dispatch behavior. Verify by tracing the
local expiry through outcome_of separately from a disconnected target.

Suggested bucket: other, incorrect retry signal on a slow host. Confidence: confirmed by source.

Possible coverage: R-JMKA8 covers a queued request with unknown delivery. Here the helm knows the session mutation has
not been dispatched.

Synthesis qualification: R-56C4C governs the relay kind. crates/farhelm/src/agent_client.rs:629 prints just the message,
discarding the kind. Correction on rechecking agent_requests.rs:951,1074-1076: the CLI includes the phase context before
sessions.rs:4850-4854. The defect is the relay kind, not missing phase wording. No claim of automated retries or a
displayed outcome-unknown warning.
