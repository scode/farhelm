# The product summary omits that a refusal cannot split streaming text or a thought

Reviewed commit: dd9db368adf1143d2f04aac9334e29c48db92038

## TLDR

Following the product summary alone could split a code block or renumber thoughts when the user sends input the agent
refuses.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `history-1/f1` at `CONTRACT/direct-agents.md:38`.

CONTRACT/direct-agents.md:38–47 describes uninterrupted stretches but omits the new exception in R-P2FZ3 at 200–205. A
viewer receiving part of a fenced reply, a refusal, then the remaining text could finish the reply on the notice under
the summary. Compare crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:84–86 and transcript.rs:1215–1245, which
correctly keep the text together. State that a refusal stays below an arriving reply or thought and never interrupts it.
This affects an ongoing block independently of the completed-turn adjacency in history-2/f1.

Suggested bucket: other, spec-only divergence under Checks beyond the verdicts.

Confidence: confirmed by text comparison.

Possible cover: R-765KA allows compression, but the omitted exception changes where the next delta goes.

Proposed drop: none.
