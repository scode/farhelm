# Tests: the helm's saved data

Nothing changes for someone using Farhelm. Twelve tests around saved hosts, settings, configuration import, containers
and sandboxes today pass even when the behavior they name is broken; afterwards they fail when it breaks.

## Goal

The product code behaves correctly in all twelve cases and stays as it is. Afterwards a test fails when:

- a refusal of an over-long remote Farhelm path or state folder repeats the long value.
- the database accepts a destination on this machine's own host row.
- launching with a custom permission leaves the previously remembered permission choice in place.
- editing a host's destination drops its sessions' groups or mutes, or removing the host leaves them behind.
- an import goes ahead after a remote host was removed while it was being confirmed.
- an import looks inside a file before checking that it is the file the user confirmed.
- an import puts one setting, permission grants included, into another setting's place.
- a machine's container account is reassigned while Farhelm still has only an old image or a helper container there.
- a container start goes ahead against an account other than the one it was prepared for.
- a second create is sent for a container whose first create was never answered, in the case where a prepared image is
  at hand.
- Farhelm deletes a sandbox or a snapshot before saving the record that lets it finish the cleanup later.
- deleting a recipe does not wait for a sandbox create that is still unanswered.

## Outcomes

All are `fix code`, and all change tests only, apart from one rule sentence the planner adds in PR 1. No entry states a
size gate; the line counts are estimates.

- `trailing-host-length-test-path-echo-check.md`: build the over-long path from the letter x, so that the existing check
  for the repeated value applies to it. About 2 lines. PR 1.
- `malformed-local-row-test-hits-unique-index.md`: set a destination on the existing local row with an update and expect
  that to be refused. About 5 lines. PR 1.
- `custom-permission-clears-default-untested.md`: record a launch with a remembered mode first, check that it is
  remembered, then record the custom launch. About 20 lines. PR 1.
- `host-edit-groups-and-mutes-untested.md`: add a group membership and a mute to the existing test and check them after
  the edit and after removal. About 30 lines. PR 1.
- `import-removed-host-case-masked.md`: use the old host, the new host and 9999 as the stale list, so that only the
  removal differs. About 4 lines. PR 2.
- `import-digest-order-untested.md`: also load bytes that are not an archive with a wrong digest and expect the mismatch
  refusal. About 10 lines. PR 2.
- `import-column-order-untested.md`: add one export and import round trip with a distinct value in every field,
  permissions included. About 80 lines. PR 3.
- `podman-claim-images-helpers-untested.md`: repeat the changed-account and duplicate-account assertions with a retired
  image, then with a helper container. About 50 lines. PR 4.
- `podman-prepared-create-wrong-claim-untested.md`: claim a different account first and expect the start to be refused.
  About 15 lines. PR 5.
- `container-second-create-test-cannot-fail.md`: retry with a prepared image and assert the refusal's text. About 12
  lines. PR 5.
- `record-before-delete-tests-miss-order.md`: check the stored record inside the fake's delete call, and add a case
  where the record cannot be written and nothing may be terminated. About 50 lines. PR 6.
- `recipe-delete-create-wait-test-cannot-fail.md`: let the deletion run as far as it can while the create is held, then
  assert that it is unfinished and has made no further calls. About 15 lines. PR 7.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided:

- Tests that cannot catch what they claim to are repaired when the repair is obvious and the behavior they guard is
  real. The repair is the one each entry describes.

The planner chose:

- Extend the existing tests everywhere except for the import round trip. Rules cite most of them (`enforced_by:`), and
  those citations then stay true.
- Say in R-RMC2Y that a Custom launch clears the remembered permission. The rule lists what clears the memory and leaves
  this case out, although the outcome's assessment states it and the app already does it. The outcome asks for no rule
  text; this only records settled behavior. It concerns what the launcher preselects, not whether an action needs
  approval, so it stays in PR 1.
- Cite the import round trip on R-YQD2C, which promises that an import replaces the configuration. R-3F6RH promises only
  that every carried column is written, which two swapped columns would satisfy.
