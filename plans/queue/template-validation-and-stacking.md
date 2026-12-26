# Check templates when they are saved, and keep YOLO answers honest when they stack

You are the executing agent for the plan `template-validation-and-stacking`. This file is your goal. It is
self-contained, except for the repository files it cites, which you read from the checkout you run in.

NOTE: This is not a spec. The module spec tree stays authoritative, and this plan changes a rule only through the edits
listed under `## Spec compliance`. A `## Decisions` entry in this file, if there is one, wins over anything in the plan
body it contradicts.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a `.git` directory). It is called "the
checkout the executing session runs in" below, and every project path here is relative to its root.

Your first action is to confirm that one of that checkout's remotes points at `scode/farhelm` on GitHub. Compare host,
owner and name; an SSH and an HTTPS URL for the same repository match, with or without `.git`. Never try an enclosing
checkout after the nearest one fails. If it is not a checkout of the project, stop before the resume protocol, write
nothing (the log included), and report that the goal has to be started from a checkout of `scode/farhelm`.

Read the checkout's state (commits, bookmarks, where `main` is) when you start. Nothing in this file about that state is
a fact you can rely on, apart from the baseline the plan was written against, commit `b24bb245b`. If a file, symbol or
rule named here has moved since, find its current place before editing.

## Resume protocol and working log

The working log is the plan's record, `plan/template-validation-and-stacking`. After the claim is yours, run
`cargo xtask records path plan/template-validation-and-stacking` from the checkout root; the log is `log.md` in the
directory it prints (`plans/.agents/outside-files.md`, "Files outside the repository"). Never create a log anywhere
else.

Right after the checkout check, invoke the `agent-resumeable` skill with the absolute path of that `log.md`, resolved at
run time. The semantics, which hold whether or not the skill spells them out:

- If the log exists, read all of it and resume where the previous session left off. Check it against reality (the VCS
  state and the open `plan/template-validation-and-stacking/*` PRs) before continuing, and do the resume check of
  `plans/.agents/executing.md`, "Executing one plan", step 7. GitHub is authoritative for what was pushed.
- If it does not exist, this is a fresh start.

Push the record when `plans/.agents/outside-files.md`, "When records are pushed", says to. Leave anything a later
claimer would need in the record's `notes/`, since nobody can read your scratch directory or your checkout after you.

## The goal

Farhelm's launch templates can be saved with values that make every later use fail, and stacking templates can lose a
YOLO warning or invent a "not YOLO" that nobody gave. When this plan is done:

1. **One save-time standard for templates.** The Templates editor, Save as template, and an agent's `template create`
   and `template edit` refuse the same bad values: a model, effort, approval mode or initial prompt that the template's
   agent type does not offer; a current built-in model that only other agents offer; a model ID with whitespace in it;
   and a folder that is neither absolute nor under `~`. Outer spaces around a model ID are trimmed. Agents are refused
   before an approval card appears, with every bad field and its remedy in one message.
2. **Agents can remove leftover settings on purpose.** `farhelm agent template edit` gains `--clear-model`,
   `--clear-effort`, `--clear-permissions` and `--clear-prompt`.
3. **A new template with a resume command needs a YOLO answer**, as an edit already does.
4. **Stacked templates never lose a YOLO warning or invent a "not YOLO".** The app and the command line use one combined
   answer.

Templates already stored with values the new checks refuse stay listed, exportable, importable, repairable, and
deletable with Undo.

What agents taught by an earlier release will notice (the maintainer accepted this with the plan):

- A new template's `--resume-command` without `--yolo` or `--no-yolo` is refused.
- A launch is refused when its stacked templates and flags leave a command line nobody answered for. That includes
  stacks made only of templates, in either order.
- A "not YOLO" template stacked on a YOLO command that stays now launches as YOLO. Only `--no-yolo` changes that.
- Template writes that fail the save checks are refused.

### Acceptance criteria

- The three app and agent save paths share one validator, and every refusal in item 1 is tested in the app and in the
  helm. The helm tests also assert that no approval card was raised.
- One agent refusal names every failing field together with the flag that changes or clears it.
- A partial template with no agent type, and an unknown but well-formed custom model ID, still save.
- Export, import, repair and Delete with Undo work for a stored template holding each newly refused value.
- Every row of the YOLO table below is tested at the shared function, and both stacking directions are tested in the app
  and through `--template`.
- `farhelm agent instructions` and the clap help describe the checks, the clear flags and the YOLO rules as built.
- The spec tree is true after each PR, not only at the top of the stack.
- The covered `TODO.md` entries and the four queued review findings are gone.

## Where the requirements come from

NOTE: These four sources are kept apart on purpose. A reviewer may challenge a planner choice. Neither a reviewer nor
you can weaken a TODO entry, a maintainer decision or a binding constraint.

### 1. The TODO entries, verbatim

The planning labels `pf-088` and `pf-093` appear in this file only. They mean nothing in the repository, so never write
them into code, specs, history, fragments or PR text.

`pf-088`, called "the validation entry" below:

> - **Apply one save-time validation standard across the desktop template editor and agent template commands.** Update
>   agent template create and edit commands to refuse any setting the template's agent type does not offer (model,
>   effort, approvals, and initial prompt) before showing an approval card, naming the incompatible fields and adding
>   explicit options so an agent can clear leftover fields deliberately on edit rather than silently dropping user
>   choices (`review_feedback_queue/agent-template-saved-with-unoffered-choices.md`). In the same change, apply three
>   missing save-time checks across both the desktop editor (including Save as template) and agent template commands:
>   refuse a built-in catalog model known to belong exclusively to another agent, refuse a model ID containing spaces
>   (trimming outer whitespace), and refuse a folder path that is neither absolute nor under `~`, explaining how to fix
>   each (`review_feedback_queue/template-keeps-other-agents-model.md`,
>   `review_feedback_queue/template-saves-model-with-space.md`,
>   `review_feedback_queue/template-saves-relative-folder.md`). Keep partial templates without an agent type, unknown
>   well-formed custom model IDs, and repair, export, import, and Delete with Undo of already-stored templates working.
>   From plan `template-editor-refuses-bad-values`.

`pf-093`, called "the stacking entry" below:

> - **Require a YOLO answer on new resume-only templates and fix template stacking in both directions.** Require agents
>   creating a new launch template with a nonblank resume command to state explicitly whether it bypasses safety checks
>   (matching template edits). Also fix template stacking across New session (making the GUI apply the combined safety
>   result rather than individual template fields), CLI and agent `--template` stacking, and older partial templates: a
>   partial template supplying a start or resume command without a safety answer must not inherit an earlier template's
>   "not YOLO" label, and a "not YOLO" resume-only (or launch-only) template must not erase an earlier template's YOLO
>   warning for a command that remains. From plan `approval-cards-tell-everything`.

### 2. What the maintainer decided

Do not reverse these silently.

- Mode: no-workhorse, chosen explicitly. See "Execution mode".
- Review gate: `opus` at `high` effort. See "Review gate".
- Release note: none for this plan. Changelog fragments are a separate matter and still required.
- The maintainer accepted every default in part 4 of this section as proposed.
- The maintainer authorized all spec updates that follow from this plan. That covers every entry under
  `### Must change`, the YOLO safety rules and the compatibility exceptions included. It does not cover a rule change
  that is not listed there.
- This plan depends on no other plan.

### 3. Binding repository constraints

- Harness dispatch is exhaustive (`R-48XTJ`; `AGENTS.md`, "Code rules").
- The clear field is load-bearing on the wire, so it comes with a protocol bump (`R-Y8JWQ`, `R-GHG95`, `R-BHMV9`,
  `R-62WE3`).
- Every rule and manual line that names a changed flag changes in the same PR (`R-JF35D`, `R-0M53W`).
- A PR that fixes a queued review finding deletes its file and its `INDEX.md` line (`review_feedback_queue/AGENTS.md`,
  "Lifecycle").
