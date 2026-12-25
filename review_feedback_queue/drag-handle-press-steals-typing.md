# Pressing a row's drag handle takes the keyboard from the terminal and never gives it back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user typing to an agent clicks a session row near its left edge to open it. The session does not open. Or they drag a
row, change their mind and let it go over nothing, or press Escape. In both cases the window looks as before, with the
terminal in place, but the keyboard now belongs to a small drag handle that shows no focus. They go on typing their
prompt and no characters appear, until they click the terminal or open a session. Ctrl or Cmd click and Shift click on
the same strip mark nothing.

## Details

Every row that can be moved has a grip over its open control, 12 by 28 pixels at the row's top left
(`crates/gui/farhelm-gui/src/session_list/pin_drag.rs:134`), and almost every session row can be moved. The grip can be
pressed even while it is transparent (`pin_drag.rs`, `grip`, about 760-868). Its press handler starts a drag for any
primary press, whatever modifier keys are held, and gives the grip focus (`focus::focus_control`). A second handler
stops the press, so the row neither opens nor gets marked.

`pin_drag_released` (about 1266) and `cancel_pin_drag` (about 1431) never return focus. The rule that sends focus home
to the terminal does not help, because a control still holds focus (R-QTNR6). The module docs say so: after a cancel
"focus stays on the grip", other keys then reach "nothing", and no focus ring is drawn. The test
`escape_a_lost_release_and_a_release_outside_send_nothing` (`pin_drag_tests.rs:771`) pins that focus stays. After a
successful drop focus usually goes home, only because the grip is not drawn while the request runs.

Verify by pressing and releasing a grip without moving, then looking at which control has focus.

A fix returns focus to where it was before the press whenever the gesture ends, and treats a press released before the
row was lifted as a click on the row, with its modifier keys.

Confidence: confirmed from source and the pinned test. Suggested bucket: `high` (borderline `high`/`other`): a small,
ordinary slip silently stops the main thing the user does, although the lost text is quick to retype.

Possible cover: R-1VJTC and R-XNTH2 specify the grip and its shared focus rules without accepting lost typing. R-S0XCJ
(`CONTRACT/keyboard-focus.md`) accepts only a key landing in a terminal unexpectedly, "in exchange for never having to
click back into the terminal", which is what this forces on the user. R-DK175 covers things that open and close, and
does not name drags.

This comes from the whole-product user-experience review.
