# A rename pushed into the untouched quick-launch naming dialog drops its whole-name selection

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After a quick launch Farhelm opens a naming dialog with the whole name selected, so typing replaces it. If something
renames the session before the user types, for example its own agent, the dialog shows the new title with nothing
selected. The typing is then joined onto that title and saved as the session's name.

## Details

Bucket: `other`. The wrong title is visible in the field and a rename is easily redone.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-list-actions-3/l3`, `gui-templates-5/l6`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-RBT5F is about text the user is typing and does not accept this.

Location: `crates/gui/farhelm-gui/src/session_list/rename.rs:445`

`RenameEditor::new` selects the text once for naming mode (`rename.rs`,
`if subject.naming_session() { title_field.input().select_all(..) }`). `RenameEditor::pushed` calls
self.title.follow(&title, ..) for every push. `DraftInput::follow` (`crates/gui/farhelm-gui/src/drafts.rs:285`) calls
`input.set_text` whenever the pushed title differs from an untouched draft, and `TextInputState::set_text`
(`components/text_input.rs:631`) goes to the kit's `set_value`, which calls `reset_selection` (gpui-base 1.1.0
`src/input/base/state.rs:1452-1468`). Nothing selects the text again. R-GSGD4 (`CONTRACT/templates-quick-launch.md`)
says the actual created name is focused and fully selected. R-W077Z (`CONTRACT/sessions-lifecycle.md`) says the editor's
'draft, selection, composition and source identity survive listing updates', and R-29D8Z makes the naming dialog that
same editor. The module docs say typing replaces the name.

Route: the farhelm agent CLI or an agent renames the new session between the dialog opening and the first key. The
existing test `templates/naming_tests.rs` `the_created_name_stays_selected_through_pushes_of_its_row` pushes only a
status change with the same title, so follow is a no-op there; `rename/tests.rs`
`an_untouched_draft_follows_a_pushed_rename_and_a_touched_one_does_not` pushes another title but in ordinary mode, where
nothing starts selected. Neither covers this.

Verify: in the naming test, push the row with another title before typing.

Fix: in pushed(), when naming and the draft is untouched, select all again after a follow that changed the text.

Reviewer's suggested bucket: other. The window is short, the wrong title is visible in the field, and a rename is easily
redone.

Confidence: confirmed from source; not executed.

Possible cover: none known. R-RBT5F is about text the user is typing and does not accept this.

Second route: agent verbs may rename any session, their own included (R-NP5JC), and the agent is already starting while
the dialog is open (R-PRE6K), so an agent that renames its session as a first step reaches this. R-57DWE also says that
naming mode preselects the whole initial name.

Where the caret lands: the docs of `typing_after_an_unrelated_push_continues_at_the_caret` in `rename/tests.rs` say that
putting the field's text back 'moves Kit's caret to the start and clears its undo history', and
`components/text_input.rs` says the same of multi-line fields after `set_value`. So typing 'fix' probably saves 'fix' in
front of the title. This comes from the repository's comments and was not run.

R-GSGD4 cites `the_created_name_stays_selected_through_pushes_of_its_row` as its test, although that test cannot catch
this. Add a title push to it.
