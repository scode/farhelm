# Tests: a host's saved data and agent kinds

Nothing changes in the app. Fifteen tests and one unreachable line of code are repaired, so that a later mistake in what
a host saves about sessions, or in which conversation Restart brings back, is caught before a release.

## Goal

For each repaired test below, removing the check it names from the product makes the test fail, and the test passes on
the code as it is.

- **Restart's offer.** Tests notice when an OMP session offers to resume a missing, broken or foreign conversation, and
  when a Codex session offers to resume one saved in a form this Farhelm doesn't know. No Grok test claims to check a
  changed permission without doing so.
- **OMP's add-on.** A test notices when a report is accepted although Farhelm's add-on file for OMP is missing.
- **A second Codex inside the first.** A test notices when it takes the session over right after `/clear`.
- **A Codex file that belongs to another conversation.** A test notices when Restart refuses but the offer to resume
  stays.
- **Late messages from an earlier run.** Tests notice when, after a Restart, one of them replaces the saved
  conversation, or adds or reopens a notification.
- **Closing an environment.** Tests notice when a session that is still starting no longer counts, and when closing an
  environment that never held a session isn't saved.
- **How a session's ending may change.** The test checks all 36 combinations, and its description claims no more than it
  does.
- **Upgraded databases.** Tests notice when an upgrade loses the limits on the owner record or on the mark for a launch
  that left nothing running, or changes a session's command.
- **Refusals saved for a retry.** Every kind of refusal that Farhelm can write is also read back.
- **Ready checkouts.** A test notices when the size limit on their record is gone.

## Outcomes

All fifteen are `fix code`, and all still hold on main. None has a size gate.

- `grok-restart-permission-test-cannot-fail.md`: delete the test, since others cover what it really checks, or build
  both snapshots from two stored Grok launches that differ only in permission. PR 1.
