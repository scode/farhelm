# Pressing the copy key soon after a drag suppresses the notice that the drag copied nothing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone drags over text in an agent that handles the mouse itself, such as Codex's prompt box, and at once presses the
copy key. Nothing is copied, and the notice that exists to explain that never shows, because any key press within 1.5
seconds of the drag cancels it for good.

## Details

Bucket: `other`. Guidance is missing at the moment it is needed; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-set-3/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-35JH4` ("the layer manager refuses an open once the user has moved on since that mark")
produces the behavior but does not mention this notice, and `R-5QGED` says the notice "appears on every such drag".
`docs/gpui/parity/terminal.md` records it as a deviation from the old app, which is not a spec acceptance. Triage may
decide that only `R-5QGED`'s wording needs fixing.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:3627`

drag_notice_released takes focus::Mark at the release (attached.rs:3624-3627); the notice waits GRACE = 1500 ms
(drag_notice.rs:41) and is then opened through layers::open_popover with that mark (attached.rs:3812-3820). The layer
manager refuses the open when focus::has_moved_on (layers.rs:1378), and Mark counts every fresh key-down
(focus.rs:339-342). On refusal open_drag_notice sets shown = None (attached.rs:3829), so the notice is dropped, not
delayed.

The spec disagrees with itself. R-5QGED (CONTRACT/terminal-links.md:193-198): 'It appears on every such drag', and the
one suppression it names for the grace window is a completed OSC 52 write. R-35JH4
(crates/gui/farhelm-gui/src/layers/CONTRACT.md:467-470): 'every open carries the mark ... its feature took when the user
acted, and the layer manager refuses an open once the user has moved on since that mark.' R-5QGED does not mention that
limit, and R-35JH4 makes no exception for this notice. The purpose of R-35JH4, that things the user did not start never
open over their work, hardly applies: this notice takes no focus and passes the pointer (R-G5V54). No test in
attached/tests.rs covers a key press inside the grace window.

Fix: open this notice with a mark taken when the grace window ends (a mouse press in the terminal already retires it in
drag_notice_pressed), or state the suppression in R-5QGED.

Confidence: confirmed from source; not executed.

Possible cover: R-35JH4 as quoted; docs/gpui/parity/terminal.md:1082 records it as a deviation from the old app ('does
not open after a key press or a click anywhere in the window during its grace window'), as do attached.rs's module docs.
