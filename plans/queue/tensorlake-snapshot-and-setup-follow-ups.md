# Coordinate Tensorlake snapshot deletion with recipe saves, and finish the sandbox setup follow-ups

You are the executing agent for this plan. It is self-contained: you have none of the conversation it was planned in.
Build the work below as a linear stack of three draft pull requests, unattended.

## Goal

When Farhelm deletes a Tensorlake sandbox, it also deletes the snapshots taken from it, except any that a recipe uses as
its base. Today that exception has holes. A recipe saved while the deletion is running can lose its base. The automatic
cleanup of temporary build and preparation sandboxes ignores the exception. One recipe Farhelm cannot read blocks work
that never needed it. This plan closes those holes, says "a recipe on this helm" everywhere the exception is described,
and finishes three small follow-ups to sandbox setup.

### Acceptance criteria

1. Every Tensorlake sandbox cleanup path (a sandbox host's deletion, a leftover's deletion under **Sandboxes not on this
   helm**, and the automatic cleanup of build and preparation sandboxes) decides about each snapshot in turn with recipe
   saves on this helm. A recipe saved before the deletion claims its base keeps that base. A save whose base is already
   claimed is refused with an explanation, whether the request is in flight, finished, or ended with an uncertain
   outcome, and the user's edits stay in the editor.
2. No lock is held across a network call, and saves with any other base never wait.
3. A sandbox without snapshots is cleaned up without checking any recipe for bases. A sandbox with snapshots loses none
   of them while a recipe's settings cannot be read, and stays listed for a retry.
4. Every caller that inspects saved recipes reads only the columns it needs.
5. Build and preparation cleanup spares a recipe's base. Recipes based directly on a snapshot that Farhelm built and
   recorded are still refused.
6. Every Tensorlake sandbox delete confirmation, the note before creating a sandbox, and Copy plan say "a recipe on this
   helm".
7. Launching on a suspended sandbox whose setup never finished says so and points to Hosts, without waking it.
8. A setup command that fails silently reports its exit status or signal, and output the sandbox did print is kept.
9. The "no create" case of the retry test waits for the retry to finish and checks again that Tensorlake was never
   asked.
10. The specs in `## Spec compliance`, `### Must change`, are edited in the PR that makes each one false, and the five
    covered `TODO.md` entries are gone.

## The checkout

This goal runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). It is
called "the checkout the executing session runs in" below, and every project path here is relative to its root.

Your first action is to confirm that this nearest checkout has a remote pointing at `scode/farhelm`, compared by host,
owner and name, so an SSH and an HTTPS URL both count. If it does not, stop before the resume protocol, write nothing,
the working log included, and report that the plan has to be started from a checkout of the project. Never try an
enclosing checkout instead. Read the repository's state when you start; nothing here records it as a fact.

`plans/AGENTS.md`, "Executor", lists what to read first, and `plans/.agents/executing.md`, "Executing one plan", governs
the claim, the base, the pushes, blocking, delivery and the close. This goal is what its step 8 runs.

## Resume protocol and working log

The working log is the plan's record, `plan/tensorlake-snapshot-and-setup-follow-ups`. After winning the claim, run
`cargo xtask records path plan/tensorlake-snapshot-and-setup-follow-ups` from the checkout root. It prints a directory,
and `log.md` in it is the working log (`plans/.agents/outside-files.md`, "Files outside the repository"). Never create a
log beside the checkout.

Right after the checkout check and the claim, follow the `agent-resumeable` skill's protocol with that `log.md`:

- If the log exists, read all of it and resume where the previous session stopped. Check it against reality first: the
  open `plan/tensorlake-snapshot-and-setup-follow-ups/*` PRs, the version-control state and the plan's `## Decisions`.
  GitHub is authoritative for what was pushed. Run the resume check of `plans/.agents/executing.md`, step 7.
- If it does not exist, this is a fresh start.

Open your claim with the entry step 5 asks for, keep the log current as you work, and push the records when
`plans/.agents/outside-files.md`, "When records are pushed", says to.

## Execution mode: no-workhorse

The maintainer chose this mode explicitly.

- No unit of your own work goes to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this
  goal is the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner at the
  same quality. That is your judgment. Agents that might conflict can use separate worktrees or jj workspaces, placed
  per `AGENTS.md`, "Agent scratch space", and you merge the results. You own the stack and every PR.
- A model your harness cannot launch natively goes through the `scode-harness-shellout` skill.

These sub-agents are required and exempt from the rule against delegating. None is routed through galaxy-brain
(`plans/AGENTS.md`, "Sub-agents this file requires"):

- the resume check, the cold read of a Blocked question and the cold read of the report: fresh-context, read-only, at
  your own model;
- the spec-compliance review: fresh-context, read-only, at your own model, one per shard;
- the final user-facing text review: `gemini-4-neon` at `high` effort through Antigravity, never another model
  (`.agents/user-facing-text-review.md`).

The review gate keeps the model and effort demanded below. Scope reassessment runs at your own model and effort.

## Resource watchdog

Start the watchdog right after the resume protocol and before the first delegation, and keep it for the whole run. It is
mandatory: a full disk or an out-of-memory kill ends an unattended run with no signal. Use the Deno script
`scripts/watchdog` bundled with the `scode-build-goal` skill. Find it at run time next to that skill's `SKILL.md`, with
symlinks resolved. Write no watchdog of your own.

**What it watches.** The status file is `farhelm-plan-tensorlake-snapshot-and-setup-follow-ups-watchdog.json` in the
parent directory of the executing checkout, derived as `scode-build-goal`, "Placing the files", describes. It never goes
in the record's directory. Pass each of these to `sample` as `--path`: the checkout's root, the home directory, the
system temporary directory, the directory holding the status file, your scratch directory, and any worktree or build
directory you later create on another filesystem (restart the sampler with it added). Sample every 60 seconds, with the
script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size when smaller than 20 GiB),
or under 10% free while also under 20 GiB; memory under 10% available while also under 4 GiB.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout. Arm the observer
first. Every line either prints is a notification. The observer reports `STALE` once the status file is two intervals
old. Whenever one is re-armed or restarted, stop the other, arm both again, observer first, then run `check`. An expiry
notice is routine; a monitor exit is a monitoring failure.

