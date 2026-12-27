# The form summary omits the requirement to keep a hidden-answer warning visible beside Submit

Reviewed commit: 03639bf832dea144f7574c4cbbd17d4db79e3f32

## TLDR

The short specification permits a form where the escaped answer scrolls away and nothing by Submit tells the user to
check it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-1/f1` at `CONTRACT/direct-agents.md:510`.

Added range-end references. R-YC4WY summary at CONTRACT/direct-agents.md:76, detail at 514-516. R-YC4WY's summary
promises escaped plain text but omits both the raw editor exception and the pinned warning in
CONTRACT/direct-agents.md:510-517. A layout with a scrollable escaped answer and no fixed reminder would meet the
summary yet fail the detail when a long question scrolls the escaped copy away. See
crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:1579 and view/question_dock.rs:1732-1740. Amend the summary
to mention the raw answer, escaped copy and pinned warning. The implementation already supplies them.

Suggested bucket: other, specification mismatch only.

Confidence: confirmed by text comparison, no execution.

Possible cover: none

Proposed drop: none
