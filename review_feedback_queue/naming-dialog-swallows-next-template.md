# Starting a second template right after the first renames the first session instead

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user wants two agents and starts two templates in a row. When the first session opens, a dialog to name it takes the
keyboard with the whole name selected. If the user now presses the shortcut for the second template, nothing happens and
nothing says why. If they use the sequence shortcut, 2 and Enter, the first session is renamed to "2" and no second
session starts.

## Details

`open_naming` (`crates/gui/farhelm-gui/src/session_list/rename.rs:118`) focuses the title field with everything selected
(`:422`). The quick-launch and number shortcuts return silently while a dialog is open (`on_page`,
`crates/gui/farhelm-gui/src/templates/dispatch.rs:400`), and so does starting a sequence (`begin`,
`crates/gui/farhelm-gui/src/templates/armed.rs:233-246`). A text field outside New also keeps the sequence shortcut for
itself: on a Mac it is Cut and removes the selected name, on Linux it does nothing (`TEXT_FIELD_KEYS` in
`crates/gui/farhelm-gui/src/actions.rs`). The digit then replaces the name and Enter saves it.

Fix: in this dialog only, let a template shortcut accept the generated name, close the dialog and go on; or at least say
that the dialog must be closed first. Verify with two marked keys pressed one after the other, waiting for the first
session to open in between.

Confidence: confirmed from source, not run. Suggested bucket: other; the rename is visible and reversible and the
setting "Name sessions on quick launch" can be turned off. Possible cover: R-GSGD4 and R-DBRVK specify that the dialog
keeps the keyboard and R-NJ651 that a text field keeps the prefix; none accepts this result. The missing explanation in
the dialog is `quick-launch-naming-dialog-unexplained.md`.

Source: the whole-product user-experience review of the commit above; source analysis only.
