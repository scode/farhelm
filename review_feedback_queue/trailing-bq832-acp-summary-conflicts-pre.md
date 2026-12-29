# R-BQ832’s ACP-only summary conflicts with the pre-publication Restart rule for Codex

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

A Restart already in progress can keep the old conversation if the clear has not committed. The supervisor summary
implies otherwise.

## Details

Review codex-11/l7 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static source review at 6551db148. Under crates/farhelm-supervisor/src/, direct_agent/INTERNALS.md R-BQ832 says once the
candidate passes validation the old ID cannot satisfy a new Restart, and its summary reserves keeping the old pair for
ACP. In service/core/direct_agents.rs:4354-4406, let candidate validation finish after the decision but before close.
restart_may_close at 1263-1273 checks liveness and work only. carry_at_close at 1179-1198 substitutes the old pair on
unconfirmed even for Codex. direct_agent/runtime.rs:6989-7001 skips withdrawal if close wins. The durable row still
passes service/core/resume_goal.rs:234-242 and the post-stop check at direct_agents.rs:4499-4507. No published clear or
changed capture is required here. Clarify which boundary governs, and if validation governs, refuse an unnamed Codex
switch under the close lock. Check the interval before the switch checkpoint, distinct from the tested pending
candidate.

Suggested bucket: other, conflicting contract for an unpublished switch. No loss of a published conversation
established. Confidence: confirmed source path, disputed expectation under CONTRACT/sessions-restart.md:485-487,521-526
R-BPTZ2 which protects committed clears and allows a later unrecorded switch to lose Revision: codex-3 c1 correctly
rules out a committed reversal. service/capture.rs:111-135 withdraws before publication, and
service/core/direct_agents.rs:4509-4537 checks the old capture and ownership version even when no second probe runs.
R-BQ832 detail at direct_agent/INTERNALS.md:315-316,358-367 sets a decision point. Align the ACP-only summary at :46-50
with R-BPTZ2’s committed boundary. This finding concerns spec text only.

Possible coverage: R-BPTZ2, CONTRACT/sessions-restart.md:485-487,521-526. Revision after comparing R-BWGME at
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2490-2504 and R-BQ832 at INTERNALS.md:315-316. The latter says
“new Restart”, whereas this Restart was already underway. Treat this as a spec ambiguity about the ACP-only wording
rather than a proven reversal of a committed switch.
