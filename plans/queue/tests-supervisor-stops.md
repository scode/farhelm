# Tests: stops, sweeps and reports on a host

Nothing changes for someone using Farhelm. Twelve findings say that a test of what a host does on Stop, Delete, a
supervisor start, an upload or a conversation report could miss the mistake it is named after, or that such a test is
missing. This plan makes the tests able to catch it.

## Goal

Each bullet names a mistake that must make a test fail afterwards. The product behaves the same before and after.

- **Uploads.** Farhelm acknowledges or saves data beyond the announced size, a committed upload stops counting against
  the limit of eight while it is still being saved, or Delete stops waiting for a session's uploads.
- **Attachment cleanup at a start.** The test no longer claims a deletion that Farhelm doesn't do. See "Dependencies".
- **Failed Delete.** Farhelm's own Delete fails after it freed the session's retry key.
- **Refused archive.** Delete removes Claude's trust in a folder that it left in place.
- **Reused process number.** Stop or Delete kills an unrelated program that now has a dead terminal's process number.
- **Supervisor start.** A start ends a launch of a directly integrated agent that is still in progress, for a session it
  lists.
- **Mac app.** A new session gets the program path of one Farhelm version instead of the path that survives updates.
- **Process reader.** Farhelm returns the wrong data for a command line, or accepts one that is too long or cut off on
  Linux.
- **Oversized report.** Farhelm reads a conversation report that is over the size limit.
- **Report format.** A field of the report file is renamed without a new format version, including the three fields that
  the test leaves out today.
- **Resizing.** Farhelm resends the scrollback at every step of a window drag.
- **Mouse.** The state Farhelm builds for the app holds the wrong mouse mode, or always "off".

## Outcomes

All are `fix code`. No entry states a size gate.

- `attachment-orphan-test-has-no-orphan.md`: use two deleted sessions, leave one's folder in place and quarantine the
  other's, and require that both are gone. About 12 lines. Another plan removes the deletion first, so only the
  bookkeeping is left (see "Decisions already made"). PR 2.
- `upload-tests-miss-their-property.md`: assert that no acknowledgement exceeds the declared size; fill the other slots
  before the commit and expect one more upload to be refused; add a unit test that the abort stays pending until every
  upload has ended. About 65 lines. PR 1.
- `mac-forwarder-test-checks-legacy-hooks-only.md`: call the function real launches use from the test. A full create in
  the test is the larger alternative. About 20 lines. PR 3.
- `reload-first-stage-test-stand-in-unsignalable.md`: use the sibling test's stand-in process and assert it was actually
  ended. About 15 lines. PR 2.
- `resize-drag-test-skips-settle-rule.md`: wait for a frame at each width, as the sibling test does. About 10 lines.
  PR 4.
- `process-reader-tests-cannot-fail.md`: compare the live read with the test's own arguments, drop the always-true
  assertion, and test the Linux byte handling at and just over the limit. The last part may need the byte handling split
  into its own function. About 30 lines. PR 3.
- `oversized-report-test-ignores-size-limit.md`: write a valid report followed by spaces; at the limit it must read, one
  byte past it must be refused for its size. About 12 lines. PR 3.
- `report-format-pin-omits-optional-fields.md`: give the pinned fixture a value for each of the three fields, and read
  the same JSON back. About 12 lines. PR 3.
- `failed-delete-test-runs-test-only-code.md`: call the product's delete in that test. About 10 lines. PR 2.
- `refused-archive-trust-test-reads-early.md`: wait for the deferred worker the way the sibling test does before reading
  the config. About 8 lines. PR 2.
- `recycled-pid-test-uses-absent-pid.md`: use a live child without Farhelm's marker, pass its number with a wrong start
  time, and assert that it survives the sweep. About 20 lines. PR 2.
- `mouse-mode-forwarding-untested.md`: one unit test that turns each mouse mode on in an emulator and checks the state
  sent to the app. Leave out the end-to-end reattach check, and remove the unused fixture or keep it for later. About 25
  lines. PR 4.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer, on 2026-12-24:

- Tests that can't catch what they claim to: "Fix the ones with an obvious repair that guard real behavior, drop the
  rest". Dropped are those that need new test machinery, repeat another test, or guard something trivial.
