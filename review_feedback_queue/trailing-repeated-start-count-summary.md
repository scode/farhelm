# GUI work summary omits how to count repeated starts and where to put their outcomes

Reviewed commit: b359d2984b8e09a5a88ee5123555a6b15c63d660

## TLDR

Following the GUI summary alone could make a repeated tool report look like a second command or place its failure on the
wrong work row.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-2/f2` at `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:70`.

crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:70–76 specifies live counts and Tool details but never says which
reports count or where. R-F20D9 detail at :544–549 requires distinct calls counted at their first appearance with their
latest outcome. A command reported again across a steering prompt and then failed distinguishes counting each group
independently from the required behavior. Compare transcript/work.rs:258–268,1140–1152. Add the repeat rule or a
specific pointer to that case to the summary per .agents/spec-compliance-review.md:289–294.

Suggested bucket: other, spec consistency.

Confidence: confirmed by text comparison, no runtime claim.

Possible cover: work-1/f1 concerns a different summary and different omissions. The GUI summary likewise limits grouping
to a turn whereas :559–561 covers work outside any known turn. Coordinate that wording with work-1/f1.

Proposed drop: none
