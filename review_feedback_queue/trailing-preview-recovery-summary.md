# Preview rule summary permits omitting the recovery advice required for a dismissed preview

Reviewed commit: 35cb161c923091b0d0fe80f3b5e1b6c1c63bd726

## TLDR

A change following the short rule could leave users without instructions for getting the preview back.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `tables-1/f8` at `CONTRACT/terminal-links.md:74`.

R-7RPY1 at CONTRACT/terminal-links.md:74-76 only limits when the explanation can advise enlarging. A refusal saying only
that the preview was dismissed meets that summary but violates lines 310-312 requiring moving the pointer and hovering
again. Include that action and the repeated size refusal case in the summary. The shipped wording at
crates/gui/farhelm-gui/src/terminal/disclosure.rs:126-136 already supplies the advice.

Suggested bucket: other, contract summary only.

Confidence: confirmed by text.

Possible cover: none

Proposed drop: none