- No edits under `website/src/content/docs/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").
- Tests follow `.agents/test-authoring.md`. Validation follows `AGENTS.md`, "Tests and validation".

### 4. Planner choices, accepted as defaults

The TODO entries do not dictate these. Each comes with its reason, so that a reviewer can argue with it.

- Four dedicated `--clear-*` flags, on `template edit` only. `--no-model` and the like would sit too close to
  `--no-resume-command`, which stores a reset rather than removing a field. A repeatable `--clear <field>` would need a
  hand-written conflict check, where four flags get clap's.
- `--clear-permissions` also drops the custom permission flags, which mean nothing without the permission.
- An explicit `--yolo` or `--no-yolo` on the command line keeps winning over a template, as today (`R-RWJSJ`), and
  speaks for every command line of the resulting launch.
- A template that sets only a YOLO answer follows the same stacking rule as any other. A template holding nothing but
  "not YOLO" therefore no longer affects a command from the form or from another template. The user answers in the form,
  or passes `--no-yolo`. Letting it override would erase the warning for a command that stays, which the stacking entry
  forbids for the neighbouring cases.
- An earlier YOLO stays when a later template replaces the command without giving an answer, as today. Only an earlier
  "not YOLO" lapses.
- After a custom agent's command template, switching the declared agent to a built-in one asks the YOLO question again
  instead of restoring an earlier "not YOLO".
- Agents taught by an earlier release get the new refusals too, with a message naming the fix. This matches the
  maintainer's answer of 2026-12-24 for template edits.
- Agent template writes refuse `--permissions` for agents that always run in YOLO mode, and `default` for a choice the
  agent does not have, as the Templates editor already does.
- A shortcut-only edit is refused while the stored template holds a setting that does not fit.
- The clear flags cannot turn an agent template into a command template. That still means deleting and recreating it.
- Typing only spaces around a model ID is not an unsaved change. A stored model with outer spaces opens with Save
  enabled, so that it can be repaired, and closes without asking while untouched.
- While the app has no model list, it saves a model or effort it cannot check. Applying the template later still refuses
  one that does not fit.
- The path-shape check stays separate from the similar one in `crates/farhelm-helm/src/checkout_config.rs`. Sharing it
  would pull an unrelated file into the diff to save about six lines.

## Implementation outline

The work is medium-sized: three PRs, one new wire field with a protocol bump, one shared template check, and one YOLO
combining rule used by the app and the helm. There is no database or on-disk format change.

It extends these existing mechanisms, and builds nothing beside them:

- `LaunchHarness`'s exhaustive capability methods and `compatible_efforts`, for what an agent type offers.
- The predicate inside `apply_template` that recognizes another agent's model, extracted into one private helper with
  two callers.
- `validate_model_or_effort`, for the custom-agent grammar.
- `apply_template` in `crates/farhelm-proto/src/launcher.rs`, the one pure function (`R-AZKKN`) that both sides already
  fold templates through.
- `TemplateShortcutEdit`, as the pattern for a strict edit-only payload.

### 1. One shared validator, beside the two permissive checks

`crates/farhelm-proto/src/launcher.rs` gains one exported pure function and one exported normalizer:

- `check_template_save_values(&TemplateFields, Option<&[LaunchCatalogModel]>) -> Vec<TemplateSaveIssue>`
- `TemplateFields::trim_model(&mut self)`, which trims outer whitespace on `Some(Some(model))`

Per-field helpers stay private. The function is the only source for the per-agent compatibility rules and the new value
checks. It returns every issue as a structured value that names its field, at most one per field, so that the app can
word rows and the helm can word CLI remedies.

Two existing checks do not change, and nothing new is added to them:

- `check_stored_template_fields`: configuration export and import (`R-XQSR9`).
- `check_template_shape`: `PUT /api/templates`, and the editor's choice between Delete with Undo and "Delete
  permanently" (`R-MDN9D`, `R-95N90`, `R-NNAQK`). Undo restores through that route, so a new rule there would break Undo
  for stored templates.

The checks:

1. _Per-agent settings_ (`model`, `effort`, `permissions`, `prompt`; explicit resets count as set). Judged when an agent
   type is set, through the exhaustive `LaunchHarness` methods and `compatible_efforts`. Shells and YOLO-only agents
   offer no approvals choice, so any `permissions` value is refused there, as the editor does today.
   - Judge against `fields.kind.or(fields.implied_kind())`. An agent's edit keeps `kind: None` on a legacy template
     (`R-43G42`). Requiring an explicit Agent kind would refuse every agent field on it and block repair.
   - Skip these checks for a retired agent type, so that both callers keep reporting the retired agent first.
   - A custom effort word on a built-in agent type counts as not offered.
   - For a custom agent type, a model or effort that breaks the custom-agent grammar (`validate_model_or_effort`,
     `R-HBESS`) is an issue on that field, so that agent writes can name it and its clear flag. An effort with no agent
     type is held to the same grammar, as the editor does today. The two permissive checks keep their own grammar
     checks.
2. _Another agent's model._ With an offered built-in agent that has a model choice, and a non-empty catalog, refuse a
   model that no catalog entry offers to this agent while a current (`latest`) entry offers it to another. Borrowed
   catalogs, older non-current IDs and unknown well-formed IDs stay allowed. Name the owning agent when exactly one owns
   it. Partial templates without an agent type skip this check. So does the app while it has no catalog.
3. _Model text._ Judged trimmed. Refuse text that is empty after trimming, and any inner `char::is_whitespace`, even
   with no agent type. This issue takes the place of a grammar issue on the same model.
4. _Folder._ Accept a path starting with `/`, the bare `~`, or a path starting with `~/`. Refuse `~user` (saying it is
   unsupported) and other relative paths (saying to start with `/` or `~/`). Test the text and not the local OS's
   `Path::is_absolute`, since the path belongs to another host. An empty folder is its own issue.

### 2. The Templates editor and Save as template

- `crates/gui/farhelm-gui/src/templates/fields.rs`: `Field::refusal` and `Draft::refusal` delegate checks 1 to 4 to the
  shared validator and map issues to row wording, the custom-agent grammar included. What stays in `fields.rs`:
  `Field::offered` (the Add-field menu, Save as template's candidates, and refusing agent-only fields under "Don't
  switch", `R-867CZ`), the retired container, plain Custom on the Agent tab, and the new-environment home-folder
  refusal.
- An empty folder stays with `Draft::refusal`'s existing "Enter a destination" message. It is not a row error on a field
  that was just added.
- `Draft::template()` and `SavePanel::template()` trim the model. Trim before `check_template_shape`, which applies the
  custom-agent grammar.
- `crates/gui/farhelm-gui/src/templates/editor.rs`:
  - `dirty` compares the draft, with its model trimmed, against the stored template as it is. Typing only a trailing
    space on a clean template then does not enable Save, while a stored model with outer spaces opens with Save enabled,
    as a template with an inferred switch does (`R-867CZ`).
  - `needs_leave_confirmation` keeps its two existing comparisons on the draft as typed, and also returns false when the
    trimmed draft equals the stored template. An untouched legacy value then closes without asking, a trailing space
    typed on a clean template does not ask, and deleting a stored outer space does ask.
  - `wrapper_input` tracking and the legacy launch-kind and workspace-trust handling stay as they are.
  - `finish_save` puts the trimmed fields into the draft and both baselines, and the settled write calls `sync_inputs`,
    so that the Model box shows what was stored.
  - The Folder path help says "an absolute path or starting with ~", as the launcher's does.
- Row refusals and Save as template's error line render as plain text. The new messages must not repeat the model or
  folder text (`R-07RYQ`, `R-BHA03`, `R-N9C6S`). Agent display names are fine.

### 3. Agent template writes

- `AgentVerb::TemplateEdit` gains `clear: TemplateFieldClear`: four booleans, `#[serde(deny_unknown_fields)]`, defaulted
  and skipped when empty, next to `TemplateShortcutEdit`. It cannot live in `TemplateFields`, whose absent and null
  already mean "not given" and "reset" (`R-TQZ9Q`) and which is also the stored format (`R-ZRHPM`).
- Bump `PROTOCOL_VERSION` to the next unused number: 120 if your base is at 119. An older helm would otherwise ignore
  `clear` and save the old fields. Other plans may take the same number while you run. That needs nothing from you,
  since the landing rebase renumbers.
- `validate_agent_verb` in `crates/farhelm-supervisor/src/service/handlers.rs` needs no change: it matches the verb with
  `..`, and four booleans have nothing to bound. Its test `validate_agent_verb_bounds_template_writes` builds a
  `TemplateEdit` in full, so it gains `clear` or stops compiling. The full constructions in the helm's and the CLI's
  tests change the same way.
- CLI: the four flags on `template edit` only. Each conflicts in clap with its set flag. `--clear-prompt` conflicts with
  both `--prompt` and `--prompt-file`, so `--prompt-file - --clear-prompt` fails before stdin is read (`R-GB5BP`).
- Helm, in `write_template_for_agent`, in this order, all of it before any card and for shortcut-only edits too:
  1. A non-empty `clear` counts as a change. Setting and clearing one field is refused.
  2. Before applying clears, refuse with `changes_launch_kind` an edit that gives a command field when the stored
     template sets agent-only fields and its kind (stored, else implied) is Agent, even if the edit clears those fields
     (`R-4BFBR`). Otherwise `--clear-model --command c --yolo` would turn a template stored without a launch kind from
     an agent template into a command template. A stored template that already mixes both sides can still be repaired by
     clearing.
  3. `merge_template_fields` applies clears. Clearing permissions also clears `permission_flags` (`R-2NW45`).
  4. Trim the model of the **merged** template with `trim_model`, before the checks and the card, so that an unrelated
     edit does not store an outer space again. The check for changes made while the card waited keeps comparing the raw
     stored fields (`R-NA2KE`, `R-EAS4J`). `agent create` and `spawn` are untouched, so request digests stay as they are
     (`R-SCFE9`, `R-791W0`).
  5. Keep the existing launch-kind and retired-agent refusals next, each on its own.
  6. Run the shared validator, with the release catalog, on the merged template. One refusal lists every failing field.
     The remedy fits the verb: on edit, the flag that changes the field or its `--clear-*` flag; on create, change the
     flag or leave it out. `--cwd ""` is refused here (`R-JH3ZF`), since only the app had an empty-folder check.
  7. Run `check_template_shape` only when the validator reports nothing. It stops at its first problem and names no
     clear flag, so running it first would hide the other failing fields.
- The manual (`crates/farhelm/src/agent_instructions.rs`) and the clap help describe the checks and the clear flags, and
  stop saying an edit cannot unset any field.

### 4. A YOLO answer on create

Drop the `!create` condition in the helm's check, so that a nonblank `--resume-command` needs `--yolo` or `--no-yolo` on
create too, with the existing refusal text. `--no-resume-command` and blank text still need none. Update both clap help
texts and the manual.

### 5. How YOLO answers combine

One launch has one YOLO answer, and it covers the start and the resume command (`R-TFMRJ`). In `apply_template`, for a
template that sets any command field, judged against the state before the template:

- `command_stays`: the earlier start command is nonblank and the template sets no start command, or the earlier resume
  command is nonblank and the template neither sets nor clears it.
- `adds_command`: the template gives a nonblank start or resume command.

```rust
next.yolo = match fields.yolo {
    // "Not YOLO" cannot speak for a command line this template left in place.
    Some(false) if command_stays => state.yolo,
    Some(answer) => Some(answer),
    // Nobody answered for the new command line, so an earlier "not YOLO" lapses.
    None if adds_command && state.yolo == Some(false) => None,
    None => state.yolo,
};
```

| Earlier answer | Template gives                            | A command stays | Result     |
| -------------- | ----------------------------------------- | --------------- | ---------- |
| YOLO           | "not YOLO"                                | yes             | YOLO       |
| unanswered     | "not YOLO"                                | yes             | unanswered |
| "not YOLO"     | "not YOLO"                                | yes             | "not YOLO" |
| any            | "not YOLO"                                | no              | "not YOLO" |
| any            | YOLO                                      | either          | YOLO       |
| "not YOLO"     | a command line, no answer                 | either          | unanswered |
| YOLO           | a command line, no answer                 | either          | YOLO       |
| any            | only clears the resume command, no answer | either          | unchanged  |

**Custom agents.** A custom-agent command template carries no answer of its own, because the declaration supplies YOLO.
It follows the table, so it drops an earlier "not YOLO". If a later template switches the declared agent to a built-in
one, the question is open again, since nobody said "not YOLO" about that command. A template that only declares the
custom agent, with no command line, keeps the earlier answer.

**Command line.** `agent_launch::resolve_with` applies flags through the same function, which on its own would silently
ignore `--no-yolo` in `--template yolo-cmd --resume-command r --no-yolo`. After folding the flags, set the state's
answer to the explicit flag's answer when one was given. The fold still refuses `--no-yolo` for a custom agent. The
manual and the `--yolo`/`--no-yolo` help say the answer covers every command line of the launch, a template's included.