**Codex.** Arm `watchdog observe --status <file> --exit-on-event` and then the sampler as two separate runs through the
`skillette-codex-wake-on-exit` mechanism, then run `check` and carry on. The observer exits with status 10 on the first
event or on a stale heartbeat. On that callback, acknowledge it, arm a fresh observer, run `check` and act. After a
`STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a new
one. Stop only this session's own runs, through their handles. The wake-up needs an interactive session with a connected
client; `codex exec` uses the fallback.

**Fallback.** When the harness has neither mechanism, or it fails verification, say so in the log, run the sampler as a
plain background process, and rely on `check` before launches and at boundaries. Do not poll the status file on a timer
or lengthen the interval. Without `deno` there is no watchdog, which counts as a dead monitor: launches pause until it
is installed.

**Verification.** In each session, before the real monitors, prove the mechanism on throwaway status files in your
scratch directory with `--interval 5`, run the same way as the real ones. A sampler with `--synthetic-alert` delivers an
`ALERT`. A sampler killed through the `pid` in its status file is reported as an exit. A sampler with `--stall-after 2`,
watched by an observer armed first, produces `STALE` within two intervals of the missed sample. Stop the throwaway runs
afterwards.

**Acting on it.**

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) means act. Launch nothing new, remove worktrees
  and build caches this run owns and no longer needs, wait for or kill the delegate most likely responsible, and resume
  launches only once `check` passes. If nothing you own frees enough, log it as a blocker and keep launches paused. A
  disk alert that cannot be cleared gives the claim back, as described after step 12 of `plans/.agents/executing.md`,
  "Executing one plan".
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses new launches until monitoring is restored and `check` passes. Stop a hung sampler before starting another, so
  two never write one status file. One that dies again before writing a sample, or a source still unreadable after a
  restart, is logged as a blocker and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need only a `check`.
- Run `watchdog check --status <file>` before every new workload launch and at natural boundaries: a delegate returning,
  a PR finished, a handoff.

**Lifecycle.** Record the monitor handles, the status file, the watched paths and the delivery mechanism in the log, and
carry the running state in every handoff note. If the heartbeat is still fresh when a session starts, an earlier
session's monitors are running: stop them through the logged handles where that works, and otherwise kill the `pid` the
status file names, before starting your own. Ignore callbacks from runs you did not arm. A resumed session runs `check`
before its first launch. Stop your monitors when the plan closes.

## Requirement sources

Keep these sources apart. A reviewer may challenge the last one; only the maintainer changes the first two.

### Covered TODO entries, verbatim

These are the maintainer's request. T1 to T5 are labels for this file only.

**T1**

> - **Coordinate Tensorlake sandbox snapshot deletion with recipe saves on this helm.** Across every Tensorlake sandbox
>   cleanup path (deleting a sandbox host in Hosts, deleting a leftover under Sandboxes not on this helm, and automatic
>   cleanup of temporary build sandboxes), coordinate per-snapshot deletion with recipe creation and edits on this helm
>   without holding locks across network calls or blocking unrelated saves: if a recipe is saved before deletion claims
>   a snapshot, spare that snapshot; if deletion has already claimed it (including while a delete request is in flight
>   or timed out with an uncertain outcome), refuse the save with an explanation and keep the user's edits intact. From
>   plan `deletes-spare-what-you-use`.

**T2**

> - **Skip reading recipes when a Tensorlake sandbox has no snapshots and narrow stored-recipe reads.** Before reading
>   saved recipes during Tensorlake sandbox cleanup, check Tensorlake's snapshot list and skip recipe reads whenever the
>   sandbox has no snapshots. Across all callers that inspect saved Tensorlake recipes, read only the columns each
>   operation needs — recipe names only when recognizing build sandboxes or starting sessions, and recipe settings
>   rather than past build records when checking snapshot bases — while continuing to refuse deleting actual snapshots
>   and keeping the host listed whenever a sandbox has snapshots and any recipe's settings cannot be read (do not guess
>   by scanning raw unreadable text for snapshot IDs). From plan `deletes-spare-what-you-use`.

**T3**

> - **Spare recipe-base snapshots during automatic cleanup of temporary Tensorlake build sandboxes.** Give automatic
>   cleanup of temporary Tensorlake build and preparation sandboxes the same rule as deleting any other Tensorlake
>   sandbox: spare any snapshot that a recipe on this helm uses as its base, while continuing to refuse recipes based
>   directly on snapshots Farhelm itself built and manages as build outputs. From plan `deletes-spare-what-you-use`.

**T4**

> - **Say "a recipe on this helm" in every Tensorlake sandbox delete confirmation and pre-creation note.** Add "on this
>   helm" to the remaining Tensorlake sandbox delete confirmations (deleting a sandbox host, deleting the last session
>   in a sandbox, and bulk deletion) and to the note shown before creating a new Tensorlake sandbox, matching the
>   phrasing already used under Sandboxes not on this helm. Do this directly without waiting for
>   `review_feedback_queue/delete-question-hides-other-computers-sandbox.md`. From plan `deletes-spare-what-you-use`.

**T5**

> - **Explain unfinished suspended sandboxes in New session, include silent setup exit codes, and tighten the no-record
>   retry test.** Handle three small Tensorlake sandbox setup follow-ups together:
>   - In New session, when you select a suspended sandbox whose setup never finished, explain that its setup is
>     unfinished and point you to Hosts to resume it and run setup again (without waking the sandbox or starting
>     charges) instead of showing "Choose a connected host before launching".
>   - When a remote Tensorlake sandbox setup command (initial connection check or preparation step) exits with an error
>     without printing anything, include its exit status or signal in the error while preserving any output the sandbox
>     did print.
>   - Tighten `an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it` so its `"no create"` retry check actually
>     waits for the retry to finish and re-asserts that Farhelm never contacted Tensorlake with the saved API key. From
>     plan `sandbox-setup-recovers`.

### Decisions the maintainer made

Do not reverse these. A later `## Decisions` entry in this file wins over anything here.

Process:

- No-workhorse mode, one reviewer on Opus at `high` effort for each PR, and no release note.
- The five entries are planned together as this one plan.
- The spec updates that follow from this plan are authorized. An edit listed under `### Must change` is never a reason
  to block.

Behavior, proposed during planning and accepted as proposed:

- **D1.** If Tensorlake answers a snapshot deletion with a conflict, the outcome counts as unconfirmed, and saves based
  on that snapshot are refused until the helm restarts. Reason: a conflict can mean that another deletion is already
  under way.
- **D2.** If a saved recipe cannot be read, deleting a leftover ends the sandbox first and then keeps its snapshots,
  instead of refusing up front. Deleting a sandbox host already works this way.
- **D3.** An unfinished container points to deleting it in Hosts and starting a new one, because Hosts cannot run a
  container's setup again.
- **D4.** Deletion claims live in memory only, and a helm restart forgets them.
- **D5.** Importing a configuration while a leftover is being cleaned up is not coordinated with that cleanup. Only
  recipe creation and edits are. A rule says so.
- **D6.** A snapshot picked as a base while its own build is still completing it can still be deleted later. This rare
  case exists today and gets written down.
- **D7.** Host and leftover deletion share one snapshot cleanup loop. Build cleanup keeps its own, because it carries on
  after an error.

### Binding repository constraints

- The module spec tree is authoritative. `## Spec compliance` below lists the rules that bind this work.
- `AGENTS.md`, "Code rules": provider decisions belong in the provider implementation or in one exhaustive method, and
  UI wording in the exhaustive UI module. Shared code never compares providers or adds a wildcard arm over them.