- A start keeps the attachment folder of a session it doesn't know, and logs it (outcome of
  `startup-sweep-deletes-attachments-after-db-restore.md`, which `restored-backup-keeps-newer-work` carries out).

Choices of the planner:

- **The attachment finding gets its bookkeeping alone.** `restored-backup-keeps-newer-work` removes the deletion that
  the finding wants proven, tests that the folder survives, and cuts the misnamed test down to its quarantine case.
  Building the criteria as written would then test for a loss of files that the maintainer decided against. This is the
  shared text's case of a finding that another change has already settled, not a block. If main still deletes such a
  folder when this plan runs, something went wrong with the other plan: that is a block for this one finding.
- **The first-stage test asserts both that a start leaves the process alone and that the process can be ended.** The
  criteria ask for a stand-in that "was actually ended". For a session the database lists, a start leaves an unconfirmed
  launch alone while its first stage runs, and the next start or retry looks again (R-HQJ57). Ending that stage would
  widen what a start cleans up, which needs approval (R-7NVTN). So the start itself must not end it. The test ends it
  afterwards, with the same verified signal a retried create uses. That meets the criteria, and it shows why the process
  surviving the start means something.
- **The upload slot is fixed once.** `tests-supervisor-sessions` holds a finding about the same gap in the same test,
  with stricter criteria. This plan lands after it and confirms the result.
- **The size test also makes a second write fail.** The criteria ask only that no acknowledgement exceeds the declared
  size. That alone would miss a chunk that is written first and refused afterwards, which this finding's own assessment
  names. It is an addition of about one line with an existing stand-in for the file system. The maintainer dropped
  `oversize-upload-test-ignores-writes.md`, which is about the same mistake, so leave the addition out if it turns out
  to need more than that.
- **The dropped finding about Delete's wait doesn't change this one.** The maintainer dropped
  `delete-upload-wait-untested.md`, but this finding's own criteria ask for that unit test, so it is built.
- **The citation of R-KEMQY is corrected along the way.** No outcome asks for it. The finding about the forwarder test
  names it, and it is one line in a list of tests.
- **PRs 2 and 3 group small fixes by theme**, not by file: what cleanup leaves alone, and what a host reads or hands to
  a session. All are small test repairs in one crate, and a PR for each would cost more to review than it separates.
- **The unused mouse fixture stays.** The outcome allows either. Removing it would delete much more than the test adds.
- **No test is renamed**, so the rules that cite them stay true.

## Implementation outline

Paths without a directory are under `crates/farhelm-supervisor/src/`. Update each changed test's doc comment to say what
it now proves. For each repaired test, make the mistake it guards against in a scratch copy, see the test fail, undo it,
and record the result in the working log. No change to product behavior is planned; the one product edit is a private
function split out in PR 3. If a repaired test fails on correct-looking code, the product has a fault: leave the product
alone, keep the evidence, and block for that finding.

### PR 1, uploads

`crates/farhelm/tests/e2e/attachment_uploads.rs` and `service/uploads.rs`.

- `an_upload_past_its_declared_size_is_aborted_before_the_bytes_land`: start the harness with
  `FailingFs::seam("write", 1)`, which lets the first write through and fails the second. Read with `next_control`
  instead of `next_outcome`, collect the acknowledgements until the abort arrives, and require that there is at least
  one and that none exceeds 8. Require that the abort's reason names the declared size ("declared 8 bytes"). If the
  extra chunk were written first, the reason would be the failed write.
- `a_commit_frees_neither_the_channel_nor_the_slot_until_the_transfer_ends`: `tests-supervisor-sessions` fills the
  connection, holds the save with `GatedPublicationFs`, and requires that a ninth upload is refused until the save ends.
  Confirm on main that a slot freed at the commit fails the test. Nothing else to build.
- New unit test in `service/uploads.rs`, on `upload_fixture`: put two `UploadHandle`s of `session-1` and one of another
  session into `sup.uploads`, with the test holding the `finished` senders and the signal receivers. Poll
  `abort_session_uploads` with `poll_fn`, as `a_send_stuck_behind_a_full_queue_yields_to_a_cancellation` does. It is
  pending, and both uploads of the session have their signal. Drop one sender: still pending. Drop the other: it
  returns, within a bounded wait. The other session's upload is still registered and got no signal. Don't compare the
  message text, which `deletes-finish-or-say-why` rewords.
