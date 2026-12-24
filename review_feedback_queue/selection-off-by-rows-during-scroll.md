# Finishing a mouse selection just as output scrolls can copy lines a few rows higher

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If you finish a mouse selection at the exact moment new output scrolls the terminal, the clipboard can get lines from a
few rows higher than the ones you highlighted. Starting a selection at that moment can begin it a few rows too low. The
gap is short, so this should be rare, but nothing tells you the copy is wrong.

## Details

Bucket: `other`. It needs a mouse press or release inside a short gap while output scrolls. The clipboard's contents can
be copied again, but the wrong copy is silent.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-2/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md's sub-second race filter may cover this. It was not applied, because how long
the gap lasts was not measured and the wrong clipboard text stays until the user copies again. The 'Ordering' section of
`crates/farhelm-proto/src/grid.rs` makes the message order intended, not its effect on selections.

Location: `crates/gui/farhelm-grid-model/src/lib.rs:376`

A selection is held by absolute line number, and screen row 0 is number `screen_base()`, which is `history_next`
(`crates/gui/farhelm-grid-model/src/lib.rs:485-487`). Accepting a History message advances `history_next` at once (376),
while the screen rows move only when the later Frame applies its shift. In between, screen line numbers are ahead of the
rows by k, the number of lines appended: a selection of rows a..b (a >= k) reads the text of rows a-k..b-k. The
supervisor sends the history, rows and frame of one cycle as separate messages
(`crates/farhelm-supervisor/src/service/grid_stream.rs`, cycle), each of which can wait for a pause or a full queue.

What the surface does (`crates/gui/farhelm-gui/src/terminal/attached.rs`): the delivery loop applies whatever has
arrived, at most BATCH = 8 messages (299), and yields between batches (open, 1057-1071), so mouse events can run with a
history applied and its frame not. output (1116-1172) passes the run to the view with no check that it ends in a frame.
The mouse-up listener (2379-2399) calls `end_selection` directly, and that (4413-4424) copies `selected_text()` from the
live model (`crates/gui/farhelm-gui/src/terminal.rs:851-857`). press (4120) maps its row through `selection_position`
and `line_at_row` (`terminal.rs:652-664`), also live. The one paint-based check in press, `web_link_was_painted`
(`terminal.rs:806`), only decides whether a web link click is admitted, not where a selection starts. The model's
`update_open` flag is set by Rows (`lib.rs:334`), so it is false after a lone History, and its only reader is the
replay-complete check (425). A double-click pressed in the gap and released after the frame copies the same columns of a
line k rows below the word clicked.

Verify in the grid model: apply a history append, call `selection_text` for a screen range before applying the frame,
and compare with the text before the append.

Fix: keep the screen's numbering tied to the last committed frame, or hold a history append back until the frame of the
same update.

Confidence: confirmed by source reading that the state is reachable and read unguarded; not executed, and how long the
gap lasts in practice was not measured.

Possible cover: the protocol's 'Ordering' section (`crates/farhelm-proto/src/grid.rs`) requires history before its
frame, so the order is intended; nothing found accepts the effect on selections.
