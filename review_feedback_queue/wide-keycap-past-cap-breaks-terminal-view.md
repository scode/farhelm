# A keycap emoji printed after a terminal's extras limit is full makes the terminal impossible to view

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a terminal whose output has used up the limit on links, combining marks and underline colors, printing an ordinary
keycap emoji such as a boxed 1 disconnects the terminal view. The app reconnects about every half second and fails the
same way each time. This lasts until that character scrolls out of the history, is overwritten or is cleared. The
program keeps running, but the user cannot use it from Farhelm.

## Details

Bucket: `high`. The user cannot use a running program's terminal from Farhelm, also after a supervisor restart. It is
severe but rare, because about 64 MiB of cell extras must be held in one terminal. Nothing is lost and no process ends.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-hosts-terminal-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: crates/farhelm-terminal-emulator/CONTRACT.md R-Q0KMA says that marks are dropped past the
64 MiB cap. It does not accept losing the terminal view.

vendor/alacritty_terminal/src/term/mod.rs input_emoji_selector (1165-1242) sets WIDE_CHAR on an eligible base and then
calls push_zerowidth, which drops the selector when ExtraStorage has no room
(vendor/alacritty_terminal/src/term/cell.rs; the code says 'Layout follows the selector even when the extra-storage cap
drops the mark', and test emoji_selector_layout_survives_the_extra_storage_cap asserts exactly WIDE_CHAR with no
zerowidth, using a heart, which is not ASCII). '#', '*' and '0'..'9' are eligible bases (unicode-width table). The
following U+20E3 is dropped too. row_from_cells (crates/farhelm-supervisor/src/grid_output.rs:198-245) then emits text
"1" at width 2. farhelm-proto/src/grid.rs Run::validate refuses a plain ASCII run whose text length is not its width, so
GridOutput::encode errors and GridStream::send (crates/farhelm-supervisor/src/service/grid_stream.rs, 'a grid message
could not be encoded') ends the attachment as StreamFailed. catch_up sends the whole screen and history, so each later
attach meets the same cell.

What the app does: StreamFailed is reported with DetachCode::Other (crates/farhelm-supervisor/src/service/connection.rs,
detach_naturally), which the client always retries (crates/farhelm-helm-client/src/terminal.rs:601-610, detach_stops).
The catch-up's hello is queued before the failing message, and the client marks the socket attached at the first grid
message (serve, the Message::Binary arm), so run() resets the ladder on every failure and the next wait is always the
first rung, 500 ms (crates/farhelm-helm-client/src/reconnect.rs, TerminalLadder::default). It never reaches the 30 s
probes of R-QX3VH, and R-13JEK's bounded stop covers only messages the client cannot decode, not ones the supervisor
refuses to send. Each try sends the scrollback again up to the bad row.

Survival: a checkpoint keeps the cell as it is (crates/farhelm-terminal-emulator/src/snapshot/v1/wire.rs, cell(): a cell
with no extras is returned with its flags), so a supervisor restart or update restores the same unviewable terminal.

Test gap: hostile_text_packs_into_messages_a_client_accepts (crates/farhelm-supervisor/src/grid_output/tests.rs) claims
program text cannot make an unencodable message but has no wide ASCII cell without marks.

Verify: fill extra storage as the vendored test does, print '1' U+FE0F, and encode rows_messages(screen).

Fix: in row_from_cells, do not emit width 2 for one printable ASCII character (for example width 1 plus a blank for the
spacer, or put U+FE0F back in the text). Separately, a supervisor-side stream failure that repeats should not restart
the ladder.

Route: program output only; needs about 64 MiB of cell extras held in one terminal (vendor comment: about 400,000 cells
with extras, or about 25,000 longest hyperlinks), then any keycap sequence. Unusual for ordinary output, easy for a
hostile or decoration-heavy program.

Confidence: confirmed by source reading, not executed.

Possible cover: R-Q0KMA accepts that marks are dropped past the cap, but does not accept losing the terminal view.
