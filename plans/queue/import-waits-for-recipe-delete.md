# Don't let a settings import lose a recipe to an older Delete

## Goal

The user deletes a sandbox recipe, then imports settings that contain a recipe of the same name before the Delete has
been answered. The Delete can then remove the imported recipe. After this plan the import is refused, with the reason,
until the Delete has been answered.

The maintainer asked for these fixes in triage, then on 2026-12-28: "I want to move straight into the to-do planning
flow to execute the decisions", and agreed to group these outcomes in one plan. Each outcome below is quoted from
`TRIAGE_OUTCOMES.md`; its Decision and Completion criteria are requirements. The planning notes are the planner's
proposals: keep to them unless the code shows a better way within the same criteria.

## Outline

One PR. The app already refuses an import while other work is running and already keeps a record of that work. Give a
recipe Delete a kind of its own in that record and add it to the check. The helm's own check stays as the second line of
defence, and no message changes.

## PR 1: trailing-import-overtakes-recipe-deletion.md

Bookmark `plan/import-waits-for-recipe-delete/01-refuse-import-during-delete`, title type `fix`.

### Outcome as recorded

- Outcome: `fix spec+code`
- Assessment: The user deletes a recipe while something slow holds up the queue, then imports a configuration with a
  recipe of the same name. The delayed Delete removes the imported one. Confirmed. The delay can last up to about 20
  seconds, and the recipe can be imported again. Checked on main (`18aa078e2`) by reading the code
  (`crates/farhelm-helm/src/environment/recipes.rs`, `crates/farhelm-helm/src/ui_channel.rs`,
  `crates/gui/farhelm-gui/src/settings/editing.rs`), not reproduced. Bucket: `highest`.
- Decision: One question settled 5 findings: "Which very rare failures that can cost a session, an agent or a recipe are
  worth guarding against?" The maintainer chose "Fix items 22, 24, 26, accept 23 and 25" on 2026-12-28. For this finding
  that means `fix spec+code`. The item's text said that an import waits until a recipe Delete has been answered. Rule to
  change: R-818J3 (`CONTRACT/settings-and-preferences.md`).
- Completion criteria: Importing a configuration is refused, with the reason, while a recipe Delete is unanswered,
  including one started before Settings was closed and reopened. Keep the helm's own check. A test covers a Delete still
  waiting in the queue.
- Execution: pending

### Planning notes: the code today

- `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs` `Editor::delete` (about 345-460) sends the Delete as
  `Work::Save` on `OpKey::recipe`. That is the ordered lane.
- `crates/farhelm-helm/src/ui_channel.rs` starts an ordered command only when the previous one has answered, so a Delete
  can wait there unregistered.
- `crates/gui/farhelm-gui/src/settings/transfer.rs` sends the inspection and import over HTTP, outside that queue.
  `transfer_refusal` (957-994), used for both the press and the confirming answer, has no recipe Delete check.
- `crates/farhelm-helm/src/environment/recipes.rs` `delete_recipe_owned` (about 1604) reads the import count at 1622,
  when its handler starts. A Delete that waited through the import sees the new count, so the check passes and it
  deletes the imported recipe of the same name.

### Planning notes: the change

- `operations.rs`: add `Work::DeleteRecipe`: ordered lane, no late action, creates no session, changes no host registry.
- Send the Delete with it (`leaving.rs` 380), and record a failed one under it in both places: the note at 447 and
  `Operations::note_recipe_users` (`operations.rs`, about 1532).
- `transfer_refusal`: for an import, refuse while `any_in_flight` finds `Work::DeleteRecipe`. The operations store
  belongs to the UI session, not to Settings, so closing and reopening Settings does not lose it. `launch_in_flight` and
  `host_change_in_flight` (`hosts.rs` 1681-1705) are the same pattern. Suggested words: "Not imported: a recipe is being
  deleted. Wait for it to finish, then import again."
- Exhaustive matches needing an arm: `hosts/status.rs` (about 199), `hosts/progress.rs` (about 326),
  `session_list/outcome.rs` (`prefix`, about 111, and `waiting`, about 385). The list at about 751 is written by hand in
  a test; add the kind there too.