A launch whose stacked answer is now missing hits the existing refusal. Reword it so that it stays true when a template
did carry an answer, for example: "a command launch needs --yolo or --no-yolo unless a template's answer covers every
command line".

**App.** In `replay` in `crates/gui/farhelm-gui/src/templates/apply.rs`, replace the `choose_command_yolo(yolo)` call
with: when `fields.sets_command_fields()`, set `draft.command.yolo = applied.yolo`. `applied` is the fold's state after
that template, and `replay` already sets draft fields directly, so no new `LaunchDraft` setter is needed. This covers
multi-template batches, repeated picks, a template over a hand-filled Command form, and Restart with. A quick launch
left unanswered opens New through the launcher's own check (`R-AFV1Z`). Answering by hand still replaces the answer.

## The PR stack

Each PR carries its spec edits, their history entries and the changelog fragment its type needs. The rule texts are
under `### Must change`, by the entry numbers given here.

### PR 1: `fix(templates): refuse unusable models and folders at save`

Bookmark: `plan/template-validation-and-stacking/01-save-checks`.

- Code: `crates/farhelm-proto/src/launcher.rs` (validator, `trim_model`, shared model-owner helper);
  `crates/gui/farhelm-gui/src/templates/fields.rs`, `editor.rs` and `save_panel.rs`.
- Comments that become false: in `fields.rs`, the module docs' list of the editor's own refusals and `Field::refusal`'s
  "Its text is not judged against the catalog"; in `editor.rs`, the docs of `dirty`, `needs_leave_confirmation` and
  `refusal` (the catalog judges the model too); in `save_panel.rs`, the doc of `catalog`. In `launcher.rs`,
  `check_template_shape`'s doc says the single-line editor cannot show or preserve hidden characters, which `R-FFS9P`
  contradicts. Correct it in passing.
- Tests:
  - Validator: each check; a kindless legacy agent template; a retired agent skipped; a partial template; an unknown
    custom ID; a borrowed catalog; an older non-current ID; a missing catalog; an empty folder; `~user`; a custom effort
    on a built-in agent; the custom-agent grammar naming its field. Assert that both permissive checks still accept
    every value that only the new checks refuse.
  - Editor: a trailing space neither enables Save nor asks on leaving; saving trims the store, the baselines and the
    box.
  - Editor, stored model with outer spaces: Save is enabled and closing does not ask; deleting only the space asks on
    closing, and Save stores it trimmed; with no stored launch kind, removing the inferred switch still closes without
    asking.
  - Editor: a folder or model holding a hidden or line-separator character is refused without the raw text in the
    message; a stored template that fails only the new checks deletes with Undo; with no model list, a model only
    another agent offers saves, and with the list it is refused.
  - Save as template refuses the three new cases.
  - Extend `every_grandfathered_template_shape_survives_a_move` in `crates/farhelm-helm/src/store/config_bundle.rs` with
    the newly refused values, so that export and import are covered end to end.
  - Rename `incompatible_fields_refuse_saving_but_any_model_text_fits`, whose name becomes false, and update
    `enforced_by` on `R-2AMC4`, `R-BKGDB` and `R-72V1B`.
- Specs: entries 4 to 9, 24, 26, 29, 33, 34 and 35, with the PR 1 wording where an entry gives one.
- History: `spec-lore/HISTORY.md`; `spec-lore/crates/farhelm-proto/src/launch/HISTORY.md`;
  `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md`; `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`;
  `spec-lore/crates/gui/farhelm-gui/src/components/HISTORY.md`.
- Review queue: remove `review_feedback_queue/template-keeps-other-agents-model.md` and
  `review_feedback_queue/template-saves-model-with-space.md` with their `INDEX.md` lines. Keep
  `review_feedback_queue/template-saves-relative-folder.md`, narrowed to the agent commands (its last section covers
  `--cwd .`), and narrow its `INDEX.md` line to match.

### PR 2: `feat(agent-cli): check template writes and add clear flags`

Bookmark: `plan/template-validation-and-stacking/02-agent-writes`.

- Code: `crates/farhelm-proto/src/lib.rs`; `crates/farhelm-helm/src/agent_requests.rs`; `crates/farhelm/src/main.rs`;
  `crates/farhelm/src/agent_instructions.rs`. Test-only: `crates/farhelm-supervisor/src/service/handlers.rs`;
  `crates/farhelm/tests/agent_cli.rs`.
- Comments that become false: in `lib.rs`, on `AgentVerb::TemplateEdit` ("no way to unset a field"); in
  `agent_requests.rs`, on `write_template_for_agent`, `mixes_launch_kinds` and `merge_template_fields`. Cite `R-WVMVV`
  instead of restating it.
- Tests:
  - Wire: `TemplateFieldClear` refuses unknown fields; an empty and a non-empty `clear` round-trip; the pinned protocol
    version.
  - Helm, each asserting that no card was raised: an unoffered model, effort, approvals (YOLO-only agents included) and
    prompt; another agent's model; inner whitespace; relative, `~user` and empty folders; several failures in one
    message; a shortcut-only edit of a legacy template with a bad field.
  - Helm, no card, and every failing field with its `--clear-*` flag in one message: a custom-agent template with effort
    `long_run`, a model and a relative folder, edited with a built-in `--agent`; a Codex template with model
    `gpt-6.2-sol`, edited to a registered custom agent.
  - Helm: `--clear-model --command c --yolo` on a kindless agent template is refused as a launch-kind change, with no
    card; a stored template that mixes both sides is repaired by clearing.
  - Helm: switching a kindless legacy template's agent is refused naming `--clear-model`, then succeeds with it; an
    unrelated edit of that template succeeds; clearing permissions drops the custom flags; a clear-only edit counts, and
    its card shows the result.
  - Helm: an unrelated edit of a template whose stored model has outer spaces stores it trimmed; `agent create` digests
    are unchanged.
  - CLI: each set-plus-clear pair is a usage error; `--prompt-file - --clear-prompt` exits without reading stdin.
- Specs: entries 13 to 17, 19, 21, 22, 28, 30 and 31; the save-check clauses of 18 and 20; the agent-write clauses of 7,
  8, 24, 26 and 29; 23 for the save-value rule; 32 except its create clause; and `enforced_by` on `R-4BFBR`.
- History: `spec-lore/HISTORY.md`; `spec-lore/crates/farhelm-proto/HISTORY.md` (the protocol bump);
  `spec-lore/crates/farhelm-proto/src/launch/HISTORY.md`; `spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md`;
  `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md`; `spec-lore/crates/farhelm/src/agent/HISTORY.md`.
- Review queue: remove `review_feedback_queue/agent-template-saved-with-unoffered-choices.md` and
  `review_feedback_queue/template-saves-relative-folder.md` with their `INDEX.md` lines.

### PR 3: `fix(templates): keep YOLO answers honest when stacking`

Bookmark: `plan/template-validation-and-stacking/03-yolo-stacking`.

- Code: `crates/farhelm-proto/src/launcher.rs` (`apply_template`); `crates/farhelm-helm/src/agent_launch.rs`;
  `crates/farhelm-helm/src/agent_requests.rs` (the create check and its comment);
  `crates/gui/farhelm-gui/src/templates/apply.rs`; `crates/farhelm/src/main.rs`;
  `crates/farhelm/src/agent_instructions.rs`. Comment-only: `crates/gui/farhelm-gui/src/launcher.rs`;
  `crates/gui/farhelm-gui/src/launcher/draft.rs`; `crates/gui/farhelm-gui/src/templates/dispatch_tests.rs`.
- Comments that become false: replace each quotation of `R-VBXRE`, `R-DSP39` and `R-GGHZ4` ("exactly as by hand", "later
  ones win") with the rule ID and the local consequence, in the files above and in
  `crates/gui/farhelm-gui/src/templates/apply_tests.rs`. In `crates/farhelm-proto/src/launcher.rs` that is the module
  docs, the docs of `apply_template` and `apply_templates`, and the test docs that quote `R-VBXRE`. The module docs of
  `apply.rs` say only things with no hand edit are set directly; say there why the replay sets the YOLO answer from the
  fold.
- Tests:
  - Fold: every row of the table; a launch-only "not YOLO" over a YOLO resume command; an answer-only template; "not
    YOLO", then a custom-agent command template, then a built-in command template without an answer, which leaves it
    open; a template that only declares the custom agent, which keeps the earlier "not YOLO".
  - Helm: `--template yolo-cmd --template not-yolo-resume` stays YOLO; `--template yolo-cmd --no-yolo` and
    `--template yolo-cmd --resume-command r --no-yolo` are "not YOLO".
  - Helm, each refused naming both flags: `--template not-yolo-cmd --resume-command r`;
    `--template not-yolo-cmd --template unanswered-resume`; `--template unanswered-cmd --template not-yolo-resume`;
    `--template unanswered-cmd --template only-not-yolo`.
  - Helm: a new test `a_template_creates_resume_command_needs_its_own_yolo_answer`, with blank text and
    `--no-resume-command` accepted.
  - App: both directions within a batch, across two picks, over a hand-filled form, and in Restart with.
  - App: update `generic_custom_command_template_clears_an_old_registration` in `apply_tests.rs`. It pins today's
    behavior ("the built-in keeps its explicit answer"); its last assertion becomes an unanswered command.
  - Manual: extend `the_manual_asks_for_a_yolo_answer_with_a_templates_resume_command` to create and edit, and to a
    command line added to a template.
- Specs: entries 1, 2, 3, 10, 11, 12, 25, 27 and 36; the YOLO clauses of 18 and 20; 23 for `R-GGHZ4`; the create clause
  of 32.
- History: `spec-lore/HISTORY.md`; `spec-lore/crates/farhelm-proto/src/launch/HISTORY.md`;
  `spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md`; `spec-lore/crates/farhelm/src/agent/HISTORY.md`;
  `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`.
- Optional: a short pointer in `website/docs-notes.d/` that "the later template wins" now has a YOLO exception. Facts
  and pointers only.
- `TODO.md`: this is the last code PR, so it removes **both** covered entries, "Apply one save-time validation standard
  across the desktop template editor and agent template commands." and "Require a YOLO answer on new resume-only
  templates and fix template stacking in both directions."

## Execution mode

No-workhorse mode, by the maintainer's explicit choice.

- Never send a unit of your own decomposition of this work to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If galaxy-brain is already
  active when you start, this paragraph is the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they are likely to finish the work sooner
  without costing quality. That is your judgment. Concurrent agents that might conflict can work in separate worktrees
  or jj workspaces, placed per `AGENTS.md`, "Agent scratch space", whose results you merge back. You own the stack and
  every PR.
- Give a delegate a bounded unit within the outline above. An unapproved new mechanism is outside its task: if it finds
  it needs one, it leaves that part unimplemented and reports the dependency, the checks it ran and what is incomplete.
- A sub-agent whose model is not available natively is launched through `scode-harness-shellout`.

These run regardless of the delegation rule above, and are never routed through galaxy-brain (`plans/AGENTS.md`,
"Sub-agents this file requires"):

- the resume check, on your own model;
- the cold read of a Blocked question and the cold read of the delivery report, on your own model;
- the spec-compliance review, on your own model, one reviewer per shard when the routing splits;
- the final user-facing text review, on `gemini-4-neon` at `high` effort via Antigravity, with no substitute model
  (`.agents/user-facing-text-review.md`).

The review gate and the scope reassessment review are independent reviews and not units of your decomposition either.
The gate runs at the model and effort demanded below; scope reassessment runs at your own.

## Resource watchdog

This is mandatory. An unattended run fans out builds, worktrees and test directories, and a full disk or an OOM kill
ends it with no signal. Start the watchdog right after the resume protocol and before the first delegation, and keep it
running for the rest of the plan.

Use the Deno script `scripts/watchdog` bundled with the `scode-build-goal` skill, beside that skill's `SKILL.md`.
Resolve its path at run time with symlinks resolved, and write no watchdog of your own. Its module docs describe each
subcommand's output.

**What it watches.**

- Status file: `farhelm-plan-template-validation-and-stacking-watchdog.json` in the parent directory of the executing
  checkout, derived the way `scode-build-goal`'s "Placing the files" section derives it. It never goes in the record's
  directory. Pass it as an absolute path.
- Watched paths, each passed to `sample` as `--path`: the root of the checkout, the home directory, the system temporary
  directory, the directory holding the status file, your own scratch directory, and any worktree or build directory you
  later create on another filesystem (restart the sampler with it added).
- Interval: 60 seconds. Do not lengthen it.
- The script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, for one smaller than
  20 GiB), or under 10% free while also under 20 GiB; memory, any cgroup limit included, under 10% available while also
  under 4 GiB. It reports a shortage once, again each time another quarter is lost, and once on recovery.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, then
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
status file is two sample intervals old. Whenever either is re-armed or restarted, stop the other and arm both again,
observer first, then run `check`. An expiry notice is routine. A monitor exit is a monitoring failure.

