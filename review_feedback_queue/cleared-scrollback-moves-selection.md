# After scrollback is cleared, the first line to scroll off moves the selection to other text

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a terminal whose scrollback was just cleared (the shell's `clear`, or an agent that redraws from scratch), select
some text and let new output scroll the screen. The highlight jumps to different lines or disappears. Copying it then
puts text on the clipboard that the user did not select, and a drag still in progress does the same or copies nothing.

## Details

Bucket: `other`. Wrong text can reach the clipboard, but only for a selection held across the first scroll after a
clear, and the highlight visibly moves.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-1/f14`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-TASG4 covers copying again, not which text is copied.

Location: `crates/gui/farhelm-grid-model/src/lib.rs:485`

Selections are held as absolute line numbers, meant to survive scrolling. With no history, the model numbers the screen
from 0 (`history_next.unwrap_or(0)`, `lib.rs:485`; HistoryReset sets it to None, `lib.rs:392-394`). On `CSI 3 J` the
supervisor sees a new layout. The emulator's count of scrolled lines survives the erase (vendored test
`history_counters`), so the next line is numbered `base + scrolled - held` = N, the lines ever scrolled off
(`crates/farhelm-supervisor/src/grid_output.rs:738-743`).

No message tells the client N. The supervisor builds `GridOutput::History` in one function only, `history_messages`, at
`grid_output.rs:990` and :1002. The first is reached when a full pack is replaced inside the loop over lines, the second
only `if !pack.is_empty()` (:1001), so no lines gives no message, as its comment says (:979-981). Both senders pass the
batch straight to it: `send_history` (`service/grid_stream.rs:595-601`), used by the attach catch-up (:474), and the
live cycle (:775-779). The live cycle sends a lone `history_reset` for an empty batch; the attach sends nothing between
the first screen and ReplayComplete.

When k lines later scroll off, history arrives as first=N and the screen's base goes from 0 to N+k instead of k
(`lib.rs:376`). `TerminalView::sync` clears a selection only on a resize, `history_reset` or screen switch
(`crates/gui/farhelm-gui/src/terminal.rs:606-619`), not on an append. A selection on lines a..b now names text N rows
higher up; `trim_before(N)` cuts its start, or drops it when b < N. Cmd+C and a drag's release
(`terminal/attached.rs:4413`) read the text at the new place; a drag whose selection was dropped ends without copying.
Example: N=5, screen lines 6..8 selected, one line scrolls: that text is now lines 11..13, while the selection still
says 6..8.

Route: a program sends CSI 3 J with scrollback present, or the user attaches while the scrollback is empty after such a
clear; then a selection is made before the next line scrolls off. It lasts until the first scroll after each clear.

Tests: `tests/model.rs` `history_anchors_caps_empty_appends_and_reset` sets the base after a reset with an EMPTY history
message, which the shipped sender never sends. `erasure_and_relayouts_reset_history` (`grid_output/tests.rs`) checks
that the batch after the erase is an empty reset, not its number.

Fix: send an empty `history` carrying the next line's number after a reset or on attach when there are no lines (the
format allows an empty `rows`), or have the model report a base first learned from None as a reset.

Confidence: confirmed by source reading, not executed. The numbering half is in the supervisor.

Possible cover: none found; R-TASG4 covers re-copying, not which text is copied.
