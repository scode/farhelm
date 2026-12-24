# An Enter still held when a quick-launched session opens closes the naming dialog at once

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Finishing a quick-launch sequence with Enter opens a dialog to name the new session once it is created. If the user
still holds that Enter, the key's repeat accepts the generated name and closes the dialog. They see a flash at most and
lose the offer to name the session.

## Details

Bucket: `other`. The user misses the offer to name the session; nothing is lost and it can still be renamed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-templates-1/f3`, `gui-list-actions-3/l4`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: `R-57DWE` and `R-GSGD4` say an unchanged Enter in naming mode keeps the created name;
neither mentions a held Enter.

Location: `crates/gui/farhelm-gui/src/templates.rs:292`

name_quick_launched (templates.rs:292) opens the Rename editor in naming mode when the create succeeds and the user has
not moved on. Held repeats do not count as moving on: focus::note_press (focus.rs:348) returns before advancing the
count when is_held. The editor builds its field with DraftInput::new and Self::save (session_list/rename.rs:413), and
DraftInput::new discards the submission's held flag (drafts.rs:225-241; with_submit exists for editors that need it).
save() then finds the untouched name equal to the current title in naming mode and calls cancel, which closes the dialog
(rename.rs:453-462). The dialog's close does arm the closing guard, so later repeats stop there and do not reach the new
terminal.

Rules: R-9K1CK, "A held or composing Enter never answers a newly shown question or confirms a dialog".
components/text_input.rs (the section "A held Enter") argues the Rename editor is covered because its save is refused
while one is in flight, but naming mode's unchanged-name path sends nothing, so that reasoning does not cover it.

Verify by source as above.

Fix: use with_submit and ignore a held Enter in the Rename editor, with a test that a held Enter leaves a new naming
dialog open.

Confidence: confirmed from source; not executed. Not established: how often a create replies within a normal long press.

Possible cover: R-57DWE and R-GSGD4 say an unchanged Enter in naming mode keeps the created name. Neither mentions a
held Enter, so they do not accept this.

Why only this route is affected: the focus coordinator swallows repeats of a key press that closed a layer
(`focus.rs:260-296`), so Rename from the row menu and picks made with Enter in the Cmd+J list or the switcher are
protected. An armed sequence is not a layer: `templates/armed.rs:329-332` ends it and dispatches,
`templates/dispatch.rs` starts the launch without drawing the launcher, and nothing on that route calls
`focus::note_closing`. The dialog's own container already ignores a held Enter (`layers.rs:2566-2569`); only its field
does not.

Tests to add: send the naming editor a `Submitted { held: true }` event right after it opens and check it stays open;
and arm a sequence, press Enter, answer the create, then send held Enters. Ignore held submissions in the Rename editor
in every mode.
