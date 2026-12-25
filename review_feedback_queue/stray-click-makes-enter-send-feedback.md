# After a click beside the fields in Send feedback, the next Enter sends the unfinished message

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user writing feedback clicks a blank part of the dialog. On a Mac, clicking the "Reuse for future feedback" checkbox
or the Discord link does the same. The cursor leaves the message with no visible sign. What they type next is lost, and
when they press Enter to start a new paragraph, the dialog sends the half-written message to the maintainer. In the
message box the same key makes a new line, so nothing prepares them for it, and a sent message cannot be taken back.

## Details

`crates/gui/farhelm-gui/src/feedback.rs:149-151` gives the dialog a main action that sends, and line 173 sets
`keeps_focus_on_empty_click: false`. The comment there gives the only reason: R-K8WN2 does not list this dialog.
`empty_press` (`crates/gui/farhelm-gui/src/layers.rs:1150`) turns `false` into a press that focuses the dialog itself,
and the dialog's key handler (`layers.rs:2605`) runs the main action for a plain Enter while the dialog itself holds
focus. `FeedbackDialog::send` (377) refuses only a blank or over-long message.

On macOS a press on a button, link or checkbox gives it no focus and falls through to the dialog
(`crates/gui/farhelm-gui/src/focus.rs:1917` and `press_was_taken` at 1949). `focus_tests.rs`,
`a_click_into_a_dialogs_text_field_leaves_the_field_focused`, pins this for empty space and for a button. On Linux only
empty space does it, because a click there focuses the control. No focus ring shows, since the last press was a mouse
press. The checkbox appears once the contact field holds text.

A fix keeps focus on the control in use, as New session, Add host and Settings do, by setting the flag to `true`, and
adds the dialog to the list in R-K8WN2 (`CONTRACT/keyboard-focus.md`). It is also worth asking whether a dialog whose
main field takes several lines should have Enter as its main action at all.

Confidence: confirmed from source; the case was not run. Suggested bucket: `high`: an ordinary click leads to lost
typing and to a send the user did not intend and cannot undo. It is not `highest`, because the text goes only to the
person it was written for and can be followed by a second message.

Possible cover: none that accepts it. R-K8WN2 names its known gaps and this dialog is not among them. R-JM7S7 says that
Enter on a dialog presses its main action, without this consequence. R-964CS promises that no feedback leaves the
machine until the user presses Send, which this breaks in spirit. `take-over-question-loses-cancel-focus.md` in this
queue is the same mechanism in two host questions.

This came from the whole-product user-experience review. It was read from source and not reproduced.
