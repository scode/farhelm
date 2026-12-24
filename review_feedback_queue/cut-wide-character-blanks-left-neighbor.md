# Overwriting a wide character cut at the right edge also blanks the character to its left

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a full-screen program's window is narrowed so that a double-width character is cut at the right edge, or an insert
pushes one half off the row, the next character written in the last column also erases the character just before it.

## Details

Bucket: `other`. One screen cell is wrong until the next full redraw.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-PT2FR` accepts inserting characters only when the insert starts at a wide character's
spacer column. That covers part of the insert route and nothing of the resize route.

Location: `vendor/alacritty_terminal/src/term/mod.rs:1304`

Supported by source, not executed. In `write_at_cursor` (`vendor/alacritty_terminal/src/term/mod.rs:1300-1311`) the
branch is
`if wide && point.column < self.last_column() { drop the spacer flag to the right } else if point.column > 0 { clear_wide(point.column - 1) }`.
The else arm is meant for a target that is a spacer, whose lead is one column to the left. It is also taken when the
target is itself a `WIDE_CHAR` lead in the last column, which has no spacer to its right. `clear_wide` then sets the
cell at column - 1 to a blank and drops its combining marks, although that cell has nothing to do with the pair.

Routes to a lead in the last column: (a) a narrowing resize of the alternate screen, which does not reflow:
`Term::resize` passes reflow = !`is_alt` (`mod.rs:756-758`), and `shrink_columns` then pushes the split row as it is
(`vendor/alacritty_terminal/src/grid/resize.rs`, the `_` arm after row.shrink), so the lead stays and its spacer is cut
off; (b) `insert_blank` (`mod.rs:1670-1695`) or insert mode shifting a pair so that only its lead stays on the row. A
program that then writes the row left to right without erasing it first loses the second-to-last character. A program
that clears the screen or the line first (ED or EL) is not affected, because an erased cell carries no wide flag.

This is upstream logic that Farhelm's patch touches (the `clear_wide` call goes through ExtraStorage) but does not
change. The same function also blanks a new wide character written over a stale spacer; that is a different cause. Here
the overwritten cell is a lead without a spacer.

How to verify: on the alternate screen, 6 columns, put a wide character in columns 5 and 6, resize to 5 columns, write
`d` in column 4 and `e` in column 5; column 4 reads blank instead of `d`.

Fix: take the `clear_wide` arm only when the target cell has `WIDE_CHAR_SPACER`.

Reviewer's suggested bucket: other. The damage is one screen cell, repaired by the next full redraw. Confidence:
confirmed by source reading; whether a supported agent repaints after a resize without clearing first is not
established.

R-CAP7W (full fidelity) is the governing promise. `vendor/README.md` does not mention this.

Possible cover: `CONTRACT/terminal-core.md` R-PT2FR accepts only 'deleting or inserting characters starting at a wide
character's spacer column (DCH or ICH)' and says 'The list is the whole set of accepted divergences, not examples.'
Route (a), the resize, is not on that list. Route (b) is covered only when the insert starts at a spacer column; an
insert further left that pushes a pair off the edge is not.
