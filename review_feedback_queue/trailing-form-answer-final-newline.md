# Review and opened history lose the final newline of a free-text answer

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A final newline in a written answer is sent to the agent but disappears from Review answers and opened history.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l13` at `crates/gui/farhelm-gui/src/direct_agent/question.rs:650`.

crates/gui/farhelm-gui/src/direct_agent/question.rs:201-209,389,649-650 keeps raw plain text.
view/question_dock.rs:597-603,675-690 uses a composer supporting Shift+Enter (../components/text_input.rs:644-646).
Compare an answer ending in a visible letter with the same text followed by one line break. Review at
view/question_dock.rs:1633-1641,1171-1184 and opened history at transcript.rs:2878-2892,2936-2939 use
crates/farhelm-proto/src/direct_agent.rs:1334-1348 layout_lines, intentionally dropping that final break for terminal
layout. crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:969-974 forwards the unmodified string.
CONTRACT/direct-agents.md:546-547 promises exact review. Add an explicit trailing break indication for answer values
without changing terminal layout generally.

Suggested bucket: other, small but real difference in free text.

Confidence: confirmed by source.

Possible cover: GUI CONTRACT.md:358 requires expanding tabs. No exception found for hiding a final newline on review.

Proposed drop: none