- `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation", as they stand when you run.
- `AGENTS.md`, "The live install is off-limits", "Sharing the machine with other agents" and "Agent scratch space".
- `plans/AGENTS.md`, "Editing rules" and "Public-repo hygiene".

### Planner's implementation choices

Everything under "Implementation outline" and "PR stack" that the sources above do not require is the planner's choice,
with its reason. You may simplify such a choice when the requested behavior and the repository's constraints still hold;
log that as a DECISION. The main ones are:

- claims held by the object that already owns recipe builds, rather than a new subsystem or stored state;
- one claim per snapshot, settled before the next, rather than one lock around a whole cleanup;
- a cap on settled claims (4096), so they cannot accumulate forever;
- five narrowed readers that reuse the existing decoders;
- the split into three PRs.

## Dependencies

`bulk-delete-fixed-warnings.md` and `launcher-focus-and-custom-id.md` have already landed on `main`, so no queue
`(after ...)` dependency is needed. Read what they built on your base before designing against these files:

- The first adds per-provider warning wording for bulk Delete to `crates/gui/farhelm-gui/src/environment_ui.rs` and
  edits `CONTRACT/destructive-consent.md`. T4 also covers any wording it added about snapshots that are kept.
- The second edits `crates/gui/farhelm-gui/src/launcher/request.rs`, which T5 edits too.

## Implementation outline

This is a medium-sized change, with roughly as much test code as product code or more. Nearly all the risk is in PR 2:
in-memory coordination between recipe saves and destructive network calls that can time out or be cancelled. PR 1 is
mechanical and PR 3 is mostly wording. There is no database schema, supervisor protocol or `farhelm-proto` type change.
The work builds on what exists: the store's single connection and its immediate transactions, `decode_spec` and
`decode_state`, `CommandResult::into_failure`, `ProviderUi`, and the recipe editor's handling of refused saves.

Functions are named as they were at planning. Find them by name, and recheck every caller before changing it.

### 1. Narrow the stored-recipe reads (T2)

Every recipe reader on `HelmStore` in `crates/farhelm-helm/src/environment/recipes.rs` decodes both the settings
(`spec_json`) and the build record (`state_json`). Add five narrowed readers that reuse `decode_spec` or `decode_state`.
Paths in this table are under `crates/farhelm-helm/src/`.

| Reader                     | Callers                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `tensorlake_recipe_names`  | `agent_requests.rs`: `resolve_agent_create`, `plan_environment_create` (PR 1). `tensorlake/orphans.rs`: `known_sandboxes` (PR 2)                                                                                                                                                                                                                                                                                                                                                    |
| `tensorlake_recipe_exists` | `environment/build.rs`: `lock_snapshot_use`, `lock_podman_use`. `provisioning/tensorlake_add.rs`: the two existence checks in `start_session_environment` and `start_tensorlake_add`                                                                                                                                                                                                                                                                                                |
| `tensorlake_recipe_spec`   | `tensorlake/tunnels.rs`: the read of a host's tunnel settings. `agent_requests.rs`: `require_recipe_without_host`. `environment/podman.rs`: `rebuild_recipe`                                                                                                                                                                                                                                                                                                                        |
| `tensorlake_recipe_states` | `tensorlake/key_check.rs`: `recorded`. `environment/podman.rs`: the three reads that list and delete leftover containers                                                                                                                                                                                                                                                                                                                                                            |
| `tensorlake_recipe_state`  | `tensorlake/build.rs`: `ensure_snapshot`, `join_or_build_missing`, `recipe_state`, `delete_retired`, `clean_tensorlake`, `ensure_prepared_snapshot_inner` (twice), `prepare_steps`. `environment/recipes.rs`: `delete_recipe_owned`. `environment/build.rs`: `fresh_prepared_snapshot`. `provisioning/tensorlake_add.rs`: the state read in `start_tensorlake_add`, `tensorlake_steps` (twice), `prepared_tensorlake_steps`. `environment/podman/build.rs`: `state`, `clean_images` |

- Keep both columns where both are used: `view_response` and `list_recipes` in `environment/recipes.rs`, `recipe_places`
  in `hosts.rs`, `start_definition` in `tensorlake/build.rs`, `start_session_environment`'s and
  `probe_tensorlake_owned`'s full reads in `provisioning/tensorlake_add.rs`, and `launch_environment_for_agent` in
  `agent_requests.rs`. The recipe list keeps failing with its decode diagnostic (`R-W991D`).
- Confirm what each caller really uses before narrowing it. Planning did not check all the callers in
  `tensorlake/build.rs` one by one. A caller that turns out to need both columns keeps both.
- Do not add a reader for all recipes' settings. `tensorlake_recipes` stays test-only, because PR 2 leaves no production
  caller for it.
- `write_recipe_state` decodes a recipe's own settings and build record before every build-state write. Leave it as it
  is.

### 2. One claim per snapshot (T1, T2, T3)

**Where claims live.** Add `SnapshotDeletionClaims`, a small shared (`Arc`) mutex-guarded map keyed by snapshot ID, as a
field of `RecipeBuilds` in `crates/farhelm-helm/src/environment/build.rs`. It has its own lock, separate from
`Registry`. The `Tensorlake` service already holds `RecipeBuilds`, so every cleanup path and the recipe routes can reach
it. `HelmStore` stays storage only, and nothing is persisted (D4).

**What a claim records.** The number of active deletions, and a fate: none, `Uncertain` or `Deleted`. Settled entries
are capped at 4096, oldest evicted first. An entry with an active deletion is never evicted.

**Taking a claim.** `claim_tensorlake_snapshot_for_delete` runs inside one store call (`conn().call(...)`):

1. Decode every recipe's settings. A build or preparation sweep also decodes every build record. A row that cannot be
   decoded fails the claim before anything is claimed.
2. If a recipe uses the snapshot as its base, return `Spared`. A build or preparation sweep also returns `Spared` for a
   snapshot recorded as a current built or prepared one. Retired snapshots are not spared (`R-D6B9J`).
3. Otherwise mark it in flight and return a guard.

The match over kinds of recipe base stays exhaustive, as in today's `snapshots_to_delete`. Create the guard inside the
closure, so that a caller cancelled while waiting cannot leak an active claim.

**Saving a recipe.** The `create_recipe` and `update_recipe` routes pass the claims into the store's existing immediate
transaction. After `RecipeState::refuse_owned_snapshot`, a Tensorlake snapshot base that is in flight, `Uncertain` or
`Deleted` is refused with a new `Refusal::SnapshotDeleting`, answered as HTTP 409. The order matters: a retired snapshot
that is still recorded can be claimed too, and it must keep today's refusal, which names the owning recipe (`R-REK0H`).

Saves and claims share the store's one connection (`farhelm_common::db::Db::call`), so one always finishes before the
other starts. The claims' lock is taken only inside those closures and when settling, and never held across an `.await`.
Locks that callers already hold across Tensorlake calls (a host's provisioning lock, the per-recipe source mutex) keep
their scope. The versions of `create_tensorlake_recipe` and `update_tensorlake_recipe` that take no claims become
test-only, so that no production caller can bypass the check.

Starting wording, which the final text review may adjust:

- In flight: "Farhelm is deleting this snapshot along with its sandbox. Choose a different base."
- Uncertain: "Farhelm started deleting this snapshot and couldn't confirm whether it's gone. Choose a different base."
- Deleted: "Farhelm deleted this snapshot along with its sandbox. Choose a different base."

Keep "started deleting" rather than "tried to delete": it is also true when the work was cut off between the claim and
the request. The recipe editor (`crates/gui/farhelm-gui/src/settings/recipes/editor.rs`) already keeps the draft open
and shows the reason for any refused save, so it needs a test and no code change.

**Settling a claim.** One helper turns the result of `delete_snapshot` into the claim's outcome, with the reason for
each case beside it (`R-R73TB`):

| Result                                                          | Outcome                                                 |
| --------------------------------------------------------------- | ------------------------------------------------------- |
| `Ok`, or `NotFound` (the same key had just listed the snapshot) | `Deleted`                                               |
| `Auth`, `Refused`                                               | released, unless an earlier attempt left it `Uncertain` |
| `Conflict`, `Transport`, `Decode`, `Status`                     | `Uncertain` (D1 for `Conflict`)                         |
| Guard dropped without settling (a timeout or a cancellation)    | `Uncertain`                                             |

**The cleanup loops.** All three paths list the snapshots first and keep those taken from this sandbox. With none left,
they finish without checking any recipe for bases or recorded snapshots. Otherwise they claim, delete and settle one
snapshot at a time.

- `delete_binding` in `tensorlake/hosts.rs` and `sweep_orphan` in `tensorlake/orphans.rs` share one helper (D7). It
  protects recipe bases, bounds each call at 20 seconds and stops at the first error. It replaces `snapshots_to_delete`.
  Each caller keeps its own error wording. `delete_binding` also serves a session sandbox's last Delete, the warned
  whole-sandbox Delete and the cleanup after a failed launch, so those are covered too.
- `sweep_owned_sandbox_with_limit` in `tensorlake/build.rs` keeps its own short loop, because its rules differ. It also
  protects recorded current snapshots, uses its outer time limit, and carries on after a failed deletion and returns the
  first error. A claim that fails because a recipe is unreadable ends this loop too. Remove
  `recorded_tensorlake_snapshots`.

**Error wording.** Both sandbox deletes say today that Farhelm "didn't delete any of its snapshots" when the recipes
cannot be read. Recipes are now read once per snapshot, so a recipe can become unreadable after some snapshots are gone.
Use "didn't delete any" only when it is true. Otherwise say that Farhelm stopped before deleting the rest.

**Ownership check for leftovers.** `known_sandboxes` reads recipe names only. An unreadable recipe then no longer stops
a leftover's deletion before its sandbox is ended (D2). Only unreadable host rows or recipe names do. Its snapshots are
still kept. This makes `R-BY75T` false, so it belongs in PR 2.

**A limit on build sandboxes.** A build sandbox's sweep reads its own recipe's record to find the key, and rewrites that
record at the end. If that same recipe is unreadable, the sweep still fails and the sandbox stays recorded, even with no
snapshots. Skipping the check helps when a different recipe is unreadable. Write the build-sweep test that way.

**Not covered, and written into rules instead.** Both limits exist today:

- A configuration import replaces recipes without going through a save (D5). It is already refused while environment
  hosts or recipe artifacts exist, but not while a leftover's cleanup is running. Later edits of a recipe imported that
  way are refused until it gets another base or the helm restarts. Mention this in the report.
- A snapshot chosen as a base while its build is still completing it (D6). If the build then records it as its own,
  `delete_retired` can delete it later without checking any recipe's base.

### 3. "On this helm" wording (T4)

Change "a recipe uses as its base" to "a recipe on this helm uses as its base" in:

1. Copy plan, in `crates/farhelm-helm/src/environment/mod.rs`;
2. `crates/gui/farhelm-gui/src/environment_ui.rs`: the note before creating a sandbox, Delete sandbox in Hosts, deleting
   a session in a connected sandbox, and deleting the whole sandbox;
3. any wording about snapshots being kept that `bulk-delete-fixed-warnings` added to `environment_ui.rs`, and to
   `CONTRACT/destructive-consent.md` if its rules carry the phrase. Its plan's rule text did not, so expect no spec edit
   there.

`crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs` already says it. Update the tests that quote the text:
`provisioning/tensorlake_add_tests.rs` in the helm, and `hosts/environment_tests.rs`, `launcher/sandbox_view_tests.rs`,
`session_list/environment_delete_tests.rs` and, if it quotes the text, `session_list/bulk_tests.rs` in the GUI. Update
the GUI goldens only if a golden scene shows changed text (`plans/AGENTS.md`, "Trivial fixes go in the work, not the
report").

### 4. Unfinished sandboxes, silent setup exits and the retry test (T5)

**The launcher's refusal.** Add one exhaustive method, `ProviderUi::unfinished_wake_refusal(self)`, in
`environment_ui.rs`. `LaunchDraft::host_refusal` uses it in New, Clone and Replace with when
`can_wake(host) && setup_unfinished(host)`. An unfinished sandbox that is running or unreachable, rather than suspended,
keeps "Choose a connected host before launching". Restart with keeps its existing words. Nothing is resumed, previewed
or created.

- Tensorlake: "This sandbox's setup hasn't finished. Open Hosts to resume it and run setup again."
- Podman (D3): "This container's setup hasn't finished. Open Hosts to delete it, then start a new one."

The method takes no argument for whether the container is stopped, because neither sentence changes with it. Never tell
the user to start an unfinished container and run setup again: `R-45WQF` and `R-3RFY3` rule that out.

Update the expected text and docstrings of `an_unfinished_sandbox_is_not_woken_by_a_launch` in
`launcher/request_tests.rs` and `an_unfinished_suspended_sandbox_is_refused_without_a_resume` in
`launcher/checkout_tests.rs`. Add two cases: a stopped, unfinished container, whose text mentions neither resuming nor
running setup again; and an unfinished sandbox that is unreachable rather than suspended, which keeps the ordinary
refusal.

**Silent setup exits.** In `crates/farhelm-helm/src/provisioning/tensorlake_backend.rs`, the fallback arms of
`wait_sandbox_ssh_within` and `prepare_sandbox` switch to the existing `CommandResult::into_failure`, keeping their
current context text. It adds the exit status or signal and keeps what the sandbox printed to stderr. That is all of the
failure output: the preparation script writes only the home directory to stdout, and only on success.

Tests:

- both functions: a silent nonzero exit, and preserved output;
- `prepare_sandbox`: a command ended by a signal, which reaches its fallback arm;
- `wait_sandbox_ssh_within`: a command ended by a signal. `tensorlake::ssh::classify` turns a missing exit code into
  `Unreachable`, so this takes the retry arm, which already calls `into_failure`. Test it there, at the end of the wait,
  with the short bounds the function already accepts.

**The retry test.** In `an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it` in
`crates/farhelm-helm/src/manager.rs`, take a `status_receiver` and mark its value seen before `retry_now`. In the "no
create" case, wait on that receiver until the retry has published `Unreachable` again, then assert once more that
`sandboxes.checks()` is empty. Use no sleeps. Confirm that the change you wait for comes from the retry finishing and
not from the nudge itself: the test must fail when you temporarily remove the no-record guard.

## Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review of it at your own model and
effort. Supply the TODO entries, the maintainer's decisions, the outline, the current diff, and the proposed departure:
what changed, why it is necessary, and which simpler alternative was ruled out. A new parser, registry, recovery
protocol or compatibility layer can signal such a departure. So can a mechanism that does the job of an existing one, or
a generalization the outline did not plan. These are examples, not a blacklist. Repeated corrective reviews of one
component also call for reassessing whether it is needed before another repair round. Reuse a review checkpoint that can
answer the question rather than scheduling extra ones.

Give that reviewer this charter in full, with a private findings file named in the prompt:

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

A close reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the
agreed scope: decide it after the reassessment and log it as a DECISION. Any departure that changes agreed behavior
follows "Unattended fallback" below. Give sub-agents bounded units within the outline. One that finds it needs a
mechanism the outline does not have leaves that part unbuilt and reports the dependency, stating its checks and
unfinished work honestly.

## PR stack

Use the `jjstack` skill for a linear stack of bite-sized PRs.

- The base is `main@origin` as set up in step 6 of `plans/.agents/executing.md`, "Executing one plan", or this plan's
  own open PRs on a resume; never another plan's PRs. Stay on it. Never rebase onto `main@origin` between PRs or before
  delivery: the landing monitor does the one careful rebase. If `main` moves in a way that matters, note it for the
  report.
- Bookmarks are `plan/tensorlake-snapshot-and-setup-follow-ups/<nn>-<short-name>`.
- Every PR stays a draft. Never mark one ready and never merge one.
- Correct a PR by restructuring the stack, not by adding a correction on top. That includes PRs an earlier session of
  this plan opened. Code added in one PR and removed in a later one means the stack is shaped wrongly.
- Before every push, follow step 9 of the same section: confirm the queue line still carries your claim id, and push the
  records first.
- Never edit `plans/`. Never edit `website/src/content/docs/` or `scripts/docs-shots/`; the one exception,
  `custom-agent-contract.md`, does not apply here. If a gotcha would be easy to miss from the diff and `CONTRACT/`,
  leave a short factual note in `website/docs-notes.d/`.
- Commit messages, PR titles, changelog fragments and validation follow `AGENTS.md`, "Conventional Commits", "Changelog
  fragments" and "Tests and validation", with the files those sections point to. Test changes also follow
  `.agents/test-authoring.md`, whose full text goes to the PR's reviewer as well. A new source file in a directory
  listed as `mixed` needs a claim in a module manifest.

### PR 1, `01-narrow-recipe-reads`: read only the recipe columns each caller needs

Covers the first half of T2.

- Outline section 1: the five readers and every caller in the table except `known_sandboxes` and the snapshot sweeps.
  Add `tensorlake_recipe_names` here for its two agent callers.
- Correct the comment on `tensorlake_recipes`, which says that the routes read definitions and build state together
  through `tensorlake_recipe_rows`. That stays true only of the routes that need both.
- Spec: the narrowed-reads rule in `crates/farhelm-helm/src/environment/INTERNALS.md`.
- A changelog fragment, `kind: fixed`. PRs 2 and 3 extend this same fragment.

Accepted when tests show that an unreadable build record stops neither tunnels nor agent recipe-name lookups, that an
unreadable definition does not stop the key check's answer, and that the recipe list still fails with its diagnostic.
The key check test must not expect that recipe's key fingerprint to be recorded, because that write still decodes the
definition.

### PR 2, `02-coordinate-snapshot-deletion`: take turns with recipe saves

Covers T1, the second half of T2, and T3.

- All of outline section 2, `known_sandboxes` included.
- Spec edits: `R-9ANMT`, `R-ZT96Z`, `R-ZK4YA`, `R-0JKHE`, `R-TE2SD`, `R-G6YCY`, `R-BY75T`, `R-6982A`, `R-PEHDG`,
  `R-D6B9J`, `R-NX86K`, `R-DKE2D`, `R-CBBM5`, three new rules, and the history entries.
- Extend the changelog fragment.
- Correct these comments, citing the rule instead of restating it:

  | Place                                        | Says now                                                                | Correction                                                                           |
  | -------------------------------------------- | ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
  | `tensorlake/build.rs`, `take_snapshot`       | an unrecorded snapshot is left to the builder, "whose sweep deletes it" | unless a recipe uses it as its base (`R-6982A`)                                      |
  | `tensorlake/build.rs`, `sweep_owned_sandbox` | deletes every snapshot except the ones a recipe records                 | it also spares recipe bases, and claims each snapshot first (`R-D6B9J`)              |
  | `tensorlake/hosts.rs`, `snapshots_to_delete` | a recipe saved after the read is not protected                          | goes away with the function; fix the link to it from the comment on `delete_binding` |

Accepted when these are tested, for each of the three cleanup paths unless noted:

- a recipe saved before the claim keeps its snapshot;
- create and edit are refused after the claim: in flight, timed out, cancelled, conflict, and deleted;
- a deletion answered "not found" makes a later save say that the snapshot was deleted;
- an unrelated save succeeds while a deletion is blocked in flight;
- a rejected key or a refused request releases the claim, but not one an earlier attempt left uncertain;
- a sandbox without snapshots is cleaned up although another recipe is unreadable, and a leftover then leaves the list;
- a sandbox with snapshots loses none of them when a recipe's settings are unreadable, and stays listed;
- an unreadable build record stops neither host nor leftover deletion, but does stop a build sweep that has snapshots;
- build and preparation sweeps keep a recipe's base, after a successful build as well as a failed one, and the machine's
  record is gone afterwards;
- a save based on a recorded Farhelm-built snapshot is still refused, and a retired one that is also claimed still names
  its owning recipe;
- a build sweep does not spare a retired snapshot;
- one claim test runs through a session sandbox's last-session Delete or a failed launch's cleanup;
- settled claims are evicted at the cap, and active ones never are;
- the recipe editor keeps the user's edits on the new refusal, in Settings and in Add host.

Rework `deletion_keeps_a_recipes_base_and_waits_for_recipes_it_can_read` in `tensorlake/orphans.rs`. It asserts today
that an unreadable recipe stops the deletion before the sandbox is ended. It should cover three things: unreadable
recipe names refuse before termination; unreadable settings with snapshots end the sandbox, delete no snapshot and stay
unfinished; and a retry after the repair keeps only the base. If you rename it, update `enforced_by` on both `R-BY75T`
and `R-AGMPB`.

### PR 3, `03-sandbox-wording-and-setup-exits`: wording, setup exits, the retry test and TODO removal

Covers T4 and T5.

- All of outline sections 3 and 4, with the tests named there.
- Spec edits: `R-CGF1W`, `R-HE8FA`, `R-HMJBJ`, `R-6J06Y` and `R-ESEV3`.
- Extend the changelog fragment.
- This is the last code PR. Remove all five covered entries from `TODO.md` under "Plan follow-ups", each with its nested
  bullets and its `Plan:` line. Leave the neighboring entries alone, including the one-off live Tensorlake check on
  named images. No remainder is retained. Run `python3 -B scripts/todo-picker.py check`.

### Review feedback queue

Planning found no item in `review_feedback_queue/` that this plan fixes, in whole or in part. Leave
`review_feedback_queue/delete-question-hides-other-computers-sandbox.md` untouched, as T4 says: it asks for more than
this wording. `review_feedback_queue/launch-refused-while-host-resumes.md` and
`review_feedback_queue/restart-with-says-wait-for-host-needing-user.md` are about other states of the same launcher
refusal, so they stay too. If what you build does fix or narrow an item, remove or narrow it, with its index line, in
the PR that does so, per `review_feedback_queue/AGENTS.md`.

## Review gate

Every PR passes this review before it is finished. The maintainer demands this reviewer explicitly: a single
fresh-context agent on `opus` at `high` effort. Do not substitute another model or effort, and do not run a swarm.
Launch it natively when your harness can reach that model at that effort, and otherwise through
`scode-harness-shellout`, which owns the launch mechanics. "Fresh context" means that it starts with none of this
session's conversation.

The reviewer has nothing but its prompt, so give it: the root of the checkout, filled in at run time; the commit range
or bookmark; this goal file with its `## Decisions`; the full text of `.agents/test-authoring.md`; the file its findings
go to, in your scratch directory; and this charter, word for word:

