# The test for saved terminal colors cannot notice a missing color

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A test meant to guard saved terminal colors would still pass if a color were left out of the list it guards. Nothing is
wrong for users today.

## Details

Bucket: `other`. A test gap with no current effect; the table is complete today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-terminal-emulator/src/snapshot/v1/wire.rs:805-820`, `every_named_color_round_trips`.

The test loops over `NAMED_COLORS` and round-trips each entry. Its doc says "a duplicate or missing slot would turn one
color into another, or fail to decode". A duplicate slot fails it, but a `NamedColor` variant absent from the table is
never visited.

An absent variant would panic in `named_slot` (`.expect("NAMED_COLORS lists every named color")`) while encoding a cell
or cursor fixup of that color. The supervisor catches encoder panics (`crates/farhelm-supervisor/src/hosts/terminal.rs`,
`start_encode`'s `catch_unwind`) and then has no new snapshot for that terminal. Today the table is complete: 29 entries
for the 16 ANSI colors, foreground, background, cursor, 8 dim colors, and bright and dim foreground. The gap matters
when `alacritty_terminal` or `vte` is upgraded and adds a variant.

Fix: make `named_slot` an exhaustive match, so that a new variant fails to compile, or have the test match exhaustively.
The neighboring `every_flag_has_a_bit` does it right, comparing with `Flags::all()`.

Confidence: confirmed by source; nothing was executed.
