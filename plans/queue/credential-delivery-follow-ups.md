# Credential delivery: separate failures, retried cleanup, an SSH host sweep and a clearer take-over error

NOTE: This is the goal for an unattended run, not a design document. The module spec tree stays authoritative. This plan
changes a rule only through the edits listed under "Spec compliance".

- Slug: `credential-delivery-follow-ups`
- Runs after: nothing. It depends on no other plan.
- Size: four small PRs, very roughly 300 to 450 changed lines outside tests. That is a planning estimate, not a target.
  Most of the risk is in PR 3.

## Goal

Farhelm puts two private credential files on a host: one with Claude's and Codex's API credentials (the "launch" file)
and one with the GitHub token. The earlier plan `removed-credentials-stay-removed` left four follow-ups in how those
files are delivered and cleaned up. When this goal is done:

1. After a failed take-over, rerunning sandbox setup leaves an existing shared credentials file alone. The next full
   connection still updates or removes both agents' credentials.
2. A problem with Claude's or Codex's credentials no longer stops a GitHub token from being updated or removed on the
   same host, and the other way round. When both fail, the user sees both reasons. On sandboxes and containers, an old
   temporary copy that cannot be removed while a credential is replaced now produces a warning and is retried on
   reconnect, as on ordinary SSH hosts.
3. When Farhelm cannot save its local cleanup note before a take-over, the error says so, instead of blaming credential
   storage or SSH.
4. Ordinary SSH hosts get the same one-time check for leftover temporary copies that sandboxes and containers already
   got.

### Acceptance criteria

- Each of the four outcomes above holds and has tests that would fail without the change, on every host kind the outcome
  names.
- The delivery lock is held across both credential files, a superseded connection still stops the whole pass, and each
  success is recorded on its own.
- The database upgrade changes only ordinary SSH hosts' delivery records, and runs once.
- Every edit on the "Must change" list is made in the PR it names, and no other rule changes meaning.
- The four covered `TODO.md` entries are gone.

### Out of scope

- Any wire protocol change. An ordinary SSH host's supervisor gives one answer for a failed write and for a failed copy
  cleanup, so that host's warning can still say a credential could not be installed when only an old copy stayed. Say so
  in the delivery report.
- Any GUI layout change. The existing warning and error surfaces carry the new text.
- Other wording problems in credential warnings, and the missing reason on failed sandbox and container uploads. Both
  have their own items in `review_feedback_queue/`.

## Requirement sources

These four kinds of requirement are kept apart on purpose. A reviewer may challenge the last kind freely, and must not
weaken the first three.

### 1. The covered TODO entries, verbatim

The `pf-` labels are this plan's shorthand. They do not appear in `TODO.md`; find an entry there by its bold title, in
the `## Plan follow-ups` bucket.

**`pf-004`**

> - **Keep Codex API credentials intact during a sandbox setup rerun after a failed take-over.** When Farhelm clears its
>   delivered-credential record before attempting a take-over, keep remembering that Codex credentials were delivered
>   there (forgetting only Claude and GitHub delivery stamps, matching how lost replies and post-update sweeps already
>   work) so a follow-up setup rerun leaves an existing shared credentials file alone while the next full connection to
>   the supervisor still updates or removes both agents' credentials. From plan `removed-credentials-stay-removed`.

**`pf-005`**

> - **Decouple API credential failures from GitHub token changes, and warn and retry on failed temporary-copy cleanup
>   during sandbox and container credential replacements.** Across sandboxes, containers, and ordinary SSH hosts, a
>   failure delivering or removing API credentials — from an undeletable temporary copy, a full disk, or another write
>   error — must never stop Farhelm from removing or updating a GitHub token on the same host (and vice versa); attempt
>   both while keeping the delivery lock and stopping on a superseded connection, record each success independently,
>   report both failures if both fail, and consider per-slot timeout budgets if straightforward. In the same work, when
>   replacing a credential file on a sandbox or container (including removing only Claude's or Codex's token while
>   keeping the other, or rotating a GitHub token), apply the replacement, warn if an old temporary copy could not be
>   removed, and retry cleanup on reconnect to match ordinary SSH hosts (keeping GitHub CLI helper setup out of retry
>   loops if simple). From plan `removed-credentials-stay-removed`.

**`pf-006`**

> - **Reword the error shown when Farhelm cannot save its pre-take-over cleanup note.** Replace the generic
>   credential-delivery storage error on this specific failure (with user-facing wording review) so it says plainly that
>   this take-over attempt stopped before contacting the host because Farhelm could not save its local cleanup note, and
>   that Retry (or another connection attempt) will go ahead with the take-over using the existing confirmation until
>   Farhelm restarts — without claiming an earlier lost-reply attempt never reached the host. From plan
>   `removed-credentials-stay-removed`.

**`pf-007`**

> - **Run the one-time post-update sweep for leftover temporary credential copies on ordinary SSH hosts.** Give ordinary
>   SSH hosts the same one-time check the next time they connect after updating, removing any leftover temporary
>   credential copies over the existing supervisor connection without running host setup or changing personal Git or
>   agent settings, and retrying on reconnect if cleanup fails. Update the draft release note to drop the SSH-host
>   exception if this ships in the same release. From plan `removed-credentials-stay-removed`.

### 2. Maintainer decisions

The planner proposed these defaults and the maintainer accepted them as proposed. Do not silently reverse them.

1. **Save the take-over note before opening the supervisor connection.** The steps that move do not use the connection.
   Hosts then truthfully shows that SSH did not start for the failed step. The cost is one repeated credential delivery
   if the connection then fails, a kind of cost `R-VFXDK` already accepts.
2. **The `pf-006` message departs slightly from the TODO's words.** "Before contacting the host" can be false: the user
   may have just answered an SSH sign-in question, and a container's status check can use SSH. The message says the
   attempt stopped before it reached Farhelm on the host, which is always true and keeps the TODO's intent.
3. **`gh`'s Git setup waits for copy cleanup on sandboxes and containers.** If a first GitHub token is delivered while
   an old copy cannot be removed, the token is installed but `gh` is not set up as Git's helper until that cleanup
   succeeds. Today it is set up right away. This is how `gh` setup stays out of the retry loop.
4. **API credentials get at most half of the remaining delivery time when GitHub may need work.** A stall there then
   cannot block a token removal. A very slow upload may time out sooner and be retried.
5. **The rule edits under "Must change" are authorized**, the two security-critical ones included.
6. **Telling a failed write from a failed copy cleanup on ordinary SSH hosts is left out**, because it needs a protocol
   change.
7. **Four small PRs, one per TODO entry.**
8. **Run settings:** no-workhorse mode, an `opus` `high` review of each PR, and no release note.

### 3. Binding repository constraints

- `AGENTS.md`, above all "The live install is off-limits", "Unattended runs", "Code rules" (no provider or harness
  comparisons in shared code), "Changelog fragments" and "Tests and validation".
- `plans/AGENTS.md` and `plans/.agents/executing.md`, for how the plan runs, blocks and closes.
- The rules under "Must honor" and "Must change".
- `.agents/test-authoring.md`, `.agents/validation.md` and `.agents/test-evidence.md`, for tests and evidence.

### 4. Implementation choices proposed by the planner

These are the smallest design found at planning. Each one names the requirement it serves. Change one when the code
shows a better way that still meets the first three sources, and log it as a DECISION (see "Scope reassessment" for when
that needs a review first).

- A separate SQL expression for the take-over instead of a parameter on the shared one. Identity adoption must keep
  clearing all three stamps (`R-KYHFQ`), and the take-over must keep Codex's (`pf-004`).
- One launch failure and one GitHub failure on the delivery report, in place of "unfinished from this slot on"
  (`pf-005`, "report both failures if both fail").
- A deadline per slot, slightly before the pass deadline (`pf-005`, "per-slot timeout budgets if straightforward").
  Without one, a stalled slot loses the whole report to the outer timeout.
- Reuse of the existing `remove_temporary_copies` after an install, rather than a second cleanup path (`pf-005`).
- No new persisted field. Order alone keeps `gh` setup out of the retry loop: copies are cleaned up after the new file
  is in place and before `gh` setup.
