# A mouse button let go while a terminal is dimmed or reconnecting is never reported to the program

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a user is dragging inside a program that uses the mouse and the terminal goes dim or loses its connection, letting
the button go then is never told to the program. When the terminal comes back, the program still believes the button is
down until the user clicks again.

## Details

Bucket: `other`. The next press and release ends the stuck drag, and no data is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-3/f5`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: The comment on `set_inert` (`attached.rs:757-762`) describes the dropped release, but no
spec rule accepts it.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:3983`

report_released (attached.rs:3983) clears the held-button bit and then calls mouse_report, which drops the report while
the terminal is inert or not live. The recovery for lost releases (report_moved: a move with no button down reports the
release of every button still held) finds nothing held afterwards, so it cannot help. A new attachment has the same
result: stream_changed resets the held buttons without a release. R-WHJ9X (CONTRACT/session-view.md:211) says only that
the terminal beneath the card is 'dimmed and inert'; the comment on set_inert (attached.rs:757-762) says a real release
while inert is dropped like other input. The neighbouring test a_move_dropped_while_inert_is_sent_once_usable_again
(attached/tests.rs:8609) shows a dropped move is made good later, and nothing covers a dropped release. Verify by
reading report_released, mouse_report and report_moved.

Fix: clear the bit only when the report was sent, so the next move with no button down reports the release; for a new
attachment, report the release once it is live.

Confidence: likely; not observed running. Unverified premise: how a given program behaves while it waits for the
release.
