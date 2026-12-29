# After /clear a named resume can block Restart of the old thread until the new conversation receives a prompt

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

An idle session can be told to stop a different session that has already left its conversation.

## Details

Review codex-11/l6 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static source review at 6551db148. Under crates/farhelm-supervisor/src/, trace a stopped A with capture T and a named
Create B using T (service/core/resume_goal.rs:186-213,248-295). A still has its capture. After B successfully clears and
unsubscribes, direct_agent/codex/open.rs:290-330 sets its new root unconfirmed. direct_agent/codex.rs:1496-1511 omits
this root from view().conversation. direct_agent/runtime.rs:5172-5181 therefore falls back to B’s launch plan T, so
service/core/resume_goal.rs:263-289 refuses A even though B moved on. This contradicts the ownership helper’s stated
supersession rule. Use unconfirmed_conversation() before the launch fallback. Check A can resume after B’s published
clear and successful unsubscribe without a prompt to B. Synthesis check: runtime.rs:2625-2651 resets transcript and
prompt state while leaving the launch plan intact. No assignment to core.plan.conversation on a clear displaces this
fallback. The runtime fixture at runtime/tests/codex.rs:535-543 seeds a confirmed driver root without assigning that ID
as a named launch target, so this case requires a distinct fixture.

Suggested bucket: other, temporary spurious refusal of a valid resume Confidence: confirmed

Possible coverage: none