- `a_delete_cancels_and_waits_for_every_upload_of_its_session` keeps its body. Its comment says that the waiting is
  proven by the unit test. Both comments speak of the end of the transfer, not of the last disk write, which Delete
  doesn't wait for.

Rules: R-69QAJ, R-61HN9, R-HPH6N, R-YQ1ZW, R-A24HN, R-1N89H, R-EH4TX.

### PR 2, what Delete, a sweep and a start leave alone

- `store.rs`, `a_failed_delete_leaves_both_the_session_and_its_reservation`: call
  `delete_session_archiving_memberships("s1", &[], &[])`. `DeleteSettlement` has no `Debug`, so take the error with
  `.err()` instead of `expect_err`. Require that it is the trigger's refusal. The session has no checkout, so nothing
  else changes. `delete_session_settling_reservations` stays for its other tests.
- `service/teardown.rs`, `claude_trust_survives_a_refused_archive`: before reading the config, take
  `sup.working_copy_operations.lock()` within a timeout, as `claude_trust_cleanup_is_off_reply_path_and_fences_reuse`
  does. A worker that removes trust holds that lock until it is done. The finding also suggests checking that the
  checkout's preparation record keeps its trust entry. Don't: a released checkout's record is deleted on purpose
  (`cleanup_retired_preparation`).
- `service/sweep.rs`, `a_dead_root_pid_is_never_seeded_into_the_sweep`: start a child without the session's marker, held
  in the module's `FixtureChild`, which ends it when the test finishes or fails. Read its identity with
  `capture_process_identity`, and pass its number with another start time to `reap_process_tree`. `try_wait` must then
  say that the child still runs. That a root the sweep accepts does die is proven by
  `delete_hangs_up_a_pinned_tab_shell_without_markers`; name it in the comment. Two checks protect the child
  (`validate_root_identity` and the comparison in `enumerate_tree`), so removing only one of them doesn't fail this
  test, and shouldn't: the child still survives. `changed_root_identity_is_refused_as_a_sweep_root` covers the first
  check alone.
- `service/core/tests/direct_agents.rs`, `a_reload_leaves_an_unconfirmed_launch_whose_first_stage_still_runs`: replace
  `sleep 600` with the stand-in from `a_restart_with_no_runtime_settles_the_rows_own_launch_first`, a shell loop whose
  arguments end in `--socket <socket>`. Move it into a small helper that both tests call, with the comment that explains
  it. Keep the assertion that the process still runs after the start. Then end it with
  `crate::hosts::terminate_verified` instead of `kill`, and require `Terminated` or `Killed`. The rest of the test
  stays. Today's comment says that the test also guards against added waiting and credits R-7NVTN with it. Neither is
  true: a start that only waited longer would still pass, and the rule doesn't mention waiting. Drop both claims. The
  comment limits its claim to a session the database lists and cites R-HQJ57 for it.
- `attachment-orphan-test-has-no-orphan.md`: confirm on main that an unknown folder is kept, that a test says so, and
  that no test claims otherwise. Move the ledger entry to the archive and say in it which change settled the finding.
  Its feedback file and index line are gone by then; remove them if not.

Rules: R-GYT7W, R-TG45F, R-3JDHA, R-BRTEW, R-E9QT5, R-KQHJK, R-7NVTN, R-45HRB, R-FHJE0, R-BY6RJ, R-HQJ57, R-1PMHJ,
R-FGZ0Q. Read R-HQJ57, R-1PMHJ and R-FGZ0Q as `restored-backup-keeps-newer-work` leaves them.

### PR 3, process reader, reports and the Mac app's path