- `settings/recipes.rs` (about 43) documents why builds use `Work::Save` rather than a kind of their own. Builds stay
  so; add why Delete differs, citing R-818J3.
- Comments the change makes wrong: `settings.rs`, doc of `configuration_replaced` (about 2184). Start its sentence about
  other work with "An unanswered recipe Delete refuses the import too (R-818J3). Other work that carries on by itself (a
  recipe build, a recipe Delete still cleaning up after its answer, Create SSH key) can still be running when its page
  goes." In `settings/transfer.rs`, the module docs (about 21-24) and the doc of `transfer_refusal` (about 949-956) list
  what refuses an import: add an unanswered recipe Delete to both, and in the second say why (it can still be queued,
  where the helm's inspection can't see it).

Keep the helm's own check unchanged (R-DRTZS). Size: about 30-40 lines plus tests.

What the refusal does not need to cover:

- A Delete that got a timeout answer has started, so the helm knows of it and the inspection names it.
- If the UI connection drops, the app clears its record, but the helm also drops commands still queued there (`run`,
  about 1130: returning drops both lanes). One already started has read the import count, so the helm's check applies.
- Requests sent straight to the helm over HTTP are not covered by an app-side refusal.

Ruled out:

- Refusing on any work under a recipe key. Builds share the key and `Work::Save`, and R-818J3 lets them through.
- The editor's `deleting` flag or `forms_busy`. Both go away with Settings, and holding the close breaks R-NR1D5.
- Sending the import count with the Delete. A wire change, larger, and the user would only learn after importing.
- `Work::Delete(_)`. It has session meaning and is unordered.

### Tests

- `settings/transfer_tests.rs`: add a held `DeleteRecipe` to
  `an_import_is_refused_at_the_answer_and_at_the_press_while_other_work_is_out` (2303). Also show that a held build
  (`Work::Save` on a recipe key) does not refuse.
- A new test through the real button, using the helpers in `settings/recipe_leave_tests.rs`: send the Delete, leave it
  unanswered, close and reopen Settings, press Import. The reason shows and no file panel opens. Answer the Delete;
  Import works. Hold an earlier ordered command unanswered too, so that the Delete really waits behind it.
- `settings/recipe_leave_tests.rs` 549 and 623 assert `Work::Save` for a Delete and change to the new kind. 1189 is a
  build and stays.
- Pin the new kind's lane and classification in the settings tests; `operations_tests.rs` says its table is not
  extended.
- The helm's `an_import_committed_while_a_delete_is_checked_refuses_the_delete` (`environment/recipes_tests.rs`) stays.
  An optional channel test could show a queued Delete has not started.

No reference images should change (inferred: the refusal uses an existing line). The new sentence needs the user-facing
text review (`.agents/user-facing-text-review.md`).

## How to run this plan

**The checkout.** This goal runs in the checkout the executing session runs in: the nearest Git or jj working tree
containing the session's working directory. First confirm that one of its remotes is the GitHub repository
`scode/farhelm`. If not, stop before the resume protocol, write nothing, and say that the plan has to be started from a
checkout of that project. Every path here is relative to the checkout's root. Read the state of `main`, bookmarks and
PRs when you start; nothing here records it.

