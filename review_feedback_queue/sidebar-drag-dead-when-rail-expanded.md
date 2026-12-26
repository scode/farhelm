# With host names showing, a drag can save a new width without moving the sidebar edge

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In an 800 px window with the default sidebar width and host names showing, drag the divider 50 px to the left. The edge
stays put. Hide the host names and the session list is 50 px narrower than it was before the drag.

## Details

The window now limits the width used to start a drag or a keyboard step. The extra 164 px for host names still count
only toward the displayed width. In `crates/gui/farhelm-gui/src/sidebar.rs`, `shown_width` has 478 px to work with in
this example. Both 396 + 164 and 346 + 164 exceed that, so the sidebar shows 478 px either way. Pressing Left on the
divider has the same problem in 10 px steps.

The remaining question is whether dragging or stepping should move the visible edge immediately when the window leaves
room for only part of the expanded navigation rail. The stored width is independent of expansion (R-629FX). Changing how
the gesture maps to that width needs a separate decision.

With the default width this starts below 882 px. At 800 px, 82 px of leftward travel disappear. At 720 px, even the
narrowest setting plus 164 px exceeds the 398 px available, so the edge cannot move at all.

One option is to start from the setting that matches the drawn edge. A smaller change would skip saving a gesture that
had no visible effect.

Suggested bucket: `other`. It needs an expanded rail and a narrow window. Double-click resets the width. The original
whole-product user experience review confirmed this from source and arithmetic.