- `service/core.rs`, `a_supervisor_in_the_versioned_layout_hands_sessions_the_forwarder`: replace the two calls to the
  test-only `with_hook_argv` with calls to `Supervisor::with_farhelm_args`, with
  `FarhelmArgsMode::Expand(LaunchPhase::Start, …)`, for Claude and for Goose, on a command that holds
  `FARHELM_ARGS_PLACEHOLDER`. Claude's arguments must name the forwarder and not the versioned program. Goose's returned
  environment must set `GOOSE_REPORTER_EXE_ENV_VAR` to the forwarder. Real sessions from before launch kinds go through
  the same function and get the program path from the same argument, so they need no calls of their own here. Other
  tests still use `with_hook_argv`, so it stays. A full create is not built.
- `procs.rs`, `a_process_argv_read_returns_the_live_command_line`: compare the whole result with `std::env::args_os()`
  as bytes.
- `procs.rs`, `snapshot_and_single_reads_agree_about_this_process`: remove the last assertion, and the `soft_errors`
  binding that only it uses.
- `procs.rs`, Linux module: split what `read_process_argv` does with the bytes into a private function that takes the
  buffer. The bounded read stays where it is. A new test in that module's `tests` passes it a terminated buffer of
  exactly `MAX_ARGV_BYTES_PER_PROCESS` bytes, which is returned whole, one of one byte more, which is refused, and one
  without its final NUL, which is refused.
- `hook_report.rs`, `reading_rebounds_the_file_and_its_evidence`: write a valid report padded with spaces to
  `MAX_REPORT_FILE_BYTES`, which reads back, then add one more space and require `ReadError::Invalid` with the "larger
  than any report" reason.
- `hook_report.rs`, `the_report_file_shape_is_pinned`: first require that the three fields are absent from the JSON
  while they are empty, which the test shows today. Then set `transcript_path`, `agent_id` and `ancestry_ended`, compare
  with the full literal, decode that literal, and require that encoding the result gives the literal again. `HookReport`
  can't be compared directly, and a renamed field would be missing from the second encoding.

Rules: R-ND8DR, R-HV33S, R-08R88, R-ANBTV, R-KEMQY, R-3M9FH, R-HP63B, R-1Q22S.

### PR 4, resizing and the mouse

- `service/grid_stream/tests.rs`, `a_resize_drag_resets_history_once_it_settles`: after each `sized`, wait until the
  client shows a frame of that width, as `a_resize_drag_during_a_long_catch_up_resets_once_it_settles` does. Take over
  that test's description of the steps. The limit on resets stays.
- `grid_output/tests.rs`, new test: for DECSET 1000, 1002 and 1003, send `GridOutput::State(terminal_state(&emulator))`
  to a `TestClient` through `deliver`, and require `Click`, `Drag` and `Motion` in the client's state; after the mode is
  turned off again, `Off`. Going through `deliver` covers the encoding too.

Rules: R-7MX1P, R-1Q9ZE, R-AT0XX, R-Z2KD2.

## PR stack

Every PR is of type `test`, so none needs a changelog fragment.

| # | Bookmark            | Findings                                                                                                                                                                                                         | Rough size | Rule files edited                                                                                      |
| - | ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------ |
| 1 | `01-upload-tests`   | `upload-tests-miss-their-property`                                                                                                                                                                               | 60 lines   | none                                                                                                   |
| 2 | `02-cleanup-tests`  | `failed-delete-test-runs-test-only-code`, `refused-archive-trust-test-reads-early`, `recycled-pid-test-uses-absent-pid`, `reload-first-stage-test-stand-in-unsignalable`, `attachment-orphan-test-has-no-orphan` | 65 lines   | `crates/farhelm-supervisor/src/store/CONTRACT.md`                                                      |
| 3 | `03-report-tests`   | `mac-forwarder-test-checks-legacy-hooks-only`, `process-reader-tests-cannot-fail`, `oversized-report-test-ignores-size-limit`, `report-format-pin-omits-optional-fields`                                         | 100 lines  | `crates/farhelm-supervisor/src/launch/CONTRACT.md`, `crates/farhelm-supervisor/src/procs/INTERNALS.md` |
| 4 | `04-terminal-tests` | `resize-drag-test-skips-settle-rule`, `mouse-mode-forwarding-untested`                                                                                                                                           | 35 lines   | none                                                                                                   |

## Dependencies