- Schema 118 spells out its row condition instead of reusing `ORDINARY_SSH_ROW_SQL`. That constant serves runtime
  statements, so a later change to it would silently alter a migration that already shipped (`R-D550Q`). Schema 115
  spells its condition out too.

## Implementation outline

Everything here extends what exists. There is no new subsystem, table, column, message or background task. Line numbers
are left out because they drift; the names were checked at planning, and the code at your base decides.

**Take-over stamps.** `CredentialDelivery::forget_delivered_files` (`credential_delivery.rs`) uses
`store::FORGET_STATE_FILE_STAMPS_SQL`, which clears `claude_environment`, `codex_environment` and `github`.
`HelmStore::adopt_identity` shares it and must keep clearing all three. During Setup, `apply_agent_environment` leaves
the combined file alone only when `codex_environment` is known (`R-WPGZ2`). During a full connection, an unknown
`claude_environment` alone already forces a full write or removal.

**Take-over note failure.** In `manager.rs`, `dial_once` runs `transport.connect(row)` first, then the take-over lookup,
the duplicate check and `prepare_take_over`. None of the last three uses the connection. `prepare_take_over` returns the
generic `STORAGE` text. `deadlined_attempt` then prepends `sign_in_unavailable(row)` to any failure at the
`ConnectingToHost` stage and labels it "Connecting to the supervisor". `prepare_take_over` also waits for the host's
delivery lock, so once it runs before the dial, the attempt's deadline can expire with nothing dialed.
`AttemptProgress::checking_status` is the existing pattern for a step before the dial that needs its own diagnostic in
both the failure and the deadline path.

**Delivery pass.** `apply` returns on any launch error before `apply_github_token` runs. `write_record` moves the lock
guard into `Db::call` and loses it on an SQL error. It stores the whole `Record`, so a later write also stores whatever
an earlier slot left in memory. `connect`, `setup`, `push_one` and `push_host_one` wrap all of `apply` in
`timeout_at(deadline, ...)`, and on expiry the pass's report is dropped and replaced by `TIMED_OUT`. On a sandbox or
container, `sync_file` calls `install_bytes`, whose own copy cleanup only logs a failure, while removal already calls
`remove_temporary_copies` and reports it. The ordinary SSH supervisor already removes staged copies on writes and
removals, and fails the request if a copy stays.

**SSH sweep.** At planning `helm.db` was at `SCHEMA_VERSION = 117`, and schema 115 had done this sweep for sandboxes and
containers only. Once an ordinary SSH host's stamps are unknown, its next connection's ordinary pass sends both files
over the supervisor connection, which clears leftover copies. A host nobody configured gets two removals once, which is
the sweep the TODO asks for.

## The checkout

Before anything else, confirm that the session runs inside a checkout of the GitHub repository `scode/farhelm`. The
checkout is the nearest Git worktree or jj workspace containing the working directory (a `.git` file counts as well as a
`.git` directory). It counts as the project when any of its remotes points at that repository, compared as host, owner
and name. If the nearest one is not the project, do not try an enclosing checkout: stop before the resume protocol,
write nothing, and report that the goal has to start from a checkout of `scode/farhelm`.

This file calls it "the checkout the executing session runs in". Every project path here is relative to its root. Read
the repository's current state when you start. Nothing here about where `main` stood is a fact to rely on.

## Resume protocol and working log

The working log is `log.md` in this plan's record, `plan/credential-delivery-follow-ups`. After the plan is claimed,
find its directory from the checkout root with `cargo xtask records path plan/credential-delivery-follow-ups`
(`plans/.agents/outside-files.md`, "Files outside the repository"). Never create a log beside the checkout.

Invoke the `agent-resumeable` skill with the absolute path of that `log.md`, resolved at run time:

- If the log exists, read all of it and the record's `notes/`, check it against reality (the open
  `plan/credential-delivery-follow-ups/*` PRs, the repository state, this file's `## Decisions` if there is one), and
  resume where the previous session stopped. GitHub is authoritative for what was pushed. Do the resume check of
  `plans/.agents/executing.md`, "Executing one plan", step 7.
- If it does not exist, this is a fresh start.

Open your claim in the log the way that file's step 5 says, and push the records whenever
`plans/.agents/outside-files.md`, "When records are pushed", says to. Log every major design decision as it happens,
labelled DECISION, with the alternatives considered. An unlogged decision is a hidden one.

## Execution mode: no-workhorse

The maintainer chose this mode explicitly.

- No unit of your own decomposition goes to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this
  goal is the maintainer's express instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner at the
  same quality. That is your call. Agents that could conflict can work in separate worktrees or jj workspaces, placed
  where `AGENTS.md`, "Agent scratch space", allows, and you merge the results back. You own the stack and every PR.
- Launch a sub-agent natively, with model and effort set explicitly where the harness allows. When the model it needs is
  not available natively, use `scode-harness-shellout`.

These run as fresh-context agents and are exempt from the ban above on using another model, or on delegating at all:

- the review gate of each PR (`opus`, `high`);
- the scope reassessment review, at your own model and effort;
- the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists: the resume check, the cold reads of a
  Blocked question and of the report, the spec-compliance review (one per shard), all on your own model, and the final
  user-facing text review, which is hard-coded to `gemini-4-neon` at `high` through Antigravity and never runs on a
  substitute.

## Resource watchdog

Starting this is mandatory, right after the resume protocol and before the first delegation. An unattended run can fill
the disk or get killed for memory with no signal beyond a dead delegate.

Use the `scripts/watchdog` Deno script bundled with the `scode-build-goal` skill. Do not write your own. Resolve its
real path (symlinks included) from the skill's directory at run time; its module docs describe each subcommand's output.

**What it watches**

- The status file is `farhelm-plan-credential-delivery-follow-ups-watchdog.json` in the parent directory of the
  executing checkout, derived the way that skill's "Placing the files" section derives it. It never goes inside the
  record's directory.
- Pass each of these to `sample` as its own `--path`: the root of the executing checkout, the home directory, the
  system's temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restart the sampler with it added).
- The interval is 60 seconds.
- Keep the script's default alert levels: a filesystem under 5 GiB free (or under a quarter of its size, for one smaller
  than 20 GiB), or under 10% free while also under 20 GiB; and memory, any cgroup limit included, under 10% available
  while also under 4 GiB. It reports a shortage once, again each time it loses another quarter, and once on recovery.

**Delivery in Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the status file is
two sample intervals old. Keep the two in step: when either is re-armed or restarted, stop the other and arm both again,
observer first, then run `check`. An expiry notice is routine. A monitor exit is a monitoring failure.

**Delivery in Codex.** Load the `skillette` skill and follow its `skillette-codex-wake-on-exit` entry. Arm
`watchdog observe --status <file> --exit-on-event` first, then the sampler with the same arguments as in Claude Code, as
two separate runs. Then run `check` and keep working. The observer exits with status 10, printing the event, on the
first event recorded after it started or when the heartbeat goes stale. On that callback, acknowledge it and arm a fresh
observer. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's
`stdout.log`, and arm a new one. Then run `check` and act. The sampler's own run wakes you only if it dies. Stop only
this session's runs, through their handles. The wake-up needs an interactive session with a connected client, so a
`codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or verification fails, say so in the log, run the sampler as a
plain background process, and rely on `check` before launches and at boundaries. Do not poll the status file on a timer
and do not lengthen the interval. A process-exit notification does not deliver alerts from a sampler that is still
running. Without `deno` there is no watchdog at all: treat it as a dead monitor, so launches stay paused until it is
installed.

**Verification.** In each session, before the real monitors, prove the mechanism on throwaway status files in your
scratch directory with `--interval 5`, run the same way as the real ones. A sampler with `--synthetic-alert` must
deliver an `ALERT`. A sampler killed through the `pid` in its status file must be reported as an exit. A sampler with
`--stall-after 2`, watched by an observer armed first, must produce `STALE` within two intervals of the sample it
missed. In Codex these callbacks arrive at turn ends. Stop the throwaway runs afterwards.

**Acting on it**

- A shortage (`ALERT`, `WORSE`, or `check` reporting a resource short) is an instruction to act. Stop launching
  delegates, remove finished worktrees and build caches this run owns, wait for or stop your own delegate most likely
  responsible, and resume launches only once `check` passes. Never touch another agent's processes or directories. When
  nothing you own frees enough, record the shortage in the log as a blocker and keep launches paused.
- A monitoring failure (`STALE`, `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source)
  pauses launches until monitoring is restored and `check` passes. Stop a hung sampler before starting another, so that
  two never write one status file. A sampler that dies again before its first sample, or a source still unreadable after
  a restart, is logged as a blocker and not retried before the next natural boundary.
