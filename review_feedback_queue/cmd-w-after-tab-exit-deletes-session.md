# With confirmations skipped, a Cmd+W meant for a shell tab that just went deletes the session

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, Cmd+W closes the shell tab the user is looking at, and on the session's main terminal it deletes the session.
If the last shell tab goes just before the press, because the user typed exit or double-tapped Cmd+W, the window
switches to the main terminal and the press becomes a Delete. With Skip session confirmations on, the session and its
running agent go with no question.

## Details

Bucket: `highest`. One key press meant for a shell tab can delete the whole session and end its running agent unasked.
Uncertain: the user turned confirmations off and the key's meaning on the main terminal is specified, so triage may call
it intended or lower it; the reviewer suggested `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-set-3/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-X3S14` and `R-M0DN7` describe the behavior: Cmd+W deletes the session once the main
terminal is shown, and is refused only until then. Neither says the immediate switch is accepted, or why. `R-PAD9D`
gives as its reason "so that a keystroke meant for a tab cannot end the session and every tab", which this defeats.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:2782`

close_shown (set.rs:2765-2826) returns false, 'fall back to Delete', when no tab is chosen and the frame on screen shows
the main terminal. MainView::delete_or_close_tab (main_view.rs:196-210) then runs the header's Delete. The shown-frame
check covers only the time until that frame is presented, about one display refresh, which is shorter than a person can
react. The other guard, R-PAD9D's 'a session with an open terminal tab is always asked about', stops applying when the
pushed row stops listing the tab: immediately after a shell exits on its own, and after a close once the helm's list
catches up (the list can lag the close's answer a little, so a fast double tap normally still gets the question). The
test comment on a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing (set/tests.rs:4643-4650) names this as the
'third moment' and says it follows the Delete rules; no test covers a press right after the frame shows with the switch
on and no tab listed.

How to verify: by source as above. A set test with skipping(&["t1"]): show t1, push a row with no tabs, show the next
frame, press the Mac's Cmd+W, and see the session's DELETE go out with no question.

Fix, if wanted: after the shown tab goes by itself or by a close, treat Cmd+W as aimed at that tab for a short time (or
until another key or click), or ask for a Delete that comes from Cmd+W whatever the switch says.

Confidence: confirmed from source for the sequence; not executed, and how often users hit it is not known.

Possible cover: `R-X3S14` (`CONTRACT/desktop-chrome-and-ui.md:428-429`): "In the Mac app it deletes while the session's
main terminal is shown; with a shell tab shown, Cmd+W closes that tab instead". `R-M0DN7`
(`CONTRACT/terminal-tabs.md:451-454`) refuses only when the tab "was drawn but is not yet on screen, or is gone, when
the press is handled ... and the user presses again once the new tab shows". `R-XEHXG` has `Cmd+W` do nothing only while
a tab's close is in flight. Against treating this as accepted: neither text says the immediate switch to Delete is
accepted or why, and `R-PAD9D` (`CONTRACT/sessions-delete.md:81`) gives its reason as "so that a keystroke meant for a
tab cannot end the session and every tab".
