# Deleting more characters than remain on the line also erases text before the cursor

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a program tells the terminal to delete characters from the cursor onward and gives a number larger than what is
left on the line, Farhelm also wipes characters before the cursor. The text stays missing from the screen, scrollback
and copied text until the program redraws it.

## Details

Bucket: `other`. Visible text is wiped until a redraw, but only for a count larger than what is left on the line, and no
supported agent was shown to send one.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-3/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `R-PT2FR`'s list, which it calls complete, accepts character deletion only when
it starts at a wide character's spacer column.

Location: `vendor/alacritty_terminal/src/term/mod.rs:2043`

Supported by source, not executed. `delete_chars` (`vendor/alacritty_terminal/src/term/mod.rs:2021-2047`) limits count
to the number of columns, not to the columns from the cursor to the edge. It moves the tail left and then clears
row[columns - count..]. That start is right of or at the cursor only while cursor column + count <= columns. Past that,
columns - count lies left of the cursor, and cursor column + count - columns cells before the cursor are blanked with
the current background. By contrast `insert_blank` limits its count to columns - cursor column (`mod.rs:1670` onward)
and `erase_chars` limits its end to the row (`mod.rs:2002` onward).

Route: CSI Ps P, dispatched at `vendor/vte/src/ansi.rs:1767` with the program's number and forwarded unchanged by
`crates/farhelm-terminal-emulator/src/queries.rs:336`. Example: ten columns holding abcdefghij, cursor on i, CSI 5 P.
Only i and j should go; f, g and h go too.

This is upstream code the Farhelm patch does not change, and `vendor/README.md` does not mention it. It reaches users
through Farhelm's emulator, whose README records fix other cursor and erase defects of this kind.

Test gap: `short_scripts` (`tests/snapshot.rs:1632`) and the fuzz list (`tests/snapshot_fuzz.rs:27`) send CSI 3 P, but
compare a restored terminal with the original or look for panics, so both sides share the error and nothing notices.

How to verify: a vendored test with the example above, asserting row text abcdefgh and two blanks.

Fix: limit count to columns - cursor column.

Reviewer's suggested bucket: other. It loses visible text, but only for an over-large count; no supported agent was
shown to send one. Confidence: confirmed by source; which programs reach it is not established.

Possible cover: none. R-PT2FR's list, which it calls complete, accepts DCH only when it starts at a wide character's
spacer column. R-CAP7W (full fidelity) governs.