- Assert the kind of database error (a CHECK violation) in the malformed-row test, for both of its halves. Today's test
  passes on an unrelated uniqueness error, which a bare "it failed" cannot tell apart.
- Read the remembered permission as the raw stored column in the custom-permission test. The normal read hides a stored
  `custom` value, so it would report "nothing remembered" even if the word had been stored.
- Give each switch in the import round trip a number and run one round trip per binary digit. A switch holds only 0 or
  1, so one round trip cannot tell more than two switches apart; five separate today's 21. One import per switch would
  need about 35 imports.
- Test only a failing write for sandbox hosts, not also a write that silently changes no row. The outcome asks for one
  case in which the record cannot be written. Builders get such a case too, because the finding names both tests and
  they take different code paths.
- Keep the import round trip and the container-claim cases in PRs of their own, because both exceed about 40 lines.

## Implementation outline

Every changed test is checked once by breaking the product line it guards, locally and never committed, and seeing the
test fail. The breaks are listed per fix as "Fails when".

### PR 1: hosts, launch memory and session viewer state (`crates/farhelm-helm/src/store.rs`)

- `host_values_over_the_length_limit_are_refused_everywhere`: `long_path` ends in `at("x")` instead of `at("y")`. The
  existing `!contains("xx")` check then covers the remote Farhelm path and state folder, including the case with a
  trailing NUL. Fails when: either path's refusal includes the value.
- `schema_check_rejects_a_malformed_row_shape`: replace the INSERT of a second local row with
  `UPDATE hosts SET destination = 'not-allowed' WHERE kind = 'local'`. A fresh store has a local row; an UPDATE that
  matched none would succeed, so expecting an error also proves the row was there. Assert for both halves that the
  extended error code is `SQLITE_CONSTRAINT_CHECK`; the same file already matches on extended codes. Fails when: the
  table's CHECK no longer covers a local row's destination.
- `only_an_explicit_selection_shapes_history_and_remembered_defaults`: after the Goose step, record a new session with
  an explicit YOLO selection and assert that `yolo` is remembered. Then record the existing custom launch and assert
  that the stored `preferences.remembered_permissions` is NULL. The added session needs an ID and sequence of its own,
  because only a new session updates the memory. Fails when: the custom launch leaves the column alone, or stores its
  own word. Rules R-JY8JV, R-4VQPH, R-P2C21, and R-RMC2Y with its new text ("Must change").
- `viewer_state_is_paired_and_follows_only_the_entry_lifetime`: directly before `update_ssh_destination`, put session
  `a` into a group with `create_session_group` and mute it with `mute_session`, and assert both. This goes after the
  test's last `replace_host_sessions` call. Earlier, the replacement session would inherit the group, or the refresh
  with an empty list would rightly clear the membership (R-8776G). After the edit and the adoption of the new
  installation, assert that both are still there (`session_group_projection`, `session_mutes`). After `remove_ssh_host`,
  assert that the membership, the emptied group and the mute are gone. Extend the docstring. Fails when: the edit purges
  either, or removal leaves either. Rules R-JM5AR, R-C17C9, R-8776G, R-YYFAZ.

### PR 2: import checks (`crates/farhelm-helm/src/store/config_bundle.rs`)

- `an_import_refuses_when_the_remote_hosts_changed_since_they_were_locked`: build the stale list from the host IDs read
  after the new host was inserted, plus 9999. The removed host is then the only difference; today the new host's absence
  from the list already causes the refusal. Fails when: the check only looks for added hosts. Rule R-YQD2C.
- `an_import_refuses_a_bundle_other_than_the_confirmed_one`: load bytes that are not an archive, first with their own
  digest, expecting `Malformed`, then with a wrong digest, expecting `DigestMismatch`. The first load proves that
  unpacking those bytes fails. Fails when: the digest is compared after unpacking. Rules R-XQSR9, R-D49ES, R-MSEN9.

### PR 3: every setting arrives in its own column (`crates/farhelm-helm/src/store/config_bundle.rs`)

