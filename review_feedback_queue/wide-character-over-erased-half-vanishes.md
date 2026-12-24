# A wide character printed over the leftover half of an erased one disappears

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a program erases just the left half of a double-width character (Chinese, Japanese or Korean text, or an emoji) and
then prints another double-width character in the same place, the new character is shown as a blank. It is also missing
from scrollback and copied text until the program redraws it. Other terminals show the new character.

## Details

Bucket: `other`. One character is missing until the program redraws it, and no supported agent was shown to send this
sequence. The missing text also affects scrollback and copied text.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `terminal-emulator-1/f1`, `terminal-emulator-3/f1`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: No cover. `R-PT2FR` accepts only "deleting or inserting characters starting at a wide
character's spacer column (DCH or ICH)" and calls its list the whole set, so the erase routes here are outside it.

Location: `vendor/alacritty_terminal/src/term/mod.rs:1306`

Supported by source, not executed. `erase_chars` (`vendor/alacritty_terminal/src/term/mod.rs:2002-2018`) and
`clear_line` Left (`mod.rs:2118-2137`) replace cells without looking at the other half of a wide pair, so erasing just
the lead cell leaves an orphan `WIDE_CHAR_SPACER` at col+1. Printing a wide character at col (`mod.rs:1600-1612`) then
does: `write_at_cursor`(base) at col, whose old cell carries no wide flag, so the orphan at col+1 is left alone; cursor
+= 1; `write_at_cursor`(' ') with the spacer flag. That second write sees the orphan `WIDE_CHAR_SPACER`, takes the
`else if point.column > 0` branch (`mod.rs:1306-1310`) and calls `clear_wide` on col, the character just written: c
becomes ' ' and `WIDE_CHAR` is removed. The cursor still advances two columns. The wide-character path is upstream
behavior, but Farhelm's own selector patch repeats it: `input_emoji_selector` sets `WIDE_CHAR` on the base and then
writes the spacer the same way (patch lines 838-850, `mod.rs` `input_emoji_selector`), so U+2764 followed by FE0F over
an orphan spacer blanks the heart, and FE0F is then pushed onto the blank.

Sequence: print a wide character at column c, move back to c, CSI 1 X (or CSI 1 K with the cursor on c), print another
wide character at c.

How to verify: an emulator test feeding that sequence and asserting the lead cell holds the second character.

Fix: when the spacer of a pair is being written, do not clear the preceding lead (or drop the orphan flag at col+1
before writing the base); alternatively make the erases clear both halves of a split pair.

Reviewer's suggested bucket: other. A display and copied-text error needing an uncommon erase of exactly half a pair; no
shipped agent was shown to emit it. Confidence: confirmed by source reading; which real programs reach it is not
established.

R-CAP7W (full fidelity) is the governing promise. `vendor/README.md` does not mention orphaned halves;
`snapshot/v1/paint.rs:39` mentions that halves can be left alone by an erase.

Possible cover: `CONTRACT/terminal-core.md` R-PT2FR accepts only 'deleting or inserting characters starting at a wide
character's spacer column (DCH or ICH)' and says 'The list is the whole set of accepted divergences, not examples.' The
erase routes here (ECH, EL to the left) are not on that list, so the rule does not cover this.

Every live feed reaches this code through `crates/farhelm-terminal-emulator/src/queries.rs:297` (`input`). The insert
and delete paths (`mod.rs:1670-1695`, `2021-2047`) also overwrite only the cells in range. In the selector path,
`input_emoji_selector` sets `WIDE_CHAR` on the base at `mod.rs:1208` and writes the spacer at `1211-1214`, so a digit,
`#` or a heart is blanked and the selector is pushed on the blank cell. After the loss a fresh spacer is written at the
next column, so the orphan persists and printing the character again there loses it the same way.

Another way to fix it is to take the `clear_wide` branch only for a cell that is a `WIDE_CHAR_SPACER`, and only when the
cell before it is a lead other than the one being written. A fix changes how a version 1 snapshot stream replays, so
replay must keep the old behavior or be shown not to depend on it. To verify, feed the sequence to an `Emulator` and
read `screen_text`.
