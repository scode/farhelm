# On Linux, answering an approval card with the mouse can move focus from Cancel to Delete in the dialog under it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Questions that delete a sandbox or container for good start on Cancel, so that a habitual Enter is harmless. On Linux,
if the user answers an agent's approval card with the mouse while such a question is open, keyboard focus does not go
back to Cancel. It goes to the dialog button nearest to the card button that vanished, which for Deny is normally
Delete, and no focus ring shows it. The next Enter then deletes the machine.

## Details

Bucket: `highest`. The result is the irreversible loss of a sandbox's files and sessions, from an Enter the user expects
to be harmless. Uncertain: that Delete is the nearest control was computed from layout constants, and it takes a card
during such a question, a mouse answer on Linux, and then Enter. If the layout does not land on Delete, this is other.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: CONTRACT/keyboard-focus.md R-KR9GC (focus moves to the closest remaining control) and
R-9K1CK (a fresh Enter goes to the new focus) describe the parts, and layers/CONTRACT.md R-EN4P4 says focus goes "into
the topmost dialog". None accepts undoing the start on Cancel that R-4PAGG requires.

Location: `crates/gui/farhelm-gui/src/focus.rs:2071`

(1) Cards stay usable over a dialog (layers/CONTRACT.md R-EN4P4, R-1Q5TH). (2) A Linux click focuses the pressed button
(components/button.rs:29-32, focus.rs OnPress::Control). Answer buttons are ordinary Buttons (approvals/card.rs:802) and
do not use keeps_focus_on_press. (3) The answer removes the card, GPUI reports focus lost, and recover (focus.rs:2071)
picks closest_control (focus.rs:1331): the tab stop in the top dialog whose center is nearest the lost control's.
Nothing remembers that Cancel held focus before the click. (4) Card answers are laid out from the left with the last
one, Deny, pushed to the right edge (card.rs:744-761, model.rs answers). The card is up to 660 px wide and centered in
the main pane, which lies right of the host rail; the question is centered in the window with its answers right-aligned,
Cancel then Delete (dialog.rs justify_end, prompt.rs answers). So Deny is to the right of both and Delete is the nearer
one. (5) hosts/remove.rs:285-286 starts a machine's deletion on Cancel, 'so a stray Enter keeps the machine'. (6)
shows_ring needs the last press to be a key (focus.rs), so there is no ring until the next key, and that Enter is a
fresh press the button accepts. Other questions that start on Cancel (configuration import, uninstall, and so on) share
the mechanism; where focus lands depends on layout. A click on Allow at the left may land on the question's text scroll
stop or Cancel, which is harmless. Not affected: macOS, where a click focuses no button. With no dialog open, focus goes
home as R-EN4P4 specifies.

Tests: focus_on_an_approval_card_outlives_the_dialog_and_goes_home_with_the_card (layers_tests.rs:4730) covers the card
going only with no dialog open; a_machines_deletion_starts_on_cancel_and_enter_keeps_it (hosts/environment_tests.rs) has
no card. Verify: with clicks focusing controls, open Delete sandbox, push an approval, click its Deny after the pause,
remove the approval, and read the focused control. Fix: when the lost control was outside the top layer, return to the
control that last held focus inside that layer, or else to its starting control, rather than measuring distance from the
card; or let card answers keep focus where it was on a press.

Reviewer's bucket suggestion: high. The result is irreversible loss of a machine's files and sessions, but it needs
three things together (a card during such a question, Linux with the mouse, then Enter), and the Enter is the user's
own. It meets the letter of highest if that Enter counts as part of an established route. Confidence: likely. The focus
rule and click rule are confirmed from source; that Delete is nearest is worked out from layout constants at an ordinary
window size, not measured. Possible cover: CONTRACT/keyboard-focus.md R-KR9GC ('when the focused control goes, focus
moves to the closest remaining control there') and R-9K1CK ('a fresh Enter goes to the new focus'). R-KR9GC is written
for a control inside the dialog; R-EN4P4 says only that focus goes 'into the topmost dialog'. Neither mentions undoing
the Cancel start that R-4PAGG requires.

A second route needs no answer at all. Clicking a waiting request's header on Linux focuses that header, and choosing it
removes it from the list in the next frame (approvals/region.rs:287-291 and render's `others` filter), so the same
recovery runs while every request still waits. The header fills the card's width, so its center is the pane's center,
which lies right of the window's center by half the rail. Which dialog control is nearest then depends on layout and was
not worked out.
