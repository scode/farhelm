# R-DQE5Y promises scrolling to history behind a running full-screen program, which the app hides

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The product description says the user can always scroll back through a terminal's earlier output, also while a
full-screen program is running. The app does not allow that: until the program leaves full screen or exits, scrolling
reaches nothing above the program's screen.

## Details

Bucket: `other`. A wrong rule text can lead someone to change correct behavior. No harm to a user was shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-2/f2`. Source and contract analysis only, unless the text
says otherwise.

Location: `CONTRACT/terminal-core.md:111`

R-DQE5Y's summary (CONTRACT/terminal-core.md:111): 'Scrollback stays while a full-screen program shows and after it
exits; ... every retained line and the lost-output notice can be scrolled to.' Its detail: 'Every retained line can
still be scrolled to and selected, including the history above a full-screen program's final frame.' Neither excepts a
running full-screen program. GridModel::hides_primary_history (crates/gui/farhelm-grid-model/src/lib.rs:515) is true
whenever the alternate screen is on and the program has not exited; the viewport (viewport.rs:62 and :102), the
selection (selection.rs:196) and Select All (crates/gui/farhelm-gui/src/terminal.rs:829) all drop history then. That is
on purpose: TerminalView's docs say 'A live alternate screen hides history', and
an_exited_alternate_screen_can_scroll_and_select_its_primary_history (attached/tests.rs:3162), which R-DQE5Y lists as
enforcing it, asserts 'primary history is hidden while the program runs'. So the test cited for the rule contradicts the
rule as written. Hiding is the usual behavior of a terminal's alternate screen, so the rule's text is the likelier
error. It also applies to a disconnected snapshot of such a program, where no control scrolls.

How to verify: compare the lines above.

Fix: say in R-DQE5Y that the history is kept but cannot be scrolled to while a running program shows its full-screen
display (or, if the rule is meant literally, make it reachable).

Confidence: confirmed by source reading that text and code disagree; which one is meant is the maintainer's to say.
