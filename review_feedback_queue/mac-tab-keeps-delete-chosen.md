# On a Mac, pressing Tab to back out of a Delete question leaves Delete chosen, and Enter deletes

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user with the system's default keyboard settings chooses Delete on a session. The question opens with Delete
chosen. They change their mind, press Tab to move to Cancel, as on Windows, Linux or a web page, and press Enter. Tab
moved nothing, because by default a Mac's Tab skips buttons. Enter deletes the session. The keyboard mark on Delete is
the only sign.

## Details

The question for a session's Delete starts on its confirming button, except when a whole sandbox or container would go
(`crates/gui/farhelm-gui/src/session_list/delete.rs:180-190`). `walk` (`crates/gui/farhelm-gui/src/focus.rs:1777-1815`)
looks for the next control that Tab may reach. With the system's Keyboard navigation off it skips every button, finds
nothing else in the dialog, and puts focus back where it was. A fresh Enter then presses Delete.

`tab_in_a_dialog_of_buttons_stays_put_where_tab_skips_buttons` (`crates/gui/farhelm-gui/src/focus_tests.rs:1387`) pins
that Tab leaves focus in place, there with a dialog that starts on Cancel. The other questions that start on the
confirming button, such as Stop, Replace, closing a tab and Trash's permanent deletion, behave the same way.

Verify in a GUI test: set Tab to reach text fields only, ask to delete a live session, press Tab and then Enter, and
check whether the request is sent.

Fix: inside a question that holds only buttons, let Tab move between its answers whatever the system setting says. If
the Mac convention should stay, let a Tab that finds nowhere to go in such a question move focus to Cancel, or make the
next Enter do nothing.

Suggested bucket: `highest`, uncertain. Ordinary keys end in a deleted session, by a user who was trying to back out.
`high` can be argued: after Tab the mark is still visibly on Delete, Escape cancels, and native Mac dialogs skip buttons
in the same way.

Confidence: confirmed from source for where focus goes and what Enter presses. How often Mac users press Tab here is a
judgment.

Possible cover: R-YNKQ8 (`CONTRACT/keyboard-focus.md`) accepts that "from a row's menu, Delete then Enter deletes",
because "the user has already made their intent clear". Someone who presses Tab to reach Cancel has made the opposite
intent clear, so that reason does not reach this case. R-HHRNV in the same file and R-MC09V
(`crates/gui/farhelm-gui/src/focus/INTERNALS.md`) describe which controls Tab reaches on a Mac and give no reason. No
rule considers the two together.

This came from the whole-product user-experience review at the reviewed commit. It was read from source, and nothing was
run.
