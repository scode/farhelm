# Option- or Alt-clicking a web link opens it and also sends arrow keys to the program

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A quick Option-click (Alt-click on Linux) is Farhelm's gesture for moving the program's cursor to the clicked spot. On a
web link the same click also opens the browser, so one click does two unrelated things, and the program gets cursor keys
for a click meant for the link.

## Details

Bucket: `other`. The keys only move the program's cursor and nothing is submitted.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-3/f4`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:2424`

on a primary release the window listener runs end_selection and then link_released (attached.rs, the MouseUpEvent
listener in render). end_selection calls alt_click when Alt is held and the press was quick; alt_click sends the
cursor-moving keys through send_user, which also clears the selection, so link_released's 'nothing selected' check
passes and the link opens. It needs the live screen and a press that starts a local selection: mouse reporting off, or
the forcing modifier held (on a Mac that is Option itself). The Alt-click tests (attached/tests.rs:3840 and 3891) use
plain text; no test or rule covers a link. Verify by reading end_selection, alt_click and link_released.

Fix: let one of the two claim the click, for example by skipping alt_click when a link press is pending.

Confidence: likely; not observed running. Unverified premise: none in the call chain; how a given program reacts to the
arrow keys is its own.
