# A tall question can leave no transcript visible in the narrowest pane

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

Likely, based on source inspection. With large text and a long form the conversation the user needs to answer can
disappear entirely.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-2/l6` at `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1235`.

Under crates/gui/farhelm-gui/src/direct_agent/, tests.rs:7915–7929 models a 320×420 pane. At 28 points stacked settings
take 14 + ceil(27×1.4) + 6 = 58px (view/prompt_strip.rs:239–246,345–349), plus 6px standalone padding
(view.rs:10188–10197). view/question_dock.rs:69,1235–1244 gives a long form up to 84% of 362, leaving only 52px after
padding. view.rs:8303–8322 wraps the 180px minimum label and Stop turn/Minimize controls
(view/question_dock.rs:1111–1168) onto two rows with 19px extra spacing. This exceeds the remainder. The transcript has
zero minimum with no permission request (view.rs:10204–10209,10385–10399). tests/questions.rs:1790–1810 checks only dock
< pane, never positive transcript height or the narrow, short and zoomed combination with settings. Budget for actual
activity controls and standalone spacing before capping the dock. Verify the transcript stop retains visible content.

Suggested bucket: other, constrained layout. The old layout also risked this, but this change explicitly recalculates
the cap and adds a taller strip.

Confidence: likely, actual flex sizing and button wrapping not observed.

Possible cover: R-YC4WY and R-F20D9 require part of the transcript in view.

Proposed drop: none