- `restored-backup-keeps-newer-work`: it changes what a start does with the attachment folder of an unknown session, and
  rewrites the test that `attachment-orphan-test-has-no-orphan.md` is about. It also changes how a start looks up an
  agent's recorded launch, which the first-stage test exercises.
- `tests-supervisor-sessions`: it repairs the slot half of the same upload test. Without the order, both plans would
  write the same change.

Shared text only, in either order; the executor starts from what is on main and keeps the other plan's words:

- `deletes-finish-or-say-why`: messages of a Delete's upload cancellation, and steps around the Delete's transaction and
  the refused archive. What the tests here check doesn't change.
- `files-arrive-whole`: other tests in `attachment_uploads.rs`, and the answer to a failed save.
- `host-commands-do-not-wait`: the queue behind an upload. The size check and the acknowledgement after each write stay.
- `agents-start-behind-wrappers`: one sentence in the detail of R-3M9FH, and other parts of `procs.rs`, `hook_report.rs`
  and `service/sweep.rs`.
- `direct-history-survives-restart`: the text of R-E9QT5, which this plan leaves alone.
- `hosts-reconnect-with-reasons`: other tests in `grid_stream/tests.rs`.
- `status-follows-the-agent`: nothing found in common.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-supervisor-stops`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-supervisor-stops`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-supervisor-stops/<nn>-<short-name>`. Never mark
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
`farhelm-plan-tests-supervisor-stops-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-7NVTN, R-HQJ57: a start gains no sweep or lock, and leaves the first stage of a listed session's unconfirmed launch
  running. The first-stage test guards that; a start that only waited longer would still pass.
- R-45HRB: the approved start-up cleanup still ends the first stage of a launch whose session is known only from its
  launch record. The first-stage test's comment doesn't deny that.
- R-BY6RJ: a verified signal goes only to a process with the recorded identity whose arguments end in that socket.
- R-MPCM6: a sweep root is re-checked by process number and start time.
- R-DAAZV, R-KEMQY: in the Mac app's layout, a tab's helper starts through the forwarder.
- R-AR0S4: a session's attachments are deleted with it.
- R-FHJE0: a retried create, not a start, waits for a first stage and ends it with the verified signal.
- R-HQJ57, R-1PMHJ: a direct agent's unconfirmed launch whose first stage is not confirmed ended stays unadopted, with
  no address, and the next start or retry looks again. A start adopts only a host whose tag names the session and that
  launch.
- R-FGZ0Q, R-A24HN: only Delete removes a session's attachments.
- R-8QVF2, R-EDBS2, R-EH4TX: a partial file is never published, a failed upload is visible, and an abandoned publication
  may still land.
- R-1N89H: a failed Delete may leave partial progress and is reported.
- R-GYT7W: Delete frees the retry key in the transaction that removes the session.
- R-TG45F, R-3JDHA, R-BRTEW: a refused archive leaves the folder and its trust in place. Removing trust runs after the
  reply and holds directory admission.
- R-E9QT5, R-KQHJK: Stop, Restart and Delete root their sweep only at the pinned child, re-checked against the process
  table.
- R-TMNM3: a process that can't be examined counts as unconfirmed, never as gone. A changed identity is not that case.
- R-AZJV7: a bare process number is never carried across an unbounded wait.
- R-ND8DR, R-HV33S, R-08R88: what a session keeps names the forwarder, and the launch shim stays the versioned program.
- R-ANBTV: Goose's reporter settings ride in the launch's environment; a legacy session gets them as a prefix.
- R-HP63B: the report file's format is versioned. R-1Q22S: its vendor stays a required, closed value. The test pins both
  and changes nothing.
- R-3M9FH: over-budget or cut command lines count as missing. Splitting the function changes no result.
- R-7MX1P, R-1Q9ZE, R-AT0XX, R-Z2KD2: history is resent once a drag settles, and each change reaches the viewer in
  `state`, with the modes. R-VMZVR: `state` stays a JSON control.
- R-61HN9, R-69QAJ: uploads are bounded by their window, and a failed write publishes nothing.
- R-HPH6N, R-YQ1ZW: an upload is acknowledged after each disk write, with the running total.
- R-48XTJ: no branch on a single agent in shared code.
- R-JZ3D1: tests may signal processes they recorded in the same run.
- R-WKWRY: clippy stays green for all targets.

