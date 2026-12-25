# Resizing a session whose full-screen agent was killed permanently cuts its last screen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A full-screen agent is killed or crashes, and Farhelm keeps its last screen so that the user can read it. The user
presses the larger-text button to read it better, narrows the window, or opens the session from a smaller window. Every
row is cut at the new width. Going back to the old size shows blanks where the text was. A running program would have
redrawn itself, but this one is gone, so that part of its last screen is lost.

## Details

Confidence: the mechanism is confirmed from source, not run. How often agents end without leaving full screen is not
established; a clean exit and an ordinary Stop normally leave it. Suggested bucket: `highest`, uncertain. The text lost
is what the user came back to read, and it is lost for good. It is uncertain whether an ended program's last screen
counts as user data. For it: the permanent loss of retained terminal output after an extreme number of resizes was
queued in `highest` (`resize-journal-exhaustion-does-not-trigger-checkpoint.md`, since closed: the maintainer accepted
that extreme case, see the filter for extreme cumulative resizes in `review_feedback_queue/FILTER.md`). Against it:
R-YHMHC lets Restart discard the same frame, and an agent usually keeps its own transcript. If it does not count, this
is `other`.

`Emulator::resize` (`crates/farhelm-terminal-emulator/src/emulator.rs:229-232`) passes every size on. `Term::resize`
(`vendor/alacritty_terminal/src/term/mod.rs:756-757`) rewraps only the primary screen. For the alternate screen,
`Row::shrink` splits off the cells past the new width and nothing keeps them. A shorter terminal can lose rows from the
top as well, since the alternate screen has no history to hold them.

Nothing stops this after the program's exit. The window sends the size that fits on every attach and every change
(`crates/gui/farhelm-gui/src/terminal/attached.rs:989-1013`), `HostTerminal::resize`
(`crates/farhelm-supervisor/src/hosts/terminal.rs:2414-2427`) refuses only an invalid size or an ended runtime, and the
runtime of an exited program goes on. The cut screen then goes into the next checkpoint.

A program that ended on the ordinary screen is not affected, because its text is rewrapped.

To verify: feed an emulator `CSI ? 1049 h` and a full row, resize it narrower and back, and read the row.

Fix: once the program has exited on the alternate screen, keep the emulator at its size and let the view clip or scroll
it.

Possible cover: R-0BN45 (`CONTRACT/session-view.md`) says that the terminal takes the attached window's size, without
speaking of ended programs. R-7BF1B says that such a frame stays showing and that "the terminal keeps it", which points
the other way. R-YHMHC accepts losing the frame on Restart only.

This came from the whole-product user-experience review, by source reading only.
