# Both summaries omit that a visible refusal between a quiet end and a prompt must be ignored

Reviewed commit: 321b64b0c854ecd1680cb144e5bc37ba4b3361bf

## TLDR

Someone following only the summary could keep a misleading completion after a refused input, making live history differ
from history after reconnecting.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `history-2/f1` at `CONTRACT/direct-agents.md:46`.

R-P2FZ3 at CONTRACT/direct-agents.md:46-47 and R-F20D9 at crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:83-84 say
“unless a prompt comes right after it.” The first detail at :224-225 says “apart from a refusal of something the user
sent” and the second at :670 says “A refusal of this viewer's own input between the two doesn't count”. A visible
intervening refusal reverses the adjacency decision, as tested in transcript/work.rs:860-891. Under
.agents/spec-compliance-review.md, Checks beyond the verdicts, put “unless the next item, ignoring refusals of this
viewer’s input, is a prompt” in both summaries. No behavior or history change.

Suggested bucket: other, specification discrepancy only.

Confidence: confirmed by source, actual rendering follows detail.

Possible cover: R-765KA permits ordinary compression, but this exception changes the decision on the very adjacency
condition introduced.

Proposed drop: none
