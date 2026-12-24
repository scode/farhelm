# Changing the text size on a disconnected terminal draws old-size letters in new-size cells

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a terminal is showing its last screen but is not connected, and the user makes the text bigger or smaller, the grid
changes size but the letters do not. The kept screen becomes gappy, or cramped and clipped. It stays like that until the
terminal reattaches, which for a stalled or errored terminal happens only when the user asks.

## Details

Bucket: `other`. Display only. A kept screen becomes hard to read and recovers when the terminal reattaches.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-terminal-set-1/f1`, `gui-terminal-set-3/f2`, `gui-goldens-4/f5`. Source and
contract analysis only, unless the text says otherwise.

Location: `crates/gui/farhelm-gui/src/terminal.rs:396`

TerminalView::set_metrics (crates/gui/farhelm-gui/src/terminal.rs:396-401) replaces the metrics and notifies, but does
not drop the shaped rows; invalidate_shapes (1019-1023) is called only for a default-colour change (1012-1014). prepaint
shapes a row only while row.shaped is None (1233-1238), and a ShapedLine keeps the font size it was shaped at
(shape_line with self.metrics.font_size(), in shape(), from 1100), while the cell box and glyph placement use the new
metrics (request_layout, paint_rows). The row cache is rebuilt only from model damage (update_grid: damage.all or size,
changed dimensions, or a row whose content changed). AttachedTerminal::follow_text_size (terminal/attached.rs, the
function calling set_metrics at 3110) then relies on the pane fit's resize (fitted, attached.rs:979-1010); with no open
stream that resize is only kept for the next attach, so no output arrives to rebuild rows.

Route: the top row's - and + buttons (session_pane/header.rs:1009, drawn whenever the session is not retired, with no
unavailable or inert condition; text_size.rs controls() never disables them) or the size chord
(crates/gui/farhelm-gui/src/main_view.rs:393-402, gated only on any terminal being open) call text_size::step, which
needs only a UI session. Retained screens while not live are specified: R-WHJ9X, R-QT6HH. R-1G35Z and R-7V91N say the
step changes the text of every open terminal together. The existing test a_text_size_step_resizes_every_open_terminal
(terminal/attached/tests.rs, near 11007) checks the metrics and the resize request, not that cached rows are reshaped.

How to verify: in-process, attach a screen, end the stream, step the size, draw, and compare the font size of the cached
shaped lines with the view's metrics.

Fix: call invalidate_shapes from set_metrics when the metrics change, and assert it in a test. Source analysis; not
executed.

Confidence: confirmed by source, not observed in a running app.

More detail: smaller text gives letters crowded over and clipped by their neighbors; larger text gives small letters
spread apart. On a live terminal the resize that the step causes comes back as a frame of a new size, and `update_grid`
then rebuilds every row (`terminal.rs:984-993`), so the mismatch is short. A recoverable drop also keeps the last screen
under its card (`R-48MNQ`). `set_metrics` has one caller, `follow_text_size` (`attached.rs:3110`), which has no live
check. The size controls work while a terminal is open whatever its stream state (`R-WQ1JJ`). No test in
`terminal/tests.rs` changes metrics after a draw; one there could draw a screen, call `set_metrics` with another size,
draw again with no new output, and compare the shaped pieces' font size.

The rule for steps is broken on live terminals too, for a moment. R-KG94Z
(`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`) says that stepping the size shows immediately, but each step draws
old-size letters in new-size cells until the program's resized screen comes back. A terminal that is reconnecting stays
wrong for the whole outage. The line shown when a program has exited is drawn at the new size
(`crates/gui/farhelm-gui/src/terminal/attached.rs:2240`), so both sizes can be on screen together.

`a_text_size_step_resizes_every_open_terminal` says that each screen 'draws at 15 points' but compares only the view's
metrics field, so it passes with stale letters. No terminal scene in `goldens/terminal.rs` changes the size after the
first draw. Calling `invalidate_shapes` from `set_metrics` covers the shown history rows as well as the screen rows.
