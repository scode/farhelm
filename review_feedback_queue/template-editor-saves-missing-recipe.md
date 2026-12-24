# A new sandbox or container template saves with no recipe chosen, and every use is then refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In the Templates editor the user chooses New sandbox or New container while no fitting recipe exists or the recipe list
has not loaded. Recipe stays on `Choose a recipe`, yet Save accepts the template. Each later use is refused for naming
an unavailable recipe, although the user never chose one.

## Details

Bucket: `other`. The later refusal is clear enough to recover from, and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-JWW47` says the editor offers placement "without checking readiness", because "a
template only names a recipe and place for later launches, which check readiness themselves". This template names no
recipe, so the rule does not accept it.

Location: `crates/gui/farhelm-gui/src/templates/fields.rs:524`

environment_choices offers a segment with an empty recipe name when no recipe fits
(crates/gui/farhelm-gui/src/launcher/destination_rows.rs:88-97), and the editor passes an empty recipe list while the
catalog is loading or unreadable (crates/gui/farhelm-gui/src/templates/editor.rs:1093-1096), so choose_runs_on stores
target {recipe: "", place} (editor.rs:568-590). Draft::refusal refuses a present text left empty for command, model,
resume command, host, session name and destination (crates/gui/farhelm-gui/src/templates/fields.rs:521-555), including
`Choose a host, or remove this field`, but never looks at the environment's recipe; Field::refusal has no Host case
either. The shared save check does not look at the recipe's text (crates/farhelm-proto/src/launcher.rs:601-670,
680-760), and the helm's PUT runs only that check (crates/farhelm-helm/src/templates.rs:99-110). At use, apply_template
requires the recipe name to be in known_recipes and refuses `host names a recipe that is unavailable here`
(launcher.rs:1322-1327). The state is reached by a shipped sequence that editor_tests.rs:1323-1346 itself drives
(`environment("", PodmanHost(2))`, Recipe on `Choose a recipe`), but that test stops before Save, so nothing covers the
missing refusal. fields.rs's own module docs state the intended rule: a present field the user has not filled in yet
refuses saving. Source inspection only, not executed.

Fix: in Draft::refusal, refuse a launch_target whose recipe is empty with `Choose a recipe, or remove this field`, and
extend the test through Save.

Confidence: confirmed from source.

Possible cover: R-JWW47 (CONTRACT/launcher-flow.md) says the editor does not check readiness; that concerns unusable
hosts and unbuilt recipes, not a missing choice.

`R-MDN9D` (`crates/farhelm-helm/src/launches/CONTRACT.md`) says of the shared save check: "Whether the remaining fields
fit the assembled launch is decided on application." That scopes the helm's check, not the editor's own refusals under
`R-BKGDB`.

`R-GFBK1` (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`) gives the principle for a sibling field: "applying a
command template that declares such a type is refused, so the editor must not offer to write one." There is a precedent
in the tests: `a_command_template_refuses_an_agent_no_command_may_declare` (`templates/fields_tests.rs`) exists because
such a template "saved and then failed on every application (R-BKGDB, R-MDN9D)", and that was fixed by refusing the
save. This is the same pattern on another field.

Reach: the editor only. Save as template leaves out an environment with no recipe chosen and says so (`from_draft` in
`templates/save.rs`, `R-0ZDVS`).
