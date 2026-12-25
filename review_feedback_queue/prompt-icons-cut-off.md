# Icons in shell prompts and file listings are cut off on the right

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user whose shell prompt or file listing shows icons (starship, powerlevel10k, `eza --icons`) opens a shell tab. The
folder, home, clock and git icons are sliced off on the right, even when an empty cell follows. The terminal font cannot
be changed, so there is no way out in the app.

## Details

Confidence: confirmed from the code and the bundled Regular font's own tables, not observed on screen. The other three
faces were not measured. Suggested bucket: `other`, cosmetic but permanent for people with icon prompts.

The bundled font is the "JetBrainsMono Nerd Font" variant (`crates/gui/farhelm-gui/src/assets.rs:136-157`), whose icons
are wider than one cell. A cell is 600 units wide. The ink of the folder icon U+F07B reaches 924, home U+F015 1041,
clock U+F017 923, GitHub U+F09B 894, git U+E702 789, branch U+F418 751 and file U+F15B 692. So 13 to 42 percent of these
icons is cut. The powerline separators fit.

The supervisor sends each non-ASCII cell as a run of its own, one cell wide for these characters
(`crates/farhelm-supervisor/src/grid_output.rs:203-247`). `paint_rows`
(`crates/gui/farhelm-gui/src/terminal.rs:1354-1378`) clips such a run to its cell: "other text is clipped to its own
box". The clip exists so that a fallback glyph cannot disturb later columns, but it also catches the app's own font.

To verify: print U+F07B followed by a space in a shell tab.

Fix: let a private-use icon followed by a blank cell draw into that cell, as other terminals do, or scale it to its
cell, or bundle the single-width "Nerd Font Mono" faces.

Possible cover: none. R-PT2FR (`CONTRACT/terminal-core.md`) says that its list "is the whole set of accepted
divergences, not examples", and cut icons are not on it.

This came from the whole-product user-experience review, by source reading only.