**Delivery in Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with
the same arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load
the `skillette` skill and follow that entry). Then run `check` and keep working. The observer goes first because it
relays only events recorded after it started. It exits with status 10 on the first event or on a heartbeat going stale.
On that callback, acknowledge it and arm a fresh observer. After a `STALE`, also stop the hung sampler with
`wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new sampler. Then run `check` and act. Stop
this session's own runs only through their handles. The wake-up arrives when the current turn ends, and only in an
interactive session with a connected client; a `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, and do not count a process-exit notification as delivering alerts from a sampler that is still running.
Without `deno` there is no watchdog at all, which counts as a dead monitor: launches pause until it is installed.

**Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status files
in your scratch directory with `--interval 5`, run the same way as the real ones. A sampler run with `--synthetic-alert`
delivers an `ALERT`. A sampler killed through the `pid` in its status file is reported as an exit. A sampler run with
`--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample intervals of the sample
it missed. Stop the throwaway runs afterwards.

**Acting on it.**

- Run `watchdog check --status <file>` before every new workload launch, and at natural boundaries (a delegate
  returning, a PR finished, a handoff).
- A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to act. Stop
  launching delegates, remove finished worktrees and build caches this run owns, wait for or kill the delegate most
  likely responsible, and resume launches only once `check` passes. Never delete anything another agent owns. If nothing
  you own can free enough, record the shortage in the log as a blocker and keep launches paused. A disk alert that
  cannot be cleared is a reason to give the claim back, per the paragraphs after step 12 of
  `plans/.agents/executing.md`, "Executing one plan".
- A monitoring failure (a `STALE` or `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable
  source) pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after
  stopping a hung one, so that two never write the same status file. A sampler that dies again before writing a sample,
  or a source that stays unreadable after a restart, is logged as a blocker and not retried before the next natural
  boundary.
- A `RECOVERED` or `FRESH` line needs nothing beyond that `check`.

**Lifecycle.** Record the monitor handles, the status and watched paths, and the delivery mechanism in the working log,
and carry the watchdog's state in every handoff note. If the status file's heartbeat is still fresh when a session
starts, an earlier session's monitors are still running: stop them through the handles the log records where that works,
and otherwise kill the `pid` the status file names, before starting your own. Ignore callbacks from runs this session
did not arm. A resumed session runs `check` before its first launch, because the sampler does not repeat an alert it
already delivered. Stop your monitors when the plan closes (`plans/.agents/executing.md`, "Executing one plan", step
12).

## PR discipline

- Build a linear stack with the `jjstack` skill, one reviewable change per PR, as laid out above. Bookmarks are
  `plan/template-validation-and-stacking/<nn>-<short-name>`. You may split a PR further when that makes it easier to
  review, renumbering as needed, as long as each PR leaves the spec tree true.
- The base is `main@origin` as set up at step 6 of `plans/.agents/executing.md`, "Executing one plan", or this plan's
  own open PRs on a resume. It is never another plan's PRs.
- Once that base is set up, stay on it. Never rebase onto `main@origin` between PRs or before delivery, whatever lands
  on `main` meanwhile. The landing monitor does the one careful rebase. If `main` moved in a way that affects the stack,
  note it for the report.
- PRs stay drafts. Never mark one ready, and never merge.
- Do not add code in one PR that a later PR of the stack deletes. When a PR needs correcting, restructure it rather than
  stacking a correction on top. That applies to all of this plan's open PRs, including ones an earlier run built.
- Before every push of a plan bookmark, do what step 9 of `plans/.agents/executing.md`, "Executing one plan", says: run
  `queue status`, confirm the line still carries your claim id, and push the records first.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. This plan does not change the public custom-agent CLI
  contract, so the `custom-agent-contract.md` exception does not come into play.
- Commit messages, PR titles and changelog fragments follow `AGENTS.md`, "Conventional Commits" and "Changelog
  fragments", as those sections stand when you run. Choosing and reporting checks follows `AGENTS.md`, "Tests and
  validation", and the files it names. This plan adds no checks of its own to those.
