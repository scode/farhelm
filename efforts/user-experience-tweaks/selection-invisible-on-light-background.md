# Selected text on a white or reversed background shows no highlight

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some terminal text is drawn dark on white: a pager's status line, an editor's title bar, a chosen menu row, or a whole
program with a light theme. When the user drags across it to copy, no highlight appears. The text is copied, but they
cannot see where the selection starts or ends, and nothing else confirms the copy.

## Details

`paint_selection` (`crates/gui/farhelm-gui/src/terminal.rs:1310-1324`) fills each selected stretch with the terminal's
foreground color at 30% opacity (`SELECTION_ALPHA`, 340). That foreground is pure white (`theme.rs:483`). Reversed text
uses the same white as its background (`ink`, `crates/gui/farhelm-grid-model/src/colors.rs:156`). White over white stays
white, and dark letters under it only turn grayer.

The underline of a hovered link has the same weakness, because it is drawn in the default foreground
(`terminal.rs:1291-1303`).

Fix: choose the overlay for each cell from the lightness of its background, dark over light cells and light over dark
ones, or swap the selected cells' colors. Do the same for the underline.

Confidence: confirmed from source by the colors; not looked at on screen.

Suggested bucket: `other`. The copy works, and most terminal text is light on dark.

Possible cover: none. R-J1KKS fixes the default palette and does not mention the highlight.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.
