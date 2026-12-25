# Dimmed terminal text is hard to read, and the terminal's colors cannot be changed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Shells and editors commonly print suggestions, comments and hints in the terminal color called bright black. In Farhelm
that is a mid gray on a dark gray ground, well below the usual contrast for readable text. A user who needs more
contrast cannot read it comfortably. Farhelm has no setting for terminal colors, and choosing Light or Dark does not
change them.

## Details

Confidence: the colors are confirmed from source and the ratio is calculated. How often common agents use this color was
not checked. Suggested bucket: `other`. The text is visible, and these are another terminal's defaults, so some users
know the look.

`TERMINAL.ansi[8]` is `0x666666` and the background is `0x282c34` (`crates/gui/farhelm-gui/src/theme.rs:482-505`). By
the WCAG formula that is about 2.4 to 1, where 4.5 to 1 is the usual minimum for body text. `TERMINAL` is one constant
for both appearances. No minimum-contrast adjustment or color setting was found.

To verify: print text with `ESC [ 90 m` in a session.

Fix: apply a minimum contrast when foreground colors are painted, perhaps as a setting, or raise this one color.

Possible cover: R-J1KKS (`CONTRACT/terminal-core.md`) says that the default palette, foreground and background are
Ghostty's defaults. That settles which palette is used. Its detail section gives no reason and does not mention
contrast. If triage reads it as deciding this, what remains is the missing setting.

This came from the whole-product user-experience review, by source reading only.
