# The terminal reports newline mode as on but does nothing with it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A program can ask the terminal to return to the start of the line on every line feed. Farhelm's terminal answers that
the mode is on but keeps moving straight down, so such a program's output is drawn as a staircase.

## Details

Bucket: `other`. The mode is rarely used and programs normally send a carriage return themselves. The harm is a garbled
display for a program that relies on it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-terminal-emulator/src/queries.rs:280`

`mode_state` answers DECRQM 20 from `TermMode::LINE_FEED_NEW_LINE` (`queries.rs:280-282`), and the module docs say
'alacritty's report, since it implements the mode' (`queries.rs:127`). It does not. The flag is read for behavior only
in `Term::newline` (`vendor/alacritty_terminal/src/term/mod.rs:1953-1959`), and nothing in the parser calls newline:
vte's execute sends LF, VT and FF to handler.linefeed (`vendor/vte/src/ansi.rs:1354`), and ESC E calls linefeed and
`carriage_return` itself (`ansi.rs:1858-1861`). A search of vendor/vte/src, `vendor/alacritty_terminal/src` and this
crate finds newline() called only from alacritty's own unit tests. So CSI 20 h sets a flag that changes nothing except
this answer. R-C4TV8 requires each answer to be true of this emulator, and R-CAP7W with R-PT2FR's complete list of
divergences does not list this mode. `tests/queries.rs:171` checks only the reset answer (CSI 20;2 $y), so it cannot
notice. The snapshot stream also writes CSI 20 h last on the belief that it changes painting
(`snapshot/v1/paint.rs:391-393`); harmless today. Verify: feed `CSI 20 h`, `ab`, LF, `c`, and read the screen: c lands
in column 3, not column 1. Fix: route LF, VT and FF to a carriage return as well when the mode is set, or answer 0 (not
recognized) for mode 20. If LF starts honoring the mode, check that replaying a version 1 stream is unaffected; the
stream sets the mode after its last LF.

Reviewer's suggested bucket: other. The mode is rarely used and programs normally send CR LF. Confidence: confirmed from
source, not executed.

Possible cover: none known; `vendor/README.md` has no record matching newline or LNM.
