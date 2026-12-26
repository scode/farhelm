# The menu of number shortcuts for templates is cut off in a short window

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps Farhelm in a short window, such as half of a small screen. They open Templates and click a template's key
button. The menu lists "No shortcut" and ten numbers with two lines each, and it is taller than the window. Its end is
cut off, the mouse wheel does nothing, and nothing shows that more follows.

The numbers out of sight are the last ones, which are the most likely to be free. The arrow keys do reach them, but the
user cannot see which one is chosen.

## Details

Confidence: confirmed from source that the menu has no height limit and no scrolling. Its height is an estimate.

The menu is drawn at `crates/gui/farhelm-gui/src/templates/dialog.rs:1240-1300` with a fixed width and nothing else. Its
header and eleven items need about 575 to 600 px, and more when long template names wrap; a comment in
`templates/dialog_tests.rs` says "roughly 600 pixels tall". The smallest window Farhelm allows is 720x560 (`R-A373P`). A
menu that is too tall is moved to the top of the window and the rest runs off the bottom
(`crates/gui/farhelm-gui/src/layers.rs`, `popover_origin`). In the default 1100x760 window it fits.

Other long menus limit their height with `window_cap` and scroll: the session menu (`session_list/menu.rs:981`) and the
Help menu (`help_menu.rs:435`).

To verify: make the window 560 px tall and open a template's key menu.

Fix: the same limit and scrolling here, with the focused item scrolled into view.

Bucket: `other`. It happens only in windows shorter than the default.

Coverage: none found. The filter "Dialog explanations out of view but reachable by scrolling" does not fit, because this
menu cannot be scrolled and what is hidden is a choice.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