- `RECOVERED` and `FRESH` need nothing beyond a `check`.
- Run `watchdog check --status <file>` before every new workload launch, and at natural boundaries: a delegate
  returning, a PR finished, a handoff.
- When a watchdog blocker cannot be cleared and the work cannot go on, it is a problem with the machine, not a question
  for the maintainer. Give the claim back as `plans/.agents/executing.md`, "Executing one plan", describes after its
  step 12 for a disk alert that cannot be cleared.

**Lifecycle.** Record in the log the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the
status file, the watched paths and the delivery mechanism. Carry the watchdog's state in every handoff note. If the
heartbeat is still fresh when a session starts, an earlier session's monitors are still running: stop them through the
recorded handles where that works, and otherwise kill the `pid` the status file names, before starting your own. Ignore
callbacks from runs this session did not arm. A resumed session runs `check` before its first launch, because the
sampler does not repeat an alert it already delivered. Stop your monitors when the plan closes.

## Stack and PR discipline

- Use the `jjstack` skill for one linear stack of small, reviewable PRs. Code added in one PR and deleted in a later one
  means the stack should have been shaped differently.
- The base is `main@origin`, or this plan's own open PRs when it resumes, set up once per `plans/.agents/executing.md`,
  "Executing one plan", step 6. Never build on another plan's PRs. Stay on that base: do not rebase onto `main@origin`
  between PRs or before delivery, even when `main` moves. The landing monitor does that rebase. Note in the report
  anything on `main` that affects the stack.
- Bookmarks are `plan/credential-delivery-follow-ups/<nn>-<short-name>`; the names are given with each PR below.
- PRs stay drafts. Never mark one ready and never merge one.
- When an open PR of this plan needs correcting, restructure it instead of correcting it from a later PR. That includes
  PRs an earlier run built.
- Before every push of a plan bookmark, do what that file's step 9 says, the claim check included.
- Never edit `plans/`. This plan's state moves only through the queue script, as that file describes.
- Never edit `website/src/content/docs/` or `scripts/docs-shots/`. This plan does not change the custom-agent CLI
  contract, so the exception for `custom-agent-contract.md` does not apply. If a gotcha would be easy to miss from the
  diff and the specs, you may leave a short pointer note in `website/docs-notes.d/`.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and the files that last
  section names, as they stand when you run. They are not restated here. The PR titles below are suggestions.
- `TODO.md`: PR 4, the last code PR, removes all four covered entries.
- `review_feedback_queue/`: planning found no item that this plan was written to fix. If a PR does fix a queued item,
  whole or in part, that PR removes or narrows it (`review_feedback_queue/AGENTS.md`). Check two that describe nearby
  code before you push PR 3: `credential-warning-words-mislead.md` and
  `environment-credential-failure-reason-hidden.md`. Do not widen the work to finish them.
- After the code of each PR, make a separate documentation pass over the files it touched.

## The PR stack

Paths without a directory are in `crates/farhelm-helm/src/provisioning/`, except `store.rs` and `manager.rs`, which are
in `crates/farhelm-helm/src/`. Each PR lists its new tests in the `enforced_by` of the rules it edits. "Must change"
numbers refer to the list under "Spec compliance", which has the exact texts.

### PR 1: keep Codex's credentials on a setup rerun (`pf-004`)

Bookmark `plan/credential-delivery-follow-ups/01-keep-codex-stamp`. Suggested title:
`fix(helm): keep codex credentials on setup after a failed take-over`.

- `credential_delivery.rs`:
  - Give `forget_delivered_files` its own SQL expression, which removes only `$.claude_environment` and `$.github`, with
    the same `json_valid` guard and NULL fallback as the shared one.
  - In its docs, replace the sentence that says it clears the same three stamps identity adoption does with: "Makes both
    slots unknown by clearing Claude's launch stamp and GitHub's. Codex's stays, because Setup reads it (R-VFXDK,
    R-WPGZ2)."
  - In the module docs, replace "the stamps are dropped durably" with "both slots are durably made unknown".
- `store.rs`: make the docs of `FORGET_STATE_FILE_STAMPS_SQL` describe identity adoption alone. They now mention the
  take-over and "both callers".
- `crates/farhelm-supervisor/src/service/credential_files.rs`, comment only: where the comment says what a new owner
  does before taking over, make it read "(and a new owner makes both slots unknown before taking over, or on the local
  host sends removals of both files until they are confirmed, R-VFXDK)".
- Tests, in `credential_delivery_tests.rs`:
  - New: after `prepare_take_over`, a Setup rerun leaves an existing combined file untouched, and the next full
    connection updates or removes both agents' credentials.
  - Update `failed_cleanups_after_a_take_over_still_remove_the_launch_file` and
    `a_prepared_take_over_resends_both_files_even_after_a_restart` where they expect Codex's stamp to be cleared.
- Specs: Must change 3 (PR 1 form), 4 and 5. Record the `R-VFXDK` change in
  `spec-lore/crates/farhelm-helm/src/credentials/HISTORY.md`.
- Changelog: edit `releasing/changelog.d/take-over-credential-cleanup.md`, which was unreleased at planning.

### PR 2: a clear error when the cleanup note cannot be saved (`pf-006`)

Bookmark `plan/credential-delivery-follow-ups/02-cleanup-note-error`. Suggested title:
`fix(helm): explain a take-over stopped by an unsaved cleanup note`.

- `credential_delivery.rs`: `prepare_take_over` maps a failed save, on managed hosts and on the local host, to its own
  message. Leave `STORAGE` for every other caller, and keep the existing refusal of `forget_delivered_files` for the
  local host. Starting text, for the wording review:

  > Farhelm couldn't save its local note to clean up credentials on this host, so this take-over attempt stopped before
  > it reached Farhelm there. Retry, or the next connection attempt, goes ahead with the take-over without asking you
  > again, until Farhelm restarts or this host's connection settings change.

  "This take-over attempt" is deliberate, because an earlier attempt whose reply was lost may have reached the host. The
  last clause is needed because editing the connection settings also clears the approval.
- `manager.rs`, `dial_once`:
  - Move the take-over lookup, the duplicate check and `prepare_take_over` ahead of `transport.connect(row)`, in that
    order, inside the same 20-second budget. Keep the lookup's `claims` filter, so that a dial which only asks for the
    version never uses the approval (`R-SJNQK`).
  - Give the step its own diagnostic, following `checking_status`: its own step name, SSH not started, and no
    `sign_in_unavailable` text. It covers both a failed save and the deadline passing while the step waits for the
    delivery lock. In the deadline case it says that the wait did not finish, not that the save failed.
  - Move the comment above `prepare_take_over` with the block and add: "Saved before the supervisor connection opens, so
    a failure here is not shown as an SSH failure (R-FNM4N)."
- Tests:
  - A failed save does not open the connection, shows SSH not started and keeps the approval. On a host whose state path
    is too long for interactive sign-in, the sign-in explanation is absent.
  - The deadline passing while the step waits for the lock names this step, not the connection to the host.
  - A duplicate host still fails as a duplicate and keeps its delivery stamps.
  - `no_take_over_is_sent_while_its_cleanup_cannot_be_recorded` asserts the new message, for the local host too.
  - `a_take_over_attempt_cut_short_before_its_hello_keeps_the_approval` waits for a new dial while the lock is held,
    which can no longer happen. Observe the retried attempt waiting for the lock instead, then release it. Keep the
    assertions that the approval survives and the token is redelivered.
- Specs: Must change 3 (final form) and 6. Update the credentials `HISTORY.md` for the new order.
- Changelog: edit `releasing/changelog.d/take-over-credential-cleanup.md`.

### PR 3: separate the two failures and retry copy cleanup (`pf-005`)

Bookmark `plan/credential-delivery-follow-ups/03-separate-slot-failures`. Suggested title:
`fix(helm): keep api and github credential failures apart`.

