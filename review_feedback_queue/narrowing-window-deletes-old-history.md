# Making a terminal narrower for a moment permanently deletes the oldest part of its history

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm keeps a fixed number of screen rows of history for each terminal. When a terminal gets narrower, long lines wrap
into more rows, and the rows that no longer fit are deleted from the oldest end at once. A user who shrinks the window
for a while, or steps the text up a few sizes to read something, and then goes back, finds that the history starts much
later than before. A text size step does this to every open terminal, including those the user is not looking at.
Nothing says that anything was dropped.

## Details

Confidence: confirmed from source, not run. Suggested bucket: `highest`, uncertain. The loss is permanent, silent and
comes from an ordinary resize, and once the terminal is wide again it can leave fewer lines than the 10,000 that R-KXZG3
promises. An earlier finding about lost terminal history, `resize-journal-exhaustion-does-not-trigger-checkpoint.md`,
was queued in `highest` (since closed: the maintainer accepted that extreme case, see the filter for extreme cumulative
resizes in `review_feedback_queue/FILTER.md`). What speaks against it: these are the oldest rows of a history that is
limited by design, and new output would push them out anyway. No text settles whether terminal history counts as user
data. If triage decides that it does not, `high` fits.

The limit is 12,000 rows (`DEFAULT_SCROLLBACK_LINES`, `crates/farhelm-supervisor/src/hosts/terminal.rs:338`).
`Emulator::resize` (`crates/farhelm-terminal-emulator/src/emulator.rs:229-232`) rewraps the primary screen.
`shrink_columns` in `vendor/alacritty_terminal/src/grid/resize.rs` ends with
`reversed.truncate(self.max_scroll_limit + self.lines)`, which drops the oldest rows. Widening again can only join rows
that are still there. By arithmetic, a full history of 160-column lines loses its oldest half when the terminal goes to
80 columns: 12,000 rows become about 6,000 once it is wide again.

The notice about lost output does not show, because it is set only by a gap or by a trimmed checkpoint.

Full-screen agents keep little history and are hardly affected. Shell tabs and agents that print long lines are.

Fix: allow temporary excess rows after a narrowing and trim only as new output arrives, or count the limit in unwrapped
lines. A change in `vendor/` also changes its patch file. The smaller step is to show the notice.

Possible cover: R-KXZG3 (`CONTRACT/session-view.md`) promises at least the current screen and 10,000 lines of scrollback
and does not say whether a line is a screen row. If it means rows, the promise is kept. It does not mention what a
resize removes. R-1Q9ZE says that a resize rewraps the scrollback.

This came from the whole-product user-experience review, by source reading only.
