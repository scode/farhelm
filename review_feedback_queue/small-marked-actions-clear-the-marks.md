# Moving, muting or pinning marked sessions clears the marks, so a second action needs them marked again

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user marks nine scattered sessions, moves them to a group, and then wants to mute them. The marked bar is gone and
nothing is marked. They have to find and Cmd+click all nine again, some of them now in a different place.

These small actions remove no session, and wanting a second one for the same sessions is ordinary. The marks are cleared
as soon as the action is chosen, so sessions whose change then fails lose their marks as well.

## Details

`apply_metadata` (`crates/gui/farhelm-gui/src/session_list/marking.rs:1240-1342`) clears the marks right after it has
sent the requests, at line 1294 for groups and line 1338 for the other actions. It waits for no reply. The test
`metadata_writes_go_once_per_eligible_row_and_clear_the_marks`
(`crates/gui/farhelm-gui/src/session_list/marking_tests.rs:778`) pins this.

How to verify: mark two sessions, choose Mute, and look at the marks.

New group for marked sessions loses them after a refusal too, although nothing was moved. The user marks eight sessions,
chooses New group and types a name that is already in use. The dialog says so
(`crates/farhelm-helm/src/store/session_groups.rs`, `create`). The natural next step is to close it and move the
sessions to the group that has the name, but the marks went when the request started (`RenameEditor::save` in
`crates/gui/farhelm-gui/src/session_list/rename.rs`), and all eight have to be marked again.
`marked_new_group_sends_one_request_and_clears_marks_at_dispatch` in `groups_tests.rs` pins this. Clearing the marks
only once the group is made would be enough here. This case comes from the settled item
`new-group-dead-end-when-session-gone.md`, whose fix leaves out sessions that are gone and does not touch it.

Fix: keep the marks after actions that remove no session. Clear, Escape in the list, and a plain click already dismiss
them.

Possible cover: R-EG5RF specifies that the marks are cleared once the requests are sent. It gives no reason. If they are
cleared on purpose, so that a later Stop or Delete can't hit a forgotten selection, that reason belongs in the rule, and
this item can be rejected with it.

Suggested bucket: other. It is repeated work, and nothing is lost. Confidence: confirmed from source and the test.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
