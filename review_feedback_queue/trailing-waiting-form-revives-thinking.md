# Reattaching while a form waits can revive a finished Thinking indicator

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Reconnecting while the agent waits for an answer can relabel an earlier thought as active thinking.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l18` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1162`.

Compare an open turn with a thought followed by a standalone form, no other tool or reply.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1144-1165 clears thinking for QuestionRequested live. Snapshot
history excludes this event (crates/farhelm-proto/src/direct_agent/CONTRACT.md:238-239). Replaying the thought sets
thinking true, then transcript.rs:949-961 restores the active turn and pending questions without reconciling it.
transcript/work.rs:123-126,357-359 now labels the same group Thinking instead of Thinking details despite no new
thought. GUI CONTRACT.md:545-548 reserves Thinking for the newest activity. Ensure live and snapshot paths use the same
rule for thought-only headers while forms wait, accounting also for a thought arriving after a request. Check both event
orders and reattachment.

Suggested bucket: other, misleading status in an otherwise usable session.

Confidence: confirmed by source.

Possible cover: work-2/l6 concerns disconnection rather than a successful snapshot.

Proposed drop: none
