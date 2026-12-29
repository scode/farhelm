# Open launcher can reopen the prior form when the click starts just after the new notice appears

Reviewed commit: 7cf6c8749190c6792363311f245d13c11e20da52

## TLDR

A fresh click on a new failure can open the previous session's form instead.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review launch/l1 at `crates/gui/farhelm-gui/src/main_view.rs:774`.

Source confirms the timing premise. vendor/gpui/src/window.rs:2381-2418 drains callbacks before drawing and presenting
the new notice. Its callback registered during that draw runs next frame. main_view.rs:760-779 saves the old form and
falls back to it whenever the new form fails shown_before_press. If mouse-down occurs after the new notice is presented
but before its callback, prompt.rs:1507-1509,1549-1555 and focus.rs:428-438 reject the new snapshot even after the
callback because its mark includes that mouse-down. The old snapshot passes and launcher/launch.rs:1794-1805,1826-1852
opens the old waiting form. R-G2CDR requires the form on screen at press. The held-click test begins before the new
notice is drawn. Distinguish a press already in progress at the change of form from a fresh press during the
presentation wait. Only allow fallback for the former. Synthesis confirms pointer delivery.
vendor/gpui/src/window.rs:3427-3432 schedules the callback for another frame.
vendor/gpui/src/elements/div.rs:3142-3168,3284-3320 retains the down and calls the hovered button on release.
crates/gui/farhelm-gui/src/focus.rs:1530-1545,544-555,586-590 records the primary press and sets releasing before
bubbling. components/mod.rs:562-572 forwards this ordinary click. A redraw reuses the same new ID snapshot
(prompt.rs:1543-1548). launcher/replace_with_tests.rs:2407-2456,2474-2484 covers a down before replacement, never
between presentation and callback. See CONTRACT/launcher-flow.md:615-625.

Reviewer priority — other. A wrong form opens and requires another launch action. No automatic deletion established.
Confidence: confirmed by source, no execution.
