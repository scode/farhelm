# When a terminal's host process is lost during a screen update, its last output is never shown

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the process holding a terminal dies or becomes unreachable just after the program began a screen update and before it
finished, the last output the program wrote never appears. The terminal's final picture is the one from before that
update.

## Details

Bucket: `other`. A small loss from the final picture of a terminal whose host is already gone, normally at most 150 ms
of output.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-3/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `R-K1786` and `R-HWSRK` list when an open screen update is drawn and do not
mention losing the terminal host.

Location: `crates/farhelm-supervisor/src/hosts/terminal.rs:3115`

`Runtime::run` breaks out of its loop when reconnect returns None (host gone, replaced, unavailable, or connection
unstable; `terminal.rs` reconnect, about 4215-4300) and when a turn returns Unavailable. It then runs `settle_encoding`,
drops the connection and calls finish (about 4504), which only settles requests. None of these calls `flush_sync`. The
flush sites are the deadline wake in turn (3290-3294), `cross_seen_end` (3658), `on_gap` (4046), `on_exited` (4069) and
`finish_replay` (4122), plus resizes; none is on this path. Once the loop has ended nobody wakes at the deadline either.
The `set_liveness` call wakes a viewer's stream, which runs one last cycle and then ends
(`crates/farhelm-supervisor/src/service/grid_stream.rs`, live(), about 600-625), so the last frame sent lacks the bytes
vte still holds. R-K1786 requires the runtime to draw an update at its 150 ms deadline on its own clock. How to verify:
follow run()'s two exits to finish() and look for a flush. Fix: on those exits, once the emulator is home, flush the
open update with the replay's flush mode and publish it before `set_liveness` announces the end.

Limits: needs the host to be lost while an update is open, normally a window of at most 150 ms. When the program itself
exits first, `on_exited` draws the update, so ordinary exits are unaffected. If the host is alive but unreachable, a
later adoption can replay the bytes from its journal; only a dead host makes the loss permanent. Restart takes no
history from a gone host (`service/core/host_restart.rs:497-503`), so no seed is affected.

Reviewer's suggested bucket: other. A rare, small loss from the final picture. Confidence: confirmed by source; not
observed in a run.

Possible cover: none known. R-K1786 and R-HWSRK list the exit, replay-end and resize draws and do not mention losing the
host.