**Keep the pass going after a launch failure** (`credential_delivery.rs`)

- `write_record` returns the lock guard together with an SQL error, so the lock is held across both slots. It tells "the
  row is gone or is no longer this entry" apart from other storage failures.
- After an ordinary launch failure, `apply` keeps the reason and runs `apply_github_token`.
- When a launch record write fails, put the in-memory launch stamps back to their last committed values, with
  `claude_environment` unknown, before the GitHub slot runs. Otherwise GitHub's write would save a Codex stamp for a
  file that was never sent, and a later Setup would trust it.
- When the row is gone, end the pass. Going on could upload a token to a removed host, because an already unknown GitHub
  stamp triggers no record write before the send.
- A `Replaced` answer always stops the pass. With a newer live lease, nothing is reported. Without one, both slots count
  as failed.

**Report per slot**

- Replace `UnfinishedFrom` with one launch failure and one GitHub failure on `DeliveryReport`. Keep `DeliveryError` for
  failures that end the whole pass.
- The host warning joins every warning and failure.
- `push_one` reports a failed launch lookup, a failure to send the launch file, or a launch timeout when Claude or Codex
  uses the replaced credential. It reports a legacy cleanup warning only for the agent it names, as today. It reports a
  GitHub failure only when GitHub uses the credential. A failure that ended the pass counts for every selected slot.
- `push_host_one` still confirms only a pass with no failure that synced at least one file.
- In the docs of `apply` and of the changed types, describe the per-slot results by citing `R-0FYHC` and `R-RACCN`.

**Bound each slot**

- Remote calls end at a slot deadline slightly before the pass deadline. The reserve is a small fraction of
  `self.budget`, so that a stalled slot returns its own failure before the outer timeout can discard the report. The
  pass deadline itself does not move (`R-Y6F9Q`).
- The launch slot's deadline is half of the time left until then, unless no GitHub token is chosen and the record
  already says `Absent`. In that case it is the full slot deadline. A more precise trigger would need an extra
  credential read before the slot (`R-FXK33`, `R-FBY6W`).
- Wrap only `settings_home`, `merge_settings` and `sync_file` in the launch slot, and `sync_file` and `setup_github_git`
  in the GitHub slot. Never wrap `write_record` or `retire_legacy_settings` as a whole, because they carry the lock
  guard (`R-MPQRS`).
- A `settings_home` or `merge_settings` call that runs out of time becomes that agent's `cleanup_pending` warning, like
  any other failed cleanup. Check the launch deadline before `forget_before_send`. If it has passed, fail the launch
  slot as timed out and keep the warning and the guard.
- Slot timeouts name the slot. `TIMED_OUT` stays for a pass cut off while it waits for Farhelm's own lock or database.

**Copy cleanup on replacement** (`credential_delivery.rs`, `backend.rs`)

- In `sync_file` for a sandbox or container, call `remove_temporary_copies` after `install_bytes` succeeds, and return
  its failure.
- Add a `FileWording` field for that failure rather than reusing `install`, which would say the new credential was not
  installed. Follow it with `error.rendered()`. Starting texts:
  - "the new launch credentials are in place, but an old temporary copy of them could not be removed"
  - "the new GitHub token is in place, but an old temporary copy of it could not be removed"
- `SystemBackend::remove_temporary_copies`: change its context to "removing temporary copies of the file on the host",
  and delete the comment above it that says the difference does not matter.
- Update the docs of `ProvisioningBackend::remove_temporary_copies` and the inline comment in `sync_file`. Both say an
  install needs no such step.
- Adjust `FakeBackend` in `crates/farhelm-helm/src/provisioning.rs` only if the tests need it.

**Tests.** The letters are used again under "Must change".

- (a) A launch failure (a copy that cannot be removed, a write error, a record write error) does not stop a GitHub
  update or removal on a sandbox, a container and an ordinary SSH host. A GitHub failure leaves the delivered launch
  file recorded.
- (b) Both failures are reported when both fail.
- (c) `Replaced` with a newer lease sends no GitHub request and publishes nothing. `Replaced` on the newest lease sends
  none and fails both slots.
- (d) A stalled launch upload hits its own deadline, keeps earlier cleanup warnings and lets a pending GitHub change
  finish.
- (e) A replacement on a sandbox or container installs the new file, reports the new wording, skips `gh` setup while
  cleanup keeps failing, and runs it once after cleanup succeeds. Cover a first GitHub token as well as a rotation.
- (f) A failed launch write followed by a stalled GitHub step reports both.
- (g) A Claude replacement that was delivered reports no failure when only GitHub stalls. The host warning still names
  GitHub.
- (h) A stalled legacy cleanup names its agent, sends no launch file and still lets GitHub finish.
- (i) A failed record write before the launch send leaves no Codex stamp behind after GitHub's write.
- (j) A host removed during the launch slot gets no GitHub request.
- (k) A Claude-only replacement is not reported as failed when only Codex's cleanup fails.
- Replace `a_github_save_reports_the_launch_credentials_failure_that_blocked_it` with a decoupled test and a
  blocked-pass test.
- `a_delivery_abandoned_at_the_deadline_is_resent_when_the_save_returns` expects `TIMED_OUT` for a stalled launch
  request. Expect the slot's wording. The three tests whose pass waits for the lock keep `TIMED_OUT`.

**Specs:** Must change 1 (PR 3 part), 2, 7, 8, 9, 10, 11 and 12. Record them in `spec-lore/HISTORY.md` and the
credentials `HISTORY.md`, with `R-GEKT5` next to its 2026-12-24 entries.

**Changelog:** edit `releasing/changelog.d/leftover-credential-copies.md` for the copy cleanup, and add a `fixed`
fragment for the separation of API and GitHub failures.

### PR 4: check ordinary SSH hosts once (`pf-007`), and remove the TODO entries

Bookmark `plan/credential-delivery-follow-ups/04-ssh-host-sweep`. Suggested title:
`fix(helm): check ordinary ssh hosts once for leftover credential copies`.

"118" in this file means the next free `helm.db` schema version at your base. If it is not 118, use the real number
everywhere: the code, the test names, the rule texts and the history. The landing monitor renumbers if `main` takes it
first.

- `store.rs`: bump `SCHEMA_VERSION` and the fresh database's `PRAGMA user_version`, and add the step:

  ```sql
  UPDATE hosts
  SET tensorlake_credential_delivery =
      json_set(tensorlake_credential_delivery, '$.claude_environment', NULL, '$.github', NULL)
  WHERE kind = 'ssh' AND tensorlake_sandbox IS NULL AND environment_provider IS NULL
    AND CASE WHEN json_valid(tensorlake_credential_delivery)
        THEN json_extract(tensorlake_credential_delivery, '$.claude_environment') IS NOT NULL
            OR json_extract(tensorlake_credential_delivery, '$.github') IS NOT NULL
        ELSE 0 END;
  ```

  Comment why the condition is spelled out: a shipped step must not change when a constant in current code does.
- Tests:
  - `schema_118_forgets_every_ordinary_ssh_hosts_deliveries_once`: one row of each host kind, and only the ordinary SSH
    row changes. Codex's stamp stays, and malformed records are left alone.
  - End to end: after the upgrade, an ordinary SSH host's next connection sends both files, retries on reconnect if
    cleanup fails, and sends nothing once settled. An unconfigured host gets exactly two removals, then nothing.
  - Update the cumulative assertions in `schema_109_refreshes_a_container_once_and_leaves_its_ssh_place_alone`,
    `schema_115_forgets_every_environment_hosts_deliveries_once` and
    `schema_111_refreshes_tokenless_claude_on_ssh_hosts_once` (which now sees two requests).
- Specs: Must change 1 (PR 4 part), 13, 14 and 15. Record them in `spec-lore/HISTORY.md` and in the credentials and
  store `HISTORY.md` files.
- Changelog: in `releasing/changelog.d/leftover-credential-copies.md`, change "checks each sandbox and container once"
  and the `Context:` sentence that leaves ordinary SSH hosts out. If your base no longer has that fragment because it
  shipped, add a new one.
- `TODO.md`: remove the four entries quoted under "Requirement sources".

### Paths this plan expects to touch

