# Renaming a template that was deleted elsewhere saves the new name but reports failure

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If an agent or the command line deletes a template while the user has it open, saving it under a new name works, but the
dialog says `no template has that name` and still shows unsaved changes. Pressing Save again is refused because the new
name is already taken.

## Details

Bucket: `other`. A wrong error and an editor that cannot save again until reopened; the new template is stored and
nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-templates-3/l3`, `gui-templates-4/f6`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: `R-Y3VFW` accepts that "a failure between leaves both" names; here nothing is left to
delete. `R-TSDZ2` and `R-RDBA3` accept overwrites between the app and agents, not a completed rename reported as failed.

Location: `crates/gui/farhelm-gui/src/templates/editor.rs:980`

The editor does not follow pushes, so it keeps `previous = old` after the store drops the template. save()
(editor.rs:812-822) starts Writing::Rename and PUTs the new name. rename_from (editor.rs:980 on) then always ends in
DELETE old without checking that the store still holds it. The helm answers NotFound for a missing name
(crates/farhelm-helm/src/templates.rs:165-170, "no template has that name"), settled() treats it as a refused step
(editor.rs:953-956), Step::refused gives the helm's words for the Delete step, and finish_save (editor.rs:968) never
runs, so previous, baseline and leave_baseline stay on the gone template. The next Save is again a rename and
name_refusal (fields.rs) refuses the new name as taken. A leave question answered Save is also forgotten (dialog.rs
write_settled, Ended::Stopped), so the departure does not happen. The desired end state (new name stored, old name
absent) was reached. Verify by source, or with the fake helm answering the last DELETE 404 after a push without the old
name.

Fix: when the store no longer holds `old` at the Delete step, finish the rename; or treat NotFound from that DELETE as
done. No template is lost.

Confidence: confirmed by source.

Possible cover: R-TSDZ2 / R-RDBA3 accept overwrites between GUI and agent writes; neither covers reporting a completed
rename as failed. R-Y3VFW covers a failure in between leaving both names, which is not this case.

The editor deliberately stays open on a template deleted elsewhere (`leave_tests.rs:1043-1056`). Every reply that is not
a 2xx is `Outcome::Refused` (`operations.rs:651-653`). Delete in the same editor does check for a missing stored
template (`editor.rs:847-851`); the rename does not. `a_refused_delete_of_the_old_name_shows_the_helms_words`
(`editor_tests.rs`) covers a real refusal with the old name still stored, and no test that was read renames a template
that has gone.

Route: open a template, have an agent's approved `farhelm agent template delete` remove it, change the name, press Save.
