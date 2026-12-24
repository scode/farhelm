# A template with a new sandbox or container and a folder saves, but every use is refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user edits a template that has a folder and switches it to a new sandbox or container. The editor saves it without a
warning and still shows the folder. From then on every use is refused, because a new environment starts in its home
directory, and the user learns this only when launching.

## Details

Bucket: `other`. The refusal is clear, nothing launches in the wrong place, and the template can be corrected.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-templates-4/f3`, `gui-templates-3/l4`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: `R-43XN2` calls "a recipe with a non-home Folder" inapplicable, which is the application
half and says nothing about saving. `R-72V1B` lets fields form an incomplete launch "because another stacked template
can supply what they omit"; here nothing is omitted.

Location: `crates/gui/farhelm-gui/src/templates/fields.rs:233`

Field::refusal treats Destination as always fitting (Field::offered returns true for Host, Destination and Name,
crates/gui/farhelm-gui/src/templates/fields.rs:200-203, and refusal adds nothing for them, fields.rs:232-343). Neither
Draft::refusal nor check_template_shape (crates/farhelm-proto/src/launcher.rs:680-760) compares the destination with the
environment. apply_template sets the target, then the template's own destination, then refuses `folder` /
`a new environment starts in its home directory` for any Folder other than empty or `~` (launcher.rs:1341-1353). Both
values come from this one template and are applied in that fixed order, so no other stacked template before it can make
it fit.

Route: a template with Destination `/src/project` and Host on Existing host; press Runs on, New sandbox (choose_runs_on
leaves the destination, crates/gui/farhelm-gui/src/templates/editor.rs:568-590); Save. No row shows a refusal. R-BKGDB
(CONTRACT/templates.md): incompatible template fields stay visible and prevent saving until corrected or removed. Source
inspection only, not executed.

Fix: give Destination a refusal when launch_target is set and the folder is neither empty nor `~`.

Confidence: confirmed from source.

Possible cover: R-72V1B says fields need not form a complete launch because another template can supply what they omit;
here nothing is omitted.

The desktop's application path confirms the refusal: `check` folds each template through the shared `apply_template`
(`templates/apply.rs:321-322`).

The launcher's own edit avoids the pair: `LaunchDraft::place_on` (`launcher/draft.rs:1511-1515`) resets the folder to
the environment's home. Adding a Destination of kind Folder to a template already on an environment gives the same pair
(`templates/editor/rows.rs:752-790`). `check_stored_template_fields` (`farhelm-proto/src/launcher.rs:601`) refuses only
host with environment and recipe with target. The shared test
`recipe_template_placement_is_exclusive_and_never_reuses_an_old_folder` (`launcher.rs:1382`) asserts the refusal at use,
and no test in `editor_tests.rs` saves an environment with a folder.

Where to fix: `Draft::refusal` or `check_template_shape`, not `check_stored_template_fields`, which would make existing
templates impossible to export. The editor could also reset the folder on entering an environment, as the launcher does.

`R-MDN9D` (`crates/farhelm-helm/src/launches/CONTRACT.md`) says of the shared save check: "Whether the remaining fields
fit the assembled launch is decided on application." That scopes the helm's check, not the editor's own refusals under
`R-BKGDB`.

`R-GFBK1` (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`) gives the principle for a sibling field: "applying a
command template that declares such a type is refused, so the editor must not offer to write one." There is a precedent
in the tests: `a_command_template_refuses_an_agent_no_command_may_declare` (`templates/fields_tests.rs`) exists because
such a template "saved and then failed on every application (R-BKGDB, R-MDN9D)", and that was fixed by refusing the
save. This is the same pattern on another field.

Reach: the editor only. Save as template never stores a folder beside a new environment (`from_draft` in
`templates/save.rs`, `R-VB8K5`).
