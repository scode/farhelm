# A wheel turn can move a Shift drag onto another row but leave the old marks until release

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Start a Shift drag within one row and scroll the list beneath it. The selected sessions can change for the first time as
the mouse button is released.

## Details

### Source from `tabs/l6`

Change under review: 89125b00bbba6c6bfe00066e4fbd432cdc496782 (incomplete fix, first-endpoint gate predates the change)

Location: `crates/gui/farhelm-gui/src/session_list/pin_drag.rs:1555`

Under crates/gui/farhelm-gui/src/session_list/ trace a horizontal movement of more than four pixels within a middle row,
away from edge scrolling (pin_drag.rs:126,286-289,1506-1523). It travels far enough but leaves end unset because the
target is the source. Scroll one row without further motion. hold.rs:303-309 clears only the visited rows.
pin_drag.rs:321-338 and ../session_list.rs:1061-1066 skip layout sampling with no end, as does pin_drag.rs:1552-1562.
Only release at 1285-1316 samples the new row and replaces the marks. R-AE8SZ in CONTRACT/session-list.md:352-360 does
not exempt first visits. Check against shift_drag_tests.rs:211-239, where movement to s04 already sets end before any
wheel input. Include a traveled Shift gesture in both layout gates, leaving untraveled clicks alone.

Suggested bucket: other, misleading preview without automatic action.

Confidence: confirmed by source for wheel input without another movement event. Repeated platform moves can mask this.
No runtime observation.

Possible cover: none

Proposed drop: none
