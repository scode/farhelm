# Close all pressed while a tunnel is still opening tries none and reports only the first

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user presses Close all while a tunnel they Cmd-clicked is still opening, no tunnel is closed. The message names
only the first tunnel in the list, as if the problem were that one's alone. The others stay open and are not mentioned.

## Details

Bucket: `other`. The tunnels stay visible in the list and a second press works once the open ends.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-terminal-files-2/f1`, `gui-terminal-attached-3/f2`. Source and contract
analysis only, unless the text says otherwise.

Coverage check when recorded: `trailing-tunnel-open-refusal-overwrites-busy.md` has the same trigger but is about the
open's later failure overwriting the busy message. It says nothing about the listeners that Close all never tried.

Location: `crates/gui/farhelm-gui/src/terminal/tunnels.rs:742`

close() (tunnels.rs:680) guards only on self.closing, not on an open in flight, and the list's buttons are busy only
while closing (TunnelList::render). close_next() pops the first listener and calls operations.start on OpKey::tunnels,
which the open holds; the Err branch (tunnels.rs:742-753) drops the remaining queue and calls end_close with a single
line for the popped listener. R-SGXW9 (CONTRACT/open-url-and-tunnels.md) says Close all 'tries each listener shown, in
order, and keeps failures with their reasons' and 'continuing after failures'. The code comment says the rest would fail
the same way, but nothing says so to the user.

Verify: hold the open's reply, press Close all with two tunnels listed, answer the open: the notice has one line, no
DELETE was sent.

Fix: give every remaining listener a line, or disable the closes while the key is held.

The open stays in flight until macOS has launched the browser, because the helm waits for the launch before it answers,
so the window lasts as long as that launch. Only the first close of a run can be refused this way, because the next
close starts in the same update that frees the key (`operations.rs`, `start` and `settle`).

Confidence: confirmed from source, not executed.

Possible cover: the code comment at tunnels.rs:743-745, which is not a spec acceptance.

Route: the Mac app, a remote session with at least two open tunnels and consent given. Cmd-click another loopback link,
and before the helm answers open the tunnel pill and press Close all. The list's controls are disabled only while a
close run is under way (`TunnelList::render`, `.busy(closing)` and `.disabled(closing)`), so both the row buttons and
Close all accept the press.

The same branch would also lose earlier failures of the run, but no route to that was found. Tests:
`close_all_closes_in_order_and_keeps_failures_with_their_reasons` and the two busy tests
(`terminal/attached/tests.rs:7811`, `7930`, `7957`) cover helm refusals and an open refused during a close, never a
close refused during an open. Another possible fix is to wait for the key and then run the queue.

Related queue item: `trailing-tunnel-open-refusal-overwrites-busy.md`. If the open then fails, its error also replaces
the one line this leaves.
