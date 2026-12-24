# A template with a model saves after a switch to Grok Build, then every use of it is refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user opens a template that names a model and changes its agent to Grok Build, which has no model choice. The editor
shows no warning and saves. Every later launch from the template is refused because Grok Build offers no model.

## Details

Bucket: `other`. The user gets a clear refusal at use and repairs it by removing one field; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-templates-4/f1`, `gui-templates-3/l9`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: `R-72V1B` (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`) says "Model text is
unrestricted and suggestions use the existing catalog filter; other incompatible choices stay visible and refuse save
until corrected or removed", and the test it cites pins this Grok Build case. "Other" can be read as exempting the model
altogether. The rule gives no reason for a model on an agent that takes none, and `R-BKGDB` says the opposite, so this
is left for triage.

Location: `crates/gui/farhelm-gui/src/templates/fields.rs:293`

Field::refusal decides `fits` for Field::Model as `kind == Agent && !shell`
(crates/gui/farhelm-gui/src/templates/fields.rs:293-297) instead of asking LaunchHarness::offers_model, although
Field::offered asks it for the add menu (fields.rs:215). offers_model is false for Grok, GrokBuild, Bash and Zsh
(crates/farhelm-proto/src/launch.rs:531-549), so GrokBuild is the one offered non-shell type the check misses. The
helm's shared save check does not catch it either: check_template_shape and check_stored_template_fields
(crates/farhelm-proto/src/launcher.rs:601-760) never look at offers_model. Application refuses: apply_template returns
`model` / `is not offered by grok_build` whenever the template carries a non-null model and the harness does not offer
one (launcher.rs:1138-1142). Because this template sets the agent itself, no other stacked template before it can make
it fit.

Route: Templates, open or create an Agent template with agent type Claude Code, + Add field, Model, type or pick a
model, change Agent type to Grok Build, Save. Contrast: an effort or an initial prompt that the new agent does not take
blocks the save on its own row. R-BKGDB (CONTRACT/templates.md) says incompatible fields stay visible and prevent saving
until corrected or removed; R-DGSFQ (CONTRACT/harness-grok.md) says model choices are refused for Grok. The existing
test pins the present behavior: fields_tests.rs:180-203
(`but a set model fits any agent launch; application judges it`). Verify by reading those lines; source inspection only,
not executed.

Fix: refuse Field::Model when the agent is set, not retired, and !offers_model(), keeping any model TEXT acceptable for
agents that do take one, and update the test. A null model reset is accepted by application and could stay saveable or
be refused like other unoffered fields.

Confidence: confirmed from source.

Possible cover: R-2AMC4 (`the model takes free text`) and R-72V1B (`Model text is unrestricted`) speak about the text of
a model, and may be read as covering this; neither says a model fits an agent type that has no model choice.

More on the rules:

- `R-65SFS` (`CONTRACT/launch-agent-options.md`): "Grok accepts no model choice". `R-KRCHY` there: "An invalid
  harness/model/effort/permission combination cannot launch."
- `R-94924`'s detail (`CONTRACT/templates.md`) names "a model the chosen agent type does not offer" as an application
  refusal, which confirms that every use is refused.
- `R-5EZHH` (`crates/farhelm-proto/src/launch/CONTRACT.md`) leaves only a "model-only template" to be judged when
  applied, one that sets a model without choosing an agent type. This template chooses one.
- Against the finding: `R-72V1B` (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`) says "Model text is unrestricted
  and suggestions use the existing catalog filter; other incompatible choices stay visible and refuse save until
  corrected or removed." The word "other" can be read as exempting the model. The rule's reason covers only incomplete
  launches ("Fields need not form a complete launch, because another stacked template can supply what they omit"). If
  the save is refused, amend this rule and its test too.
- `R-MDN9D` (`crates/farhelm-helm/src/launches/CONTRACT.md`) says of the shared save check: "Whether the remaining
  fields fit the assembled launch is decided on application." That scopes the helm's check, not the editor's own
  refusals under `R-BKGDB`.

`R-GFBK1` (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`) gives the principle for a sibling field: "applying a
command template that declares such a type is refused, so the editor must not offer to write one." There is a precedent
in the tests: `a_command_template_refuses_an_agent_no_command_may_declare` (`templates/fields_tests.rs`) exists because
such a template "saved and then failed on every application (R-BKGDB, R-MDN9D)", and that was fixed by refusing the
save. This is the same pattern on another field.

Reach: the editor only. The agent select leaves the model in place (`templates/editor/rows.rs`, `agent_choice`). Save as
template runs the same `Draft::refusal` (`templates/save_panel.rs:153-160`), but the launcher clears a model the new
agent cannot use when the agent changes (`R-8RFZD`).