### Must change

Only the lists of tests that enforce a rule. No rule's meaning changes, and none needs the maintainer.

**R-GYT7W**, `crates/farhelm-supervisor/src/store/CONTRACT.md`, PR 2. Follows from the outcome: the test now runs the
product's transaction. Summary and detail stay.

Current:

> enforced_by: test:crates/farhelm-supervisor/src/store.rs::deleting_a_session_prunes_its_reservations_in_every_scope

Proposed:

> enforced_by: test:crates/farhelm-supervisor/src/store.rs::deleting_a_session_prunes_its_reservations_in_every_scope,
> test:crates/farhelm-supervisor/src/store.rs::a_failed_delete_leaves_both_the_session_and_its_reservation

**R-KEMQY**, `crates/farhelm-supervisor/src/launch/CONTRACT.md`, PR 3. Corrects a citation the finding names: the
forwarder test never starts a tab, and the one proposed does. Summary and detail stay.

Current:

> enforced_by: test:crates/farhelm-supervisor/src/launch.rs::tab_window_command_enters_directory_before_login_shell,
> test:crates/farhelm/tests/e2e/terminal_tabs.rs::a_tab_refuses_a_directory_it_cannot_enter,
> test:crates/farhelm-supervisor/src/service/core.rs::a_supervisor_in_the_versioned_layout_hands_sessions_the_forwarder

Proposed:

> enforced_by: test:crates/farhelm-supervisor/src/launch.rs::tab_window_command_enters_directory_before_login_shell,
> test:crates/farhelm/tests/e2e/terminal_tabs.rs::a_tab_refuses_a_directory_it_cannot_enter,
> test:crates/farhelm-supervisor/src/service/core.rs::a_tab_starts_its_helper_through_the_forwarder_in_the_layout

**R-3M9FH**, `crates/farhelm-supervisor/src/procs/INTERNALS.md`, PR 3. Follows from the outcome: the rule covers both
platforms, and for refusing long or cut command lines it cites only the macOS test. Summary and detail stay.

Current:

> enforced_by: test:crates/farhelm-supervisor/src/procs.rs::collection_starts_at_the_live_reporter_and_climbs,
> test:crates/farhelm-supervisor/src/procs.rs::procargs2_argv_parsing_refuses_truncation_and_over_budget_reads,
> test:crates/farhelm-supervisor/src/procs.rs::the_omp_corridor_reads_the_recorded_working_directory, review

Proposed:

> enforced_by: test:crates/farhelm-supervisor/src/procs.rs::collection_starts_at_the_live_reporter_and_climbs,
> test:crates/farhelm-supervisor/src/procs.rs::procargs2_argv_parsing_refuses_truncation_and_over_budget_reads,
> test:crates/farhelm-supervisor/src/procs.rs::cmdline_bytes_over_budget_or_unterminated_are_refused,
> test:crates/farhelm-supervisor/src/procs.rs::the_omp_corridor_reads_the_recorded_working_directory, review

The new Linux test has the name used here.

### Concerns

- R-3BX7G (what an older or newer helm or supervisor sends or accepts): no. No message changes.
- R-6D400 (running hosts, tags, adoption, stored snapshots): no. The first-stage test covers adoption and changes none.
- R-RDJKN (what is fetched from farhelm.io): no.
- R-ZM4W8 (what survives a restart, formats read back): no. The report format is pinned as it is.
- R-QMPWJ (sessions started by an older Farhelm): no. How such a session gets its arguments doesn't change, and the
  tests of its argument forms stay.
- R-C5698 (installer, updater, releases): no. The Mac app's layout is only read by a test.
- Changes what an older or newer component sees: no.
- Changes what survives a restart: no.
- Changes the installer's or updater's layout, the Mac bundle or the release site: no.
- Changes the commands agents are taught, or what an agent sees in its terminal: no.
- Adds an outbound connection, a credential flow, a trust decision or a destructive action: no. Tests end only processes
  they started.
- Adds a branch for one agent or provider outside its place: no. The forwarder test names Claude and Goose, as it does
  today.

## Release note

No release note needed.