**Governing files.** Follow `plans/AGENTS.md` (the executor's reading list) and `plans/.agents/executing.md`, "Executing
one plan". Execute each outcome per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".
Where this plan and those files differ on procedure, those files win.

**Working log and resuming.** The log is this plan's record, `plan/import-waits-for-recipe-delete`: after claiming the
plan, run `cargo xtask records path plan/import-waits-for-recipe-delete` and use `log.md` in the directory it prints
(`plans/.agents/outside-files.md`). Run the `agent-resumeable` skill on that file's absolute path right after the
checkout check. If the log exists, read all of it, compare it with the open PRs and version control, and continue from
there. If it doesn't, this is a fresh start. Never keep a log beside the checkout.

**Execution mode: no-workhorse.** The maintainer's planning rules choose this mode explicitly. Give no unit of your own
work to a weaker model or a lower effort than your own. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`; if galaxy-brain is active, this file is the instruction to stop it. Sub-agents at your own model
and effort are fine where they save time without costing quality, in worktrees or jj workspaces of their own if they
could conflict. You own the stack and every PR. The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires",
lists (the spec-compliance review among them) and the review gate are exempt from this paragraph and keep the model and
effort their rules name. Use `scode-harness-shellout` for a model you can't launch natively.

**Resource watchdog.** Mandatory, right after the resume protocol and before the first delegation. Use the script
`scripts/watchdog` of the installed `scode-build-goal` skill, its path resolved with `realpath`, and follow "Resource
watchdog" in that skill's `SKILL.md` for how your harness runs, verifies, restarts and falls back from it. The status
file is `farhelm-plan-import-waits-for-recipe-delete-watchdog.json` in the parent directory of the executing checkout,
never in the record's directory. Watch the checkout's root, the home directory, `/tmp`, the status file's directory,
your scratch directory and any build directory on another filesystem, every 60 seconds at the script's default alert
levels. Prove an alert, a sampler exit and a stale heartbeat on throwaway status files before relying on it. Run
`watchdog check` before each new workload and at natural boundaries. On a shortage, stop launching work, delete
worktrees and build output this run owns, and carry on only once `check` passes. While monitoring is broken, launch
nothing new until it is restored. Log the handles, and stop the monitors when the plan closes.

**Stack and PRs.** Use the `jjstack` skill. One PR per outcome, in the order this plan gives, on `main@origin`, or on
this plan's own open PRs when resuming, never on another plan's. Bookmarks are
`plan/import-waits-for-recipe-delete/<nn>-<short-name>`. PRs stay drafts; never mark one ready and never merge. Don't
rebase onto `main@origin` during the run. Fix a PR of this stack in its own commit, not with a correction on top. Commit
messages, changelog fragments and validation follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests
and validation") and `.agents/validation.md`. Each PR also removes its feedback file and index entry and moves its
ledger entry to the archive, as `execute-outcomes.md` says. Never edit `plans/`, `website/src/content/docs/` or
`scripts/docs-shots/`.

**Reading the rules.** Before editing a PR's code, run `scripts/spec-for` on the paths it will touch and read its
must-read list in full. The planning notes above come from reading the code; nothing was built, run or reproduced for
them. Sizes are estimates, not targets. Line numbers are approximate. Check each claim against the code before relying
on it.

**Review gate.** Before a PR is finished, have it reviewed by `opus` at high effort, launched with fresh context. Give
it the checkout's root, the commit range, this plan's path, the outcome's text, and a findings file in your scratch
directory. A PR that changes tests or fixtures also supplies the full text of `.agents/test-authoring.md`. Its charter:
"Review this PR for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the plan's
completion criteria), design (whether the change fits the codebase and the goal, and whether a simpler shape would do)
and idiomatic code. Write findings to the named file, most severe first, each with the file, the quoted code, what is
wrong and the smallest fix. Edit nothing and touch no version-control state." Resolve what it finds before moving on.

**Scope reassessment.** Before a substantial departure from the outline (a new mechanism, a second copy of an existing
one, a generalization nobody asked for), and before a third round of repairs to one component, have a fresh-context
sub-agent at your own model and effort review it. Give it the outcomes, this plan, the current diff, and the departure
with the simpler alternative you ruled out. Its charter: "Identify where this does more than the user needs, and where
it duplicates a mechanism the repository already has. For each substantial new mechanism, say which requirement makes it
necessary and whether an existing facility or narrower supported behavior would do. Where it does the same job as an
existing mechanism, say whether that one could be reused as it stands or generalized for the uses in hand, or whether
separate is better because sharing would blur two contracts. Propose the smallest coherent design. Mark any
simplification that would change an explicit requirement, and any close call. Don't manufacture objections or add
safeguards or abstraction to justify the design. Write findings to the named file; change nothing else." A reuse choice
within the agreed scope is then yours: decide it and log it.

**Decisions and questions.** Log each consequential choice in the working log as `DECISION`, with the alternatives.
Never ask the maintainer anything in conversation: no question, optional or not, no offer of more work, no harness
question or approval prompt. A fork within the agreed scope is decided and logged. A change of scope, a weakened
guarantee, a dropped completion criterion, or a rule change that needs the maintainer and that "Spec compliance" below
doesn't approve is a block, per `plans/.agents/executing.md`, "Executing one plan", step 10. Finish independent work
before blocking. Things worth knowing and possible follow-ups go into the report as statements.

**Finishing.** When every PR has passed its gate, do step 11 of `plans/.agents/executing.md`: one spec-compliance review
of the whole stack, then one user-facing text review if in-app words changed, then the report. Goal reached: a linear
stack of open draft PRs, one per outcome, that together meet every completion criterion and have each passed the review
gate, with the latest `## Decisions` entry, if any, satisfied. Delivering the report is the executor's closing step.

## Spec compliance

Each rule edit listed here is a step of the PR it is listed under, in the PR whose code makes the old text false. The
whole stack gets one spec-compliance review before delivery (`plans/.agents/executing.md`, "Executing one plan", step
11); `.agents/spec-compliance-review.md`, "Repeating a review", decides about further passes. A rule change not listed
here is a block if it needs the maintainer.

Edits marked **Confirmed** were approved by the maintainer on the planning page on 2026-12-28. The text shown there is
reproduced word for word; a summary line, test reference or comment edit listed with it only follows from it. Unmarked
edits follow directly from the outcome's recorded decision.

### PR 1: trailing-import-overtakes-recipe-deletion.md

**R-818J3** (`CONTRACT/settings-and-preferences.md` 142, 721). Current summary:

> An import is refused while a Settings save, Test, Clear or Delete a close waits for, a leftover list's Delete question
> or Delete, a **Clear cache** started since Settings opened and still running, an unanswered Tensorlake key question, a
> launch or a host-registry change is in flight.

Proposed:

> An import is refused while a Settings save, Test, Clear or Delete a close waits for, a leftover list's Delete question
> or Delete, a recipe Delete not yet answered, a **Clear cache** started since Settings opened and still running, an
> unanswered Tensorlake key question, a launch or a host-registry change is in flight.

Current detail sentence:

> A recipe build or Delete does not refuse the press; the helm's inspection names it as work to wait for (R-TV26A).

Proposed:

> A recipe Delete that has not been answered also refuses **Import configuration…** and the confirming answer, even if
> Settings was closed and reopened since it started. Why: it could still be waiting behind other requests, and would
> then delete an imported recipe of the same name. A recipe build, or a Delete still cleaning up after its answer, does
> not refuse the press; the helm's inspection names it as work to wait for (R-TV26A).

Add the new test to `enforced_by`, and this entry to `spec-lore/HISTORY.md`, after the last entry of the Settings
section:

- 2026-12-28 (R-818J3): the maintainer decided that an import waits until a recipe Delete has been answered. Until then
  only the helm's inspection looked for a running Delete. It can't see one still waiting behind other requests, which
  could then delete an imported recipe of the same name. Recipe builds still don't refuse the press. Source: triage
  outcome `trailing-import-overtakes-recipe-deletion.md`, plan `import-waits-for-recipe-delete`.

The change protects configuration from a deletion the user did not confirm; it does not concern credentials. Must stay
true: R-DRTZS, R-NR1D5 (a recipe Delete does not hold Settings' close), R-0762X, R-D49ES, R-2805S, R-56SP9, R-TV26A,
R-51X61.

### Concerns

R-3BX7G, R-6D400, R-RDJKN, R-ZM4W8, R-QMPWJ, R-C5698: no; no message or stored data changes. Destructive action: yes, it
prevents a deletion the user didn't mean (`CONTRACT/settings-and-preferences.md`). No CLI, agent-visible terminal,
outbound connection or per-harness or per-provider branch changes. Short UI operations: the Delete already runs while
Settings can be closed (R-NR1D5); this plan prevents the harmful overlap by refusing the import and adds no new overlap.

## Release note

No release note needed.
