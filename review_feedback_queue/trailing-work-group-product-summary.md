# Product summary leaves out grouping outside a known turn and the closed row’s failure count

Reviewed commit: b359d2984b8e09a5a88ee5123555a6b15c63d660

## TLDR

Someone implementing only the product summary could leave loaded work spread over many rows or hide a failed command
behind a duration.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-1/f1` at `CONTRACT/direct-agents.md:38`.

R-P2FZ3 at CONTRACT/direct-agents.md:38–45 requires folding stretches “in a turn” and permits a single timed group to
read simply Worked for 48s. Lines 199–207 require every stretch and a visible amber failure count. A loaded thought and
call before the first turn, or one failed command in a timed normal turn, distinguish these requirements. The GUI
contract at crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:533–560 explicitly covers both. Bring the product
summary in line with the detail by including work outside known turns and requiring the failure count even after
settlement. Preserve the form exception. This is a summary defect under .agents/spec-compliance-review.md, Checks beyond
the verdicts.

Suggested bucket: other, spec only.

Confidence: confirmed by text comparison, no runtime claim.

Possible cover: R-F20D9 protects the current implementation.

Proposed drop: none.
