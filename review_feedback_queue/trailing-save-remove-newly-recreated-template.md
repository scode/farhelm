# Save can remove a newly recreated template when the leave question opened with no source left to rename

Reviewed commit: 899e908afeb285ce14a9d7fc20f4c896f5824385

## TLDR

A user saving edits under a free name after the original disappeared can unknowingly replace and remove a new template
recreated under the original name.

## Details

Review launch-5/l1 at 899e908afeb285ce14a9d7fc20f4c896f5824385 introduces the POST branch, carrying forward the old live
existence decision.

In crates/gui/farhelm-gui/src/templates/dialog.rs:708-712,744-753 the leave question captures the departure and focus
handle alone. Save calls :478-485. editor.rs:1490-1500 likewise checks only editor identity. At :592-599,991-997 the
current collection decides whether to create or also delete the original. Start with the missing source state in
editor_tests.rs::a_missing_source_before_save_creates_the_new_template, open the leave question, and consider an
approved agent template create under the old name pushed before answering Save. The new name remains free.
crates/farhelm-helm/src/store.rs:7483-7521 checks existence alone, deletes the new source and moves its bindings. No
Undo. Compare source presence with the presented action and frozen question, refusing a changed operation until a fresh
press. This needs no field revision checks.

Suggested bucket: highest, loss of a saved template. Confidence: confirmed by source, interpretation of same-name reuse
should be checked in synthesis.

Possible coverage: R-TSDZ2 accepts overwriting field edits to the old template. R-Y3VFW specifies PUT for a missing
source. Neither expressly addresses expanding an already presented create into removal of a newly appearing source under
R-CYFE7 and R-DT3YT. Revision confirming reachability. layers/CONTRACT.md:162 and prompt/CONTRACT.md:345-348 allow
approval over the question. crates/farhelm-helm/src/agent_requests.rs:3963-3983 checks absence at the agent create,
which holds until that create succeeds. The later GUI rename has no corresponding check that its source was present when
the question opened. Synthesis: Distinct from launch-4 l3. CONTRACT/templates.md:566 R-NNAQK explicitly removes the
current revision on Delete and launch-4 tests the Undo offer. R-TSDZ2 at :673-684 and templates/CONTRACT.md:151-166
R-TY8RF allow field overwrites and PUT races. Here a missing source makes the presented operation a create under another
name, and the press newly takes on a deletion. Preserve the finding for this operation change only, not same-name field
overwrites or a claim that the server must distinguish incarnations.

### Related report from misc-1/f1

Saving a draft under a free name can also remove another saved template that appeared while the question was open.

Review misc-1/f1 at 899e908afeb285ce14a9d7fc20f4c896f5824385 (requested cross-check of launch-5 l1, duplicate there)

templates/dialog.rs:708–712,744–753 carries the editor and departure only. editor.rs:991–997 chooses rename based on
live presence. Compare the missing source case in editor_tests.rs::a_missing_source_before_save_creates_the_new_template
with a newly approved agent create before Save (crates/farhelm-helm/src/agent_requests.rs:3963–3983). store.rs:7483–7521
tests existence then deletes the source and moves bindings. Pin the operation shown and ask again on a presence change
per R-CYFE7 and R-DT3YT.

Suggested bucket: highest, saved template loss. Confidence: confirmed from source, contingent on treating the
missing-source save as a create per templates/CONTRACT.md:165–166 R-Y3VFW. The question itself does not spell out which
action will run.

Possible coverage: R-TSDZ2 at CONTRACT/templates.md:673–684 accepts overwriting field edits to the old template, R-TY8RF
permits PUT races. Neither expressly permits adding a deletion after opening the question. Unlike Delete in launch-4 l3,
no operation removing that name was applicable when asked. Consolidate with launch-5 l1.