- `CONTRACT/environments-credentials.md`, `CONTRACT/environments-recipes.md`
- `TODO.md`
- `crates/farhelm-helm/src/credentials/CONTRACT.md`, `crates/farhelm-helm/src/credentials/INTERNALS.md`
- `crates/farhelm-helm/src/manager.rs`, `crates/farhelm-helm/src/manager/INTERNALS.md`
- `crates/farhelm-helm/src/provisioning.rs`
- `crates/farhelm-helm/src/provisioning/backend.rs`
- `crates/farhelm-helm/src/provisioning/credential_delivery.rs`
- `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs`
- `crates/farhelm-helm/src/store.rs`, `crates/farhelm-helm/src/store/INTERNALS.md`
- `crates/farhelm-supervisor/src/service/CONTRACT.md`, `crates/farhelm-supervisor/src/service/credential_files.rs`
- `releasing/changelog.d/leftover-credential-copies.md`, `releasing/changelog.d/take-over-credential-cleanup.md`, and
  one new fragment
- `spec-lore/HISTORY.md`, `spec-lore/crates/farhelm-helm/src/credentials/HISTORY.md`,
  `spec-lore/crates/farhelm-helm/src/store/HISTORY.md`

Product parts: `environments-credentials`, `environments-recipes`, `hosts-connection`, `durability-and-upgrades`.

## Scope reassessment

Before you implement a substantial departure from the outline, get a fresh-context review of it at your own model and
effort. Signs of one are a new parser, registry, recovery protocol, persisted field or compatibility layer, a new
mechanism that does the job of an existing one, or a generalization the outline did not plan. These are examples, not a
blacklist. Repeated corrective reviews of the same component also call for a reassessment of whether it is needed,
before another round of repair. Do not run it on a schedule or for every helper, and reuse a review already due if it
can answer the question.

Give the reviewer the TODO entries, the maintainer decisions, the outline, the current diff and the proposed departure:
what changed, why it is necessary, and which simpler alternative was ruled out. Name the private file its findings go
to. Include this charter in full:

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

A close call between reuse and duplication that planning did not foresee is a routine fork when every option stays
within the agreed scope: decide it after the reassessment and log it as a DECISION. Beyond that, "Unattended fallback"
decides.

Give sub-agents bounded units within the outline. A new mechanism nobody approved is outside their task. One that turns
out to need it leaves that part unbuilt and says so in its report, with checks and unfinished work stated honestly.

## Review gate

Before finishing any PR, have its changes reviewed by a single fresh-context agent on `opus` at `high` effort. This is
an explicit demand for that model and effort, not a unit to choose a model for. Launch it natively when the harness can
run that model and effort, and otherwise through `scode-harness-shellout`. It runs no review skill, and it is never a
swarm.

The reviewer has no other context, so the prompt gives it the root of the checkout you run in, the PR's commit range
(git commit ids) or bookmark, this goal file, the private file for its findings, and this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Every PR here changes tests, so also supply the full text of `.agents/test-authoring.md` verbatim (`AGENTS.md`, "Tests
and validation").

Resolve what the review finds before moving on, and log a finding you reject with your evidence. Finish this gate before
the PR's spec-compliance review, so that code fixes do not invalidate that review.

At the end of the stack, the user-facing text review of `plans/.agents/executing.md`, "Executing one plan", step 11,
runs once over the whole diff. It covers the `pf-006` message and its diagnostic from PR 2, and the slot timeouts and
leftover-copy warnings from PR 3. Never run it per PR.

## Unattended fallback

Nobody watches this run. Never ask the maintainer anything in conversation: no direct question, no question tool, no
approval or plan-mode prompt, no optional offer ("want me to also ...?"), no menu of next steps, and no turn that ends
waiting for a confirmation. This holds whatever a skill or the harness suggests. Every fork goes one of three ways:

- **Decide and log.** Settle routine implementation forks within the agreed scope with the option that best fits this
  goal, its Decisions and the specs, and log the ones that matter as DECISION. Drop planner-proposed machinery that
  turns out to be unnecessary, when the requested behavior and the repository constraints still hold.
- **Block.** A material scope expansion, a weakened guarantee, omitted required behavior, or a rule change that needs
  the maintainer and is not listed under "Must change" needs the maintainer's decision. A review finding or a log entry
  cannot authorize it. Finish the independent work that is already authorized, then block as
  `plans/.agents/executing.md`, "Executing one plan", step 10, says. Do not claim completion.
- **Report.** Things the maintainer should know, optional ideas and possible follow-ups go into the delivery report as
  statements. They are never a reason to stop, ask or block. A small, obvious fix goes into the owning PR instead
  (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

A later `## Decisions` entry wins over anything here that it contradicts. When one reduces the scope, remove the
excluded code and its checks rather than keeping them as hidden requirements.

## Done criterion

The goal is achieved when every PR of the stack exists as an open draft and has passed its review gate, the stack
together meets the acceptance criteria, and the latest `## Decisions` entry, if there is one, is satisfied. Merging is
not part of it. The whole-stack reviews and the delivery report are your closing steps (`plans/.agents/executing.md`,
"Executing one plan", steps 11 and 12), not part of the goal.

## Spec compliance

The execution-time spec-compliance reviews follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and `.agents/spec-compliance-review.md`, "Repeating a review", decides when one repeats. All four PRs edit spec files,
so each gets its step 8 review. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment or unaffected runtime checks.

A rule change that is not listed here and needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need
the maintainer") is a block.

### Must honor

- **`CONTRACT/global.md`** (`R-0GZCQ`, `R-X0VQ2`, `R-DCCV6`, `R-2N1JJ`, `R-CZJE4`, `R-S4PS3`, `R-0T985`, `R-BN9KY`,
  `R-RCF9H`): each failure says what actually happened, without secrets. One host's failure stays its own. No vendor
  logins are stored.
- **`INTERNALS.md`** (`R-7NVTN`, `R-CH45P`, `R-NVVVC`, `R-48XTJ`, `R-S6GA7`, `R-CWTPV`, `R-RVEBF`, `R-SMCM7`, `R-F64VS`,
  `R-4DGJ9`, `R-STXSN`, `R-Y8JWQ`, `R-KT45S`, `R-R73TB`): no start-up sweep or inter-process lock, exhaustive dispatch,
  server-owned saves, transactional record updates, approvals recorded as given.
- **`CONTRACT/environments-credentials.md`** (`R-QXX9C`, `R-JGYNP`, `R-GNY02`, `R-2DMB9`, `R-3241S`, `R-WTKZZ`,
  `R-MQEMM`, `R-D20J7`, `R-865TB`, `R-AJ5AV`, `R-YR3Z7`, `R-GGTZ5`, `R-JEW0T`, `R-52Y2H`, `R-4Z3DG`, `R-T0N58`,
  `R-JABXZ`, `R-4G1V6`, `R-JTP60`): the local host's cleanup stays best effort and logged only. Ordinary SSH hosts get
  only Farhelm's private files. Running processes keep their environment.
- **`CONTRACT/environments-recipes.md`** (`R-XT92Q`, `R-64NN4`, `R-JP9V3`, `R-T5PPV`, `R-W34RE`, `R-NHFCJ`): one
  delivery at a time per host, each success remembered separately, retries only on connection or replacement.
- **`CONTRACT/hosts-connection.md`** (`R-FNM4N`, `R-H3RQE`, `R-T95MM`, `R-QPEP8`, `R-JWFRY`, `R-K156Q`, `R-NQMYN`,
  `R-NEN0F`, `R-HJNNB`): the failed step and whether SSH started are reported truthfully. Take-over stays explicit. A
  duplicate entry connects nothing.
- **`CONTRACT/security.md`** (`R-2CQ24`, `R-07RYQ`, `R-GTD84`, `R-6DKB4`): private file modes, escaped host text.
- **`crates/SHARED/agent-credentials.md`** (`R-WPGZ2`, `R-Q5FB2`, `R-5XH5Y`, `R-EAJ19`, `R-ZCNA5`, `R-EWAC4`, `R-7TQEK`,
  `R-X41BC`): Setup leaves a combined file alone. Replacement is atomic.
- **`crates/farhelm-supervisor/src/service/CONTRACT.md`** (`R-TNCXY`, `R-0FP2B`, `R-Q8FVZ`, and `R-4FXJF` apart from the
  clause changed below): the fence, slot orders and copy removal are unchanged.
- **`crates/farhelm-supervisor/src/launch/CONTRACT.md`** (`R-ZVWEX`, `R-SQYV8`, `R-FXQYA`): how a launch reads the
  delivered files.
- **`crates/farhelm-helm/src/credentials/CONTRACT.md`** (`R-TD045`, `R-4TX2C`, `R-JS8RW`, `R-M6FBY`, `R-VGMBW`,
  `R-Y6F9Q`, `R-KZ4DG`, `R-NKVFJ`, `R-6X9Q3`, `R-B3HPR`, `R-XVWGW`, `R-VWMFB`, `R-MWEF5`, `R-B4ZQZ`, `R-GNCXH`,
  `R-S8F1D`, `R-AE7P0`, `R-3BGMC`, `R-QK8V7`, `R-Q15H7`, `R-CN0ND`, `R-17FTZ`, `R-69MR9`, `R-AY2M8`, `R-X6A8E`,
  `R-2VEEA`): redaction, one absolute push deadline, the 20-second reply, confirmation only by a clean pass, lease and
  cancellation behavior.
- **`crates/farhelm-helm/src/credentials/INTERNALS.md`** (`R-Q6YPE`, `R-FXK33`, `R-210AQ`, `R-HR7TV`, `R-MPQRS`,
  `R-390R6`, `R-RW2DS`, `R-FBY6W`): no new record field, launch then GitHub with each name resolved at its own slot,
  guarded writes, the per-host mutex, the onboarding seed's third.
- **The store's `CONTRACT.md` and `INTERNALS.md`** (`R-KYHFQ`, `R-7D4YH`, `R-ZVRRD`, `R-WK3VG`, `R-F3K7T`, `R-YDKKK`,
  `R-XQSR9`, `R-YQD2C`, `R-R87KW`, `R-3F6RH`): adoption still clears all three stamps. The migration is atomic and
  database-only. Fresh and migrated schemas match.
- **The manager's `CONTRACT.md` and `INTERNALS.md`** (`R-SKZ9H`, `R-AGKEP`, `R-MBSGY`, `R-B3258`, `R-SJNQK`, `R-6Y9YG`,
  `R-Z4DX3`, `R-PGBW2`, `R-542A7`, `R-DG7E9`, `R-Y54PP`): stages, the retry ladder and frozen states hold when the
  take-over block moves. A version-only dial never uses the approval.