- `omp-offer-test-passes-on-version-gate.md`: use the proven version for OMP in the three checks (no file, another
  agent's record, malformed). PR 1.
- `unknown-ownership-version-test-cannot-fail.md`: seed a verified conversation, and first assert that the known version
  offers Resume. PR 1.
- `omp-missing-reporter-test-cannot-fail.md`: also assert the message that is specific to the missing file. PR 1.
- `codex-nested-pending-clear-test-gap.md`: while the clear is pending, run the two existing stronger nested shapes,
  require the refusal that names the pinned process, and compare the stored conversation before and after. PR 2.
- `codex-mismatch-withdrawal-untested.md`: after the refusal, require that the session no longer offers to resume. PR 2.
- `stale-generation-admission-untested.md`: raise the generation, keep everything else matching, and assert that each of
  the three writes with the old generation changes nothing. PR 3.
- `stale-launch-notice-untested.md`: restart the fixture's session once, then record with the old generation and assert
  that it is refused. PR 3.
- `seal-test-misses-empty-metadata.md`: seal a new store without sessions and check that it reads back as sealed. PR 3.
- `seal-test-omits-launching-sessions.md`: repeat the refusal in the existing test with the other session still
  launching. PR 3.
- `session-outcome-policy-test-not-exhaustive.md`: add the 12 missing rows and drop the claim that the compiler enforces
  completeness. PR 4.
- `upgraded-schema-constraints-unchecked.md`: add probes with invalid values for the owner fields and
  `failed_before_host` next to the existing ones. PR 4.
- `schema-migration-test-skips-command.md`: assert the command of the upgraded session in the same test. PR 4.
- `sealed-refusal-cannot-be-read-back.md`: read "sealed" back too, and add both missing kinds to the test. PR 4.
- `spare-record-limit-test-uses-invalid-json.md`: pad with spaces and assert the error message, as the neighboring file
  does. PR 5.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, both on 2026-12-24:

- "How much should be spent on tests that can't catch what they claim to?": "Fix the ones with an obvious repair that
  guard real behavior, drop the rest". This settles fourteen of the fifteen.
- "Should these internal loose ends be tidied, although nothing goes wrong today?": "Fix the six small ones, drop the
  rest". This settles `sealed-refusal-cannot-be-read-back.md`.

The planner's:

- **Delete the Grok test** instead of rebuilding it. What it really checks, that the ID is filled into the resume
  command, is covered by `grok_resume_argv_fills_only_the_verified_uuid`. The commands of Grok's permission modes are
  pinned in `crates/farhelm-helm/src/launches.rs`, and the shared Restart with path by
  `restart_with_claude_yolo_updates_live_and_future_restarts`. No rule cites the deleted test.
- **Extend existing tests** instead of adding new ones, above all those that rules cite in `enforced_by`. The rules then
  stay true as written and no rule file is edited.
- **No further cases** than the entries ask for. The review files suggest more in places; the outline names what is left
  out.
- **Five PRs.** The first four each group two to four small fixes in the same code. The test of the ready checkouts'
  record is in other code, so it has its own small PR.

## Implementation outline

Every PR has the type `test`. None needs a changelog fragment: the one product line, in PR 4, has no effect a user could
see. Keep the existing assertions unless the outline says otherwise, and bring each changed test's docstring in line
with what it checks.

For each repaired test, show once that it can fail: remove the product check it guards in the working copy, run that one
test through `scripts/record-test-run.py`, see it fail at the new assertion, and restore the code. Never commit such a
change. Where the check is a constraint, a table row or a match arm, that is what is removed. When a test still passes,
the repair is wrong. When a new assertion fails on unchanged code, look for the reason and never loosen the assertion; a
product fault found that way is outside this plan and goes in the report.

### PR 1: `01-agent-offers`

In `crates/farhelm-supervisor/src/agent_kind/mod.rs` (read its map first; R-48XTJ):

- Delete `grok_restart_with_permission_uses_replacement_resume_template`. Its helper `ready_grok_locator` stays in use.
- `locator_round_trips_hostile_paths_and_controls_the_offer`: the checks for a record without a file, for the other
  vendor's snapshot and for malformed records call `restart_offer` with version 0. For OMP that alone answers
  `NotCaptured`. Pass version 1 instead, for both vendors: it is OMP's proven version, and Pi's offer doesn't look at
  the version. The test already asserts, for OMP only, that a valid record at version 1 offers Resume; drop that
  condition, so that the assertion is the control for both. The check of an unproven record at version 0 stays. Rules:
  R-G6Q9K, R-2RD14, R-V8M7M, R-C75GB.

In `crates/farhelm-supervisor/src/service/core.rs`:

- `an_unknown_provenance_version_is_preserved_with_no_resume`: call `verify()` on the locator before encoding it, as
  `codex_record_restoration_resolves_and_reopens_its_notification` does, and assert that it has a resume ID. Seed a
  second session with the same token at version 1 through `seed_codex_row`, and assert that its `session_snapshot`
  offers Resume and has a resume command. Then keep the assertions for version 2. The docstring and two messages speak
  of a refresh that could acquire a thread; no such path exists any more, so say instead that the version is the only
  difference between the two sessions, and that the test doesn't cover the refusal to confirm a pending record. Rule:
  R-YNEAA. Not built: checks of the listing and of a direct Restart request.
- `omp_report_with_an_unverifiable_asset_file_fails_closed`: after the file is removed, assert that the refusal says
  "does not match this build". `vendor/omp.rs` gives a missing and a changed file that message; the ancestry check after
  it and a failed read word theirs differently. The test calls the missing file unreadable in a comment, in a token and
  in the last assertion's message; correct all three. Rules: R-KZNCQ, R-NE68J, R-MJPB2, R-SE84V, R-KK4K6. Not built: a
  case for a file that can't be read.

### PR 2: `02-codex-identity`

Both in `nested_native_codex_reports_cannot_replace_the_foreground_conversation`
(`crates/farhelm/tests/e2e/codex_identity.rs`).

- **While the clear is pending.** Replace the `nested-ephemeral` step after the refused Restart by a short loop over the
  two shapes the test already runs while the conversation is ready: `nested-shell-persisted` (source `startup`) and
  `nested-shell-fileless` (source `clear`). Take `durable_binding` before the loop. For each shape, note the length of
  the hook log, send the command, read the child's ID from the new output only, require through
  `assert_hook_reply_since` a refusal that contains "pinned process", and compare `durable_binding` with the one from
  before. Keep the wait for `NotCaptured`. The replaced step can't fail, because its report is refused with or without a
  pin; the same step stays in the ready part of the test. The earlier loop's checks of the shell in between are not
  repeated. Rules: R-X97H8, R-MCZ9D, R-RA2K6, R-X0ZC7.
- **A record that names another conversation.** After the refusal with `Conflict`, call `reconcile_for_test()` on the
  supervisor and assert that the listed offer is `NotCaptured`, before the record is restored. The reconcile is needed
  because the refusal stores the withdrawal, and the list shows it after the next pass. The later wait for Resume then
  proves that a new report brings the offer back. Rules: R-816JY, R-GPBTV.

Uncertain: that a nested report during the pending clear gets exactly the "pinned process" refusal was established by
reading `service/core/vendor/codex.rs`, which judges the pin before it reads the conversation. Another test in the same
file already expects that text.

### PR 3: `03-late-writes-and-seal`

All in `crates/farhelm-supervisor/src/store.rs`, in tests that rules cite, except the one for the third write.
`begin_relaunch` keeps the conversation and its version and clears the pin, so after it only the generation tells an old
run's write from a current one.

- **Three writes of a conversation** (R-BT97N, R-ARM0G, R-RAQ1G):
  - `report_pin_cas_reload_and_relaunch_share_the_launch_contract`: after the aborted relaunch, also try
    `admit_pinned_conversation` with the old generation and no expected pin. Conversation, version and pin all match, so
    only the generation refuses it. Assert `false` and an unchanged row. The accepted admission that follows is the
    control.
  - `admitting_a_proven_binding_commits_version_atomically_with_cas`: relaunch, then call
    `admit_ownership_proven_conversation` with the old generation and the stored conversation and version. Assert
    `false` and an unchanged row, then `true` for the same call with the new generation.
  - `a_report_with_a_stale_generation_changes_nothing`: the same pair for `replace_reported_conversation_if_current`.
- **Notifications** (R-X3CFR, R-7WX44, R-JPCEW): in `session_notifications_cap_once_per_launch_and_follow_the_session`,
  after the cap is checked and before the session is deleted, relaunch it. Then record twice with the old generation: a
  new kind, which would insert a row, and a kind that is still listed, with another text and
  `NotificationAdmission::RefreshChanged`, which would refresh and reopen its row. Both return `false`, and the list is
  unchanged. The two statements each check the generation, so each needs its call. Not built: the migration test's
  second notification, which the review file mentions and the entry doesn't ask for.
- **The seal** (R-NE49M, R-5HNEH, R-2BAZZ): in `the_seal_counts_every_other_row_and_is_written_only_when_none_remain`:
  - after the exited session is deleted, insert one from `launching_row`, expect `Others(1)` and an unsealed store, and
    delete it before the seal succeeds;
  - open a second new store, assert that `supervisor_meta` has no row, seal it, reopen it and assert `is_sealed`. The
    docstring claims this case already.

### PR 4: `04-saved-data`

All in `crates/farhelm-supervisor/src/store.rs`.

- `transition_policy_covers_every_state_and_transition`: add the 12 pairs that are missing. Build the new rows with
  small constructors beside the test's `exited`, for a completed stop, a rediscovered exit and an `Error` state: written
  out like the old rows they would take about 90 lines, with constructors about 40. Leave the old rows alone. The
  docstring says instead that the table is written by hand and holds every pair, and that a new state or transition
  needs its rows added.

  | Transition         | From                                    | Result                                       |
  | ------------------ | --------------------------------------- | -------------------------------------------- |
  | `ConfirmRunning`   | `Error`                                 | no change                                    |
  | `StopRequested`    | `Launching`                             | `StopRequested`                              |
  | `StopRequested`    | `StopRequested`, `Interrupted`, `Error` | no change                                    |
  | `ObservedExit`     | `Launching`                             | exited with the code, no annotation          |
  | `StopCompleted`    | `Launching`, `Running`                  | exited with the code and the stop annotation |
  | `RediscoveredExit` | `Running`                               | exited with the code, no annotation          |
  | `RediscoveredExit` | `Exited` without a code                 | the code is filled in                        |
  | `RediscoveredExit` | `Interrupted`, `Error`                  | no change                                    |

- `migrated_and_fresh_schemas_agree`, in the loop over both databases: setting `helm_owner_tag`, `helm_owner_revision`
  or `helm_last_connected_at` alone, and setting `failed_before_host` to 2, each fail with `SQLITE_CONSTRAINT_CHECK`.
  One field at a time shows that each is part of the all-or-none rule. Add both limits to the docstring's list. Rules:
  R-0FP2B, R-N0C8H.
- `schema_25_drops_profile_snapshots_and_keeps_the_session`: read `invocation()` before the fixture is taken back to the
  old schema, and assert the same after the upgrade. Rules: R-BP4V9, R-W4NAV.
- `error_kind_from_column`: read "sealed" as `ErrorKind::Sealed`. `every_reservation_outcome_shape_round_trips`: add
  `TakenOver` and `Sealed`. Its docstring says that a kind without a spelling fails here; correct that: the list is kept
  by hand, and the compiler asks for a new kind's spelling but not for reading it back. Nothing Farhelm ships writes
  "sealed" (R-3J0VK), so no stored row changes its meaning.

### PR 5: `05-spare-record-limit`

In `crates/farhelm-supervisor/src/spare_checkouts.rs`:

- `oversized_record_and_incomplete_namespace_scan_fail_closed`: pad the valid record with spaces to one byte over
  `MAX_RECORD_BYTES` instead of growing it with zero bytes, assert that the padded bytes still parse as a record, and
  assert that the error names the byte limit. `spare_build.rs` has the pattern. The unchanged files are still checked.
  Rule: R-RX9VA. Not built: tests of the same limit in `read_record` and `write_record_with`.

## PR stack

| # | Bookmark                  | Findings                                                                                                                                                                   | Rough size                 | Rule files |
| - | ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------- | ---------- |
| 1 | `01-agent-offers`         | `grok-restart-permission-test-cannot-fail`, `omp-offer-test-passes-on-version-gate`, `unknown-ownership-version-test-cannot-fail`, `omp-missing-reporter-test-cannot-fail` | 35 lines added, 45 removed | none       |
| 2 | `02-codex-identity`       | `codex-nested-pending-clear-test-gap`, `codex-mismatch-withdrawal-untested`                                                                                                | 50 lines                   | none       |
| 3 | `03-late-writes-and-seal` | `stale-generation-admission-untested`, `stale-launch-notice-untested`, `seal-test-misses-empty-metadata`, `seal-test-omits-launching-sessions`                             | 75 lines                   | none       |
| 4 | `04-saved-data`           | `session-outcome-policy-test-not-exhaustive`, `upgraded-schema-constraints-unchecked`, `schema-migration-test-skips-command`, `sealed-refusal-cannot-be-read-back`         | 85 lines                   | none       |
| 5 | `05-spare-record-limit`   | `spare-record-limit-test-uses-invalid-json`                                                                                                                                | 8 lines                    | none       |

## Dependencies

None. No other plan changes a behavior that one of these tests checks.

Some plans change text nearby. Either order works; start from the text then on main and keep the other plan's words:

- `checkout-spares-never-block`: other functions and tests in `spare_checkouts.rs`, and `store.rs`. The record's size
  limit and its message stay.
- `restart-finds-the-conversation`: reads in `service/core/vendor/codex.rs` and tests beside those of PRs 1 and 2. The
  pin's refusal and the withdrawal for another conversation stay.
- `restored-backup-keeps-newer-work`: generation conditions of other writes in `store.rs`.
- `agents-start-behind-wrappers`: how reports are tied to a process, and how the add-on files are published. The check
  of the add-on's file stays.
- `status-follows-the-agent`: the texts of notifications, which these tests don't compare.

When main has gained a schema step, a session state, a transition or a kind of refusal by the time this runs, keep its
rows in the tables and lists and add the ones above.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-supervisor-store`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-supervisor-store`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-supervisor-store/<nn>-<short-name>`. Never mark
a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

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
`farhelm-plan-tests-supervisor-store-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-48XTJ: no comparison of harness kinds is added, and PR 1 removes one from a test.
- R-G6Q9K, R-2RD14, R-V8M7M, R-HW0AW: a record is read as its session's vendor, and Pi's stored bytes stay as they are.
- R-YNEAA, R-ZFRHN, R-C75GB, R-X4A5H: Resume needs a proven version; unknown versions keep their data and offer nothing.
- R-KZNCQ, R-NE68J, R-MJPB2, R-SE84V, R-KK4K6, R-KX083: OMP reports need the current add-on file. A changed one notifies
  the user, a missing one doesn't.
- R-X97H8, R-MCZ9D, R-RA2K6, R-X0ZC7, R-PBPAY, R-EFH4B: a nested Codex can't take over a pinned session, also while a
  clear is pending, and a clear withdraws the old conversation at once.
- R-816JY, R-GPBTV, R-8CRM9, R-BBB1K, R-4D6R9, R-H13YT: a different conversation refuses and withdraws Resume without a
  notification. After admission, only Restart checks the Codex file, never a listing.
- R-BT97N, R-ARM0G, R-RAQ1G, R-3ZMF0: the write of a conversation compares the generation and the whole prior binding,
  and a refused report changes nothing.
- R-CMP9H, R-7BV4B, R-9KS5Z, R-WY4BR: a relaunch that resumes keeps the conversation with its version and clears the
  pin, and only the proven write sets version 1.
- R-2Q321, R-EZETZ: an earlier launch's notifications stay listed after a Restart, and a report that a Restart overtook
  adds none.
- R-X3CFR, R-7WX44, R-JPCEW, R-7SHMM, R-2S0ZX, R-DDMCR: a notification belongs to a launch, with at most one of a kind
  for each. A problem reopens its own only within that launch, and only an insert beyond the tenth drops the oldest.
- R-NE49M, R-5HNEH, R-2BAZZ, R-MS02T: sessions in any state count for the seal, and the seal is stored in the database.
- R-GF2WF, R-TQ7SN: a sealed environment refuses new sessions for good.
- R-3J0VK, R-EVMXY: a sealed refusal records nothing, so "sealed" stays unwritten, and saved refusals replay as before.
- R-0FP2B, R-N0C8H, R-BP4V9, R-W4NAV, R-XAK2B, R-H7DBX, R-E86XX, R-BPV4V: what an upgraded database holds, a session's
  stored command included. No schema step is added or edited.
- R-RX9VA: the limit on the ready checkouts' record refuses cleanup and keeps the evidence.
- R-VCH5M: the two tests that it cites stay when the Grok test is deleted.
- R-JYCGP: no test of restart mechanics gets another way to bind a conversation. The store's own tests write the row
  directly, as they do today.
- Rules that name a changed test in `enforced_by` keep that name, since no cited test is renamed or deleted.
- `scripts/spec-for` doesn't list three files for the changed paths. Every review of this plan reads their summaries and
  the rules named above: `crates/farhelm-supervisor/src/service/capture/INTERNALS.md`,
  `crates/farhelm-supervisor/src/service/core/vendor/INTERNALS.md` and
  `crates/farhelm-supervisor/src/service/status/INTERNALS.md`.

### Must change

None. Every rule stays true as written, and no rule is missing: the tests check what rules already promise.

### Concerns

The triggers in root `INTERNALS.md`:

- R-3BX7G (supervisor wire): no. No message or stored launch changes.
- R-6D400 (terminal and agent hosts): no. No host, tag, snapshot or checkpoint is touched.
- R-RDJKN (release site and web): no. Nothing is fetched or served differently.
- R-ZM4W8 (persisted state): yes, in one line. This build reads the word "sealed" in a failed create request's row
  instead of refusing the row. No shipped build writes that word, and what is written doesn't change. The store's
  CONTRACT and part `durability-and-upgrades` need no edit.
- R-QMPWJ (running sessions): no. Nothing a running session holds is moved or refused.
- R-C5698 (installer and updater): no.

The checklist:

- What an older or newer component sees: no. The word "sealed" was already what this build would write. No snapshot
  fixture covers it.
- What survives a restart, or what a running session needs after an update: no.
- The installer's or updater's layout, the Mac bundle or the release site: no.
- The CLI agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, a credential flow, a trust decision or a destructive action: no. The tests of the seal guard a
  destructive step, but the step doesn't change.
- A branch per harness or provider outside its place: no.

## Release note

No release note needed.
