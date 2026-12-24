# Switching terminal tabs never tells the program left behind that it lost or regained focus

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A program that asks its terminal to report focus, such as an editor that saves when it loses focus, goes on believing
the user is looking at it after they switch to another of the session's terminal tabs. When they switch back it hears
nothing either.

## Details

Bucket: `other`. Focus-aware programs get wrong information after an ordinary tab switch. Farhelm itself loses nothing,
and no material harm to a session was shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-1/f1`. Source and contract analysis only, unless the text
says otherwise.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:1743`

The only two places that work out the focus state are cursor_phase, called from this terminal's own render
(attached.rs:1917-1918), and the window-activation observer (attached.rs:2266-2271). The session's terminal set draws
only the chosen tab. When the choice changes, TerminalSet::show_tab (terminal/set.rs:1489-1502) calls tab_hidden on the
terminal being left; tab_hidden (attached.rs:1743-1751) cancels gestures, clears the paint record and drops the voice
target, but does not touch window_focus or call report_focus. The set then focuses the new terminal in the same update
(set.rs:1407-1429, focus::choose_terminal), so no frame draws the old terminal unfocused. Its window_focus and
reported_focus stay true: no Focus{focused:false} is sent, and on return cursor_phase finds the state unchanged and
sends no Focus{focused:true}. A program in the hidden tab that starts asking for reports, or whose attachment goes live
again, is told it IS focused (output at 1156 and replay_complete at 1217 pass the stale window_focus). This contradicts
the module's stated behavior (attached.rs:219-220, 'it is told when the terminal gains or loses focus').

Route: the previous/next terminal tab shortcuts (main_view.rs:404-407, TerminalSet::step) from a focused terminal; also
a click on a tab on macOS, where a click leaves a button unfocused (comment at set.rs:1419-1420), so no intermediate
unfocused frame. On Linux a click that focuses the tab button on mouse down can draw the old terminal unfocused first
and so may escape; not established. If the whole window later loses activation the observer does send the focus-out,
late.

Test gap: a_program_asking_for_focus_reports_hears_focus_change (terminal/attached/tests.rs:10578) moves focus to
'another terminal' and expects the report, but its harness (harness_with(cx, true)) keeps the first terminal drawn
beside the second, which a terminal set never does, so it passes while the shipped tab switch does not report. Searching
attached/tests.rs and set/tests.rs for focus reports finds no tab-switch case.

Verify: a set test with a live agent terminal in mode 1004 and one shell tab, stepping to the tab, would show no
Focus{false} on the agent's stream.

Fix: in tab_hidden set window_focus = false and call report_focus(false, cx); the next render reports it focused again.
Add that test.

Confidence: confirmed from source, not executed.

Possible cover: none found in the spec. CONTRACT/session-status-row.md mentions focus reports only as not counting as
attention.
