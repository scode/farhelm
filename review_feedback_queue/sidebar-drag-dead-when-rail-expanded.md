# In a narrow window with the rail expanded, the sidebar's edge ignores drags but saves them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps Farhelm at 800 pixels beside a browser with the host names showing. They grab the sidebar's edge to give
the terminal more room and drag left. Nothing moves for the first 82 pixels, so they give up. At the minimum window
width of 720 the edge does not move at all. Every attempt is still saved, and so is every press of Left or Right on the
edge. Later, once the rail is collapsed or the window widened, the session list is much narrower than before for no
reason they can recall.

## Details

`shown_width` (`crates/gui/farhelm-gui/src/sidebar.rs:112`) gives the larger of the stored width and the smaller of the
stored width plus 164 and the window's width less 322, while the rail is expanded. Whenever the window caps the sum, the
result does not depend on the stored width. At 720 pixels every stored width from 296 to 398 is shown as 398. At 800
every one from 314 to 478 is shown as 478. For the default width of 396 the dead stretch begins below a window width of
882. `Sidebar::drag` (line 214) and `Sidebar::step` (line 250) change and write the stored width by the pointer's travel
or by 10 pixels, whatever is shown. The module documentation promises that the edge follows the pointer "while there is
room" and does not discuss the other case.

Verify: `shown_width(296, true, 720)` and `shown_width(396, true, 720)` are both 398. The one test that drags with the
rail expanded uses a roomy window.

Fix: while the window caps the width, start the drag or step from the stored width that matches the shown edge, so the
edge moves at once. Not saving a gesture that changed nothing on screen would be the smaller step.

Suggested bucket: `other`. It needs an expanded rail and a narrow window, and a double-click on the edge resets the
width. Confidence: confirmed from source and arithmetic; not executed.

Possible cover: R-629FX, R-WDYX3 and R-VJJZA (`CONTRACT/desktop-chrome-and-ui.md`) specify that the stored width is
independent of the expansion. None mentions a drag with no visible result.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