- Fold small, obvious, unambiguous fixes you or a reviewer notice into the owning PR (`plans/AGENTS.md`, "Trivial fixes
  go in the work, not the report"). If an intended change alters a rendered golden scene, that section says how to
  update it.

## Review gate

Before you finish any PR, and before its spec-compliance review, have its changes reviewed by **one fresh-context agent
on `opus` at `high` effort**. This is an explicit demand for that model and effort, not a unit for you to pick a model
for. Launch it natively when your harness can, and otherwise through `scode-harness-shellout`, whose files own the
launch mechanics. "Fresh context" means the reviewer starts with none of this session's conversation. The gate is a
single agent and never a swarm.

The reviewer has no other context, so the prompt carries this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also names the root of the checkout, the commit range to review as git commit ids, this goal file with its
`## Decisions`, and the findings file in your scratch directory. For the test changes it includes the full text of
`.agents/test-authoring.md` verbatim (`AGENTS.md`, "Tests and validation").

Address what it finds before moving on: fix it in the owning PR, or record in the working log, with evidence, why a
finding is wrong.

## Scope reassessment

Before you implement a substantial departure from the outline, have a fresh-context sub-agent at your own model and
effort review it. Supply the TODO entries, the maintainer's decisions, the outline, the current diff, and the proposed
departure: what changed, why it is necessary, and which simpler alternative you ruled out. Give it a private findings
file and this charter in full:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Signs of such a departure here: a second place that decides what an agent type offers, a new check inside
`check_template_shape` or `check_stored_template_fields`, a migration of stored templates, a compatibility layer for the
clear field, or a second function that combines YOLO answers. These are examples and not a blacklist. Repeated
corrective reviews of the same component also call for reassessing whether it is needed before another repair round.

Do not schedule this periodically or run it for every helper. A close reuse-versus-duplication call that planning did
not foresee is yours to decide after the reassessment, when every option stays within the agreed scope. Log it as
DECISION.

## Decision logging

Log major design decisions in the working log as they happen, with a scannable DECISION label and the alternatives
considered, especially ones that could reasonably have gone another way. The maintainer will ask for them later, so an
unlogged decision is a hidden one.

## When something needs a decision

Nobody watches this conversation, so a question asked in it is a question nobody answers. Never ask the maintainer
anything there: no direct question, no question tool or approval prompt you can choose to raise, no "want me to also
...?" at the end of a turn, no menu of next steps, and no turn that ends waiting for a confirmation. That holds whatever
a skill or your harness suggests, and it covers optional questions and offers too.

Every fork goes one of two ways:

- **You decide it.** Routine implementation forks within the agreed scope are yours. Take the option that best fits this
  plan, its Decisions and the specs, log it as DECISION if it is consequential, and carry on. Drop planner-invented
  machinery that turns out to be unnecessary when the requested behavior and the repository constraints still hold.
- **It is a block.** A material scope expansion, a weakened guarantee, an omitted required behavior, or a rule change
  that needs the maintainer and is not listed under `### Must change` needs the maintainer's decision. A review finding
  or a logged decision is not authorization. Finish the independent authorized work first, then block per
  `plans/.agents/executing.md`, "Executing one plan", step 10.

Things the maintainer should know, optional extras and possible follow-ups go into the delivery report as statements.
They are never a reason to stop, ask or block.

One is known already and belongs in the report: a template stored without a launch kind that holds only an agent type
can become a command template through `--command`. That predates this work, the plan does not depend on it, and closing
it would be a separate change.

## Done criterion

The goal is achieved when every PR in the stack exists as an open draft and has passed its review gate, together they
achieve the goal above, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is not your job.

Delivering the report is your closing step and not part of the goal. Before it, run step 11 of
`plans/.agents/executing.md`, "Executing one plan": the whole-stack spec-compliance review, then the one user-facing
text review, which applies here because refusals, help text and CLI output change.

## Spec compliance

The planning review ran on the draft of this plan, and its findings are folded in. During execution the spec-compliance
review runs as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, say. All three PRs edit spec files,
so each one gets a step 8 review after its ordinary review gate. When a pass is finished, and what a follow-up fix
needs, is decided by `.agents/spec-compliance-review.md`, "Repeating a review", and by nothing in this file. Verified
local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime checks.

A rule change that is not listed under `### Must change` and that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block. An unlisted one that does not meet
that bar is an ordinary co-change in the PR that needs it.

### Must honor

- **`INTERNALS.md`:** `R-48XTJ` (exhaustive dispatch); `R-Y8JWQ` (right wire shape, then bump); `R-JF35D` (every rule
  naming a changed flag); `R-SMCM7`, `R-F64VS`, `R-4DGJ9` (confirmed decisions reconciled everywhere: `R-HC4R4`,
  `R-6W088`, `R-ZZXEG`, `R-CRWGR`); `R-STXSN`; `R-PKF9T`, `R-KT45S` (the helm owns template policy, and writes wait for
  approval); `R-R73TB`.
- **`CONTRACT/global.md`:** `R-0GZCQ`, `R-KJ5VF`, `R-EF0DR` (concrete refusals, the same in app and CLI); `R-039HR`;
  `R-569FE`, `R-BN9KY` (trust checks stay strict); `R-765KA`.
- **`CONTRACT/templates.md`:** `R-1RSBF` (Save is enabled exactly when it would change what is stored); `R-BKGDB`;
  `R-867CZ` ("Don't switch" offers only host, destination, name); `R-HBESS`; `R-94924`; `R-4VP47`, `R-BHA7C`; `R-CM2KA`,
  `R-SAH4H`, `R-VB8K5`, `R-0ZDVS`, `R-THAAP`, `R-MHSFN`, `R-GAE06`, `R-1EEKC`, `R-G1759`, `R-5YPHQ`, `R-RDBA3`,
  `R-TSDZ2`.
- **`CONTRACT/templates-quick-launch.md`:** `R-W7W3F`, `R-S53ZM`, `R-4FH5Z`, `R-12PKE`.
  **`CONTRACT/sessions-lifecycle.md`:** `R-JCMPE`, `R-2YBBH`.
- **`CONTRACT/security.md`:** `R-07RYQ` (no unescaped stored text in refusals); `R-GTD84` (older templates still
  import).
- **`CONTRACT/desktop-chrome-and-ui.md`:** `R-4J7VJ`, `R-01W00`.
- **`CONTRACT/launch-agent-options.md`:** `R-0WA5C`, `R-XB084`, `R-58YZZ`, `R-98DHP`, `R-N4N6K`, `R-65SFS`, `R-KRCHY`
  (catalog spelling, borrowed catalogs, older IDs, sole-owner naming, missing catalog).
- **`CONTRACT/launcher-flow.md`:** `R-JH3ZF`, `R-A9P49` (folder forms, empty refused everywhere); `R-4S0VS`; `R-YX48Z`,
  `R-WEB5Y` (whether a folder exists is judged at launch); `R-JWW47`, `R-RHA5A` (no readiness checks at save).
- **`CONTRACT/session-creation.md`:** `R-TFMRJ`, `R-Z3TQ4`, `R-M92Q2` (the answer covers both command lines, and command
  text is never parsed); `R-14MQV` (placeholder placement is still refused at save); `R-Q8HQG`, `R-EZ7S8` (a quick
  launch stopped for a missing answer says so); `R-C1SZ9`, `R-2XND9`, `R-4Y697`, `R-G0SAA`, `R-QH23V`, `R-Z9SJZ`,
  `R-EJHF8`, `R-0Z8G0`, `R-C4JRZ`, `R-YQCPT`, `R-P62NG`, `R-MKK54`, `R-WN0VK`.
- **`CONTRACT/harness-*.md`:** `R-MNKMN`, `R-ZKT83`, `R-DGSFQ`, `R-SN1KA`, `R-WQSFF`, `R-8TXJ4`, `R-BJAP4`, `R-DZD9X`,
  `R-Y8VWY`, `R-01MKA`, `R-J6HT3`, `R-50J8Y`, `R-EJJFQ`, `R-MM2GQ`, `R-GSEYX`, `R-GXK7M`, `R-Z7D9B`, `R-4DPD7`,
  `R-K1R78`, `R-4BWJH`.
- **`CONTRACT/durability-and-upgrades.md`:** `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-7H7DZ` (clean bump, no shims);
  `R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-CC2S1` (stored templates stay readable).
- **`CONTRACT/agent-cli-launch.md`:** `R-4BFBR` (no launch-kind switch by edit, clears included); `R-HVVWM`, `R-3R2PJ`
  (flags edit the templates' result, and a custom declaration answers YOLO); `R-43G42` (kindless templates are not
  migrated); `R-EAS4J`, `R-M2T0G`, `R-2AB7P`, `R-FQ8HD`, `R-D3JF5`, `R-XNJQT`, `R-62JFN`, `R-64YSH`, `R-P4V7C`,
  `R-26DT9`, `R-83CE3`, `R-1K3Z6`, `R-2Q33Z`; `R-9XRNS`, `R-WAKXR`, `R-WS66A` (keyed retries never make a second
  session).
- **`CONTRACT/agent-cli-approvals.md`:** `R-RS4TZ`, `R-Z7K9Q`, `R-2SP52` (approval first, and the card shows the whole
  resulting template); `R-8C1PK`, `R-KMZV5`, `R-6HYAQ`, `R-HB607` (hosts that ask before YOLO still refuse command
  launches); `R-XBBYS`, `R-H87KX`; `R-PQBQ7`, `R-6FZ3Q`; `R-M77NW`, `R-E5YEC`, `R-0HEFD`, `R-CZKAR`, `R-MPB3Y`.
- **`CONTRACT/agent-cli-core.md`:** `R-W5QJT`, `R-P0WHH` (listings withhold command text); `R-TFNEP`, `R-41NWD`,
  `R-B77ZX` (manual matches the CLI); `R-W3QEM`, `R-115XT`, `R-Z7720`, `R-ZEPEX`.
- **`SHARED/running-sessions.md`:** `R-A2BX8`, `R-ZD671`, `R-V6CP2`, `R-6TQQR`: everything taught before still works,
  except what `R-6W088` records.
- **`crates/SHARED/agent-relay.md`:** `R-QYJS7`, `R-MT5QX`, `R-716X2`, `R-AHEN3`, `R-657YV`, `R-B227N`, `R-KC3RE`.
- **`crates/farhelm-proto/CONTRACT.md`:** `R-AF6SM`, `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-5MTN3`.
- **`crates/farhelm-proto/src/launch/CONTRACT.md`:** `R-AZKKN` (one pure function); `R-2NW45`, `R-XTVNJ` (flags go with
  permissions); `R-TZYXB`, `R-0MJYJ` (borrowed and older models); `R-53JY9`, `R-Q9RWS`, `R-JGKYE`, `R-M72RW`, `R-7K330`,
  `R-NQHRB`, `R-1Z1R5`.
- **`crates/farhelm-helm/`:** `R-HQ281`, `R-TQZ9Q`, `R-E1FN4`, `R-4X5BZ`, `R-2ZF2Q`, `R-Y9CTY`, `R-X51GJ`, `R-4DY22`,
  `R-T25SQ`, `R-ZRHPM` (launches); `R-V36Z3`, `R-R06S3`, `R-FZ48T`, `R-GCNBH`, `R-EPJHB`, `R-D4D9C`, `R-SCFE9`,
  `R-791W0`, `R-0Z7AZ`, `R-WKNSN`, `R-4DWBD`, `R-PNGFN`, `R-ACPZM`, `R-NA2KE`, `R-VAWDN`, `R-C1G84` (agent requests);
  `R-XC261`, `R-6CE4M`, `R-P9FQE`, `R-GYDYA`, `R-REJAN` (approvals); `R-XQSR9`, `R-YDKKK`, `R-YQD2C` (store).
- **`crates/farhelm-supervisor/src/service/core/CONTRACT.md`:** `R-RASGT` (whether a folder exists stays a launch
  question), `R-1F0W7`.
- **`crates/farhelm/src/agent/`:** `R-GB5BP` (usage errors before stdin is read); `R-9WBEC`, `R-8JK9F`, `R-HD9FB`,
  `R-WB4DB`, `R-T5BK9`, `R-5D35T`, `R-RH61W`, `R-0M53W`, `R-PZPBN`, `R-4WHFW`, `R-YM73E`, `R-ZA0RA`, `R-RMDS0`,
  `R-GAA80`, `R-YJM85`.
- **`crates/gui/`:** `R-QXHSW` (Save refreshes the baseline, and here the Model box); `R-95N90`, `R-E3M68`; `R-1V9GY`,
  `R-GFBK1`, `R-01R5P`, `R-2CBD0`, `R-XWHTV`, `R-AFV1Z`, `R-1AB5B`, `R-GESSP`; `R-BHA03`, `R-N9C6S`, `R-NJES0`,
  `R-XWXS5`; `R-Q6PFX`, `R-G645K`.
- **`crates/INTERNALS.md`:** `R-C3KTG`, `R-07KG1`, `R-WKWRY`.

### Must change

**Approval.** The maintainer authorized all spec updates that follow from this plan, so every entry here is covered.
**[maintainer-confirmed]** marks the entries that would otherwise have needed an explicit decision (YOLO safety rules,
compatibility exceptions, and removing fields by an agent's edit). For those, record the maintainer's approval of this
plan as the confirmation in history (`R-SMCM7`). The answer of 2026-12-24 behind today's `R-HC4R4` covered template
edits only, so new history entries cite this plan's approval and not that answer. **[routine]** marks the entries that
follow directly from the settled behavior.

**Two PRs, one rule.** Where a rule changes in two PRs, each PR adds only the clauses its code makes true. The text
below is the final state, with the PR 1 text given where it differs.

**New rules.** Mint IDs with `scripts/spec-for new-id`. Until then this section calls the new rules "the save-value
rule" (entry 8), "the pre-card rule" (15), "the validator rule" (26), "the stacking rule" (27) and "the clear-field
rule" (31). Where a planned text says `<save-value rule>`, write the minted ID.

**Enforcement.** Every new rule gets an `enforced_by:` paragraph. Every edited rule keeps its own and adds the PR's new
tests, or `review` where no test fits. In particular:

- `a_template_creates_resume_command_needs_its_own_yolo_answer` joins `R-HC4R4`, `R-CRWGR`, `R-6W088` and `R-ZZXEG`.
- The helm's stacking tests join `R-RWJSJ`, `R-6W088` and `R-ZZXEG`.
- The save-refusal tests join `R-6W088`, `R-ZZXEG` and the pre-card rule.
- The kindless `--clear-model --command` test joins `R-4BFBR`, which has only `review` today.
- `generic_custom_command_template_clears_an_old_registration` joins `R-YMH1Y`.

#### `CONTRACT/templates.md`

1. **`R-GGHZ4`** (PR 3) **[maintainer-confirmed]**
   - Current summary: "Fields a template omits keep the launcher's current values, so templates stack and the later one
     wins on overlap."
   - New summary: "Fields a template omits keep the launcher's current values, so templates stack and the later one wins
     on overlap, except that a template's "not YOLO" never replaces the answer for a command line it leaves in place,
     and a command line added without an answer drops an earlier "not YOLO"."
   - Current detail: "Applying `my-codex` and then `myproject-webbuilder` applies both, the later one winning where they
     overlap."
   - New detail, appended to the current one: "The YOLO answer covers both command lines of a launch (R-TFMRJ), so
     "later wins" would let an answer about one speak for the other. A template that gives a start or resume command
     without an answer drops an earlier "not YOLO" and leaves the question open; an earlier YOLO stays. A template's
     "not YOLO" counts only when no earlier start or resume command stays in place; otherwise the earlier answer, or the
     lack of one, stands. That includes a template that sets only the answer. An answer given by hand or by a
     command-line flag (R-RWJSJ) still replaces the current one."
2. **`R-VBXRE`** (PR 3) **[maintainer-confirmed]**
   - Current summary: "Applying a template is exactly the same as making its edits by hand: it sets only its own fields,
     the result stays editable, and templates can be applied in sequence."
   - New summary: "Applying a template is the same as making its edits by hand, except for how YOLO answers combine
     (R-GGHZ4): it sets only its own fields, the result stays editable, and templates can be applied in sequence."
   - Current detail, the sentence that changes: "Applying one is exactly the same as making its edits by hand in the
     launcher, and nothing more."
   - New detail, that sentence: "Applying one is the same as making its edits by hand in the launcher, and nothing more,
     except that its YOLO answer combines with the current one as R-GGHZ4 says."
3. **`R-DSP39`** (PR 3) **[maintainer-confirmed]**
   - Current summary: "Applying a template makes its edits exactly as hand edits would, in order: launch kind, agent
     type, then every other field."
   - New summary: "Applying a template makes its edits as hand edits would (YOLO answers combine per R-GGHZ4), in order:
     launch kind, agent type, then every other field." The detail does not change.
4. **`R-2AMC4`** (PR 1) **[routine]**
   - Current summary: "In the editor, choices follow the agent type when set; other fields need no agent type; the model
     takes free text."
   - New summary: "In the editor, choices follow the agent type when set; other fields need no agent type; the model
     takes any ID without whitespace, except a current catalog model only other agents offer."
   - Current detail: "Choices are model, effort, permissions and similar."
   - New detail: "Choices are model, effort, permissions and similar. IDs the catalog does not know, and older ones it
     no longer lists as current (R-XB084), are allowed."
5. **`R-FFS9P`** (PR 1) **[routine]**
   - Current summary, its end: "while keeping its raw value across saves (R-MHSFN, repository and custom-agent
     exceptions in detail)."
   - New summary, its end: "while keeping its raw value across saves unless a save check trims or refuses it (exceptions
     in detail)."
   - Current detail, the list of exceptions: "(subject to R-MHSFN's save refusals for session names and commands, to the
     repository grammar of R-V4HG8, which has no such characters, so saving refuses them in a repository, and to a
     custom agent's model grammar below)".
   - New detail, that list: "(subject to R-MHSFN's save refusals for session names and commands, to the repository
     grammar of R-V4HG8, which has no such characters, so saving refuses them in a repository, to the model check, which
     trims outer whitespace and refuses it inside, to the folder check, which refuses a path that starts with a hidden
     character, and to a custom agent's model grammar below)".
   - Current detail, on a field the user has edited: "a save stores the raw text, subject to the same refusals."
   - New detail, that clause: "a save stores the raw text, subject to the same checks."
