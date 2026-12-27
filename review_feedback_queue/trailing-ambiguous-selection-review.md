# Different selections can look identical on Review answers

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Users cannot always tell whether they are submitting one option or several.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l2` at `crates/gui/farhelm-gui/src/direct_agent/question.rs:659`.

Confirmed for review, narrowed from history since opened history marks options individually.
crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:643-674,963-979 permits commas in labels and sends an
array of the actual values. crates/gui/farhelm-gui/src/direct_agent/question.rs:649-659 joins labels with comma-space
and view/question_dock.rs:1633-1641 displays only that string. Compare a single combined label with its two parts
independently selected. CONTRACT/direct-agents.md:546 requires the exact selection. Use individually numbered or marked
rows, including an explicit empty-list state.

Suggested bucket: other, ambiguous review with no automatic misdelivery.

Confidence: confirmed.

Possible cover: none

Proposed drop: none
