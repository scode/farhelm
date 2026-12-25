# In a small window, an open session's toolbar loses buttons and terminal tabs

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user makes the Farhelm window small to sit beside another one. At the smallest size Farhelm allows, the buttons at the
right end of the open session's toolbar are cut off by the window's edge, Delete first. In a window 900 pixels wide with
a tunnel open, the strip of terminal tabs gets no room at all, and the tunnel's label runs under the text size buttons.
Nothing shows that anything is missing.

## Details

Bucket: `other`. The session's menu in the sidebar still has the actions, and shortcuts still switch tabs. `high` is
defensible, because an allowed window size hides main controls and open terminals.

The default sidebar is 396 pixels wide (`crates/gui/farhelm-gui/src/theme.rs:654`) and the smallest window is 720 by 560
(R-A373P), which leaves about 324 pixels for the pane; `MAIN_PANE_MIN_WIDTH` is 320
(`crates/gui/farhelm-gui/src/sidebar.rs:98`). In `crates/gui/farhelm-gui/src/session_pane/header/fit.rs`, the space left
for the tab strip is floored at zero (line 245), and the module's documentation says that "a pane too narrow even for
the condensed actions still clips them at the right" (line 50).

The layout test `a_pill_at_650_pixels_condenses_the_actions_beside_it` (`session_pane/header_tests.rs`) expects a
154-pixel tunnel label and a strip under 112 pixels in a 650-pixel pane. That puts the condensed actions at about 356
pixels or more. They don't fit in 324, and with the label they don't fit in the 504-pixel pane of a 900-pixel window.

R-C4V0D says that panes narrower than 650 pixels may clip the top row. It gives no reason, so it describes the behavior
without accepting the loss. R-A373P's reason for the minimum size is that the sidebar and the main pane still fit side
by side, which isn't true of this row.

A fix: below the condensed width, fold the session actions into one menu and always keep a button that lists the tabs,
or raise the minimum window size. Verify with screenshots at 720 and at 900 pixels, the second with a tunnel.
Confidence: confirmed from source and test assertions; the width at which each button is cut was not measured.

This came from the whole-product user-experience review. It was read from source and not reproduced.