6. **`R-W310D`** (PR 1), detail only **[routine]**
   - Current: "Exceptions: an inferred launch-kind switch or a removed legacy workspace-trust field enables Save but
     never makes leaving ask."
   - New: "Exceptions: an inferred launch-kind switch or a removed legacy workspace-trust field enables Save but never
     makes leaving ask. Outer spaces in a stored model ID, which Save trims, also enable Save, but leaving asks about
     them only once the user has changed the model."
   - History: outer spaces in a stored model ID enable Save on opening, so that the template can be repaired, and do not
     make leaving ask by themselves.
7. **`R-NNAQK`** (PR 1; agent writes in PR 2) **[routine]**
   - Current summary, its first sentence: "A stored template that fails the shared save check, so that Undo could not
     restore it, shows "Delete permanently" with no undo; the label the user saw decides whether undo is offered."
   - New summary, that sentence: "A stored template that fails the store's shape check, so that Undo could not restore
     it, shows "Delete permanently" with no undo; the label the user saw decides whether undo is offered."
   - Current detail, its opening: "For a stored template that fails the shared save check (R-95N90; the editor's own
     further refusals do not count),".
   - New detail, its opening: "For a stored template that fails the store's shape check (R-95N90; the further checks the
     editor and agent writes make do not count),". PR 1 says "the editor's further checks do not count".
   - History: the name of the check changed, and the maintainer-approved guarantee did not.
8. **New: the save-value rule**, under "What a template save accepts" (PR 1; agent writes in PR 2) **[routine]**
   - Current: no current rule.
   - Summary: "Saving a template, in the app or by an agent, trims its model ID and refuses settings its agent type does
     not offer, a current catalog model only other agents offer (cases in detail), a blank model ID or one with
     whitespace, and a folder that is neither absolute nor `~` or under `~/`; templates already stored with such values
     stay usable for export, import, repair and Delete with Undo." PR 1 says "in the app" only.
   - Detail: "The settings are model, effort, permissions and initial prompt, explicit resets included. A template with
     no agent type may hold any of them, since another template can supply the agent, but its model text is still
     checked. An agent type whose only approval mode is YOLO (R-4BWJH, R-Y8VWY) offers no permissions choice, so any
     value is refused. The catalog check follows R-0WA5C and R-XB084: borrowed catalogs count as the agent's own, and
     unknown or older IDs are allowed. While the app has no model list (not read yet, or its read failed), it cannot
     tell which models and efforts an agent offers, and saves them. Applying the template once the list is read still
     refuses them (R-94924). `~user` is refused (R-A9P49). A template that names a retired agent type is refused for
     that first (R-WQSFF, R-SN1KA). The checks stay out of the store's shape check (R-NNAQK) and the configuration
     import check (R-GTD84), so an older template is never lost to them."

#### `CONTRACT/index.md`

9. **The allowances for `CONTRACT/templates.md`** (PR 1) **[routine]**, bookkeeping only
   - Current: the size allowance's reason opens "44 rules, one per reviewable promise; 26.2 KB", and the summary
     allowance's "44 rule summaries come to 6.5 KB".
   - New: the same reasons with the counts and sizes the file holds after the save-value rule. Refresh the sizes in PR 2
     and PR 3 if they have moved.

#### `CONTRACT/harness-custom.md`

10. **`R-XR5J9`** (PR 3), detail only; the summary stays true **[maintainer-confirmed]**
    - Current: "A later built-in or undeclared command still uses the explicit YOLO answer the user or a template set."
    - New: "A later built-in or undeclared command still uses the explicit YOLO answer the user or a template set,
      combined as R-GGHZ4 says."
    - History: name it in the `R-GGHZ4` entry of `spec-lore/HISTORY.md`.

#### `CONTRACT/agent-cli-launch.md`

11. **`R-HC4R4`** (PR 3) **[maintainer-confirmed]**
    - Current summary: "A command line in a template write, or a nonblank resume command in a template edit, needs
      `--yolo` or `--no-yolo` with it."
    - New summary: "A command line or a nonblank resume command in a template write needs `--yolo` or `--no-yolo` with
      it."
    - Current detail: "An edit needs the answer whenever it gives a nonblank resume command, even an unchanged one.
      `--no-resume-command` and a blank value need none. The answer replaces the stored one and speaks for both command
      lines, so it is `--yolo` when either one bypasses safety checks. Why: the stored answer was given about the
      command lines the template had then, and it covers the resume command too (R-TFMRJ), so a resume command must not
      inherit an answer nobody gave about it."
    - New detail: "A create or an edit needs the answer whenever it gives a nonblank resume command, even one an edit
      leaves unchanged. `--no-resume-command` and a blank value need none. The answer speaks for both command lines, so
      it is `--yolo` when either one bypasses safety checks, and an edit's answer replaces the stored one. Why: the
      answer covers the resume command too (R-TFMRJ), so a resume command must not inherit an answer nobody gave about
      it, from the stored template or from one it is stacked on."
12. **`R-RWJSJ`** (PR 3) **[routine]**
    - Current summary, which stays: "A verb-required flag (`--cwd`, target host) may be omitted when an applied template
      sets it; an explicit flag wins over a template."
    - Current detail: none.
    - New detail: "An explicit `--yolo` or `--no-yolo` replaces the templates' answer and speaks for every command line
      of the resulting launch, a template's included; a custom agent declaration still refuses `--no-yolo`. A
      `--command` or nonblank `--resume-command` given without either flag drops a template's "not YOLO" (R-GGHZ4). The
      launch is then refused naming both flags, unless a custom agent declaration supplies the answer (R-3R2PJ)."
13. **`R-WVMVV`** (PR 2) **[maintainer-confirmed]**
    - Current summary: "Agent template writes cannot unset a field; dropping one means deleting the template and
      creating it again."
    - New summary: "An agent's template edit can remove only the model, effort, permissions and initial prompt, each
      with its own `--clear-` flag; dropping any other field means deleting the template and creating it again."
    - Current detail: "The template is deleted with `farhelm agent template delete <name>`. Why: the templates listing
      withholds command text, so an agent cannot reproduce a template it did not write, and replacing the whole template
      would silently drop that text."
    - New detail: "The flags are `--clear-model`, `--clear-effort`, `--clear-permissions` (custom permission flags go
      with it) and `--clear-prompt`. The template is deleted with `farhelm agent template delete <name>`. Why: these are
      the settings that can stop fitting when the agent type changes. The templates listing withholds command text, so
      an agent cannot reproduce a template it did not write, and replacing the whole template would silently drop that
      text."