- **`CONTRACT/durability-and-upgrades.md`** (`R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-XJFA6`, `R-5CAC5`, `R-CC2S1`,
  `R-HECB1`, `R-JS9B1`, `R-0776A`): a one-way schema step that discards only delivery stamps.
- **Client, protocol and GUI API** (`R-26B5T`, `R-GZX6D`, `R-YRX91`, `R-KRECB`): the file request and its replies are
  reused unchanged.
- **Provisioning, environment and Tensorlake hosts** (`R-9SSMC`, `R-GK76R`, `R-GWV9V`, `R-JSRGA`, `R-R0Y41`, `R-GDKME`,
  `R-QCJBG`, `R-2TAVV`, `R-4NBG4`, `R-TXBF3`, `R-H9ZJQ`, `R-0GR9Q`, `R-CVCVV`, `R-BZABV`, `R-RHMWC`): installs stay
  atomic and private, no provider comparisons, leases held through serving.
- **Everything else** (`R-MBG7X`, `R-JPHQX`, `R-2CZJV`, `R-QSNZS`, `R-X5SGW`, `R-EQYJ5`, `R-ADKGZ`, `R-MJRF6`,
  `R-4TF9J`, `R-PKRT6`, `R-JWNW2`, `R-EMX7P`, `R-NX4XQ`, `R-T7TZV`, `R-F7JYD`, `R-BEPWX`, `R-3TB7V`, `R-XM628`,
  `R-AHMF8`, `R-TJCEE`, `R-WKWRY`): existing warning surfaces, bounded waits, nothing woken or resumed, first-run
  settings and clone credentials unchanged.

### Must change

Each entry is a step of the PR it names. The maintainer authorized every spec update that follows from this plan, so all
of them are covered. Entries 1 and 2 are security-critical and are marked "maintainer-authorized". The rest are
"routine": they follow from the settled behavior. No entry's exact wording was put to the maintainer on its own, so
neither a PR nor a `spec-lore` entry may say that it was. Text not mentioned in an entry stays. Lettered tests are PR
3's.

**1. `R-42X20`, `CONTRACT/environments-credentials.md`. PR 3 and PR 4. Maintainer-authorized.**

- Current summary sentence: "Removal includes copies an interrupted delivery left; after the update that added this,
  each sandbox and container is checked once."
- New after PR 3: "Delivering or removing a credential also clears copies an interrupted delivery left; a copy that
  cannot be removed counts as a failure and is tried again at a later connection. After the update that added this, each
  sandbox and container is checked once."
- New after PR 4, last sentence only: "After the updates that added these checks, each sandbox, container and ordinary
  SSH host is checked once."
- Current detail, second paragraph:

  > Removing a credential file also removes Farhelm's own temporary copies of that file, and a removal that cannot do so
  > has failed. After the update that added this, each sandbox and container is checked once, at its next connection:
  > both files are written or removed to match the current choices, and leftover copies of them are cleaned up. A file
  > that cannot be written or removed then is tried again at a later connection (R-JP9V3, R-JGYNP). Where a file is
  > written rather than removed on a sandbox or container, cleaning up its leftover copies is best effort: a failure is
  > only logged, and the next write or removal of that file tries again. The check does not resume or start anything.

- New after PR 3:

  > Writing, replacing or removing a credential file also removes Farhelm's own temporary copies of that file. A removal
  > that cannot remove them has failed. A write or replacement still puts the new file in place, but counts as a failed
  > delivery: the host warns, a save reports it, and a later connection tries again (matching ordinary SSH hosts). On a
  > sandbox or container, gh's Git setup (R-2DMB9) waits until that cleanup succeeds. After the update that added this,
  > each sandbox and container is checked once, at its next connection: both files are written or removed to match the
  > current choices, and leftover copies of them are cleaned up. A file or leftover copy that cannot be reconciled then
  > is tried again at a later connection (R-JP9V3, R-JGYNP). The check does not resume or start anything.

- New after PR 4 (final):

  > Writing, replacing or removing a credential file also removes Farhelm's own temporary copies of that file. A removal
  > that cannot remove them has failed. A write or replacement still puts the new file in place, but counts as a failed
  > delivery: the host warns, a save reports it, and a later connection tries again (matching ordinary SSH hosts). On a
  > sandbox or container, gh's Git setup (R-2DMB9) waits until that cleanup succeeds. After the updates that added these
  > checks, each sandbox, container and ordinary SSH host is checked once, at its next connection: both files are
  > written or removed to match the current choices, and leftover copies of them are cleaned up, without running host
  > setup or changing personal Git or agent settings on an ordinary SSH host. A file or leftover copy that cannot be
  > reconciled then is tried again at a later connection (R-JP9V3, R-JGYNP). The check does not resume or start
  > anything.

- `enforced_by`: add test (e) in PR 3 and the end-to-end schema test in PR 4.

**2. New rule, `CONTRACT/environments-credentials.md`, "Delivery to hosts", after `R-JGYNP`. PR 3.
Maintainer-authorized.**

- Current text: none. `R-NEW` stands for an ID you mint.
- New summary and detail:

  > - R-NEW: A failure to deliver or remove Claude's or Codex's API credentials doesn't stop Farhelm from updating or
  >   removing the GitHub token on the same host in the same attempt, or the other way round, unless the whole attempt
  >   or its connection ended (cases in detail). Each success is remembered on its own, and the host's warning gives
  >   both reasons when both fail.
  >
  > ### R-NEW: API credentials and the GitHub token fail separately
  >
  > This holds on sandboxes, containers and ordinary SSH hosts, whatever failed: a credential Farhelm cannot read, a
  > failed cleanup of old settings, a failed write, a temporary copy that cannot be removed, a full disk or a step that
  > stalls. A GitHub failure never undoes API credentials already delivered. The attempt ends for both when it fails
  > before either is tried, when the host is gone from Farhelm, when its overall time runs out, or when its connection
  > ends or is replaced by a newer one (R-0FYHC). Whatever was not delivered is tried again at a later connection or
  > replacement (R-JP9V3).

