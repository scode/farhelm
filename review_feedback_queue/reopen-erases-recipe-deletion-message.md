# Reopening Settings erases a recipe's "deletion carries on" message while its build winds down

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Delete a recipe while its snapshot build is creating a sandbox. After 20 seconds the row says the deletion carries on,
and to delete again later to see why if the recipe is still listed. Close and reopen Settings before the build has
stopped, and the row shows only "Building snapshot", with nothing saying the recipe is being deleted.

## Details

Bucket: `other`. A lost status message on a rare path; the deletion itself is unaffected.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-settings-env-2/l5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/settings/recipes/build.rs:412`.

The 504 closes the editor and leaves its words on the recipe's operation key for the row
(crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs:298-308). A new Recipes section starts with building:
HashSet::new() (crates/gui/farhelm-gui/src/settings/recipes.rs:505) and session::observe_current runs the callback once
as the view is made (session.rs:460-464). settle_refusals (crates/gui/farhelm-gui/src/settings/recipes/build.rs:412-430)
takes the difference against the empty set, so every build already running counts as a new start, and forgets that key's
failure. The helm keeps reporting Building for as long as the job is registered
(crates/farhelm-helm/src/environment/build.rs:202-221), and a deletion waits for the cancelled job to end
(crates/farhelm-helm/src/tensorlake/build.rs:1352-1380); delete_recipe's docs say a sandbox create in flight is never
cancelled and may take ten minutes (crates/farhelm-helm/src/environment/recipes.rs:1274-1277). So the state is reachable
with shipped controls. The function's comment says reopening drops a refusal 'whose recipe started building while it was
closed'; the code also drops one whose build was running all along. The launcher avoids this by starting from
building_now (build.rs:390). The same path drops a container Rebuild refusal on reopening while another place of that
recipe builds, which a_refusal_stays_while_another_place_of_its_recipe_already_builds
(crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs:900) protects within one opening only. R-KF51V says a
deletion past 20 seconds says it carries on. No harm to the deletion itself.

Verify: extend a_delete_that_carries_on_closes_the_editor_and_the_row_says_so
(crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs:791) with a pushed Building place, then close and reopen
Settings.

Fix: keep the seen set for the life of the store rather than of the section, or do not let a build start clear a
delete's words.

Confidence: confirmed from source, not run.
