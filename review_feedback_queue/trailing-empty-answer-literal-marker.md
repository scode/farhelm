# An empty text answer and literal “(empty)” look identical even in expanded history

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Even after opening the history entry, the user cannot tell a blank answer from the seven characters “(empty)”.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l28` at `crates/gui/farhelm-gui/src/direct_agent/question.rs:648`.

Compare a batch text field with an empty default and no length constraint left unchanged versus edited to the literal
marker. crates/gui/farhelm-gui/src/direct_agent/question.rs:586-589,389-390 preserves both as submitted text, and
crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:801,970 passes distinct strings. question.rs:648-649
converts both to the same text. view/question_dock.rs:1632-1640 and transcript.rs:2871-2874,2938-2941 then show
identical review and expanded answer rows with the same styling. CONTRACT/direct-agents.md:546-548,559-561 calls for
exactly what will be sent and what was sent. Distinguish empty from literal text with a separately marked state or quote
and escape literal answers in both views.

Suggested bucket: other, unusual ambiguous text display.

Confidence: confirmed by source.

Possible cover: l2 concerns array labels distinguishable on expansion. This affects text even on expansion.

Proposed drop: none