14. **`R-FVC4K`** (PR 2) **[routine]**
    - Current summary: "`agent template edit` sets only the given fields; a new name kind defaults to base and changes
      only as given; a kind without a name is refused."
    - New summary: "`agent template edit` changes only the fields given or cleared (R-WVMVV); a new name kind defaults
      to base and changes only as given; a kind without a name is refused."
    - Current detail, first sentence: "`farhelm agent template edit <name>` takes the same flags as create."
    - New detail, first sentence: "`farhelm agent template edit <name>` takes the same flags as create, plus the
      shortcut clears (R-2AB7P) and the field clears (R-WVMVV); setting and clearing the same field is refused."
15. **New: the pre-card rule**, under agent template writes (PR 2) **[routine]**
    - Current: no current rule.
    - Summary: "An agent's template write that fails the save checks (`<save-value rule>`) is refused before any
      approval card, naming every failing field and how to fix or clear it."
    - Detail: "The checks judge the template the write would store, so an edit that changes only the agent type or a
      shortcut is refused while a stored setting does not fit. Nothing is dropped on the agent's behalf (R-8RFZD). A
      change of launch kind (R-4BFBR) or a retired agent type is refused first, on its own. The store's shape check
      (R-MDN9D) runs only once the save checks pass, since it stops at its first problem."

#### `CONTRACT/launch-agent-options.md`

16. **`R-8RFZD`** (PR 2) **[routine]**
    - Current summary, last clause: "and `agent template edit` preserves unspecified fields."
    - New summary, last clause: "and `agent template edit` keeps fields it was not told to change or clear, and refuses
      the edit if they no longer fit."
    - Current detail, last clause: "and `farhelm agent template edit` preserves unspecified fields (R-FVC4K, R-WVMVV)."
    - New detail, last clause: "and `farhelm agent template edit` keeps fields it was not told to change or clear
      (R-FVC4K, R-WVMVV) and refuses the edit, rather than dropping them, when they do not fit the new agent type."
17. **`R-P2C21`** (PR 2), detail only **[routine]**
    - Current: "`farhelm agent template edit` likewise keeps them as saved fields."
    - New: "`farhelm agent template edit` likewise keeps them, and refuses the edit if the new agent type does not offer
      Custom until they are replaced or cleared."

#### `SHARED/running-sessions.md`

18. **`R-6W088`** (save checks in PR 2, YOLO clauses in PR 3) **[maintainer-confirmed]**
    - Current summary, the clause that changes: "and so is refusing an agent's template edit that gives a resume command
      without a YOLO answer (R-HC4R4)."
    - New summary, that clause: "and so are refusing an agent's template write that gives a resume command without a
      YOLO answer (R-HC4R4), refusing a command launch whose stacked templates and flags leave a command line without a
      YOLO answer (R-GGHZ4, R-RWJSJ), keeping such a stack YOLO despite a later template's "not YOLO" (R-GGHZ4), and
      refusing a template write that fails the save checks."
    - Current detail, final sentence: "An agent taught by an earlier release that a template edit takes
      `--resume-command` alone is refused too, with a message that names `--yolo` and `--no-yolo` (R-HC4R4)."
    - New detail, replacing it: "An agent taught by an earlier release that a template write takes `--resume-command`
      alone is refused too, with a message that names `--yolo` and `--no-yolo` (R-HC4R4). So is one that relies on a
      template's "not YOLO" for a command line that another template, `--command` or `--resume-command` supplies, in
      either order (R-GGHZ4, R-RWJSJ). A "not YOLO" template stacked on a YOLO command line that stays no longer makes
      the launch "not YOLO"; only `--no-yolo` does. An agent whose template write holds a setting its agent type does
      not offer, another agent's current model, a blank model ID or one with whitespace, or a folder that is neither
      absolute nor `~` or under `~/` is refused as well; the message names each field and how to fix or clear it."
19. **Front matter `parts`** (PR 2) **[routine]**
    - Current: the list does not name `templates`.
    - New: add `"templates"`. `R-6W088` now depends on the save-value rule and, from PR 3, on `R-GGHZ4`, and today
      `scripts/spec-for --part templates` does not list this contract.

#### `crates/farhelm/src/agent/CONTRACT.md`

20. **`R-ZZXEG`** (same split as `R-6W088`) **[maintainer-confirmed]**
    - Current summary, the clause that changes: "and the refusals R-6W088 lists (Cursor, old Grok, and a template edit's
      resume command without a YOLO answer)."
    - New summary, that clause: "and the exceptions R-6W088 lists (Cursor, old Grok, a template write's resume command
      without a YOLO answer, how stacked templates' YOLO answers combine, and template writes that fail the save
      checks)."
    - Current detail, last sentence: "An agent taught that only `--command` needs a YOLO answer gets a refusal that
      names the flags to add (R-HC4R4, R-6W088)."
    - New detail, replacing it: "An agent taught that a template write's resume command needs no YOLO answer, or that
      one template's "not YOLO" covers a command line another template or a flag supplies, gets a refusal that names the
      flags to add (R-HC4R4, R-GGHZ4, R-6W088). An agent whose template write fails the save checks gets one that names
      each field and how to fix or clear it (R-6W088). That includes `--permissions` for an agent type that always runs
      in YOLO mode, and `default` for a choice the agent type does not have, both accepted before."
21. **`R-9FN1W`** (PR 2), detail only **[routine]**
    - Current: "`farhelm agent template edit <name> ...` with the same flags,".
    - New: "`farhelm agent template edit <name> ...` with the same flags plus `--no-quick-launch`, `--no-key`,
      `--clear-model`, `--clear-effort`, `--clear-permissions` and `--clear-prompt`,".
22. **`R-2C6C4`** (PR 2) **[routine]**
    - Current summary: "A template edit sends only the fields given; an omitted name kind keeps the saved kind, a
      kind-only edit merges with the saved template first, and a kind without a name after merging is refused (Base
      handling in detail)."
    - New summary: "A template edit sends only the fields given and the fields to clear; an omitted name kind keeps the
      saved kind, a kind-only edit merges with the saved template first, and a kind without a name after merging is
      refused (Base and clear handling in detail)."
    - Current detail: "Beyond R-FVC4K (an edit sets only the given fields, and a resulting name kind without a name is
      refused): an explicit Base replaces a saved Fixed before the shared writer normalizes Base out, and the kind-only
      merge happens before shape validation, so it can use the existing name."
    - New detail: "Beyond R-FVC4K (an edit changes only the given or cleared fields, and a resulting name kind without a
      name is refused): an explicit Base replaces a saved Fixed before the shared writer normalizes Base out, and the
      merge, clears included, happens before the shape and save checks, so a kind-only edit can use the existing name. A
      clear-only edit counts as a change. Setting and clearing the same field is refused by the CLI, before it reads a
      prompt file (R-GB5BP), and by the helm."
23. **Manifest `implements_rules`** (PR 2 and PR 3) **[routine]**
    - Current: `["R-X7A0R","R-06X43"]`.
    - New: add the save-value rule's ID in PR 2 and `R-GGHZ4` in PR 3. The manual this module owns teaches stacking and
      will teach the save checks. The module implements nothing else of the `templates` part.

#### `crates/farhelm-proto/`

24. **`src/launch/CONTRACT.md` `R-5EZHH`** (PR 1; agent writes in PR 2) **[routine]**
    - Current summary: "A model-only template's compatibility is decided when it is applied, not on save."
    - New summary: "Which agent a model-only template fits is decided when it is applied, not on save; its model text is
      still checked on save." PR 1 ends "is still checked when the app saves it."
    - Current detail: "Beyond R-HBESS: a model-only template sets a model without choosing an agent type."
    - New detail: "Beyond R-HBESS: a model-only template sets a model without choosing an agent type. No agent accepts a
      blank model ID or one with whitespace, so those are refused without knowing the agent."
25. **`src/launch/CONTRACT.md` `R-YMH1Y`** (PR 3) **[maintainer-confirmed]**
    - Current summary: "Desktop and CLI take a launch's YOLO answer from `effective_command_yolo`; a custom declaration
      supplies YOLO for its command without discarding the draft's explicit answer."
    - New summary: "Desktop and CLI take a launch's YOLO answer from `effective_command_yolo`; a custom declaration
      supplies YOLO for its command without itself discarding the draft's explicit answer (a template's unanswered
      command line can, R-GGHZ4)."
    - Current detail: "Beyond R-3R2PJ (a custom agent declaration supplies the YOLO answer): the draft's explicit answer
      stays available to a later built-in command."
    - New detail: "Beyond R-3R2PJ (a custom agent declaration supplies the YOLO answer): the draft's explicit answer
      stays available to a later built-in command, unless a template that gave a command line without an answer dropped
      it (R-GGHZ4)."
26. **`src/launch/CONTRACT.md`, new: the validator rule** (PR 1; agent writes in PR 2) **[routine]**
    - Current: no current rule.
    - Summary: "The app's template saves and agents' template writes share one check of template values,
      `check_template_save_values`, which the store's shape check (R-MDN9D) and the stored-template check (R-XQSR9)
      deliberately leave out." PR 1 opens "The app's template saves use one check of template values,".
    - Detail: "Adding a value check to either of those would break Delete with Undo or configuration import for
      templates stored before it. The check returns every issue, so each caller can word its own remedies. It judges a
      template stored without a launch kind by the kind its fields imply (R-43G42), and leaves a retired agent type to
      the refusals that name it. It shares its test for another agent's model with `apply_template`."
27. **`src/launch/CONTRACT.md`, new: the stacking rule**, beside `R-AZKKN` (PR 3) **[maintainer-confirmed]**
    - Current: no current rule.
    - Summary: "`apply_template` alone combines a template's YOLO answer with the current one (R-GGHZ4); callers never
      replay a template's own answer, and only an explicit `--yolo` or `--no-yolo` (R-RWJSJ) replaces the result."
    - Detail: "The app's replay sets the draft from the folded state. The helm applies command-line flags through the
      same function, then lets an explicit `--yolo` or `--no-yolo` replace the result (R-RWJSJ). An answer the user
      gives in the form is a later edit and not a caller's step."
28. **`CONTRACT.md` manifest `implements`** (PR 2) **[routine]**
    - Current: the list does not name `agent-cli-launch`.
    - New: add `"agent-cli-launch"`. The crate defines every wire verb of that part.

#### `crates/farhelm-helm/`

