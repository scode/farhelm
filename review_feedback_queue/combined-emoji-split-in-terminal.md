# Emoji made of several parts show as separate pieces in terminals and push the rest of the row out of line

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent shows a commit message or a README with a thumbs-up in a skin tone. The user sees a thumbs-up and a separate
color swatch. A woman technologist shows as a woman and a laptop, and a flag shows as two letters. Programs usually
count such an emoji as two columns, while Farhelm's terminal uses four or more for joined and skin-tone ones. In a table
or a box, the border on that row is pushed to the right, and later partial redraws can leave stray characters.

## Details

Confidence: confirmed from source for the split and the column count. The misalignment is likely; how each supported
agent counts these emoji was not checked. Suggested bucket: `other`. It is cosmetic, limited to rows with such emoji,
and some other terminals do the same.

`Term::input` (`vendor/alacritty_terminal/src/term/mod.rs:1502` and following) gives cells to each character by its own
width and attaches only zero-width characters to the previous cell. The joiner U+200D attaches to the first emoji, and
the next emoji then starts a new two-column cell. A skin tone modifier is wide by itself. A flag is two one-column
letters, so its width agrees but it is still drawn in two parts.

The window cannot join them again. The supervisor sends every non-ASCII cell as a run of its own
(`crates/farhelm-supervisor/src/grid_output.rs:225-247`), and each run is shaped alone (`shape`,
`crates/gui/farhelm-gui/src/terminal.rs:1100-1140`).

The same kind of misalignment was fixed for emoji with a variation selector (R-GPT7A). A program that asks whether the
terminal groups such sequences (DEC mode 2027) is told that the mode is not recognized, so it can adapt.

To verify: print a thumbs-up with a skin tone followed by `|` and compare the column with a plain thumbs-up.

Fix: treat joined, modifier and flag sequences as one two-column cell, as was done for selectors, keeping the snapshot
format's older replay behavior. This changes a vendored crate and its patch file.

Possible cover: R-GPT7A (`crates/farhelm-terminal-emulator/CONTRACT.md`) covers variation selectors only.
`vendor/README.md` says that the patch is not a general grapheme engine, which states a scope and gives no reason.
R-PT2FR accepts some wide-character edge cases by name, not this one, and says its list is complete.

This came from the whole-product user-experience review, by source reading only.
