# The template editor refuses what cannot launch

Saving a template says at once when its repository, its model or its name can never work, and templates already stuck
under such a name can be changed and deleted in the app. Two small defects around the templates are fixed too: holding
Cmd+X no longer starts a quick-launch sequence, and the Templates hint and the Settings loading lines are exposed to
screen readers.

## Goal

- Saving a template whose GitHub repository does not parse as `owner/repo` is refused at Save, in the words used today
  when such a template is applied. A stored template holding one still loads, is refused when applied as today, and can
  be deleted with Undo.
- Saving a template that sets a model for an agent type without a model choice (Grok Build) is refused at Save, and the
  Model row says why. Any model text still saves for an agent type that offers a model choice, and for an Agent template
  that sets no agent type.
- Creating or renaming a template to a name with `/` or `\` is refused with a sentence about the name, in the editor, in
  Save as template and in the agent's template create command. A stored template with such a name can be edited, renamed
  (the old one goes), deleted, and restored with Undo.
- Holding the quick-launch prefix in a New session text field starts at most one sequence, and only from the first
  press. Holding Cmd+X on a selection cuts it and does nothing more.
- The Templates dialog's hint and the loading lines in Settings (recipes, credentials, and the credentials of a recipe
  or a host) carry the words they show as their accessible name.

## Outcomes

- `template-editor-saves-invalid-repository.md` (`fix code`): refuse saving when the repository does not parse, with the
  same words used on launch. PR 1.
- `template-editor-saves-model-grok-build-refuses.md` (`fix spec+code`, R-72V1B): refuse a model for an agent type that
  offers no model choice, and say in the rule that only the model's text is unrestricted. PR 1.
- `template-name-with-slash-stuck.md` (`fix spec+code`, R-G1759): refuse `/` and `\` in new and renamed template names
  with a sentence about the name; for stored ones, let the app delete them by another route or point to the agent's own
  template delete; the rule states the behavior. PR 2.
- `held-cut-key-starts-template-sequence.md` (`fix code`): swallow a held repeat with nothing selected in both arms, as
  the neighboring keys already do. PR 3.
- `template-hint-and-loading-lines-silent.md` (`fix code`): label each line with the words it shows, and test one in
  each place. **Size gate:** a diff over about 100 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the
  queue removal or the changelog fragment) blocks and goes back to the maintainer. PR 4.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer:

- Something that can never work is not saved: "The editor refuses with the reason, or the limit goes away. Templates
  that are already stuck can be deleted." They added that these are basic UX issues to fix unless there is extreme
  complexity.
- Stray input is ignored everywhere the council said, which includes the held cut key.
- The outcomes ask for one check before saving. The existing save check (`Draft::refusal` in
  `crates/gui/farhelm-gui/src/templates/fields.rs`) is that one check, and the queued plan
  `folders-stay-with-their-machine` adds its two refusals (folder with a new environment, missing recipe) to the same
  place.

By the planner:

- The repository is checked at Save, not on the row while typing. A half-typed `owner/repo` never parses, so a live
  error would show during every normal entry.
- The repository check stays in the desktop app's save check. Putting it in the shared stored-template check would make
  a stored template with a bad repository impossible to export or import and turn its Delete into "Delete permanently".
- A model set to "Default" on an agent type without a model choice is refused too. Applying such a template works today,
  so this is not something that can never work; it is for consistency, because the editor already refuses an effort set
  to "Default" there, and telling the two apart would need a condition for the model alone. The effect is that such a
  row has to be removed before the next save.
- Stored names with a separator are reached through a query parameter on the existing templates route, for saving and
  for deleting. Pointing to the agent's own delete was the other shape the outcome allows, but the Decision says stuck
  templates can be deleted, and someone may not have an agent running. A delete-only route was rejected too: plain
  Delete promises Undo (R-NNAQK), a rename removes the old name, and saving another field under the old name must keep
  working (R-G1759); all three need the same two operations, and the save is a few lines once the parameter exists.
- The channel keeps refusing an encoded separator inside a path segment (R-B39R9). Relaxing that would weaken a check
  every route relies on to solve one route's problem.
- Importing a configuration still accepts such a name, as it accepts names with spaces. Refusing it would make an older
  export impossible to import, and the name is no longer a dead end.
- Duplicate suggests a name without separators, since its suggestion would otherwise be refused by its own Save.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-22S0V.

## Implementation outline

### PR 1: what the editor refuses

Everything here is in `crates/gui/farhelm-gui/src/templates/`.

_Repository._ `prepare` in `apply.rs` builds the refusal `"{repo:?} is not a GitHub repository ({})"` from
`parse_github_repo` and `repository_refusal`. Move those words into one small function there that takes the text and
returns the parsed repository or the reason, and use it from both `prepare` and `Draft::refusal`. In `Draft::refusal` it
runs after the loop that refuses empty texts, so an empty field keeps its "Enter a destination" sentence, and its reason
gets the field's label in front as the other fields' reasons do. Save as template runs the same `Draft::refusal`, so it
is covered without more code. Nothing is added to `check_template_shape` or `check_stored_template_fields`. Rules:
R-6BFEX, R-ZMCGP, R-NNAQK, R-THAAP.

_Model._ `Field::refusal` in `fields.rs` lets any model through for an agent launch with a special case. Drop it, so
Model goes through `Field::offered` like the rest, which asks `LaunchHarness::offers_model`. Add `Field::Model` to the
early return for retired agent types, so a retired agent's row stays the one that explains the repair. The local `shell`
there has no other use then and goes too. No agent type is named in code. Rules: R-72V1B, R-BKGDB, R-2AMC4, R-5EZHH,
R-HBESS.

Tests that fail without the fix:

- `fields_tests.rs`: a draft with a repository without an owner, and one with a URL, are refused with the applied words.
- `fields_tests.rs::incompatible_fields_refuse_saving_but_any_model_text_fits` currently pins that a Grok Build model
  saves. Turn that part around, "Default" included. Keep the test's name, since rules cite it.

Guards, which pass today and must keep passing:

- In the same files: a valid repository saves; an empty one keeps its sentence; any model text fits an agent type with a
  model choice; a model in an Agent template without an agent type saves, and in a Command template it is still refused;
  a retired agent type's refusal still comes from its agent row.
- `apply_tests.rs::a_destination_that_is_not_a_repository_is_refused`, unchanged, pins the shared words.
- `leave_tests.rs`: a stored template with a bad repository still offers plain Delete with Undo.

Comments: update every comment in the touched files that quotes or restates a rule this PR changes, among them the docs
of `Field::refusal` and `Draft::refusal` and the test docs of the model case.

### PR 2: template names with a slash

_New names._ `check_new_template_name` in `crates/farhelm-proto/src/launcher.rs` also refuses `/` and `\`, with "a new
template name cannot contain / or \". The editor (on a changed name), Save as template and the agent's template create
all call it already. `check_template_shape` stays as it is, so stored names keep loading and saving. `duplicate_name` in
`fields.rs` replaces `/` and `\` by `-` along with whitespace. Rules: R-G1759, R-F39RC, R-5ETNV, R-MDN9D, R-Y9CTY.

_Stored names._ In `crates/farhelm-helm/src/lib.rs`, add `put` and `delete` to the existing `/api/templates` route, with
the name in the query (`?name=`). In `crates/farhelm-helm/src/templates.rs`, the two new handlers hand the name to the
same code as `put_template` and `delete_template`. In `editor.rs`, one small function chooses the path for a name, the
query form when it holds a separator and the path form otherwise, and both `save_command` and `delete_command` use it.
`ApiPath::with_query` encodes the value, and the channel's separator check looks only at path segments, so nothing
changes there. Save, Undo, Save as template and a rename's last step all use those two commands. Both forms sit in the
same router, behind the same device authentication and ownership. Rules: R-HQ281, R-B39R9, R-97TAW, R-RDBA3, R-NNAQK,
R-F116A, R-Y3VFW.

Not built: a general way to send an awkward name to other routes, a migration that renames stored templates, or a check
in configuration import.

Tests that fail without the fix:

- `launcher.rs::new_template_names_are_words_without_rejecting_stored_names`: `/` and `\` refused as new names, accepted
  by the shape check.
- `agent_requests.rs::agent_template_create_refuses_whitespace_but_edit_preserves_legacy_names`: the same for the agent.
- `templates.rs`: put, list and delete a template named `web/api` through the query form, with the same results as the
  path form.
- `ui_channel_tests.rs`: deleting `web/api` through the query form passes the real channel. That the path form is
  refused is already tested there.
- `editor_tests.rs`: renaming a stored `web/api` sends the new save and then the old name's delete.
- `leave_tests.rs`: a stored `web/api` saves another field under its own name, and Delete followed by Undo restores it.
- `fields_tests.rs`: Duplicate of `web/api` suggests `web-api-copy`.

Comments: update every comment that quotes or restates a rule this PR changes. Besides the functions above, these are
the docs of `name_refusal`, `taken_refusal` and `duplicate_name`; the module docs of `editor.rs` and `save_panel.rs`;
`restore` in `dialog.rs`; the module and handler docs of the helm's `templates.rs`; `agent_requests.rs`; and the docs of
the tests that quote R-G1759 or R-F39RC. Prefer the rule ID over a new quotation. The user docs say that names cannot
contain spaces; leave them alone and add a note in `website/docs-notes.d/`.

### PR 3: a held cut key

In `crates/gui/farhelm-gui/src/components/text_input.rs`, both arms of `on_unselected_prefix` run the handler on a held
repeat. With nothing selected, keep stopping the key as today, but run the handler only when the key is not held:
`crate::focus::key_held(cx)` in the Mac arm, which handles an action, and `event.is_held` in the Linux arm, which
handles a key-down. The Escape and Ctrl+C handlers beside them do the same. Rules: R-22S0V, R-V68XJ, R-NJ651, R-7H6BW,
R-17VXP.

One known limit comes with `key_held` (R-7H6BW): after a held key was let go, and before any other press or click, an
action without a key behind it reads as held. Cut from the Edit menu with nothing selected may then do nothing instead
of starting a sequence. Whether a press on the Mac menu bar counts as a click is not verified. This is not worth code;
R-V68XJ states it, and so do the module docs of `text_input.rs`, which describe that menu item.

Tests in `components/tests/text_input.rs`, beside the two that pin the platform rules, for each platform: a held repeat
with nothing selected does not run the handler and changes no text. For the Mac rule also: with a selection, the first
press cuts and the repeat after it does not run the handler, and a Cut with no held key behind it still does.
`test_support::press` can send a held repeat; whether it reaches Kit's Cut action on Linux is not verified, since the
existing Mac test dispatches the action directly. If it does not, set the held state the way the tests of `key_held` do.

Comments: in `text_input.rs`, the docs of `on_unselected_prefix` and the module docs' "The sequence prefix" say that a
held repeat with nothing selected is stopped and does not run the handler. The comment on `BeginSequence` in
`actions.rs` says that a launcher text field, where another binding wins, drops the repeats itself.

### PR 4: status lines with words

The four lines have a status role but no name. Add `aria_label` with the words shown to `templates-hint` in
`crates/gui/farhelm-gui/src/templates/dialog.rs`, and to the three loading lines in `settings/recipes.rs`,
`settings/credentials.rs` and `settings/named_credentials.rs`. No helper: Settings already has two private ones for
named status lines (`containers.rs`, `tensorlake_sandboxes.rs`), each with its own look, and a third for one line per
place is not worth it. Rules: R-R6TZG, R-R42A3.

Extend the tests that already open each place: `templates/dialog_tests.rs::a_shortcut_opens_the_dialog_with_its_hint`,
`settings/recipe_tests.rs::a_catalog_not_pushed_yet_reads_as_loading`, and the loading cases in
`settings/credential_tests.rs` and `settings/recipe_credential_tests.rs`. Each asserts that the line's accessible name
is the text shown. Not built: names for other status lines the outcome does not list. Expected at about 40 lines, well
under the gate.

## PR stack

| # | Bookmark                 | Findings                             | Size                       | Rule files edited                                                                                                            |
| - | ------------------------ | ------------------------------------ | -------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-template-saves`      | invalid repository, Grok Build model | about 70 lines             | `crates/gui/farhelm-gui/src/templates/INTERNALS.md` and its `CONTRACT.md` manifest                                           |
| 2 | `02-template-names`      | name with a slash                    | about 110 lines            | `CONTRACT/templates.md`, `crates/farhelm-helm/src/launches/CONTRACT.md`, `crates/gui/farhelm-gui/src/templates/INTERNALS.md` |
| 3 | `03-held-cut-key`        | held cut key                         | about 40 lines             | `CONTRACT/templates-quick-launch.md`, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`                                    |
| 4 | `04-spoken-status-lines` | hint and loading lines               | about 30 lines (gate: 100) | `crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md` (manifest)                                                     |

PRs 1 to 3 also add history entries under `spec-lore/` (Must change).

PR 2 is larger than the triage estimate of 60 lines because it includes saving and Undo for stored names. That outcome
has no size gate.

## Dependencies

- `folders-stay-with-their-machine`: it rewords R-NNAQK so that only the shared save check decides between Delete and
  "Delete permanently". This plan's two new refusals in the editor rely on those words. It also adds refusals to
  `Draft::refusal` and `Field::refusal`. Keep them and their order; the repository check goes after the empty-text loop.

NOTE: the finding about hidden characters pasted into the template editor moved to `direct-composer-keys`.

Shared text only, in either order:

- `direct-composer-keys` and `approvals-show-hidden-text` edit how `editor.rs` and `fields.rs` show hidden characters,
  and other rules of `CONTRACT/templates.md`.
- `templates-apply-what-they-show` edits the rename steps and `refusal` in `editor.rs`, `restore` in `dialog.rs`,
  `save_panel.rs` and `replay` in `apply.rs`. This plan changes there only the path the two commands are sent to, and
  `prepare`. It also edits `CONTRACT/templates-quick-launch.md` and `templates/INTERNALS.md`, in other rules.
- `launch-answers-tell-the-truth` edits other rules of `templates/INTERNALS.md`.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/template-editor-refuses-bad-values`: after claiming the plan, find its directory with
`cargo xtask records path plan/template-editor-refuses-bad-values`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/template-editor-refuses-bad-values/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-template-editor-refuses-bad-values-watchdog.json` in the parent directory of the executing checkout, never
in the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-BKGDB: an incompatible field stays visible and prevents saving until corrected or removed.
- R-2AMC4: choices follow the agent type when it is set; the model takes free text.
- R-5EZHH: a model-only template is judged when it is applied, not on save.
- R-94924: applying a template with a field that does not fit is still refused naming the field; that check stays.
- R-HBESS: a custom agent's model is checked against its own grammar.
- R-VEA30: agent template writes accept the same repository spellings as session create; this plan leaves them alone.
- R-FFS9P: how the editor shows hidden characters does not change here.
- R-MHSFN, R-GAE06: the character rules for names and commands, and the grandfathering of older templates.
- R-ZMCGP: a refused save is reported and the draft kept.
- R-MFVYP: editor writes stay serialized.
- R-THAAP: Save as template refuses a taken name without overwriting.
- R-NNAQK, as `folders-stay-with-their-machine` leaves it, R-F116A, R-95N90: only the shared save check decides between
  Delete with Undo and "Delete permanently"; the editor's own further refusals do not count.
- R-Y3VFW, R-TZWDV, R-E3M68: a rename saves before it deletes; names are checked against the pushed list.
- R-ERVXQ, R-NE523, R-KG4WS: the quick-launch mark and number key follow a rename and go with a delete.
- R-W310D, R-1RSBF: leaving asks as today; saving is explicit.
- R-YDKKK, R-XQSR9, R-CC2S1: stored templates that export and import today still do.
- R-DGSFQ, R-SN1KA: Grok takes no model choice; an old Grok template is repaired at its agent row.
- R-V4HG8: one repository grammar.
- R-RDBA3, R-TSDZ2: template edits are last write wins, by either form of the route.
- R-MDN9D: the shape check for every save is unchanged, and stored names pass it.
- R-QWZHF: agent writes use the same store path and are checked before approval.
- R-B39R9: the channel refuses a path segment that encodes a separator.
- R-D243J, R-NK265: commands go through the typed path builder and the authenticated router.
- R-NJ651: in a launcher text field the prefix starts a sequence only with nothing selected; with a selection the key
  keeps its normal meaning.
- R-17VXP, R-7H6BW, R-QG05J: a repeat ignored for one owner is checked in that owner's hook, by `key_held` in an action
  and `is_held` in a key-down; the guard for other bindings stays.
- R-97TAW, R-G39MG: the query form runs through the same router, ownership and authentication.
- R-448M9, R-S6GA7: the two new handlers rely on the router's ownership and the shared store path, with no task of their
  own around the whole handler.
- R-3FF5Q, R-6XCCZ: a save or delete by the query form announces the change where the path form does, before the reply.
- R-GZH60: template saves by either form stay ordered commands, so a later launch cannot overtake them.
- R-4X5BZ, R-2ZF2Q: the query form decodes the same strict fields and drops the retired trust field.
- R-JGKYE: a custom agent's model is still checked by the shared shape check.
- R-7KPFS, R-07RYQ: a refusal that repeats stored text never shows hidden characters raw.
- R-0GZCQ: every refusal gives a concrete reason.
- R-48XTJ: no agent type is named in the model check.
- R-R6TZG, R-R42A3: status text is exposed to assistive technology; no new gap is added to the known ones.

### Must change

1. R-72V1B, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, PR 1. Follows from the outcome.
   - Current summary: "The template editor's per-harness choices use the shared capability answers and release catalog;
     model text is free, other incompatible choices stay visible and block save, and fields need not form a complete
     launch."
   - Proposed summary: "The template editor's per-harness choices use the shared capability answers and release catalog;
     model text is free (custom agents excepted, R-HBESS) unless the chosen agent type offers no model choice,
     incompatible choices stay visible and block save, and fields need not form a complete launch."
   - Current detail: "Beyond R-2AMC4: Per-harness choices in the editor use the shared capability answers and the
     release catalog, not another agent table. Model text is unrestricted and suggestions use the existing catalog
     filter; other incompatible choices stay visible and refuse save until corrected or removed. Fields need not form a
     complete launch, because another stacked template can supply what they omit."
   - Proposed detail: "Beyond R-2AMC4: Per-harness choices in the editor use the shared capability answers and the
     release catalog, not another agent table. Only the model's text is unrestricted (except a custom agent's, R-HBESS),
     and suggestions use the existing catalog filter. A model field, one set to Default included, is incompatible with a
     chosen agent type that offers no model choice, like any other such choice; in an Agent template with no agent type
     chosen it fits (R-5EZHH). Incompatible choices stay visible and refuse save until corrected or removed. Fields need
     not form a complete launch, because another stacked template can supply what they omit."
2. R-6BFEX, same file, PR 1. Follows from the outcome.
   - Current summary: "A template's GitHub destination is parsed as `owner/repo` before anything applies (else the whole
     batch is refused) and is chosen as a repository suggestion pick is." It has no detail text.
   - Proposed summary: "A template's GitHub destination is parsed as `owner/repo` before anything applies (else the
     whole batch is refused) and is chosen as a repository suggestion pick is; saving in the app refuses text that does
     not parse."
   - Proposed detail: "The template editor and Save as template refuse such text at Save, in the words application uses.
     The check is the app's own save check, not the shared one, so a stored template holding such text still loads and
     can be deleted with undo."
   - Add the new `fields_tests.rs` and `leave_tests.rs` tests to `enforced_by`.
3. R-G1759, `CONTRACT/templates.md`, PR 2. Follows from the outcome.
   - Current summary: "Template names are unique; creating or renaming refuses any whitespace (Unicode included);
     existing names with whitespace stay usable."
   - Proposed summary: "Template names are unique; creating or renaming refuses any whitespace (Unicode included), `/`
     and `\`; existing names holding them stay usable."
   - Current detail: "Existing names with whitespace can keep their name when other fields are saved, and retain delete
     undo. The agent's template create command follows the same new-name rule."
   - Proposed detail: "Existing names with whitespace, `/` or `\` can keep their name when other fields are saved, can
     be renamed and deleted, and retain delete undo. The agent's template create command follows the same new-name
     rule."
   - Add the new `editor_tests.rs` and `leave_tests.rs` tests for a stored `web/api` to `enforced_by`.
4. R-F39RC, `CONTRACT/templates.md`, PR 2. Follows from the outcome. Only the summary changes.
   - Current summary: "Duplicate opens an unsaved copy named `<name>-copy`, then `<name>-copy-2` and so on, with
     whitespace replaced by `-`."
   - Proposed summary: "Duplicate opens an unsaved copy named `<name>-copy`, then `<name>-copy-2` and so on, with
     whitespace, `/` and `\` replaced by `-`."
   - If Duplicate of `web/api` becomes a test of its own, add it to `enforced_by`.
5. R-5ETNV, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, PR 2. Follows from R-F39RC. Only the detail changes.
   - Current detail: "Beyond R-F39RC (`<name>-copy`, then `-copy-2` and so on, with whitespace replaced by `-`) and
     R-MDN9D (a template name is at most 128 bytes): the suggestion keeps the byte cap and the collision search (how:
     `duplicate_name` in `crates/gui/farhelm-gui/src/templates/fields.rs`)."
   - Proposed detail: "Beyond R-F39RC (`<name>-copy`, then `-copy-2` and so on, with whitespace, `/` and `\` replaced by
     `-`) and R-MDN9D (a template name is at most 128 bytes): the suggestion keeps the byte cap and the collision search
     (how: `duplicate_name` in `crates/gui/farhelm-gui/src/templates/fields.rs`)."
6. R-Y9CTY, `crates/farhelm-helm/src/launches/CONTRACT.md`, PR 2. Follows from the outcome.
   - Current summary: "New-name whitespace checks are separate from the stored-shape check, which stays permissive so
     historical names with spaces still save and delete undo can recreate them (where each check runs in detail)."
   - Proposed summary: "New-name checks (whitespace, `/` and `\`) are separate from the stored-shape check, which stays
     permissive so historical names holding them still save and delete undo can recreate them (where each check runs in
     detail)."
   - Current heading: "Where name whitespace is checked". Proposed heading: "Where new names are checked".
   - Current detail: "Beyond R-G1759 (creating or renaming refuses whitespace while existing spaced names stay usable):
     the Templates editor checks only when the name changes, Save as template always checks, and the agent
     template-create branch checks before approval. The shared store and collision checks stay permissive." and "Why: so
     historical spaced names still save unchanged and delete undo can recreate them."
   - Proposed detail: "Beyond R-G1759 (creating or renaming refuses whitespace, `/` and `\` while existing names holding
     them stay usable): the Templates editor checks only when the name changes, Save as template always checks, and the
     agent template-create branch checks before approval. The shared store and collision checks stay permissive." and
     "Why: so historical names holding them still save unchanged and delete undo can recreate them."
7. R-HQ281, same file, PR 2. Follows from the outcome.
   - Current summary: "GUI template writes are `PUT /api/templates/{name}` (create or replace, last write wins, no
     version check) and DELETE; `GET /api/templates` lists templates by name."
   - Proposed summary: "GUI template writes are `PUT /api/templates/{name}` (create or replace, last write wins, no
     version check) and DELETE, with a stored name holding `/` or `\` in the query instead (detail);
     `GET /api/templates` lists templates by name."
   - Current detail: "Beyond R-RDBA3 (template writes are last write wins): the GUI's writes are the PUT (create or
     replace, no version check) and `DELETE /api/templates/{name}`."
   - Proposed detail: "Beyond R-RDBA3 (template writes are last write wins): the GUI's writes are the PUT (create or
     replace, no version check) and `DELETE /api/templates/{name}`. A name holding `/` or `\`, which only an older or
     imported template can have (R-G1759), travels as `PUT` or `DELETE /api/templates?name=`, because the UI channel
     refuses a path segment that encodes a separator (R-B39R9). Both forms do the same."
   - Add the new `templates.rs` and `ui_channel_tests.rs` tests to `enforced_by`.

8. R-22S0V, `CONTRACT/templates-quick-launch.md`, PR 3. Follows from the outcome.
   - Current summary: "Repeated held keys add nothing to a sequence and never launch again, and the key that ends a
     sequence does nothing more until it is pressed again (exceptions in detail)."
   - Proposed summary: "Repeated held keys add nothing to a sequence and never launch again or start one, and the key
     that ends a sequence does nothing more until it is pressed again (exceptions in detail)."
   - Current detail: "The Enter, Escape or second prefix that ends a sequence goes nowhere while it stays down, whatever
     has focus afterwards and even if its modifiers come up first. A new press counts at once, and a click ends the
     guard (R-TJPYT). A key that cancels a sequence and passes on (R-APRGK) keeps its repeats where it went."
   - Proposed detail: "A held prefix starts at most one sequence, from its first press. In a launcher text field, a
     prefix still held after it cut the selection starts none. The Enter, Escape or second prefix that ends a sequence
     goes nowhere while it stays down, whatever has focus afterwards and even if its modifiers come up first. A new
     press counts at once, and a click ends the guard (R-TJPYT). A key that cancels a sequence and passes on (R-APRGK)
     keeps its repeats where it went."
   - Add the new `components/tests/text_input.rs` tests to `enforced_by`.
9. R-V68XJ, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, PR 3. Follows from the outcome and R-7H6BW. The summary
   stays.
   - Current detail: "Beyond R-NJ651: The launcher's text fields begin a sequence too when nothing is selected
     (`TextInput::on_unselected_prefix`, which every launcher field uses). On a Mac the field catches GPUI Kit's Cut
     action in the capture phase and takes it only with no selection, so a selection still cuts, and a Cut from the Edit
     menu with nothing selected begins a sequence as Cmd+X would. On Linux, where the chord is not Cut and Kit binds it
     to nothing, the field takes the chord's key-down with no selection and otherwise leaves it to the field. Either way
     the field dispatches the prefix's action, which reaches the main view as from any other control."
   - Proposed detail: "Beyond R-NJ651: The launcher's text fields begin a sequence too when nothing is selected
     (`TextInput::on_unselected_prefix`, which every launcher field uses). On a Mac the field catches GPUI Kit's Cut
     action in the capture phase and takes it only with no selection, so a selection still cuts, and a Cut from the Edit
     menu with nothing selected begins a sequence as Cmd+X would, with the exception below. On Linux, where the chord is
     not Cut and Kit binds it to nothing, the field takes the chord's key-down with no selection and otherwise leaves it
     to the field. On a fresh press the field dispatches the prefix's action either way, which reaches the main view as
     from any other control. A held repeat with nothing selected is taken and begins nothing (R-22S0V). On a Mac that
     check is `focus::key_held`, so a Cut from the Edit menu is also taken without effect when a held key was let go and
     nothing was pressed or clicked since (R-7H6BW)."
   - Add the new `components/tests/text_input.rs` tests to `enforced_by`, beside `review`.

History entries, each in the PR that changes the rule:

- PR 1, `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`: "2026-12-24 (R-72V1B, R-6BFEX): the maintainer
  decided that the template editor refuses to save what can never work. A model on an agent type without a model choice
  was saved before, and a test pinned it; a repository that does not parse was refused only on application. Source:
  triage outcomes `template-editor-saves-model-grok-build-refuses.md` and
  `template-editor-saves-invalid-repository.md`."
- PR 2, `spec-lore/HISTORY.md`: "2026-12-24 (R-G1759, R-F39RC): the maintainer decided that Farhelm refuses to save what
  can never work, so new and renamed template names also refuse `/` and `\`. Until then the app could neither save nor
  delete such a template. Stored names holding them stay usable. Source: triage outcome
  `template-name-with-slash-stuck.md`."
- PR 2, `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md`: "2026-12-24 (R-HQ281, R-Y9CTY): stored template names
  holding `/` or `\` got the query form of the template routes, because the UI channel refuses an encoded separator in a
  path segment (R-B39R9). Relaxing that check was rejected. Source: triage outcome `template-name-with-slash-stuck.md`."
- PR 3, `spec-lore/HISTORY.md`: "2026-12-24 (R-22S0V): extended to a prefix held after it cut the selection in a
  launcher field, which used to start a sequence. Source: triage outcome `held-cut-key-starts-template-sequence.md`."

Manifests. The entries of PRs 1 and 4 are for uses that exist today and that `scripts/spec-for check --warnings`
reports:

- PR 1, `crates/gui/farhelm-gui/src/templates/CONTRACT.md`: add `crates/gui/farhelm-gui/src/launcher/launch` to
  `depends`.
- PR 2, `crates/farhelm-helm/src/launches/CONTRACT.md`: add `crates/farhelm-helm/src/ui_channel` to `wire_depends`,
  because R-HQ281 now relies on R-B39R9.
- PR 4, `crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md`: add
  `crates/gui/farhelm-gui/src/settings/tensorlake` to `depends`.

`CONTRACT/templates.md` has a size allowance in `CONTRACT/index.md` that names its size. Run `scripts/spec-for check`
after the edits and update the stated size if it asks.

### Concerns

- R-3BX7G (supervisor wire): no. Nothing between helm and supervisor changes.
- R-6D400 (terminal and agent host wire): no. No host, frame or replay changes.
- R-RDJKN (release site and web): no. Nothing is fetched or served differently.
- R-ZM4W8 (persisted state): no. Templates are stored and read as before, and no stored template becomes unreadable.
- R-QMPWJ (running sessions): no. Templates act only before a launch.
- R-C5698 (installer and updater layout): no.
- Does an older or newer component see something different? No. The desktop app and its helm ship as one build, and the
  new query form is used only between them. The existing routes keep their shape.
- Does it change what survives a restart or what a running session needs? No.
- Does it change the installer's or updater's layout, the Mac bundle or the release site? No.
- Does it change the CLI surface agents are taught, or what an agent sees in its terminal? Yes, slightly: the agent's
  template create refuses `/` and `\` in a new name with a sentence. No command, flag or output format changes. R-G1759
  and R-QWZHF govern it.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? No. The query form of
  delete does what the existing delete does, behind the same authentication.
- Does it add a per-harness branch outside its places? No. The model check asks `LaunchHarness::offers_model`.

## Release note

No release note needed.