> review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on. A finding you think is wrong is answered with evidence in the log. For PR 2, ask
it to look hardest at cancellation and timeouts between taking, using and settling a claim, and at whether any lock can
be held across a network call.

Finish this gate, and resolve its findings, before launching the PR's spec-compliance review, so that code fixes do not
invalidate a finished one. PRs 1, 2 and 3 all edit spec files, so all three need that review.

## Decision logging

Log major design decisions in the working log as they happen, each marked DECISION, with the alternatives considered,
especially those that could reasonably have gone another way. The maintainer will want to go through them later, and an
unlogged decision is a hidden one.

## Unattended fallback

Nobody watches this session. Never ask the maintainer anything in conversation: no direct question, no question tool, no
approval or plan-mode prompt, no optional offer or menu of next steps, and no turn that ends waiting for a confirmation.
This holds whatever a skill or your harness suggests. Every fork goes one of three ways:

- **Yours to decide.** Implementation choices within the agreed scope, and removing planner-invented machinery while the
  requested behavior and constraints still hold. Take the option that best fits this plan, its Decisions and the specs,
  log it as a DECISION, and carry on.
- **The maintainer's to decide.** A material growth in scope, a weaker guarantee, dropping requested behavior, or a rule
  change that needs the maintainer and is not listed below, when nothing already agreed covers it. This is a block. Do
  the independent work first and push what is consistent, then block as step 10 of `plans/.agents/executing.md`,
  "Executing one plan", describes. Neither a review finding nor a log entry is authorization.
