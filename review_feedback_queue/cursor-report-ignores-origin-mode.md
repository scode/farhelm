# The cursor position report ignores origin mode

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A program can switch the terminal to addressing rows relative to a scroll region. If it then asks where the cursor is,
Farhelm gives a row number that does not match the one the program must send to return there, so it can draw on the
wrong row.

## Details

Bucket: `other`. Text can land on the wrong row, but only for programs that combine origin mode with position queries,
and none was identified.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-1/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-terminal-emulator/src/queries.rs:390`

`device_status` answers DSR 6 with cursor.point.line + 1, both in the pending-wrap branch (`queries.rs:396-400`) and
through alacritty (`vendor/alacritty_terminal/src/term/mod.rs:1822-1826`). Neither looks at `TermMode::ORIGIN`. Cursor
addressing does: `Term::goto` adds `scroll_region.start` under ORIGIN (`term/mod.rs:1642-1650`). So with a region
starting at row 5 and origin mode on, CUP 1;1 puts the cursor on absolute row 5 and DSR 6 answers 5;1; sending CUP 5;1
back lands on absolute row 9. xterm reports the row relative to the top margin in origin mode (from the reviewer's
knowledge, not checked). The module's table and docs (`queries.rs:28`, 68-74) promise the answers are true of this
emulator and list the pending-wrap departure but not this one; R-C4TV8 has the same requirement. Verify: feed CSI 5;10
r, CSI ? 6 h, CSI 1;1 H, CSI 6 n and read the reply. Fix: subtract `scroll_region()`.start when ORIGIN is set, in both
branches.

Reviewer's suggested bucket: other. Few programs combine origin mode with position queries. Confidence: confirmed that
the report and the addressing disagree under origin mode; likely that the report is the side to change. DEC's VT510
manual says of origin mode that 'the starting point for line numbers depends on the current top margin setting'
(vt100.net, DECOM). Its cursor position report page does not mention margins or origin mode. xterm's source was not
consulted. `tests/queries.rs` has no row for the report under origin mode.
