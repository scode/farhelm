# An omitted question tool can split a single stretch of work into two headings

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A user can see two consecutive work headings and a split-turn time where the agent’s question was supposed to leave only
its answer row.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l7` at `crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs:210`.

Source confirms the split. In crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1484-1519,1812-1817 a resolved form
hides its empty completed call. transcript/work.rs:207-210,249-252 treats that call as a boundary, and :306-316 uses the
extra segment for duration. Trace work, asking call, more work, then resolution and empty completion. R-P2FZ3 groups
uninterrupted tool calls and thoughts, and the settled form itself comes later. Skip absorbed calls transparently in
grouping and fold accounting. tests/questions.rs:2183 onward only places later work after resolution.

Suggested bucket: other, misleading grouping and time label.

Confidence: confirmed.

Possible cover: none

Proposed drop: none

Synthesis: Distinct from work-1/l6 = work-2/l4 (inspection remains after the sole work item is absorbed) and work-2/l7 =
work-1/l10 (a trimmed group loses its open state on late details). Here the invisible boundary splits the group even if
it was never opened.
