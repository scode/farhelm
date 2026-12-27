# Approval cards give an exact-sounding but incorrect hidden character count on mixed-width paths

Reviewed commit: 8ae8a4c0ef81e14d6984924d83bf907e9284a46d

## TLDR

A long folder with both wide and narrow characters can have more or fewer characters left to read than the card and
screen reader say.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-1/l2` at `crates/gui/farhelm-gui/src/approvals/card.rs:565`.

Corrected the contract line at range end. Source analysis only. CONTRACT/agent-cli-approvals.md:477 (R-NXJE0) requires
how many characters remain. crates/gui/farhelm-gui/src/approvals/card.rs:561-572,596-611 divides the remaining width by
the entire string's average character width. A wide prefix with a narrow suffix necessarily undercounts a sufficiently
long suffix, and vice versa. components/more_mark.rs:53-64 gives that estimate as a character count even in the tooltip.
Compare rendered character boundaries to the clip in region_tests.rs:2395-2429 with mixed widths. The current folder at
2402 uses repeated f and the oracle also assumes constant width. Count by shaped text positions at the right edge or
explicitly agree an approximate contract and label the estimate.

Suggested bucket: other, the overflow indication and scrolling still work.

Confidence: confirmed by source, no execution.

Possible cover: none, the implementation comment acknowledges approximation but R-NXJE0 does not.

Proposed drop: none
