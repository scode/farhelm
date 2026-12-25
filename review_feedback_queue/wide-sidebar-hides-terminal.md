# A widened sidebar pushes most of the terminal out of a smaller window

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a large monitor a user drags the sidebar to its widest to read long session titles. Later they tile Farhelm to half
of a laptop screen, about 720 pixels. Only a strip of 64 pixels of the terminal is visible and the rest lies past the
window's right edge. Scrolling sideways would reveal it, but nothing shows that, and a mouse with an ordinary wheel has
no evident way to do it. The terminal looks broken. Narrowing the sidebar repairs it, and then it is narrow on the big
screen too, because there is one stored width.

## Details

`shown_width` (`crates/gui/farhelm-gui/src/sidebar.rs:112`) returns the stored width unchanged while the navigation rail
is collapsed, however narrow the window is. The row that holds both panes scrolls sideways
(`crates/gui/farhelm-gui/src/main_view.rs:299`) and keeps the main pane at least 320 pixels wide (line 308), with no
scrollbar. The cut begins as soon as the window is narrower than the stored width plus 320. The test
`a_window_too_narrow_for_both_panes_scrolls_sideways` (`crates/gui/farhelm-gui/src/sidebar/tests.rs`) pins the 720 pixel
case.

Fix: while the window lacks room, draw the sidebar narrower, down to its 296 pixel minimum, and leave the stored width
alone. The rail's expansion already gives up its extra pixels that way. At the 720 pixel minimum window this always
leaves the main pane more than its floor.

Suggested bucket: `other`. It needs a widened sidebar and a narrow window, and dragging the edge recovers. Confidence:
confirmed from source; not observed running.

Possible cover: R-3WZ1J (`CONTRACT/desktop-chrome-and-ui.md`) says "The main pane keeps a 320px floor; a narrower window
scrolls horizontally." It does not say that the hidden terminal is accepted, or why.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
