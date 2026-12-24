# The 'folder does not exist' mark stays after a reconnect even when the new check finds the folder

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A launch is refused because the folder is missing, and the launcher marks the folder field. If the user creates the
folder and the host reconnects, or its entry is adopted onto another machine, the launcher checks again and is told the
folder is fine. The mark stays anyway until the user edits something or presses Launch again.

## Details

Bucket: `other`. The mark is wrong but advisory. Launch still works, and any edit or press clears it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-launcher-form-2/f1`, `gui-launcher-form-4/f6`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-6F1W6 states the opposite of the behavior.

Location: `crates/gui/farhelm-gui/src/launcher/view/folder_check.rs:203`,
`crates/gui/farhelm-gui/src/launcher/view/folder_check.rs:205`

folder_problem (folder_check.rs:203-214) takes the current check's error, and otherwise falls back to the refused
launch's words (refusal_words, view.rs:1272). The fallback also runs when the current check answered Ok, because Ok and
'no answer' are both turned into None by `.and_then(|answer| answer.as_ref().err().copied())`. Nothing ties the refusal
to a connection: RefusedLaunch (launch.rs:1250) records none, and self.refused is cleared only by changed()
(view.rs:1111), submit() (view.rs:1667) and yolo_question.rs:235. A reconnect is a store push, which calls none of them.
A new incarnation does change CheckKey (folder_check.rs:86-90), so follow_folder_check asks again, but its Ok answer
cannot take the mark away. R-6F1W6 (CONTRACT/session-creation.md) keeps the mark only 'for as long as the form names
that host, connection and folder'. The module doc (folder_check.rs:26-29) says changed() ensures this, which covers
edits and not reconnects.

How to verify: read the clearing sites above. folder_check_tests.rs::a_folder_refusal_marks_the_field covers only a
check answered before the refusal, on one connection. A test would refuse the create, push the host with a new
incarnation, answer the new check Ok and expect no mark.

Fix: record the host and incarnation the refused launch was sent on, and use the refusal's words for the mark only while
check_key still has them. A check answered Ok before the refusal on the same connection must keep losing to the refusal,
as that test specifies.

Confidence: confirmed by source; not run.

Possible cover: none known. R-6F1W6 states the opposite of the behavior.

The same happens when the host entry is adopted onto another machine. refusal_words (view.rs:1272-1280) compares only
the operation key and the kind of work, never the host's connection or installation.
