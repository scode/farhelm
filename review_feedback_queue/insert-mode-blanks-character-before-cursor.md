# Insert mode on a line that ends in a wide character blanks the character before the cursor

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a program inserts text using the terminal's insert mode on a line whose last two columns hold a double-width
character, the character just left of the insertion point disappears.

## Details

Bucket: `other`. One character is lost from the display, and no supported agent was shown to use insert mode.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-3/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `R-PT2FR`'s complete list names character deletion and insertion at a spacer
column, not insert mode.

Location: `vendor/alacritty_terminal/src/term/mod.rs:1572`

Supported by source, not executed. In insert mode `Term::input` shifts the row right with swaps from the right edge
inward (`vendor/alacritty_terminal/src/term/mod.rs:1565-1575`). The swaps rotate the row, so the old last cell ends up
at the cursor, flags included. The code never clears it, relying on the write that follows. If that cell was a
`WIDE_CHAR_SPACER`, `write_at_cursor` (`mod.rs:1293-1315`) sees the spacer flag at the cursor and calls `clear_wide` on
column - 1, blanking a character unrelated to the pair. Example: four columns, a, b, then a wide character in columns 3
and 4; cursor on b; CSI 4 h; print x. After the shift the cell at the cursor is the old spacer, so a is blanked. A
width-2 print does the same when the number of columns from the cursor to the edge is odd.

Insert characters (CSI @) is not affected this way: `insert_blank` fills the opened cells with blanks
(`mod.rs:1670-1695`).

Two other defects sit in the same cleanup in `write_at_cursor`, with different triggers: a stale spacer right of a new
lead, and a lead without a spacer in the last column. Here the shift brings the stale flag to the cursor. Taking the
`clear_wide` branch only for a spacer, which fixes the lead without a spacer, does not cover this. Requiring also that
the cell to the left is a `WIDE_CHAR` would cover this example.

Test gap: the vendored insert-mode test (`mod.rs:4111-4120`) covers selector resizing, which does not shift. The
round-trip and fuzz lists do enter insert mode, but compare restored with original or look for panics.

How to verify: a vendored test with the example, asserting that the first cell still holds a.

Fix: blank the opened cells after the shift, as `insert_blank` does.

Upstream logic, not changed by Farhelm's patch.

Reviewer's suggested bucket: other. One character, and it needs insert mode plus a wide character at the right edge.
Confidence: confirmed by source; whether a supported agent uses insert mode is not established.

Possible cover: none. R-PT2FR's complete list names DCH and ICH at a spacer column, not insert mode.
