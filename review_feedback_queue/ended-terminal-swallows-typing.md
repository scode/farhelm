# An ended session's terminal looks ready for typing, but every key vanishes

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens a session whose agent exited earlier. The old conversation is there with a focused, perhaps blinking,
cursor under it. They type or paste the next prompt and nothing appears. If they had scrolled back or selected text, the
first key also jumps to the bottom and clears the selection. The only explanation is a line such as "Process exited with
status 0". Nothing says that typing is pointless or that Restart is the way to continue.

## Details

Confidence: confirmed from source, not run. A program that was killed while its cursor was hidden shows no cursor.
Suggested bucket: `other`. The exit line and the Restart button are on screen, and at worst a prompt has to be typed
again.

`is_live` looks only at the stream, and an ended program's terminal keeps a live stream so that its last screen can be
read. `cursor_phase` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1922-1927`) therefore draws the focused cursor,
and `send_user` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1430-1445`) moves the view to the bottom, clears the
selection and sends. The supervisor discards input for an exited program and deliberately does not treat it as a failure
(`crates/farhelm-supervisor/src/service/grid_stream.rs:149-152`), so nothing comes back.

The app considers the exit elsewhere. Voice dictation is refused with "Voice dictation requires a connected, running
agent." (`crates/gui/farhelm-gui/src/terminal/attached.rs:1725-1748`), and mouse reporting is off for an exit frame
(`program_mouse_state`).

Fix: once the terminal's state carries an exit, draw the cursor as inactive or not at all, leave the view and the
selection alone on a key, and have the closing line or a short notice on the first key say that the program has ended
and that Restart continues the session, where Restart is offered.

Related: files dropped or pasted there are refused, by `AttachedTerminal::unready` in `terminal/attached.rs`, which came
from the settled finding `upload-into-ended-terminal-vanishes.md`. Keys and pasted text don't ask it.

Possible cover: R-7BF1B and R-DQE5Y keep the ended terminal viewable and say nothing about typing.

This came from the whole-product user-experience review, by source reading only.