29. **`src/launches/CONTRACT.md` `R-MDN9D`** (PR 1; agent writes in PR 2) **[routine]**
    - Current summary: "Every template save checks a non-empty name of at most 128 bytes without surrounding spaces or
      control characters, fields within 64 KiB, and standalone unquoted placeholders. A field selecting or declaring
      Cursor or old Grok (R-WQSFF, R-SN1KA), or a command template declaring an undeclarable agent (a shell per R-8TXJ4
      or a directly integrated agent per R-YHNGN), fails the save check."
    - New summary: "The template store's shape check covers a non-empty name of at most 128 bytes without surrounding
      spaces or control characters, fields within 64 KiB, and standalone unquoted placeholders. A field selecting or
      declaring Cursor or old Grok (R-WQSFF, R-SN1KA), or a command template declaring an undeclarable agent (a shell
      per R-8TXJ4 or a directly integrated agent per R-YHNGN), fails it. Save-time value checks run ahead of it, not in
      it (detail)."
    - Current detail, the parts that change: "the shared save check validates name, field size and placeholder
      placement" and "Whether the remaining fields fit the assembled launch is decided on application."
    - New detail: the first says "the store's shape check validates name, field size and placeholder placement". The
      second becomes "The app and agent writes check other field values before this (R-QWZHF, and the shared value check
      in `crates/farhelm-proto/src/launch/CONTRACT.md`). The store does not, so Delete with Undo can restore a template
      stored before those checks, as R-Y9CTY does for names. Whether a partial template fits the launch it ends up in is
      decided on application." PR 1 opens the second with "The app checks other field values before this (the shared
      value check in `crates/farhelm-proto/src/launch/CONTRACT.md`)."
30. **`src/launches/CONTRACT.md` `R-QWZHF`** (PR 2) **[routine]**
    - Current summary: "An agent's template writes use the same store path as the GUI's, with a precondition and
      refusals of their own. Even a shortcut-only edit must pass the save check on the merged template before approval.
      If it still selects or declares Cursor or old Grok, the helm refuses the edit (R-WQSFF, R-SN1KA, R-WVMVV)."
    - New summary: "An agent's template writes use the same store path as the GUI's, with a precondition and refusals of
      their own. Before approval the merged template must pass the shape check and the shared value check, even for a
      shortcut-only edit, so one that still holds Cursor, old Grok or a setting that does not fit is refused (R-WQSFF,
      R-SN1KA, R-WVMVV)."
    - Current detail, second paragraph: "`agent template edit` accepts `--no-quick-launch` or `--no-key` alone
      (R-2AB7P), but saves the template and its bindings together (R-M2T0G). Omitting `--agent` keeps the saved choice
      (R-WVMVV), so a Cursor or old Grok template still fails the save check (R-WQSFF, R-SN1KA). Clicking the lit bolt
      in Templates clears only the preference (R-KXXMT, R-W7W3F)."
    - New detail, second paragraph: "`agent template edit` accepts `--no-quick-launch`, `--no-key` or a field clear
      alone (R-2AB7P, R-WVMVV), but saves the template and its bindings together (R-M2T0G). Omitting `--agent` keeps the
      saved choice, so a Cursor or old Grok template still fails (R-WQSFF, R-SN1KA). Clicking the lit bolt in Templates
      clears only the preference (R-KXXMT, R-W7W3F)."
31. **`src/agent_requests/CONTRACT.md`, new: the clear-field rule**, after `R-FZ48T` (PR 2) **[routine]**
    - Current: no current rule.
    - Summary: "The fields a template edit clears travel in their own strict payload, `TemplateFieldClear`, not in
      `TemplateFields`; clearing permissions clears their custom flags too."
    - Detail: "`TemplateFields` already uses absent for "not given" and null for a reset (R-TQZ9Q), so it has no value
      left for "remove". It is also the stored template format (R-ZRHPM), where a removal means nothing. Clears are
      merged before the card is built, so the card shows the result (R-V36Z3)." The protocol number goes in history and
      not in the rule.
32. **`src/agent_requests/INTERNALS.md` `R-CRWGR`** (PR 2; create's resume command in PR 3) **[routine]**
    - Current summary: "Before any card, the helm refuses a template edit with nothing to change, a `--command` or an
      edit's nonblank `--resume-command` without a YOLO assertion, and a write whose result would mix agent-launch and
      command-launch choices."
    - New summary: "Before any card, the helm refuses a template edit with nothing to change or clear, a field both set
      and cleared, a `--command` or nonblank `--resume-command` without a YOLO assertion, a result that would mix
      agent-launch and command-launch choices, and a result that fails the shared value check." PR 2 keeps "a
      `--command` or an edit's nonblank `--resume-command`".
    - Current detail: "Beyond R-HC4R4 (a command line in a template write, or a nonblank resume command in an edit,
      needs `--yolo` or `--no-yolo`): the YOLO assertion is `--yolo` or `--no-yolo`."
    - New detail: "Beyond R-HC4R4 (a command line or nonblank resume command in a template write needs `--yolo` or
      `--no-yolo`): the YOLO assertion is `--yolo` or `--no-yolo`. An edit that adds a command to an agent template is
      refused even when it clears that template's agent settings (R-4BFBR)." PR 2 keeps today's parenthesis and adds the
      last sentence.
    - Current Why: "a template mixing agent-launch and command-launch choices could never be applied by
      `farhelm_proto::launcher::apply_template`."
    - New Why: "a template mixing agent-launch and command-launch choices could never be applied by
      `farhelm_proto::launcher::apply_template`. One whose agent type does not offer its settings is usually refused
      there too, so the agent hears it before the user is asked to approve it."

#### `crates/gui/farhelm-gui/src/components/CONTRACT.md`

33. **`R-3K9DF`** (PR 1), detail only; the summary makes no byte-for-byte promise **[routine]**
    - Current: "The draft, the launch and a saved template hold the raw text, and a value nobody edited is sent or saved
      byte for byte."
    - New: "The draft, the launch and a saved template hold the raw text, and a value nobody edited is sent or saved
      byte for byte, except that saving a template trims outer whitespace from its model ID (R-FFS9P)."

#### `crates/gui/farhelm-gui/src/templates/INTERNALS.md`

34. **`R-72V1B`** (PR 1) **[routine]**
    - Current summary: "The template editor's per-harness choices use the shared capability answers and release catalog;
      model text is free (custom agents excepted, R-HBESS) unless the chosen agent type offers no model choice,
      incompatible choices stay visible and block save, and fields need not form a complete launch."
    - New summary: "The template editor's per-harness choices use the shared capability answers, release catalog and
      value check (custom agents also R-HBESS); incompatible choices stay visible and block save, and fields need not
      form a complete launch."
    - Current detail, the part that changes: "Only the model's text is unrestricted (except a custom agent's, R-HBESS),
      and suggestions use the existing catalog filter."
    - New detail, that part: "The model box takes free text, which the shared value check judges, and suggestions use
      the existing catalog filter."
35. **`R-6BFEX`** (PR 1), detail only; the summary does not change **[routine]**
    - Current, last sentence: "The check is the app's own save check, not the shared one, so a stored template holding
      such text still loads and can be deleted with undo."
    - New, last sentence: "The check is the app's own, outside both the shared value check, which judges folders, and
      the store's shape check, so a stored template holding such text still loads and can be deleted with undo."
36. **`R-P14BV`** (PR 3) **[routine]**
    - Current summary, its end: "setting directly only what has no hand edit."
    - New summary, its end: "setting directly only what has no hand edit and the YOLO answer the fold settled."
    - Current detail, the parts that change: "the command fields", in the list of hand-edit methods, and the end of the
      last sentence, "the removal of a retired container choice, and the initial prompt the fold leaves."
    - New detail: "the command and resume text" in that list, and "the removal of a retired container choice, the
      initial prompt the fold leaves, and the YOLO answer, which the fold combined (R-GGHZ4)." Reword the lead-in "sets
      directly only what has no hand edit" to match, since the YOLO answer does have a hand edit.

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): **yes**. `AgentVerb::TemplateEdit` gains `clear`, with a protocol bump. Opened
  `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-proto/src/launch/CONTRACT.md`, `crates/SHARED/agent-relay.md`,
  `crates/farhelm-helm/src/agent_requests/CONTRACT.md` and `CONTRACT/durability-and-upgrades.md`. The grid and
  direct-agent CONTRACTs of `crates/farhelm-proto` and `crates/SHARED/agent-credentials.md` were checked and are not
  affected.
- `R-6D400` (terminal and agent hosts): no. `R-RDJKN` (fetches): no. `R-C5698` (installer, bundle, release site): no.
- `R-ZM4W8` (stored data): **yes**. The format is unchanged and both permissive checks stay as they are, but older
  partial Command templates combine differently when stacked. Opened `CONTRACT/durability-and-upgrades.md`,
  `CONTRACT/templates.md`, `crates/farhelm-helm/src/store/CONTRACT.md` and
  `crates/farhelm-helm/src/launches/CONTRACT.md`. The supervisor store CONTRACT and
  `CONTRACT/settings-and-preferences.md` were checked and are not affected.
- `R-QMPWJ` (something a running session was taught): **yes**. Three kinds of newly refused command: a create with a
  resume command and no answer; a command launch whose stacked templates and flags leave a command line unanswered (a
  flag added to a "not YOLO" template, or templates alone in either order); template writes that fail the save checks.
  One changed meaning: a "not YOLO" template over a YOLO command that stays launches as YOLO. Opened
  `SHARED/running-sessions.md`, `crates/farhelm/src/agent/CONTRACT.md`, `CONTRACT/agent-cli-launch.md` and
  `CONTRACT/durability-and-upgrades.md`. The terminal-host and agent-host CONTRACTs were checked and are not affected.
- What an older or newer component sees, protocol, persisted meaning: **yes**, as above. The pinned protocol and wire
  tests change with it.
- What survives a restart, or what a running session needs after an update: no. Sessions do not refer to templates
  (`R-BHA7C`).
- The installer's or updater's layout, the Mac bundle, the release site: no.
- The CLI surface agents are taught: **yes**, as under `R-QMPWJ`, plus the new flags.
- An outbound connection, credential flow, trust decision or destructive action: **yes, YOLO classification**. Template
  stacking only gets stricter. An explicit command-line answer behaves as it does today. Opened
  `CONTRACT/session-creation.md`, `CONTRACT/agent-cli-launch.md`, `CONTRACT/agent-cli-approvals.md` and
  `CONTRACT/templates.md`.
- A per-harness or per-provider branch outside the allowed places: no.

## Release note

No release note needed.
