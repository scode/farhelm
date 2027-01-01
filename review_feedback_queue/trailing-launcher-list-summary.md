# Launcher list summaries omit reopening and caret rules and overpromise preservation after switching apps

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

An implementation following the summaries could ignore Enter after Escape or move the caret and still appear compliant.

## Details

Review report launcher-1/l1 on ab116ceb61b7f359676265d532a1c82ba0420669

R-A5CD9 at CONTRACT/checkouts.md:40–42 lists click and arrows but 357–362 also requires focus, typing and Enter, with no
automatic choice on reopening. The launcher actually reopens on Enter at
crates/gui/farhelm-gui/src/launcher/view/checkout.rs:891–896. R-NE0C2 at CONTRACT/launcher-flow.md:89–90 also leaves
preservation of the click position, text and filter to detail (see Closing the folder dropdown). A handler that reset
the caret to the end on click would insert the next character in the wrong place while satisfying both summaries.
Include these constraints and return to a different control in both summaries, keeping details consistent.

Suggested bucket: other, specification maintenance. Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none

Revision reason: the same commit edits two more summaries with the same focus boundary.
CONTRACT/launcher-composer.md:57–59 and :119–121 promise unconditional retention on return. R-D5KC3 at :296–297 and
R-9TKH5 at :574–575 require closure on return to another control and preserve ordinary updates. Returning with focus
moved to Name without clicking would wrongly keep Search results open under the summary alone. Qualify both with return
to the same control and normal updates while away.
