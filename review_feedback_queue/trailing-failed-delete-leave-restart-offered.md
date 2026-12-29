# A failed Delete can leave Restart offered after Codex’s saved conversation was withdrawn

Reviewed commit: 1a7162b16ecc75104bc0aa3b26d417be6967b4fb

## TLDR

If Delete stops the agent host but fails to finish, the session can keep offering Restart even though no saved
conversation remains. Restart then refuses.

## Details

Review codex-1/l3 at 1a7162b16ecc75104bc0aa3b26d417be6967b4fb

Static interleaving at range end, all paths under crates/farhelm-supervisor/src/. During a clear,
service/capture.rs:106–131 checks closed before awaiting the database withdrawal, then clears only its own mirror. After
the write but before that task resumes, service/teardown.rs:808–823 can close the handle, end its host and fail the
final survivor check. Lines 343–353 reopen it. service/core/direct_agents.rs:5014–5069 starts a new runtime with a fresh
binding (2326) and service/core.rs:3915–3942 copies the still-old capture into a separate mirror without the capture
claim. The original task clears only the retired cell. With the host already gone no adoption repeats the withdrawal.
service/capture.rs:425–437 skips a NULL source and cannot repair it. service/status.rs:584–593,791–801 keeps deriving
Resume from the stale cell. Compare the persisted row with that new cell at those scheduling boundaries. Serialize the
same-generation copy with withdrawal or reuse the existing mirror on same-generation reopen. Cover a withdrawal already
past the closed check when teardown fails, alongside the existing pre-claim close test. Synthesis confirms the missing
synchronization. direct_agent/runtime.rs:5084–5088,5118–5125 closes without joining.
service/core/tests/direct_agents.rs:2271–2291 closes before the claim and relies on an adopter, leaving the post-check
case uncovered. In runtime.rs:5198–5205 lost_clear and continues_none are distinct, and direct_agent/codex.rs:1511 sets
the latter false. service/status.rs:770–792 therefore still consults the new mirror. service/core.rs:14430–14448 reads
the store for the actual Restart. R-XJFA6 does not excuse this ordering, which requires one Delete failure and ordinary
scheduling without a crash or second independent fault.

Suggested bucket: other, rare stale action and refusal. The durable row still prevents resuming the old conversation.
Confidence: confirmed by source ordering only.

Possible coverage: R-ABQ1B, R-F9K19, R-W5NN8 require consistency.