- `enforced_by`: tests (a), (b), (c), (d) and (f).

**3. `R-VFXDK`, `crates/farhelm-helm/src/credentials/CONTRACT.md`. PR 1, then PR 2. Routine.**

- Current summary: "Before a hello that carries a take-over, durably record that cleanup is due: clear a managed host's
  state-file stamps, or mark the local host. Without that no take-over is sent. The local host gets both removals at
  each connection until both are confirmed, best effort and logged only. A restart cannot lose the cleanup."
- New summary after PR 2 (final): "Before opening the supervisor connection for a take-over, durably record that cleanup
  is due: make both of a managed host's credential files unknown (clear its Claude launch and GitHub stamps; Codex's
  stays, for Setup), or mark the local host. Without that no take-over is sent. The local host gets both removals at
  each connection until both are confirmed, best effort and logged only. A restart cannot lose the cleanup."
- Current detail, first paragraph:

  > Before a connection sends a hello that carries a take-over, the helm drops the state-file stamps
  > (`claude_environment`, `codex_environment` and `github`, the ones identity adoption also removes, R-KYHFQ) from the
  > host's delivery record and commits that, under the host's delivery lock and within the connection attempt's budget
  > (R-D77PC). Unknown stamps are the record that cleanup is due, so it survives a lost reply, an edit or a restart, and
  > the next connection's pass writes or removes both files. If the write fails, the attempt fails, no take-over is sent
  > and the approval stays for the next attempt. If the take-over does not go through, the cost is one repeated
  > delivery, or one needless removal on the local host. After a power loss the write can be lost like any other recent
  > one (R-ZVRRD).

- New detail, first paragraph, after PR 2 (final):

  > Before the helm opens the supervisor connection for a take-over, it drops the `claude_environment` and `github`
  > stamps from the host's delivery record and commits that, under the host's delivery lock and within the connection
  > attempt's budget (R-D77PC). Both files being unknown is the record that cleanup is due, so it survives a lost reply,
  > an edit or a restart, and the next connection's pass writes or removes both files. `codex_environment` stays: Setup
  > reads it to leave an installed combined file alone (R-WPGZ2), and Claude's unknown stamp already makes a connection
  > send that file for both agents. Identity adoption still drops all three (R-KYHFQ). If the write fails, the attempt
  > fails before it opens the supervisor connection, no take-over is sent and the approval stays for the next attempt.
  > If the take-over does not go through, or the host cannot be reached, the cost is one repeated delivery, or one
  > needless removal on the local host. After a power loss the write can be lost like any other recent one (R-ZVRRD).

- PR 1 changes only which stamps are dropped and why. It keeps the current ordering words: "Before a hello that carries
  a take-over" in the summary, and in the detail "Before a connection sends a hello that carries a take-over", "the
  attempt fails, no take-over is sent" and "If the take-over does not go through, the cost is". PR 2 changes those.
- `enforced_by`: add the Setup-rerun test (PR 1) and the manager's failed-save test (PR 2).

**4. `R-4FXJF`, `crates/farhelm-supervisor/src/service/CONTRACT.md`. PR 1. Routine.**

- Current detail clause: "before taking over, a new owner drops the slots' state-file stamps, and sends no take-over if
  that fails"
- New: "before taking over, a new owner makes both slots unknown in its delivery record (R-VFXDK), and sends no
  take-over if that fails"

**5. The manifest of `crates/farhelm-helm/src/credentials/CONTRACT.md`, for `R-2CQ24`. PR 1. Routine.**

- Current: the manifest has no `implements_rules`.
- New: `implements_rules = ["R-2CQ24"]`, because delivery chooses the 0600 and 0700 modes. The rule's own text does not
  change.

**6. `R-D77PC`, `crates/farhelm-helm/src/manager/INTERNALS.md`. PR 2. Routine.**

- Current: "One connection attempt has a 20-second budget covering the transport, recording that credential cleanup is
  due before a take-over (R-VFXDK), hellos, identity recording and the browser-link setting."
- New: "One connection attempt has a 20-second budget covering recording that credential cleanup is due before a
  take-over (R-VFXDK), the transport, hellos, identity recording and the browser-link setting."

**7. `R-0FYHC`, `crates/farhelm-helm/src/credentials/INTERNALS.md`. PR 3. Routine.**

- Current summary: "Commit each slot's stamp before starting the next (unknown slots retry); mark a changed slot unknown
  before every send, on every transport; over the supervisor connection, send with a strictly increasing in-memory
  order, retrying `Behind` once and stopping on `Replaced` unless a newer lease is live." Its last clause already
  contradicts the detail, which stops on every `Replaced`.
- New summary: "Commit each successful slot's stamp before starting the next (unknown slots retry), and run the GitHub
  slot even when the launch slot failed; mark a changed slot unknown before every send, on every transport; over the
  supervisor connection, send with a strictly increasing in-memory order, retrying `Behind` once. `Replaced` stops the
  whole pass, and is a failure unless a newer lease is live."
- Current detail, first paragraph: "Beyond R-64NN4 (each host remembers successes per setting, and a later failure does
  not undo an earlier success): each successful file's stamp commits before the next file is attempted. Unknown slots
  retry."
- New first paragraph:

  > Beyond R-64NN4 (each host remembers successes per setting, and a later failure does not undo an earlier success):
  > each successful file's stamp commits before the next file is attempted. Unknown slots retry. A launch slot that
  > fails, whether at its write, at cleaning up its temporary copies, at its share of the deadline or at recording its
  > state, does not keep the GitHub slot from running in the same pass, and the host's delivery mutex is held across
  > both (R-MPQRS). If recording the launch slot's state failed, the GitHub slot's own write leaves the launch file
  > unknown. Only a failure before either slot, a host row that is gone, a Replaced answer, or the pass deadline or the
  > end of the lease ends the pass early.

- Second paragraph, current: "the new stamp is written only after the send is confirmed and any gh setup the slot needs
  has succeeded (R-GEKT5)". New: "the new stamp is written only after the send is confirmed, the file's temporary copies
  are gone (R-42X20) and any gh setup the slot needs has succeeded (R-GEKT5). Copies are cleaned up after the new file
  is in place and before the gh setup, so a cleanup that keeps failing never reruns that setup".
- Second paragraph, current: "the helm also gives up on a request at the pass deadline or when the connection's lease
  ends". New: "the helm also gives up on a request at the slot's or the pass's deadline or when the connection's lease
  ends".
- New paragraph after the second:

  > Each slot's remote steps end before the pass deadline, so a stalled one is reported as that slot's failure beside
  > the other slot's result. Unless the host has no GitHub token chosen and none recorded, the launch slot gets only a
  > share of the remaining time, so it cannot use up the GitHub slot's. Record writes are never cut off by a slot's
  > deadline, since they carry the mutex guard.

- In the bullet that starts "Otherwise the pass's connection is the host's newest", after "a save reports the slot's
  failure", add: "(a GitHub save too when the launch slot was the one refused, since its own slot then did not run)".
- `enforced_by`: tests (a), (c), (d), (i) and (j).

**8. `R-T15QW`, `crates/farhelm-helm/src/credentials/CONTRACT.md`. PR 3. Routine.**

- Current summary: "A save reports only failures affecting its selected slots, including an earlier failure that kept a
  slot from running; a save for either entry of the combined launch file reports a failed launch lookup."
- New summary: "A save reports only failures affecting its selected slots, plus a failure that ended the pass before a
  selected slot could run; a launch failure alone is not a GitHub save's to report, or the other way round. A save for
  either entry of the combined launch file reports a failed launch lookup or a failure to send that file."
