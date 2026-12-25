# The terminal's cursor cannot be seen in a program with a light background

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a shell tab, someone opens an editor with a light color scheme and starts inserting text, where the cursor becomes a
thin bar. Farhelm draws the cursor white whatever is behind it, so a one-pixel white bar on a white page cannot be seen.
The same goes for an underline cursor and for the outline shown when the terminal is not focused.

## Details

Confidence: confirmed from source, not observed on screen. Suggested bucket: `other`. It needs a program with a light
background, but then it lasts the whole time.

`paint_cursor` (`crates/gui/farhelm-gui/src/terminal.rs:1429-1463`) uses `TERMINAL.cursor` (`0xffffff`,
`crates/gui/farhelm-gui/src/theme.rs:484`) for every shape and state. Bars and underlines are one pixel wide. Cell
backgrounds, and the default background after a program's OSC 11, are painted in the program's own colors. A focused
block cursor over a blank light cell disappears as well; over a character it shows only through the character's changed
color.

To verify: run an editor with a light scheme in a shell tab and enter insert mode.

Fix: compare the cursor's color with the background of the cell it covers and use a dark one, or the inverse, when the
contrast is too low.

The hovered link's underline has a weaker form of this: it uses the terminal's default foreground, white unless the
program set another (`paint_link_underline`, `terminal.rs:1290-1305`).

Possible cover: R-GC548 (`CONTRACT/terminal-core.md`) says the cursor "is drawn in the theme's color even when a program
sets its own cursor color". It gives no reason and does not speak of light backgrounds.

This came from the whole-product user-experience review, by source reading only.
