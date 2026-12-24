# Double-clicking a web link opens it twice when the running program uses the mouse

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In a session whose program uses the mouse, double-clicking a printed web address opens two browser tabs. With a program
that does not use the mouse, the same double-click opens one.

## Details

Bucket: `other`. The cost is one extra browser tab at the address the user chose.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-3/f3`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:4208`

AttachedTerminal::press records a link press whatever click_count is. Under mouse reporting with the default link
choice, the withheld branch (attached.rs:4208) clears the selection and returns before the click_count match, so the
second release passes link_released's 'nothing selected' check (attached.rs:2874) and opens the address again. Without
reporting, the second press selects the word, so that check stops the second open.

Route: a session whose program turned any mouse mode on, pointer on a printed address, double-click. A program's
hyperlink needs its display presented again between the clicks, so printed addresses are the usual case. R-MMYJW says
links open on click and R-TDWGH gives avoiding a second browser tab from the same click as its reason; neither mentions
a double-click. No test presses a link with click_count 2 or 3. Verify by reading press and link_released.

Fix: ignore a link press whose click_count is above 1.

Confidence: likely; not observed running. Unverified premise: that the second click still reaches Farhelm once the first
has brought the browser forward.
