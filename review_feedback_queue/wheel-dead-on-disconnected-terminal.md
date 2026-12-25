# Text on a disconnected terminal's kept screen can't be selected if its program used the mouse

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a terminal loses its connection, its last screen stays up so the user can keep reading and copying. If the program
in it was using the mouse, dragging over the text highlights nothing. A notice then gives advice that can't work,
because no program is listening any more.

## Details

Bucket: `other`. No loss. Holding Option or Shift while dragging still selects, as the notice's last sentence says.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. It was added to an item about
the wheel, which is why this file has the name it has. The wheel is fixed: it scrolls the kept screen's history
(R-VW7J4, plan `terminal-scrolls-and-draws`). That decision covered the wheel alone.

The user drags over a line of a disconnected terminal to copy it. Nothing is highlighted, and 1.5 seconds later a notice
says that the program handles mouse selection itself and to use the program's own copy command, or for Codex to press
Ctrl+C while the text is highlighted. No key reaches the program, and nothing is highlighted. Only the notice's last
sentence, about holding Option or Shift while dragging, works.

`AttachedTerminal::press` (`crates/gui/farhelm-gui/src/terminal/attached.rs`) treats any mouse mode the kept view still
has as the program's without asking whether the terminal is live, and arms the notice before `report_press`.
`mouse_report` then drops the report, and `drag_grace_over` checks only whether the terminal is inert.

Fix: treat a terminal that is not live like an exited one, in `program_mouse_state` or its callers, which gives drags
and clicks back to the terminal at once, as R-VW7J4 does after exit. Buttons still held when the connection drops need
care, because their releases were never reported. Extend `a_stalled_snapshot_still_selects_and_copies_and_sends_nothing`
with mouse reporting on and a plain drag.

Confidence: confirmed from source.
