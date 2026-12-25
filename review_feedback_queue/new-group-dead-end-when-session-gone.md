# New group is refused for the whole selection when one chosen session is gone, with no way on

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user marks several sessions, chooses New group and types a name. If an agent, another window or a finished Replace
removes one of them meanwhile, Create fails with 'no such session on this host entry'. Every retry fails the same way,
the message does not say which session is missing, and the marks are already gone.

## Details

Bucket: `other`. Only the selection and the typed name are lost, and the timing is uncommon.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-actions-3/f5`, `gui-list-core-2/f3`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-YF39B says the group contains 'the targeted sessions' and R-EQEC0 describes the dialog.
Neither says what happens when one goes. Clearing the marks at dispatch follows R-EG5RF and is tested, so that part
alone is not a defect.

Location: `crates/gui/farhelm-gui/src/session_list/rename.rs:358`

`marking.rs` `apply_metadata` freezes the marked keys into `Subject::NewGroup`. While the dialog is open the editor
watches the store for the other subjects, but `Subject::unavailable` returns false for NewGroup (`rename.rs:358`) with
the comment that creation validates its targets, and `Subject::command` always sends the original list. The helm
resolves every id before writing and returns the first error (`crates/farhelm-helm/src/sessions/groups.rs:55-60`,
through `viewer_session` and `resolve_owner`), so one missing session refuses the group. The words are
`no_such_session`'s fixed text (`crates/farhelm-helm/src/sessions.rs:784-789`), which names no session.
`RenameEditor::save` calls `clear_marks` as soon as the request starts, so after the refusal and Cancel the marks are
gone too. The helm's reason for all or nothing is not to leave a partly filled group without the user knowing; that does
not require a dead end in the dialog. The same marked menu's move to an existing group skips a vanished row and moves
the rest (`groups.rs`, the `eligible_member` check in the batch). For one session's New group the dialog also keeps
Create enabled, where Rename disables Save and says the session is gone.

Route: mark two or more rows, open the bar's menu, Move to group, New group; an agent runs `farhelm agent delete` on one
of them, or a Replace already running on one completes; type a name and press Enter.

Verify: open the dialog over [a, b], push a complete listing without b, press Enter: the request still names b; answer
it 404: the dialog shows the fixed sentence and a second Enter sends the same list.
`marked_new_group_sends_one_request_and_clears_marks_at_dispatch` (`groups_tests.rs`) covers only a duplicate-name
refusal.

Fix: leave out sessions a complete listing proves gone, saying so in the dialog, and disable Create when none is left;
or clear the marks on success only and name the missing session.

Reviewer's suggested bucket: other. Nothing is lost except the selection and the typed name, and the timing is uncommon.

Confidence: confirmed from source; not run.

Possible cover: R-YF39B says the group contains 'the targeted sessions' and R-EQEC0 describes the dialog; neither says
what happens when one goes. The clearing of marks at dispatch is deliberate and pinned by the test above.

On the helm, `viewer_session` (`crates/farhelm-helm/src/sessions.rs:4565-4580`) refuses a session that is gone
(`resolve_owner`, with `no_such_session` deliberately omitting the reference), one being deleted, or a retired
containerized one (`cached_active_launch`, `refuse_retired_source`). Any of these blocks the group. Refusing the whole
request is deliberate and avoids a partial group; the defect is that the refusal is not actionable (R-0GZCQ in
`CONTRACT/global.md` asks for a 'concrete, actionable error'). The proof to use in the dialog is
`session::listing_proves_gone`.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this, from reading the source
only.

The marks are also lost after a more ordinary refusal, in which every chosen session still exists: the name is already
in use. The user marks eight scattered sessions, chooses New group and types a name. The dialog answers that a group
already has that name (`crates/farhelm-helm/src/store/session_groups.rs:41`). The natural next step is to close the
dialog and move the sessions to that existing group. By then all eight marks are gone and nothing has been moved, so the
user has to mark every session again.

The cause is the same place. `RenameEditor::save` (`crates/gui/farhelm-gui/src/session_list/rename.rs:478-487` at the
commit above) clears the marks when the request starts, and the dialog closes only on success.
`marked_new_group_sends_one_request_and_clears_marks_at_dispatch`
(`crates/gui/farhelm-gui/src/session_list/groups_tests.rs:249`) uses this very refusal.

Leaving out sessions that are gone would not fix this case. Clearing the marks only when the group has been made fixes
both. R-EG5RF specifies clearing at dispatch and gives no reason, so its text and the test would have to change. The
bucket stays `other`: only the selection is lost.
