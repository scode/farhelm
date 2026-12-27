# New approval line labels use index-derived element IDs despite the GUI rule

Reviewed commit: d772fa9d8995110fc35c75e33432d5a10b8346b1

## TLDR

New screen-reader labels are identified by their positions. No current state mix-up demonstrated because a pending
approval's text is fixed.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/l5` at `crates/gui/farhelm-gui/src/approvals/card.rs:845`.

crates/gui/farhelm-gui/src/approvals/card.rs:843-849 enumerates lines and appends their index to the existing positional
box identifier at :791. crates/gui/farhelm-gui/INTERNALS.md R-SAMRN explicitly prohibits IDs derived from indices. The
card test also expects positional IDs. Use approval ID, semantic box key and a stable source-line identity, or expressly
document immutable source offsets as an exception. Source only.

Suggested bucket: other, rule compliance only.

Confidence: confirmed.

Possible cover: R-SAMRN has no immutable text exception.

Proposed drop: none.
