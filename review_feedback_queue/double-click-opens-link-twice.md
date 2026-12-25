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

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds a second place with the same
defect: links in a directly integrated agent's conversation. Double-clicking a web address in a reply, out of habit or
to select it, opens two browser tabs. Double-clicking a file path can save the file twice, the second copy under a free
name beside the first.

`pressed` and `released` in `crates/gui/farhelm-gui/src/direct_agent/links.rs` (lines 1232 and 1366) take only the
position and the modifiers, so nothing there knows that a press is the second of a pair. A web address that opens in the
browser needs no display first, and the second release calls `open_url` again (`links.rs:1403`). For a file, the first
press closes its preview and a new one opens after the release; once that is on screen, the next click saves again.
Unlike the terminal, this happens whatever program runs, and no word is selected on the second click that could stop it.
The same code is on main at `f3cacd97a`.

PR 6 of `plans/queue/terminal-links-open-whole.md` fixes the terminal only and says "The transcript's own clicks belong
to other findings". The fix is the same: pass the click count on and ignore a link press whose count is above 1.
Confidence: confirmed from source for web addresses. For files it is likely, on the unverified premise that the new
preview is on screen before the second press. Nothing was run.