A new test, `every_setting_arrives_in_its_own_column`, beside `every_carried_column_is_written_by_an_import`. That one
checks that each column is named in the import's hand-written statements; it cannot see two columns swapped. The new one
exports and imports for real and reads the destination back by column name.

- Reuse the module's `populate_source` and `destination` helpers, the destination with an identity that differs from the
  SSH host's, since an import clears the grants of a host that is this machine.
- Compare against the planted values, not against the source read through the same code.
- Fields that hold a value get a distinct valid one each. `populate_source` already plants the SSH host's alias, icon,
  color and identity, the checkout root and post-clone command, the recipe's two times, and seven preferences. The test
  asserts those values and plants the missing ones itself: the host's Farhelm path and state folder, and the preferences
  `remembered_permissions`, `terminal_link_click`, `remembered_wrapper_prefixes`, `open_extensions`, `appearance`,
  `sidebar_width` and `terminal_text_size`.
- Switches get numbers from 1 upwards within their statement: the host's permission grants and Tailscale switch, the
  eight checkout switches, and the 21 in `preferences`. Round N plants digit N of each number and imports again into the
  same destination, passing the SSH host IDs current at that round. There are as many rounds as the largest number has
  digits, five today. Any two swapped switches differ in at least one round.
- Derive the lists of switches for `checkout_config` and `preferences` from the module's own classification (`TABLES`,
  `PREFERENCE_COLUMNS`), taking the carried columns minus the row key and the ones given a value. A column added later
  is then covered or makes the test fail. Host grants are classified as special, so they are listed by name.
- Not built: a general comparison of all tables. The local row's alias and icon, checkout overrides, credentials,
  outbound tunnels and custom agents already have round-trip tests.
- Fails when: two of the asserted fields are swapped in `SSH_HOST_INSERT`, `CHECKOUT_UPDATE`, `PREFERENCES_UPDATE` or
  `RECIPE_INSERT`.
- The new test joins the `enforced_by` list of R-YQD2C ("Must change"). Rules R-YQD2C, R-3F6RH, R-CC2S1, R-YDKKK.

Uncertain: which words the seven missing preferences accept. R-4ZP04 and R-XVKZJ
(`crates/farhelm-helm/src/preferences/CONTRACT.md`) give some, `read_preferences` and `decode_preferences` the rest; a
value the import normalizes must be planted in its normalized form.

### PR 4: container accounts stay claimed while images or helpers remain (`crates/farhelm-helm/src/store/podman.rs`)

Extend `podman_place_claim_follows_the_supervisor_only_when_unused`, between the `try_claim_podman_place` assertions and
the registration of the pending container, so that the artifact is the only thing referring to the place.

- Create a recipe with the existing `environment::recipes::tests_support::create`.
- For a retired image and then for a helper container, each alone:
  - plant it in the recipe's state for the first place with `update_recipe_place_state`;
  - claiming another account for the first place answers `Changed`;
  - the second place's claim of the first one's account answers `Twin` naming the first place, even with a verified
    supervisor;
  - clear the artifact.
- Fails when: `referenced_place_reason` stops counting retired images or helper containers, or
  `claim_podman_place_with_twin` skips it on either path.
- Rules R-H69T6, R-31EF2 and R-A6CS7 cite this test. Rules R-96VWX, R-67PGC, R-7X33P.

### PR 5: container starts (`store/podman.rs`, `environment/podman/tests.rs` in `crates/farhelm-helm/src/`)

- `pending_login_and_selected_facts_are_admitted_atomically_before_send`: once the test has claimed the place's account
  and before the call that succeeds, call `set_podman_prepared_create` for the same machine with another account, and
  for another machine with the same account. Both must be refused. The claimed account then differs from the one being
  started, as the outcome asks, without any claim to undo. Fails when: the write checks only that some claim exists, or
  compares only the machine or only the account. Rules R-GVT14, R-DJVBD, R-6ZS6K, R-VJVZW.
