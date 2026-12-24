# Many failed attachments can cover a terminal, cannot be dismissed, and hide the oldest failures

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Dropping many files that all fail puts one error line per file over the bottom right of the terminal. The block grows
upward over the program's output, cannot be scrolled or dismissed, and goes away only when the user pastes or drops
another file. Once it is taller than the terminal, the lines for the first files are cut off and never seen.

## Details

Bucket: `other`. The files are still on the user's machine, and it takes a large failing batch to cover much of the
screen. Pasting any attachment clears it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-terminal-files-1/f1`, `gui-terminal-files-2/f5`. Source and contract
analysis only, unless the text says otherwise.

Coverage check when recorded: `trailing-direct-agent-multiline-strip-overflows-body.md` is about the direct agent's
surface, not a terminal's.

Location: `crates/gui/farhelm-gui/src/terminal/attachments.rs:317`

Each failed upload or dropped folder adds one line (Attachments::finished, push and add in
crates/gui/farhelm-gui/src/terminal/attachments.rs). Lines are removed only by attach, refuse and live (live removes
refusals only). An ordinary text paste does not reach this module (terminal/attached.rs, pasted), so nothing else clears
them. strip() (attachments.rs:317-341) places the overlay absolute, right_0, bottom_0, max_w 80%, with no max height, no
scrolling and no pointer input. strip_lines draws the busy line first, then failures oldest first, so growth pushes
those out of the top. Clipping: the strip is a child of a relative box inside the terminal's root, and the root sets
overflow_hidden (terminal/attached.rs, end of render), so what passes the root's top is not drawn. The directly
integrated agent's placement of the same lines has a height cap, scrolling and an overflow cue (InFlowStrip,
attachments.rs:343-430), and its test a_new_upload_failure_scrolls_into_view_in_a_full_strip pins that; the terminal has
neither the cap nor such a test (the_strip_never_resizes_the_terminal uses one line). R-EDBS2 (CONTRACT/attachments.md):
'Upload failures must be visible; an attachment must never disappear silently.' The accessible name still holds every
line, so this affects sighted users.

Fix: cap the overlay's height and summarize the rest by count, or give it a dismiss control. A separate finding covers
clicks that pass through the same overlay. Conclusion from source, not executed; the number of lines at which it
overflows was not computed.

Confidence: confirmed from source.

Possible cover: none in the spec. The module docs in `attachments.rs` say a failure stays until the next paste or drop,
and do not address overflow.

More detail: `finished()` pushes one line for each directory and each failure (`attachments.rs:1019-1036`). The owner
draws the strip as it is (`attached.rs:2449-2465`). Typing does not clear it, and `hand_over()` carries the lines to the
session's next terminal, so leaving the session and returning does not clear them either. `InFlowStrip` is capped for
the stated reason that a batch of failures must not take the owner's layout. To see it, drop 30 folders on a small pane.
The accumulation would matter more if large failed drops turned out to be common.
