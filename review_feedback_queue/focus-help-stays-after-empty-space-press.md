# Help shown by keyboard focus stays up after a click on a dialog's empty space

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Tab to a control in the session launcher or Settings and its help card appears. Clicking an empty part of the dialog
should put the card away, but it stays, still covering what it was drawn over, until focus moves, the pointer reaches
another control with help, or the dialog closes. The focus ring does go on that click, so the two disagree.

## Details

Bucket: `other`. Cosmetic. The help card takes no input and goes away when focus moves.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-components-4/l2`, `gui-components-1/f4`, `gui-layers-focus-2/f1`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: The module NOTE in layers/tooltip.rs (27-44) lists known deviations and does not include
this one.

Location: `crates/gui/farhelm-gui/src/layers/tooltip.rs:622`

R-MJM9P (crates/gui/farhelm-gui/src/layers/CONTRACT.md:777): 'Escape with no layer open, or a press, puts focus help
away until focus next lands on a control, the same one included.' R-QA2VK
(crates/gui/farhelm-gui/src/focus/CONTRACT.md): 'The focus ring, and the hover help that focus shows, show while the
user's latest press in the window was a key rather than a mouse button', and 'a press of any mouse button clears it'.
The second wording settles that any press counts, not only one on the helped control. The code puts help away on a press
only through pointer_pressed (layers/tooltip.rs:622), wired by components::with_hover_help as a mouse-down listener on
each control with help. put_tooltip_away's other callers are in layers.rs (about 1404, a layer opening, and 1822, Escape
with nothing to dismiss). The window-wide press listener in focus.rs root (about 1040-1052) calls note_input(false) and
note_click and never touches the tooltip. The redraw does not end the help either: focus_drawn returns early while the
same control is still focused and reads the keyboard flag only at a landing, and ByFocus ends only when focus leaves.
Shipped route: the launcher opens with keeps_focus_on_empty_click true (launcher/view.rs:232), which makes its container
OnPress::Keep (layers.rs:1138-1150). Its Permissions row has a '?' button and segments with help
(launcher/view/choices.rs, permission_row). Tab to one, wait for the help, click the dialog's empty space. Settings
(settings.rs:295), add host, host settings, host refusal and the quick switcher also set it. With a layer open Escape
goes to the layer. On the main page an empty-space press moves focus to its resting place, so help goes there. Tests:
R-MJM9P cites only hover_help.rs:972 focus_help_goes_with_focus_and_escape_keeps_it_down_until_focus_moves, which never
presses the mouse. R-QA2VK cites list_row.rs
the_ring_and_help_outlast_pointer_movement_and_a_press_ends_the_ring_until_a_key, whose only click is on the focused,
helped row itself, so pointer_pressed runs and the test passes with this defect. Both tests can fail for what they do
assert. How to verify: from source as above; or a component test in a keep-focus dialog that tabs to a control, waits
for the help, presses empty space and expects no tooltip. Not run. Fix: put focus-owned help, shown or waiting, away
from the window-wide capture press listener, keeping pointer_pressed for the hover winner, and add that test.

Reviewer's bucket suggestion: other. The card takes no input and nothing is lost; it covers part of the dialog.
Confidence: confirmed by source.

Possible cover: none known.

More routes: the Stop and Delete questions (session_list/stop.rs:199, session_list/delete.rs:195) and the quick switcher
(quick_switcher.rs:421) keep focus the same way, as do the Restart and Replace questions under R-K8WN2. So does a press
on the veil of a dialog that cannot be dismissed. Focus leaving the control does end its help (`ByFocus::watching`,
tooltip.rs:748), so a press that moves focus works.