- `lost_session_create_records_login_and_refuses_an_automatic_second_run`: take the place's use lock again and retry
  with the prepared image. Assert that the refusal says "an unanswered container create may still be running". Today's
  retry passes no image, so it would still fail if the check were removed. Fails when: the unanswered-create check is
  removed. Rules R-S1AE1 and R-GVT14 cite this test.

### PR 6: record before delete (the test files in `crates/farhelm-helm/src/tensorlake/`)

- Snapshots (`build_tests.rs`, `prepared_tests.rs`): the fake API's `verify_prepared_retirement` hook already reads the
  stored recipe state inside `delete_snapshot`. Rename it to `verify_retirement` and give it a function that picks the
  replacement's ID, prepared or built. It asserts that a replacement is recorded, that it is not the snapshot being
  deleted, and that the latter is recorded as retired. The prepared case keeps all its assertions. Use it in
  `a_rebuild_deletes_the_old_snapshot_only_after_recording_the_new_one`.
- Sandbox hosts (`hosts_tests.rs`): `a_recovered_id_is_saved_before_terminating_so_a_retry_still_sweeps` gets a first
  phase in which a temporary trigger makes the write of the sandbox ID fail, as
  `lifecycle_sends_no_mutation_if_recovered_id_cannot_be_saved` does. The removal fails, only lookups were sent, no ID
  is stored and the pending create is still recorded. Then the trigger is dropped and the existing flow runs.
- Builders (`build_tests.rs`): `a_builder_found_by_name_is_recorded_before_it_is_terminated` gets a first phase with the
  existing `fail_builder_record` switch. The build fails while cleaning, nothing is terminated, no ID is stored and the
  pending create is still recorded. Arm the failing snapshot listing only after this phase.
- Fails when: the record is written after the delete call, or a failed write does not stop the delete.
- Rules R-2665F, R-RKA57, R-TE2SD, R-9FJHP, R-QPNYR, R-BXWM2, R-DKE2D, R-YTTP7, R-9JRSS, R-0JKHE.
- Not built: a general call-order recorder. The preparer's snapshots are already checked by the hook.

### PR 7: recipe deletion waits for an unanswered create (`crates/farhelm-helm/src/tensorlake/prepared_tests.rs`)

`delete_waits_for_preparer_create_and_durable_record`: note the API calls made before the deletion starts. After the
cancel signal, replace the immediate `is_finished()` check, which runs before the deletion had a chance to go on, with a
five-second `tokio::time::timeout` on the deletion that must expire. The test's clock is paused, so the timeout expires
only once nothing else can run. Then assert that no further API call was made, that the pending create is still recorded
and that no preparer ID is stored, and release the create.

Two things hold the deletion back: it awaits the preparation task, and it takes the recipe's source lock, which the
preparation holds during the create. The test checks their combined effect. Removing only the await does not make it
fail, and no machinery is added to tell the two apart. Fails when: the create can be cancelled (wrap the
`create_sandbox` call in `prepare_remote`), or both the await and the lock are removed from `clean_tensorlake`. Use one
of these for the check by breaking the code. Rules R-301NF, R-TBEXT, R-YT976, R-G6YCY.

## PR stack

| # | Bookmark              | Findings                                                                                                                                                                      | Rough size | Rule files edited                           |
| - | --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | ------------------------------------------- |
| 1 | `01-hosts-and-memory` | `trailing-host-length-test-path-echo-check`, `malformed-local-row-test-hits-unique-index`, `custom-permission-clears-default-untested`, `host-edit-groups-and-mutes-untested` | 60 lines   | `CONTRACT/launch-agent-options.md`          |
| 2 | `02-import-checks`    | `import-removed-host-case-masked`, `import-digest-order-untested`                                                                                                             | 15 lines   | none                                        |
| 3 | `03-import-columns`   | `import-column-order-untested`                                                                                                                                                | 80 lines   | `crates/farhelm-helm/src/store/CONTRACT.md` |
| 4 | `04-container-claims` | `podman-claim-images-helpers-untested`                                                                                                                                        | 50 lines   | none                                        |
| 5 | `05-container-starts` | `podman-prepared-create-wrong-claim-untested`, `container-second-create-test-cannot-fail`                                                                                     | 30 lines   | none                                        |
| 6 | `06-record-first`     | `record-before-delete-tests-miss-order`                                                                                                                                       | 50 lines   | none                                        |
| 7 | `07-recipe-delete`    | `recipe-delete-create-wait-test-cannot-fail`                                                                                                                                  | 15 lines   | none                                        |