- **Worth knowing.** Things the maintainer should know, optional ideas and possible follow-ups go into the report as
  statements. They are never a reason to stop or ask.

If a later decision reduces the scope, drop the excluded code and its checks rather than keeping them as leftover
requirements.

## Done criterion

The goal is reached when all three PRs exist as open drafts, each has passed its review gate, and the latest
`## Decisions` entry, if there is one, is satisfied. Merging is not part of the goal.

Delivering the report is your closing step, not part of the goal. Follow steps 11 and 12 of
`plans/.agents/executing.md`, "Executing one plan": the whole-stack spec-compliance review, then the one user-facing
text review (this stack changes visible text), then the report and its cold read, then `queue deliver` and the close.
The report mentions the configuration import limit (D5) and the rare build-time limit (D6).

## Spec compliance

Planning ran the spec-compliance review twice over every shard. It found no violation and nothing that needs the
maintainer, and the text repairs it asked for are in the lists below.

At execution, the reviews are those of `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11. When a pass
has to be repeated is decided by `.agents/spec-compliance-review.md`, "Repeating a review", and by nothing in this file.
Verified local text and spec corrections do not restart ordinary code review, scope reassessment or unaffected runtime
checks.

A rule change that is not listed here and needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need
the maintainer") is a block. One that does not need the maintainer is made in the PR it belongs to and reviewed on its
merits.

### Must honor

**Root and global**

- `R-48XTJ`: provider decisions stay in their exhaustive homes, with no provider comparison in shared code.
- `R-7NVTN`, `R-CH45P`: coordination stays inside one helm process, with no start-up sweep, inter-process lock or
  ownership marker.
- `R-SDPP7`: by analogy, since the rule itself is about supervisor metadata, settled claims do not accumulate without
  bound.
- `R-S6GA7`, `R-CWTPV`: accepted cleanup stays helm-owned.
- `R-R73TB`: each Tensorlake failure is translated case by case, with the reason recorded there.
- `R-WT3JB`: no added checks for hypothetical corruption.
- `R-0GZCQ`, `R-KJ5VF`, `R-BN9KY`: errors are concrete and actionable, matching surfaces use the same words, and no
  secret is shown.

**Storage, waits, setup and configuration**

- `R-2N1JJ`, `R-AHFM9`, `R-09A25`, `R-N7GHQ`, `R-NX4XQ`, `R-T7TZV`: neither the store connection nor the claims' lock is
  held across a network call, and unrelated work never waits.
- `R-97TAW`, `R-FECK4`, `R-JC44E`, `R-DRTZS`: helm-owned work and bounded replies are unchanged, and so are the import's
  locks and their order.
- `R-S5M76`, `R-5CAC5`, `R-14F9Q`, `R-FZ8NX`, `R-W79B6`, `R-CC2S1`, `R-WK3VG`, `R-ZVRRD`, `R-7D4YH`, `R-YQD2C`,
  `R-818J3`: stored formats, durability, and import and export with their blockers are unchanged.
- `R-TXR86`, `R-2TYD7`, `R-6GT58`, `R-40V4W`, `R-ZSA5V`, `R-18MN3`, `R-SGMFC`: setup reports the remote command's real
  status or signal, keeps its output and its specific messages, and never invents a code.
- `R-KTTYS`, `R-7FTA7`, `R-0GMZM`, `R-GR876`, `R-JG3W4`, `R-623VR`: Copy plan and the confirmation stay in sync, and
  creation authorizes the same things.
- `R-FNM4N`, `R-H3RQE`, `R-AGKEP`, `R-SKZ9H`: connection diagnostics, Retry and connection states keep their meaning.

**Delete questions and consent**

- `R-MSEN9`, `R-MVW5B`, `R-FMMJV`, `R-KZ5JW`, `R-CR7XB`, `R-BTHWQ`, `R-HXPNJ`, `R-G7ACS`, `R-V46F9`: delete questions
  stay accurate, are never skipped, and cover only what they list.

**`CONTRACT/tensorlake-hosts.md` and Hosts**

- `R-ZSN74`, `R-SQ526`, `R-2GEDF`, `R-8ZHNE`, `R-NJ35R`: a host is forgotten only after its sandbox and snapshots are
  gone, except a recipe's base; same-name sandboxes are never touched without an outstanding create; Delete sandbox
  always asks.
- `R-B9R0S`, `R-D3VYB`, `R-A3C6M`: reserved names, what counts as a leftover, and the visible leftover list.
- `R-EGQGR`, `R-JGN2F`, `R-MB905`, `R-BPR6W`: suspended sandboxes are not dialed and never resumed by Farhelm on its
  own.
- `R-B4C16`, `R-TFC91`, `R-HPPWE`, `R-EZK2T`: an ordinary wake keeps its progress and failure reports.
- `R-RHMWC`, `R-MQH4Q`, `R-C4QBW`, `R-WP8W5`, `R-VH3G7`: unfinished setup stays listed, and Hosts resumes a sandbox
  before running setup again.
- `R-HW2HV`, `R-2BNDN`, `R-5NZCP`, `R-Q9K79`, `R-DMMTA`: the question, Copy plan and setup keep their scope.
- `R-RAVMJ`, `R-QAZZH`: the API key is never shown, and the check before a save still sees every record.
- `R-QC2AG`, `R-XYM7C`: no new or unrequested Tensorlake call.

**`CONTRACT/environments-sandbox-sessions.md`**

- `R-QNERE`, `R-43XN2`, `R-QFTN1`, `R-NNPK9`, `R-8N38Y`, `R-4TF9J`: where creates, templates, Clone and Replace with
  land, and no automatic build or resume.
- `R-X40DV`, `R-CTE70`, `R-1FQYB`, `R-NHF77`, `R-H5QV0`: creation notes keep every disclosure, and mismatched consent is
  refused before billing.
- `R-DS5H8`, `R-7EY82`, `R-5TXJT`, `R-5J4XP`: a failed launch cleans up only its own sandbox and stays findable.
- `R-21Z2X`, `R-CNY1E`, `R-CWXNF`, `R-TDR5H`, `R-ADJTZ`, `R-4S0RT`, `R-XTYXT`: only the last session's Delete destroys
  the sandbox, and a failed deletion shows its reason and Retry before anything is forgotten.
- `R-T5Y4Q`, `R-KDK57`, `R-9953G`, `R-0KDNY`: the Delete questions say what goes.
- `R-9DAVH`, `R-1CJK0`, `R-AJ1SR`, `R-7MKHY`, `R-YKQTS`, `R-F6ZZ7`, `R-V1F7P`: 20-second replies and bulk Delete's lanes
  stay.

**Containers and the launcher**

- `R-45WQF`, `R-0H0EZ`, `R-ADKGZ`, `R-313KE`, `R-HKQQ0`, `R-6A9D5`, `R-3RFY3`: a stopped container is never called
  suspended, an unfinished one is neither checked nor started, and Hosts offers it no setup rerun.
- `R-MQ2SJ`, `R-VQZWW`, `R-H7CQF`, `R-S5F31`, `R-04C7G`, `R-1ZYR9`, `R-G2CDR`, `R-B0KFE`, `R-WZERZ`, `R-169ME`,
  `R-QXVGM`, `R-Q2JT9`, `R-12PKE`: the launcher refuses before submission, in its existing refusal line, and Folder
  keeps its own message.
- `R-0AXBD`, `R-M542Q`, `R-G1BPM`, `R-EPZTY`, `R-RH01T`: launcher consent, sizes and quick launch are unchanged.
- `R-9BKQW`: the refusal points to Hosts in words only.

**Recipes**

- `R-HXMHF`, `R-AGMPB`, `R-EVWJS`, `R-YTTP7`, `R-JDKE0`, `R-JGA4K`, `R-7JSJ7`, `R-DNXCK`: leftover listing, question,
  retry and key rules are unchanged, with no new claim on a sandbox Farhelm does not own.
- `R-YT976`, `R-6ZTX0`, `R-KF51V`, `R-9JRSS`, `R-8T4SM`, `R-VY8PB`: recorded ownership, deletion exclusion and safe
  replacement are unchanged.
- `R-M101V`, `R-W34RE`, `R-NHFCJ`, `R-C9QCN`, `R-VBYPY`, `R-3W8WF`, `R-K187S`: a save's other checks and effects are
  unchanged, and it never builds.
- `R-H6N07`, `R-TCEW9`, `R-Y7AMH`, `R-TTVXZ`, `R-68T9A`, `R-4NHYT`, `R-ZAXXN`, `R-MBG7X`, `R-NR1D5`, `R-56SP9`,
  `R-4ZHP5`, `R-FCTN5`: a refused recipe save keeps the user's edits, in Settings and in Add host.
- `R-W991D`, `R-H8X3D`, `R-9HM01`, `R-5S7YT`, `R-WVPRC`: the recipe list still reports unreadable rows, and only
  successful saves notify clients.

**Helm `environment` module**

- `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`, `R-M46JE`: provider wording and decisions keep their homes.
- `R-1FPMZ`, `R-ZQ3JT`, `R-ZFHX4`, `R-25N6W`, `R-99W16`: recipe routes, separate writers for settings and build state,
  and ownership records stay.
- `R-469ZQ`, `R-5ZPB9`, `R-S8BCN`, `R-ST7V9`, `R-GR406`, `R-4PAYJ`, `R-YY269`: recipe deletion's checks, refusals and
  reply bound stay.
- `R-S8H3A`, `R-6EA17`, `R-QS05Z`, `R-9JJ4R`, `R-6JWHW`, `R-TDZ5G`, `R-TXBF3`: destruction evidence, bounds and retries
  stay, with no start-up cleanup.
- `R-T4580`, `R-1R701`: host removal keeps its lock and forgets the host only after cleanup.
- `R-MAV0X`, `R-WEF8J`, `R-Y8CT1`, `R-BVBT7`: recipe artifacts, build records, the place projection and fixed refusal
  messages keep their meaning under the narrowed reads.

**Helm `tensorlake` module**

- `R-REK0H`: a recorded Farhelm-built snapshot is refused as a base, naming its recipe, before any claim is considered.
- `R-BXTG1`: the client's failure classes keep their meaning.
- `R-EE48X`, `R-3YTCW`, `R-ZY79T`, `R-7XK88`, `R-8FHSN`, `R-M4MM3`, `R-X5F51`, `R-VZG2Q`, `R-VB603`: leftover discovery,
  retry, display, bounds and key binding are unchanged.
- `R-V61JM`, `R-VT9RJ`, `R-A9HEB`: the offer to forget, the key check and key fingerprints keep their meaning.
- `R-E9DEE`, `R-BQNDA`, `R-DMA03`, `R-A55N7`, `R-HMWNP`: Add sandbox checks and the registration remedy stay.
- `R-2665F`, `R-3C4T1`, `R-TBEXT`, `R-BXWM2`, `R-301NF`: billed resources stay recorded until their deletion is
  confirmed or the user forgets them.
- `R-2AHN9`, `R-7VEFW`, `R-F9S5B`: the source mutex keeps its scope, with no new lock cycle.
- `R-9FJHP`, `R-QPNYR`, `R-7X291`: recovery and removal by recorded ID or outstanding create stay.
- `R-W601X`, `R-37D2V`, `R-689P5`: an unfinished sandbox is never dialed, and one without a record is never asked about.
- `R-PNGPJ`: unreadable tunnel settings still mean Failed with no claim.

**Agent requests**

- `R-TQM8X`, `R-YJGJ9`, `R-4M20R`, `R-7S8S4`: launch checks still run before an approval card, and agents still cannot
  delete sandboxes.

### Must change

The maintainer authorized every edit in this list with the plan. None was put to the maintainer as a separate wording
question. Each entry says which kind it is:

- **Routine**: follows directly from a TODO entry or records what the code already does.
- **Maintainer-accepted behavior**: states a default the maintainer accepted, named by its D number. The behavior is
  settled. The wording is the planner's.

New rules get their IDs at execution. Replace "[ID of the new product rule]" with that rule's ID. Tests added in the
same PR go into each rule's `enforced_by`, replacing `review` on `R-6982A`. Detail text not mentioned stays as it is.

#### `CONTRACT/environments-recipes.md` (PR 2)

**`R-9ANMT`** — Maintainer-accepted behavior (D6)

- Current summary: "A recipe cannot use any recorded snapshot Farhelm built for a recipe (its own included) as its base;
  that save is refused (known gap in detail)."
- New summary: "A recipe cannot use any recorded snapshot Farhelm built for a recipe (its own included) as its base;
  that save is refused (unrecorded builder and preparer snapshots, and a known gap, in detail)."
- Current detail: "Known gap: a snapshot a builder took that no recipe records yet (the helm stopped between taking and
  recording it) can be selected as a base, and the next sweep of that builder then deletes it (R-6982A)."
- New detail: "A snapshot a builder or preparer took that no recipe records yet (it is still being completed, or the
  helm stopped before recording it) can still be selected as a base until its cleanup claims it. Once saved, that
  cleanup spares it like any other base (R-6982A). Known gap: if the build or preparation goes on to record that
  snapshot as its own, a later rebuild, preparation or deletion of that recipe deletes it."

**`R-ZT96Z`** — Routine (T3)

- Current: "A failed build leaves the previous snapshot in use and deletes its builder and the builder's snapshots."
- New: "A failed build leaves the previous snapshot in use and deletes its builder and the builder's snapshots, except
  any snapshot a recipe on this helm uses as its base."

**`R-ZK4YA`** — Routine (T3); summary unchanged

- Current, step 8: "terminates the builder and deletes the builder's other snapshots."
- New, step 8: "terminates the builder and deletes the builder's other snapshots, except any snapshot a recipe on this
  helm uses as its base."

**`R-0JKHE`** — Routine (T3)

- Current summary: "Every builder and snapshot is recorded before anything else happens; leftovers are deleted by the
  next build or recipe deletion, never at helm start, except that one the saved Tensorlake key cannot confirm stays
  recorded (detail); the row says when something awaits deletion."
- New summary: "Every builder and snapshot is recorded before anything else happens; leftovers are deleted by the next
  build or recipe deletion, never at helm start, except a snapshot a recipe on this helm uses as its base, which is
  kept, and one the saved Tensorlake key cannot confirm, which stays recorded (detail); the row says when something
  awaits deletion."
- Current first detail sentence: "Whatever a failed deletion or a helm stopping mid-build leaves behind is therefore
  deleted by the next build or by deleting the recipe, as long as the saved Tensorlake key can confirm it."
- New first detail sentence: "Whatever a failed deletion or a helm stopping mid-build leaves behind is therefore deleted
  by the next build or by deleting the recipe, as long as the saved Tensorlake key can confirm it, except a snapshot
  that a recipe on this helm uses as its base."
- Added at the end of the detail: "A builder or preparer snapshot kept for that reason still costs money. Once its
  machine is cleaned up, Farhelm no longer tracks it and doesn't delete it later."

**`R-TE2SD`** — Routine (T3)

- Current: "Preparation records the new snapshot before retiring and deleting its predecessor, then terminates its
  preparer and deletes its other snapshots."
- New: "Preparation records the new snapshot before retiring and deleting its predecessor, then terminates its preparer
  and deletes its other snapshots, except any snapshot a recipe on this helm uses as its base."

**`R-G6YCY`** — Routine (T3)

- Current summary, first sentence: "Deleting a recipe first cancels its build and deletes its builder and snapshots; if
  any of that is refused or a recent build sandbox may still appear, the recipe stays with the reason."
- New summary, first sentence: "Deleting a recipe first cancels its build and deletes its builder and snapshots (except
  any snapshot a recipe on this helm uses as its base); if any of that is refused or a recent build sandbox may still
  appear, the recipe stays with the reason." The rest of the summary is unchanged.
- Current first detail sentence: "Deleting a recipe cancels its running build and deletes its builder and snapshots
  first."
- New first detail sentence: "Deleting a recipe cancels its running build and deletes its builder and snapshots first,
  sparing any builder or preparer snapshot a recipe on this helm uses as its base."
- Write "a recipe", not "another recipe": the recipe being deleted still exists during its cleanup, so its own base is
  spared too. The gap stated in `R-9ANMT` is a narrow exception to this under `R-765KA`.

**New rule, after `R-9ANMT`: snapshot deletion and recipe saves** — Routine (T1, T2) and maintainer-accepted behavior
(D1, D4, D5)

- Current: no current rule.
- New summary: "Deleting a sandbox's snapshots takes turns with recipe saves on this helm, one snapshot at a time: a
  recipe saved first keeps its base. Until the helm restarts, a save whose base is a snapshot whose deletion has
  started, finished or ended unconfirmed is refused with an explanation, keeping the user's edits. Unrelated saves never
  wait (limits and the configuration import gap in detail)."
- New detail, first paragraph: "This covers every deletion of a sandbox that has a host entry (from Hosts, with its last
  session, or after a failed launch), deleting a leftover under **Sandboxes not on this helm**, and automatic cleanup of
  temporary build and preparation sandboxes. A sandbox without snapshots is cleaned up without checking recipes for
  bases. When it has snapshots and any recipe's settings cannot be read (for a build or preparation sandbox, any
  recipe's settings or build record), Farhelm deletes no further snapshot and keeps the host, leftover or machine listed
  for a retry. A deletion Tensorlake definitely refused does not block later saves, unless an earlier attempt ended
  unconfirmed. The helm remembers a limited number of finished deletions, and only until it restarts; a save is then
  accepted."
- New detail, second paragraph: "Known gap: a configuration import does not take turns with this. One that lands while a
  leftover's deletion is still going can bring in a recipe based on a snapshot that is then deleted. A host's or
  recipe's own cleanup already blocks the import (R-CC2S1)."

#### `crates/farhelm-helm/src/tensorlake/CONTRACT.md` (PR 2)

**`R-BY75T`** — Routine (T1, T2) and maintainer-accepted behavior (D2, D5)

- Current summary: "A leftover's DELETE rechecks the prefix, refuses sandboxes this helm owns and concurrent cleanup of
  the same ID, then terminates it and deletes its snapshots, except any that a stored recipe names as its base."
- New summary: "A leftover's DELETE rechecks the prefix, refuses sandboxes this helm owns and concurrent cleanup of the
  same ID, then terminates it and deletes its snapshots, except any that a recipe on this helm uses as its base,
  coordinating each deletion with recipe saves."
- Current detail: "`/api/tensorlake/orphans/{id}` DELETE rechecks the reserved name prefix and refuses a sandbox whose
  name belongs to a current host or recipe on this helm, and concurrent cleanup of the same canonical sandbox ID. It
  terminates the sandbox, waits for termination, and deletes snapshots by source sandbox ID, except any that a stored
  recipe names as its base, using the existing bounded removal calls. While the recipes cannot be read, the delete is
  refused before the sandbox is terminated; when that shows only afterwards, no snapshot is deleted and the cleanup
  stays listed as unfinished. The accepted gap in R-PEHDG applies here too: the base of a recipe saved after the recipes
  are read is not protected."
- New detail: "`/api/tensorlake/orphans/{id}` DELETE rechecks the reserved name prefix and refuses a sandbox whose name
  belongs to a current host or recipe on this helm, and concurrent cleanup of the same canonical sandbox ID. That
  ownership check reads host rows and recipe names only, and refuses before the sandbox is terminated when it cannot
  read them. The cleanup then terminates the sandbox, waits for termination, and deletes its snapshots by source sandbox
  ID under R-PEHDG's rules, using the existing bounded removal calls. When the sandbox has snapshots and a recipe's
  settings cannot be read, it deletes no further snapshot and stays listed as unfinished. The configuration import gap
  in [ID of the new product rule] applies here: an import is not checked against these claims."

**`R-6982A`** — Routine (T1, T3)

- Current summary: "A snapshot a builder took but no recipe records yet can be chosen as a base and is then deleted by
  the next sweep of that builder (known gap)."
- New summary: "A snapshot a builder or preparer took that no recipe records yet can still be chosen as a base: the next
  sweep of that machine spares it if the recipe was saved before the sweep claimed it, and a save is refused while a
  claim stands."
- Current detail: "Not covered: a snapshot a builder took that no recipe records yet (the helm stopped between taking it
  and recording it) can be named as a snapshot base, and the next sweep of that builder then deletes it. Finding its ID
  takes listing the account's snapshots by hand."
- New detail: "R-REK0H does not catch such a snapshot. One exists while Tensorlake is still completing it, and is left
  behind when the helm stops before recording it. Finding its ID takes listing the account's snapshots by hand. Sweeps
  of builders and preparers follow R-D6B9J and R-CBBM5. For one that its build records after it was chosen, see
  R-9ANMT."

**New rule, after `R-REK0H`: saves on a claimed snapshot** — Routine (T1) and maintainer-accepted behavior (D1, D4)

- Current: no current rule.
- New summary: "Recipe `POST` and `PUT` answer 409 with an explanation when the chosen base snapshot is claimed by
  sandbox snapshot deletion on this helm (in flight, unconfirmed, or deleted since the helm started) and no recipe
  records it (R-REK0H refuses those); saves on other bases never wait."
- New detail: "The explanation tells the three cases apart. The stored recipe is unchanged. Tensorlake rejecting the key
  or the request itself (R-BXTG1's auth and refused classes) releases the claim, unless an earlier attempt left it
  unconfirmed. "Not found" counts as deleted, since the same key had just listed the snapshot. Any other failure, a
  conflict included, and a deletion that was cut off count as unconfirmed. Claims are kept in memory and bounded, so the
  oldest settled ones are eventually forgotten."

#### `crates/farhelm-helm/src/tensorlake/INTERNALS.md` (PR 2)

**`R-PEHDG`** — Routine (T1, T2)

- Current summary: "Removing a recorded sandbox waits up to 30 seconds for termination, deletes its snapshots that no
  recipe uses as its base, then forgets the row; each call is bounded at 20 seconds and every step is idempotent."
- New summary: "Removing a recorded sandbox waits up to 30 seconds for termination, deletes its snapshots that no recipe
  on this helm uses as its base, claiming each against recipe saves first, then forgets the row; each call is bounded at
  20 seconds and every step is idempotent."
- Current middle of the detail, replaced: "It then lists the namespace's snapshots and deletes those whose `sandbox_id`
  is the sandbox's (a missing one counts as deleted, since the key is known to reach the sandbox) and that no stored
  recipe names as its base. If the recipes cannot be read, no snapshot is deleted and the removal fails, although the
  sandbox is already terminated; the entry stays listed."
- Current accepted gap, removed: "Accepted gap: the recipes are read once, after the snapshots are listed and just
  before the first is deleted. The base of a recipe saved after that read is not protected."
- New middle of the detail, in place of both: "It then lists the namespace's snapshots and keeps those whose
  `sandbox_id` is the sandbox's. With none, it reads no recipes. Otherwise it claims and deletes them one at a time (a
  missing one counts as deleted, since the key is known to reach the sandbox). Taking a claim reads every recipe's
  settings, not its build state, in the same store call: a snapshot a recipe uses as its base is spared, and settings
  that cannot be read stop the removal before that snapshot is claimed, leaving the entry listed although the sandbox is
  already terminated. Neither the store's connection nor the claims' own lock is held across a Tensorlake call."
- The first sentence of the detail and the two that begin "Under a key known to reach the sandbox" and "Under any other
  key" stay.

**`R-D6B9J`** — Routine (T1, T2, T3)

- Current summary: "Sweeping a builder terminates it, waits for the termination and deletes the snapshots sourced from
  it, except any a recipe records as current; a failure keeps the builder recorded."
- New summary: "Sweeping a builder terminates it, waits for the termination and deletes the snapshots sourced from it,
  except any a recipe on this helm records as current or uses as its base, claiming each against recipe saves first; a
  failure keeps the builder recorded."
- Current first detail sentence: "Sweeping lists every snapshot and deletes those whose `sandbox_id` is the builder's."
- New opening of the detail: "Sweeping lists every snapshot and keeps those whose `sandbox_id` is the builder's. With
  none, it checks no recipe for bases or recorded snapshots. Otherwise each is claimed as in R-PEHDG, except that the
  claim also reads every recipe's build state and spares the snapshots recorded as current there. The sweep's own recipe
  is still read and rewritten to settle its record." The rest of the detail is unchanged.

**`R-NX86K`** — Routine; corrects a summary that already disagreed with `R-D6B9J` and the code

- Current: "Current and retired built and prepared snapshot IDs are protected from sweeps and refused as recipe bases."
- New: "Current built and prepared snapshot IDs are protected from sweeps, and current and retired ones are refused as
  recipe bases."
- PR 2 rewrites the set this describes. Following the old text would wrongly add retired snapshots to it.

**`R-DKE2D`** — Routine (T3)

- Current gloss in the detail: "(a failed build keeps the previous snapshot and deletes its builder and the builder's
  snapshots)"
- New: "(a failed build keeps the previous snapshot and deletes its builder and the builder's snapshots, except a
  recipe's base)"

**`R-CBBM5`** — Routine (T3)

- Current summary: "Preparer cleanup terminates it, waits for the termination, deletes its other snapshots and retries
  retired deletions; failures keep ownership recorded."
- New summary: "Preparer cleanup terminates it, waits for the termination, deletes its other snapshots under R-D6B9J's
  exceptions and retries retired deletions; failures keep ownership recorded."
- Current detail: "Beyond R-TE2SD (preparation terminates its preparer and deletes its other snapshots): cleanup also
  retries retired deletions."
- New detail: "Beyond R-TE2SD (preparation terminates its preparer and deletes its other snapshots, except a recipe's
  base): cleanup also retries retired deletions."

#### `crates/farhelm-helm/src/environment/INTERNALS.md`, "Shared recipe catalog"

**New rule: narrowed recipe reads (PR 1)** — Routine (T2)

- Current: no current rule.
- New summary: "A recipe read decodes only the columns its caller uses, so an unreadable build record or definition
  fails only the work that needs it; a build-state write also needs its own recipe's definition to be readable."
- New detail: "The recipe list still reads both columns (R-W991D). Every build-state write decodes both columns of the
  recipe it writes, so a recipe whose definition cannot be read cannot have its build state updated."

**New rule: snapshot deletion claims (PR 2)** — Routine (T1) and maintainer-accepted behavior (D4)

- Current: no current rule.
- New summary: "`RecipeBuilds` owns the in-memory snapshot deletion claims. A save's check and a deletion's claim each
  happen inside one store call, never across a network call, and a claim dropped unsettled counts as unconfirmed."
- New detail: "The store's single connection puts saves and claims in order, so neither needs a lock of its own across
  the database write. Settled claims are capped so they cannot grow without limit; active ones are never evicted. The
  claims stay out of `HelmStore` because it holds storage only."

#### Wording edits (PR 3)

**`R-CGF1W`** (`CONTRACT/environments-sandbox-sessions.md`) — Routine (T4); summary unchanged

- Current detail: "except any that a recipe uses as its base"
- New detail: "except any that a recipe on this helm uses as its base"

**`R-HE8FA`** (`CONTRACT/environments-sandbox-sessions.md`) — Routine (T4); edit summary and detail together

- Current summary: "The whole-sandbox confirmation warns everything in the sandbox (incl. unlisted sessions), except a
  recipe's base snapshot, will be removed and that resuming/updating avoids it."
- New summary: "The whole-sandbox confirmation warns everything in the sandbox (incl. unlisted sessions), except any
  snapshot a recipe on this helm uses as its base, will be removed and that resuming/updating avoids it."
- Current detail: "except any snapshot that a recipe uses as its base"
- New detail: "except any snapshot that a recipe on this helm uses as its base"

**`R-HMJBJ`** (`crates/farhelm-helm/src/environment/CONTRACT.md`) — Routine (T4); summary unchanged

- Current detail: "except any that a recipe uses as its base (R-ZSN74)"
- New detail: "except any that a recipe on this helm uses as its base (R-ZSN74)"

**`R-6J06Y`** (`CONTRACT/tensorlake-hosts.md`) — Routine (T5); summary unchanged

- Current last detail paragraph: "A sandbox whose setup has not recorded where Farhelm is installed cannot connect until
  setup is run again in Hosts (R-RHMWC)."
- New: the same sentence, followed by "Launching on a suspended one from New session, Clone or Replace with is refused
  with an explanation that its setup hasn't finished, pointing to Hosts to resume it and run setup again."

**`R-ESEV3`** (`CONTRACT/environments-containers.md`) — Maintainer-accepted behavior (D3)

- Current summary: "A launch on a stopped container starts it and says **Starting**; failures speak of starting, never
  resuming, and restore the draft with **Starting the host failed:**."
- New summary: "A launch on a stopped container starts it and says **Starting**, except one whose setup never finished,
  which is refused; failures speak of starting, never resuming, and restore the draft with **Starting the host
  failed:**."
- Current detail: says nothing about a container whose setup never finished.
- Added at the end of the detail: "A container whose setup never finished is not started. New, Clone and Replace with
  refuse the launch and point to Hosts to delete the container, because Hosts offers no setup rerun for one (R-45WQF)."
- The launcher already refuses this case, with other words. Add the new container test to `enforced_by`.

**`CONTRACT/destructive-consent.md`** — Routine (T4), and only if it applies

- Add "on this helm" only if text that `bulk-delete-fixed-warnings` landed there mentions a recipe's base without it.
  This list covers that wording alignment and no other change to the file.

#### History (PR 2)

- `spec-lore/crates/farhelm-helm/src/tensorlake/HISTORY.md`: one decision entry for `R-PEHDG`, `R-BY75T`, `R-6982A`,
  `R-D6B9J` and `R-CBBM5`. The gap for a recipe saved after the read, accepted in the plan `deletes-spare-what-you-use`,
  is closed for recipe creation and edits. A configuration import during a leftover's cleanup is still not covered.
  Builder and preparer cleanup now spares a recipe's base.
- `spec-lore/HISTORY.md`: a matching short entry for the product rules, naming `R-9ANMT`, `R-ZT96Z`, `R-ZK4YA`,
  `R-0JKHE`, `R-TE2SD`, `R-G6YCY` and the new product rule.
- No rule is retired.

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-QMPWJ`, `R-C5698`: no. Nothing changes in the supervisor protocol, the terminal
  host, the release site, what old sessions need, or the installer.
- `R-ZM4W8`: no. The same columns are read with the same meaning, and claims are never stored.
- What an older or newer component sees: no `farhelm-proto` type, schema or stored format changes. Recipe create and
  update gain a new reason for a 409, in the existing plain-text form. GUI goldens change only if a scene shows the new
  text.
- What survives a restart, or what a running session needs after an update: no. Claims cover the running helm only, and
  the new product rule's summary says so.
- Installer or updater layout, Mac bundle, release site: no.
- CLI surface, or what an agent sees in its terminal: no command or output format changes. An unreadable recipe can fail
  fewer agent requests.
- Outbound connection, credential flow, trust decision or destructive action: yes, snapshot deletion. Planning opened
  `CONTRACT/environments-recipes.md`, `CONTRACT/tensorlake-hosts.md`, `CONTRACT/environments-sandbox-sessions.md`,
  `CONTRACT/destructive-consent.md`, `CONTRACT/environments-containers.md`, `CONTRACT/host-operation-waits.md`, and the
  helm's `tensorlake` and `environment` module specs. The change only spares more snapshots, and it adds no Tensorlake
  call.
- A per-harness or per-provider branch outside the places `AGENTS.md`, "Code rules", names: no.

## Release note

No release note needed.