- Current detail:

  > Beyond R-JGYNP (a failed credential lookup keeps the agents' last delivered credentials and warns per agent): a save
  > for either entry in the combined file reports the failed launch lookup, because the replacement could not reach the
  > host. A save reports only failures affecting its selected slots, including an earlier failure that kept a slot from
  > running.

- New detail:

  > Beyond R-JGYNP (a failed credential lookup keeps the agents' last delivered credentials and warns per agent): a save
  > for either entry in the combined file reports the failed launch lookup, because the replacement could not reach the
  > host. The same holds when the file itself could not be sent. A failed legacy cleanup is reported only for the agent
  > it names (R-5QXB1). Otherwise a save reports only failures affecting its selected slots. A launch failure does not
  > stop the GitHub slot (R-0FYHC), so a GitHub save reports one only when it ended the pass: an error before either
  > slot, or a refusal because a newer connection has replaced this one.

- `enforced_by`: replace the coupled test with the decoupled and blocked-pass tests, and add (g) and (k).

**9. `R-RACCN`, `crates/farhelm-helm/src/credentials/CONTRACT.md`. PR 3. Routine.**

- Current: "Host details report earlier launch-lookup and cleanup warnings alongside a failure that stops the GitHub
  step."
- New: "Host details report every warning and failure of a delivery pass together (first-run setup, launch lookup,
  legacy cleanup, the launch file and GitHub), including a slot that runs out of time. A pass left to a newer connection
  reports nothing (R-0FYHC), and one cut off while waiting for Farhelm's own lock or database reports only the timeout."
- `enforced_by`: add (b) and (f).

**10. `R-5QXB1`, `crates/farhelm-helm/src/credentials/CONTRACT.md`. PR 3. Routine.**

- Current: "A failed legacy cleanup keeps its stamp for retry and withholds that agent's entry, rewriting or removing
  the launch credentials file even when its contents are unknown; the other agent and GitHub still proceed unless that
  write fails. The warning names the agent even then, except that a pass that times out reports only the timeout."
- New: "A failed legacy cleanup, including one that runs out of time, keeps its stamp for retry and withholds that
  agent's entry, rewriting or removing the launch credentials file even when its contents are unknown. If the launch
  slot has no time left, the file waits for the next delivery. The other agent proceeds unless the file cannot be sent,
  and GitHub proceeds either way unless the pass itself ended (R-0FYHC). The warning names the agent in each case,
  except when the whole pass is cut off while waiting for Farhelm's own lock or database."
- The detail stays. `enforced_by`: add (h).

**11. `R-GEKT5`, `crates/farhelm-helm/src/credentials/CONTRACT.md`. PR 3. Routine.**

- Current summary: "On an environment host whose GitHub stamp is not a known token stamp when a token is delivered,
  delivery runs `gh auth setup-git --force --hostname github.com`; a missing gh skips it and completes the slot, and a
  failure leaves the slot unknown, so the next delivery sends or removes the token file again. Ordinary SSH hosts never
  run it."
- New summary: "On an environment host whose GitHub stamp is not a known token stamp when a token is delivered, delivery
  runs `gh auth setup-git --force --hostname github.com` once the token file is in place and its old temporary copies
  are gone; a missing gh skips it and completes the slot. A failure, including a copy that cannot be removed, leaves the
  slot unknown, so the next delivery sends or removes the token file again. Ordinary SSH hosts never run it."
- Detail, after the current "The command is token-free.", add: "While an old temporary copy cannot be removed (R-42X20),
  the step is not reached, even though the new token is already installed, so a failing cleanup does not rerun it at
  every connection."
- Detail, current list of triggers: "after an interrupted delivery, a take-over, an adoption or a schema step
  (R-FZTH7)". New: "after an interrupted delivery, a failed cleanup of temporary copies, a take-over, an adoption or a
  schema step (R-FZTH7)".
- `enforced_by`: add (e).

**12. `R-GS2BM`, `CONTRACT/environments-recipes.md`. PR 3. Routine.**

- Current detail sentence, which stays: "It reports `Saved, but couldn't deliver to <host>: <reason>` when delivery to a
  selected slot failed or could not start."
- New sentence after it: "On a sandbox or container, a new file that is in place while an old temporary copy of it could
  not be removed counts as a failure here, and the reason says the new file is in place (R-42X20)." The summary stays
  true.

**13. `R-FZTH7`, `crates/farhelm-helm/src/credentials/CONTRACT.md`. PR 4. Routine.**

- Current last summary sentence: "Schema 115 invalidates every environment host's Claude launch and GitHub stamps once,
  so credentials left behind earlier are removed."
- New: "Schema 115 invalidates every environment host's Claude launch and GitHub stamps once, and schema 118 every
  ordinary SSH host's, so credentials and copies left behind earlier are removed."
- New detail bullet after schema 115's:

  > - Schema 118 sets every known `$.claude_environment` and `$.github` stamp on an ordinary SSH host to null, so its
  >   next connection writes or removes both files over the supervisor connection, which also removes leftover copies
  >   (R-4FXJF, R-42X20). No host setup or gh setup runs and no agent or Git settings are edited there (R-2DMB9).
  >   `$.codex_environment` stays. The `json_valid` guard skips malformed records.

- `enforced_by`: add both new schema tests.

**14. `R-D550Q`, `crates/farhelm-helm/src/store/INTERNALS.md`. PR 4. Routine.**

- Current summary: "Schemas 107, 109, 111 and 115 rewrite stored JSON under `json_valid` guards. Their paths never
  follow later renames and current code must accept what they write. Only 107 is safe to replay unchanged. Schema 111
  invalidates tokenless Claude launch stamps on all hosts, including ordinary SSH hosts. Schema 115 invalidates every
  environment host's Claude launch and GitHub stamps."
- New summary: "Schemas 107, 109, 111, 115 and 118 rewrite stored JSON under `json_valid` guards. Their paths never
  follow later renames and current code must accept what they write. Only 107 is safe to replay unchanged. Schema 111
  invalidates tokenless Claude launch stamps on all hosts, including ordinary SSH hosts. Schemas 115 and 118 invalidate
  the Claude launch and GitHub stamps of every environment host and every ordinary SSH host."
- New last detail paragraph:

  > Schema 118 does what schema 115 does, for every ordinary SSH host (R-FZTH7). Its paths name the schema-117 keys and
  > current decoding must accept the nulls. Replaying it would clear stamps that current delivery wrote.

- `enforced_by`: add `schema_118_forgets_every_ordinary_ssh_hosts_deliveries_once`.

**15. `R-HK5RP`, `crates/farhelm-helm/src/credentials/CONTRACT.md`. PR 4. Routine.**

- Current detail clause: "after that, a host nobody configured sends nothing at connection."
- New: "after that, a host nobody configured sends nothing at connection until its stamps are made unknown again, by a
  take-over (R-VFXDK) or a schema step (R-FZTH7)."

### Planning checklist of concerns

| Concern                                                           | Answer                                                                                                                                                                                                                                                        |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `R-3BX7G` supervisor wire                                         | No. The existing file request is reused unchanged.                                                                                                                                                                                                            |
| `R-6D400` terminal and agent hosts                                | No.                                                                                                                                                                                                                                                           |
| `R-RDJKN` release site and web                                    | No.                                                                                                                                                                                                                                                           |
| `R-ZM4W8` persisted state                                         | Yes. Schema 118 clears two stamps on ordinary SSH hosts, and a take-over now keeps Codex's stamp. No new column or record field. Opened the store and credentials contracts, `durability-and-upgrades` and `settings-and-preferences`.                        |
| `R-QMPWJ` running sessions                                        | No.                                                                                                                                                                                                                                                           |
| `R-C5698` installer and updater                                   | No.                                                                                                                                                                                                                                                           |
| An older or newer component sees a change                         | Yes, the persisted row only.                                                                                                                                                                                                                                  |
| Survives a restart                                                | Yes: the take-over note and the one-time SSH check.                                                                                                                                                                                                           |
| Installer, updater, Mac bundle, release site                      | No.                                                                                                                                                                                                                                                           |
| CLI, or what an agent sees in its terminal                        | No.                                                                                                                                                                                                                                                           |
| Outbound connection, credential flow, trust or destructive action | Yes, credential flow. Opened `environments-credentials`, `environments-recipes`, `hosts-connection`, `security`, `agent-credentials`, and the credentials, manager and supervisor service contracts. No new connection, trust decision or destructive action. |
| Per-harness or per-provider branch                                | No.                                                                                                                                                                                                                                                           |

## Release note

No release note needed.