All PRs are typed `test` and need no changelog fragment. Every PR runs `python3 -B scripts/spec-for check`, because each
deletes its findings' files.

## Dependencies

None. The plans below touch the same code or rules. Whichever lands second keeps the other's words, and a test here
follows the behavior then on main:

- `config-transfer-is-safe`: refuses an import on a machine whose own host has no identity yet. PR 3 imports into a
  destination that has one, so it works in either order. It also edits R-YQD2C's text and one citation; PR 3 only adds a
  line to that list.
- `containers-leave-nothing-behind`: splits `referenced_place_reason`, changes its text and edits R-H69T6. PR 4 asserts
  the claim's answer, not that text, and must still show that images and helpers alone keep a claim.
- `recipes-and-containers-settings`: recipe and container deletion in Settings. No shared behavior is expected.
- `replaced-key-keeps-sandboxes`, `deletes-spare-what-you-use`, `sandbox-setup-recovers`: change sandbox removal and
  builder cleanup, the fake APIs and the call lists, and edit R-0JKHE, R-301NF, R-2665F and R-9FJHP. PRs 6 and 7 assert
  that nothing is terminated or deleted before the record exists. That holds in either order; exact call lists follow
  main.
- `trust-stays-with-its-machine`, `hosts-reconnect-with-reasons`: reword refusals in `store/podman.rs` and add a `hosts`
  column. A new carried column needs a value or a number in PR 3's test.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-helm-store`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-helm-store`, then invoke the `agent-resumeable` skill with that file's absolute
path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the version-control
state first. If it does not exist, this is a fresh start.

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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-helm-store/<nn>-<short-name>`. Never mark a PR
ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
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
`farhelm-plan-tests-helm-store-watchdog.json` in the parent directory of the executing checkout, never in the record.
Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory, and any
build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check` before
every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-YQD2C, R-CC2S1: what an import replaces and what stays on this machine; permission grants travel on ordinary SSH
  hosts only; an import is refused unless the SSH hosts it would delete are exactly those the caller locked.
- R-3F6RH, R-YDKKK: one classification decides what travels, and per-install values never enter a bundle.
- R-XQSR9, R-MSEN9, R-D49ES, R-GTD84: a bundle is untrusted, and only the exact file the user confirmed is unpacked.
- R-ER0B2, R-FMHRZ: an SSH entry has a destination, and this machine's own row has none a user can set.
- R-JM5AR, R-C17C9, R-MXQDN, R-7P4ZT, R-ZHCRA, R-M7A94, R-VPW6S: pins, groups, seen stamps and mutes follow a host
  entry's lifetime, not its destination.
- R-8776G, R-YYFAZ: a complete refresh without a session clears its group membership; removing a host removes its
  sessions from groups and prunes the groups it empties.
- R-JY8JV, R-4VQPH, R-RMC2Y, R-P2C21, R-MWNX1, R-0S4WZ, R-TN5FC, R-183AG: only the user's explicit choice sets the
  remembered permission, Custom never does, and a harness's default clears it.
- R-H69T6, R-31EF2, R-A6CS7, R-96VWX, R-67PGC, R-7X33P, R-B42MP, R-EC0HD, R-S6JK2: one host entry per machine and
  account, and its claim is fixed while containers, images or helpers remain there.
- R-GVT14, R-DJVBD, R-6ZS6K, R-VJVZW, R-A0W0N: a container's create needs the current claim for the selected machine and
  account, recorded before it is sent.
