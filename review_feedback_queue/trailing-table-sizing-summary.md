# The sizing summaries omit the limits and live timing rules needed to implement their details

Reviewed commit: e53c5b11c08aff30e3e0a36b32a9efc28c56871c

## TLDR

A maintainer following only the summaries could increase live work or make tables jump on every arriving row while still
satisfying those summaries.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/f7` at `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:50`.

Correcting the summary location to lines 50-52 and adding CONTRACT/direct-agents.md:107-117,791-796 for the second rule.
R-9AFFA in crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md says to bound sizing evidence and rescoring, but a
finite limit of 256 rows or 128 KiB would violate lines 481-488 (128 rows, 64 KiB and 4096 bytes per cell). R-PW8TS in
CONTRACT/direct-agents.md says first complete rows and material improvement, but taking five rows to set minimums or
moving for every material gain does not meet the detail's first three and increasingly infrequent moves. Name the
limits, sampling window and batch/cooldown requirement in the summaries or explicitly route to their governing cases per
.agents/spec-compliance-review.md, Checks beyond the verdicts.

Suggested bucket: other, specification consistency.

Confidence: confirmed from text.

Possible cover: none

Proposed drop: none
