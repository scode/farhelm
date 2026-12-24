# Changing a terminal's height many times removes the notice that its history was trimmed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After a recovery that had to drop old scrollback, the terminal says its history was trimmed. Making the terminal shorter
and taller many times can remove that notice although no new output replaced the missing lines. The scrollback then
looks complete when it is not.

## Details

Bucket: `other`. Only a notice disappears too early, after a trimmed recovery and many height changes.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-3/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `R-H5R7V` says the mark lasts until as many new lines as the history held have
entered it.

Location: `crates/farhelm-terminal-emulator/src/emulator.rs:330`

Supported by source, not executed. `trim_remaining` (`emulator.rs:327-336`) subtracts the growth of the primary grid's
`lines_scrolled_into_history` from the count left. That counter also counts lines a resize scrolls. `Grid::shrink_lines`
calls `scroll_up` when the cursor would fall off the bottom (`vendor/alacritty_terminal/src/grid/resize.rs`,
`shrink_lines`), and `scroll_up` adds every line (`vendor/alacritty_terminal/src/grid/mod.rs`, `scroll_up`). Growing
again pulls the same lines back out of history (`grow_lines`, `decrease_scroll_limit`) without lowering the counter. So
each shorter-then-taller cycle uses up as many lines of the mark as it moved, though they are the same lines. Growing
past the available history also adds to the counter.

R-H5R7V says the mark lasts until the program clears its history or 'as many new lines as the history held have entered
it'. The counter's own documentation in `grid/mod.rs` says it includes 'the scrolling a resize does' and that 'an
embedder has to treat a resize and a history erase ... as changes of shape'; `trim_remaining` checks for the erase but
not for the resize.

Route: a terminal restored from a trimmed snapshot with its cursor near the bottom, resized through the viewer. The mark
starts at up to a full scrollback, 12,000 lines by default, so a 30-line change takes about 400 cycles, fewer once
output has used up part of it.

Test gap: `the_trimmed_mark_survives_restores_with_its_progress` (`tests/snapshot.rs:1433`) and
`the_trimmed_mark_ends_when_the_history_has_turned_over` (`tests/snapshot.rs:1120`) advance the mark only by output,
never by a resize.

How to verify: restore a trimmed blob, note `trim_remaining`, resize shorter and back, and compare.

Fix: in `Emulator::resize`, move the mark's `lines_scrolled` forward by however much the resize itself raised the
counter.

Reviewer's suggested bucket: other. It needs a trimmed recovery first and then many height changes, and only a notice is
wrong. Confidence: confirmed by source.
