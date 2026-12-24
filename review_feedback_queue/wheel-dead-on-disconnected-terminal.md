# The wheel does not scroll a disconnected terminal's kept screen if its program used the mouse

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a terminal loses its connection, its last screen stays up so the user can keep reading. If the program in it was
using the mouse, turning the wheel over that screen does nothing, although no program is listening. The scrollbar and
Shift+PageUp still scroll.

## Details

Bucket: `other`. No loss, and the scrollbar and Shift+PageUp still scroll. It needs a program that reports the mouse on
the ordinary screen.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-2/l4`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:1485`

wheel() (attached.rs, from 1470) takes the mouse mode from the kept view through program_mouse_state (about 3876), which
turns it off only once the program has exited. When wheel_goes_to_program is true and is_live() is false it returns
after stopping propagation, so neither the program nor the local history gets the event. This applies during a
reconnect, its catch-up, a stalled detach, a refusal and the red band. The module docs, 'The reconnect card', 'The
pointer', say of the kept screen: 'the wheel still scrolls its history, so the kept screen stays readable'. The doc
comment on wheel() says 'A wheel the program owns goes out only while the terminal is live' and does not say the local
scroll is withheld too. No spec rule decides it: R-VW7J4 (CONTRACT/terminal-links.md) hands the wheel back only after
exit, and R-DQE5Y's 'Every retained line can still be scrolled to' is met on the ordinary screen by scroll_page and
scrollbar, which have no live check. No test that was read turns the wheel on a non-live screen with mouse reporting on.

How to verify: read the paths above, or extend a_stalled_snapshot_still_selects_and_copies_and_sends_nothing with
history and a wheel turn.

Fix: when not live, fall through to the local scroll instead of returning.

Confidence: confirmed by source reading; not observed in execution.

The finding is limited to mouse reporting on the ordinary screen. On the alternate screen the primary history is hidden
from every control until the program exits (`GridModel::hides_primary_history`), so a dead wheel costs nothing there.