- R-S1AE1: containers left by failed cleanup and interrupted launches stay discoverable for deletion, and nothing
  resumes a launch when the helm starts. No rule states the refusal PR 5 asserts (no second create while an unanswered
  one may still be running); it is today's behavior.
- R-2665F, R-RKA57, R-TE2SD, R-9JRSS: a new snapshot is recorded before the old one is retired and deleted.
- R-9FJHP, R-QPNYR, R-D7QJJ, R-2GEDF: a sandbox found by name is recorded before it is terminated.
- R-BXWM2, R-DKE2D, R-YTTP7, R-0JKHE, R-ZT96Z: a builder found by name is adopted only from an outstanding create and
  recorded first; an unrecorded one is left alone.
- R-301NF, R-TBEXT, R-YT976, R-G6YCY, R-EGJ9Q, R-2AHN9: recipe deletion waits for the preparation, cleans up first and
  keeps the record when cleanup fails.
- R-WKWRY: clippy stays green for all targets.

### Must change

- R-RMC2Y, `CONTRACT/launch-agent-options.md`, PR 1, a planner's choice that follows from the outcome's assessment:
  "After a launch with custom permissions, Farhelm should not go on suggesting the permission mode used before it." It
  records what the app does already.
  - Current summary:

    > The permission mode of the last successful agent launch is remembered helm-wide across clients, except a harness
    > default or forced YOLO clears the memory instead.

  - Proposed summary:

    > The permission mode of the last successful agent launch is remembered helm-wide across clients, except a harness
    > default, a forced YOLO or a Custom launch clears the memory instead.

  - Current detail:

    > The memory is helm-wide, across every client. A harness's default or a forced YOLO clears it instead of
    > preselecting YOLO for another harness; an explicit YOLO on a harness with a non-YOLO default is remembered.

  - Proposed detail:

    > The memory is helm-wide, across every client. A harness's default or a forced YOLO clears it instead of
    > preselecting YOLO for another harness, and a Custom launch clears it because Custom is never remembered (R-P2C21);
    > an explicit YOLO on a harness with a non-YOLO default is remembered.

  - `enforced_by` gains
    `test:crates/farhelm-helm/src/store.rs::only_an_explicit_selection_shapes_history_and_remembered_defaults`.
- R-YQD2C, `crates/farhelm-helm/src/store/CONTRACT.md`, PR 3, follows from the outcome. Summary and detail stay; only
  the citation list grows.
  - Current end of `enforced_by`:

    > test:crates/farhelm-helm/src/store/config_bundle.rs::a_version_mismatch_needs_explicit_acceptance

  - Proposed end:

    > test:crates/farhelm-helm/src/store/config_bundle.rs::a_version_mismatch_needs_explicit_acceptance,
    > test:crates/farhelm-helm/src/store/config_bundle.rs::every_setting_arrives_in_its_own_column

### Concerns

Concern triggers:

- R-3BX7G (messages between helm and supervisor): no, tests only.
- R-6D400 (running terminal and agent hosts): no, tests only.
- R-RDJKN (release site, website, feedback endpoint): no, tests only.
- R-ZM4W8 (what survives a restart or is read by another build): no. The tests read and write temporary databases; no
  schema, format or default changes.
- R-QMPWJ (sessions started by an older build): no, tests only.
- R-C5698 (installer, updater, uninstall, release contents): no, tests only.

Checklist:

- Changes what an older or newer component sees: no; no message, format, meaning or default changes, and no snapshot
  fixture is involved.
- Changes what survives a restart, or what a running session needs after an update: no.
- Changes the installer's or updater's layout, the Mac bundle or the release site: no.
- Changes the command line agents are taught, or what an agent sees in its terminal: no.
- Adds an outbound connection, a credential flow, a trust decision or a destructive action: no. The tests use temporary
  databases and fake providers only, and check existing trust and deletion rules without changing them.
- Adds a per-harness or per-provider branch outside the agreed places: no.

## Release note

No release note needed.
