# Tests: sessions on a host

Nothing changes in the app. Thirteen tests of what a host does with sessions (create, Restart, Stop, Delete, upload,
download) pass today even if the behavior they claim to guard breaks; afterwards they fail when it does.

## Goal

Every behavior below already works. After this plan, breaking it makes a named test fail.

- **Upload limit.** A file that is still being saved keeps counting toward the eight uploads one connection may have.
- **Cancelled download.** Once a cancelled download has nothing left in the queue, the host sends nothing more for it,
  neither data nor an end, even when it is granted more room.
- **Restart keeps the last words.** What the agent prints while it is being stopped for a Restart is in the restarted
  terminal's history.
- **Delete with an unreadable record.** When the record of the agent's host, or of a shell tab's host, cannot be read,
  Delete is refused and the session stays.
- **A refused Restart with changes nothing.** The live agent keeps running as the same process and the same run.
- **Restart into a missing or moved folder.** The refusal comes before the live agent is touched, both when the folder
  is gone and when its path now leads to another folder.
- **Exited, not Error.** A program that ran and exited with 126 or 127 shows Exited after the host has classified the
  exit, and a leftover error from an earlier launch does not mark a later one.
- **"Stopped by user" survives.** Exit processing that runs while the user's Stop is in progress does not remove the
  annotation.
- **One checkout, one record.** A retried or interrupted checkout create leaves exactly one record of the checkout.
- **Interrupted creates recover from the stored session.** The retry tests for the first prompt and the extra
  instruction go through the stored session, as real retries do.
- **Old long wrappers still restart.** The test reaches the check that must let them through.
- **Stored create identities stay readable.** The form written for a create with a first prompt is pinned literally.
- **Checkout creates are recognized as such.** The routing test accepts only the checkout route's own result.

## Outcomes

All thirteen are `fix code`, settled by one Decision: "Fix the ones with an obvious repair that guard real behavior,
drop the rest". Sizes in the entries are estimates; no entry sets a line limit. One entry sets a condition:
`restart-seed-wait-untested.md` is to be discarded if it needs a new hook in production code (it does not, see PR 9).

- `checkout-retry-tests-miss-duplicate-record.md` (`fix code`): read the list of checkout records at the end of both
  tests and require exactly one. PR 1.
- `oversized-wrapper-restart-test-skips-prefix-check.md` (`fix code`): give the in-memory session entry the launch the
  test stored, so the restart checks the oversized wrapper. PR 1.
- `create-fingerprint-test-pins-one-form.md` (`fix code`): add a literal for the first-prompt form to the pinned
  encoding test. PR 1.
- `checkout-dispatch-test-wrong-refusal.md` (`fix code`): use the matching folder name and assert the specific result
  that only the checkout route gives. PR 1.
- `create-retry-tests-skip-stored-session.md` (`fix code`): store the interrupted session in both tests before retrying,
  as the neighboring named-start test does, and check what the retry recovers. PR 2.
- `download-abort-untested.md` (`fix code`): after the cancel, grant the old download more room and require no further
  data or end for it, with a later reply as the boundary; or check directly that its task ends. PR 6.
- `restart-with-refusal-liveness-untested.md` (`fix code`): in the shared helper, compare the agent's process and run
  number before and after the refusal, and require that the listing still shows it live. PR 4.
- `exit-code-classification-untested.md` (`fix code`): run the reconciliation step after the exit, then check both the
  listed and the stored result; add the same call before the weaker check in the sibling restart test. PR 3.
- `stop-annotation-race-test-inert.md` (`fix code`): run exit processing concurrently with Stop, and correct the wording
  that names listing as the observer. PR 3.
- `vanished-directory-restart-liveness-untested.md` (`fix code`): with a live agent, restart into a removed folder and
  into a repointed link, check that the same process and run number survive the refusal, and Delete the session at the
  end. PR 5.
- `upload-slot-test-never-fills-connection.md` (`fix code`): fill the connection with eight uploads, commit one while
  its save is held by the existing gated file system stand-in, and require a ninth to be refused until that save
  finishes. PR 7.
- `delete-unreadable-host-record-untested.md` (`fix code`): corrupt the agent's record, delete, and check that Delete is
  refused and the session stays; repeat for a shell tab's record. PR 8.
- `restart-seed-wait-untested.md` (`fix code`): with the existing stand-in terminal, start a Restart, end the program,
  send its last output and exit notice only once the Restart is waiting, and require that output in the new terminal's
  history. Discard it if it needs a new hook in production code. PR 9.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's:

- Repair these tests, with the completion criteria above; do not extend the work to the dropped test findings.
- A new production hook for the Restart history test means dropping that finding, not building the hook.

The planner's:

- Test code only. No production function, seam or visibility outside `#[cfg(test)]` changes. All seams needed exist.
- Existing test names stay, because spec files cite them in `enforced_by`.
- The download boundary is the replacement download's own data, not a control reply. Control replies leave the host on a
  different queue and could overtake a late frame of the cancelled download.
- The dispatch test uses a host program that refuses to start. With the matching folder name, the create gets as far as
  starting a host, and the test's present setup would start the test runner itself as that host. Its doc comment, which
  the change makes wrong, is corrected too.
- One PR holds fixes to the same code only. PR 1 is the host's own unit tests of the create and relaunch checks
  (`core.rs` and the dispatcher that calls it); PR 3 is the two end-to-end tests that lack the same reconciliation step.
  The other end-to-end repairs have their own PRs although they are small.
- The interrupted create's stored session holds no prompt or extra instruction, although its entry says "Store a session
  with a prompt and options". The product never stores them (R-P62NG, R-6K6BY); the stored request identity and the
  retry carry them.
- No rule text is added. That a refused Restart leaves the agent running when its folder is missing or moved is settled
  behavior that only the code and the tests state; the outcomes ask for tests.
- The Restart history test does not cover the five-second bound of the wait. The outcome asks only for the wait.
- The Stop test makes the overlap between Stop and exit processing possible, not certain. Forcing it would need a new
  hook, which the outcome does not ask for; the test's comment says so.
- Three new tests are added to the `enforced_by` lists of the rules they guard. No rule's meaning changes.

## Implementation outline

Line numbers move; find the functions by name. For each repaired test, once: break the guarded behavior locally, see the
test fail, restore it, and log that. The deliberate break to use is named with each.

### PR 1: small create and checkout tests

`crates/farhelm-supervisor/src/service/core.rs` unless named otherwise.

- **Checkout records.** At the end of `a_fresh_checkout_creates_exactly_one_directory_and_replays` and
  `an_ambiguous_planned_checkout_never_adopts_a_foreign_directory`, replace the `member_working_copy(..).is_some()`
  check with `store.working_copy_rows()` holding exactly one row whose ID is the plan's. Break: insert a second record.
  Rules: R-PHCN9, R-QE606.
- **Oversized wrapper.** `restart_ambiguous_create`, the helper behind
  `a_stored_wrapper_prefix_over_the_limits_still_restarts`, stores the launch in the database but leaves the entry's
  default one. Set `info.launch`, `info.agent_kind`, `info.invocation` and `snapshot` (`IntegrationSnapshot::of`) on the
  entry from the launch it stores. Nothing else in the helper changes. The helper's other caller also gets its real
  launch. Break: make `prepare_launch`, and separately `wrapped_agent_shell_line`, apply `check_wrapper_prefix` (the
  capped check) instead of the shape check. Rules: R-NQHRB, R-75ND8.
- **Fingerprint.** In `the_persisted_fingerprint_encoding_is_pinned`, add the literal string that `create_fingerprint`
  gives today for a create with a first prompt (tag `prompt_session_launch_v1`, wrapping the ordinary form). Write it
  out as a literal, not derived by the test. Break: change the tag. Rules: R-W1XCE, R-J3J0B.
- **Dispatch.** `github_checkout_dispatch_paths_preserve_authority_and_require_configuration` in
  `crates/farhelm-supervisor/src/service/handlers.rs` ends with a create that is refused because its folder is `bar` and
  the checkout route computes `bar-1`; the missing root is not the cause. Use `bar-1` in the folder name and `cwd`,
  build the root from the canonical state path, and build the supervisor with `refusable_host_program(&state)`,
  `starts.refuse()` and `scopeless_seams()` (test-only; make it `pub(crate)`). Assert that the error contains "allocated
  and is kept for inspection", which only the checkout route adds, and that `working_copy_rows()` holds exactly one row.
  Drop the assertion that no session exists, since a failure after allocation keeps one. The reservation assertions
  stay. Correct the doc comment ("must leave no owned checkout behind") and the inline comment about the root, citing
  R-GQ3YZ (a failure after allocation keeps the session and its checkout) and, for the missing root, R-JRGQJ, rather
  than restating them. Do not cite R-T6ZVQ or R-1NYXP in this file: they are rules of the `checkouts` part, which its
  module does not implement. `a_host_start_failure_after_allocation_retains_the_error_session_and_ownership` already
  checks the full end state below the dispatcher, so this test does not repeat it. Break: drop the checkout payload in
  the dispatcher. Rules: R-37AVQ, R-T6ZVQ, R-GQ3YZ, R-1NYXP, R-JRGQJ.

### PR 2: create retries with a stored session

`a_retry_takes_its_own_extra_instructions_and_is_not_refused_for_them` and
`initial_prompt_retry_keeps_request_identity_and_refuses_changed_pending_text` pass a hand-built reservation with no
stored session, so `validate_retry` takes its fallback for a missing row. Their neighbor
`named_create_retry_retains_transient_argv_and_fingerprint` stores one. Move its seeding (a `Launching` row and its key,
through `store.insert_session`, then `store.reservation`) into one helper that all three use. It takes the key,
fingerprint, session ID, folder, title and launch. The stored row holds no prompt and no extra instruction, as in the
product (R-P62NG, R-6K6BY).

Store a title the retry does not send, and assert the recovered title is the stored one: only the row branch gives it.
Also assert the recovered prompt and extra instruction. Replace "the row is absent" with the premise that it is stored
and launching. Keep the rest of the prompt test (changed prompt refused, settled request replays). Do not keep a retry
without a row: R-1F0W7 allows a relaunch only from the stored row, and the product commits the reservation and the row
together. The fallback for a missing row stays as it is, untested by these two; say so in the report. Break: drop
`extra_instructions`, then the prompt, in the row branch. Rules: R-6K6BY, R-NCDCD, R-KF45V, R-KY4QV, R-452P4, R-1F0W7.

### PR 3: results decided after an exit

In-process end-to-end tests run no periodic pass, so a listing can show Exited, but nothing looks for a launch error or
records the outcome until `reconcile_for_test` is called. Both repairs under `crates/farhelm/tests/e2e/` add that call.

- **Exit codes** (`launch_sentinel_error_status.rs`, `exec_that_succeeds_and_exits_126_or_127_is_exited_never_error`).
  Call it after `wait_for_exit_code`, then assert Exited with the code and no annotation in both the listing and
  `host_terminals::stored_outcome`. In `a_stale_generation_zero_sentinel_cannot_taint_generation_one`
  (`restart_under_concurrency.rs`) add the call between `wait_for_dead_agent` and the `live_read` listing; the check
  after the reload already works. Break: classify 126 and 127 as Error; look up generation 0's sentinel. Rules: R-HWJTJ,
  R-158VX, R-0WZW2.
- **Stop annotation** (`boot_id_durable_outcome.rs`, `a_list_polling_through_a_stop_never_erases_the_annotation`). The
  concurrent task calls it before each listing. Correct the doc comment, comments and messages that name listing as what
  records the exit: a listing can show a host's current exit but never commits an outcome; reconciliation does. The
  comment cites R-FGV3A for that. Say that the overlap is likely, not forced. Break: let the exit write replace an
  existing annotation. Rules: R-V9P78, R-ZKTPS, R-20VZQ, R-ABQ2M, R-FGV3A.

### PR 4: a refused Restart with

In `assert_restart_with_refused` (`crates/farhelm/tests/e2e/restart_with_resume.rs`), assert before the refusal that the
listing shows the session live, and record `agent_pid` and the generation. Afterwards require the same process and
generation, still live. Its three callers get the check. Break: stop the agent before the offer check. Rules: R-8J5JV,
R-VE4WN, R-2S4A6, R-19H3A.

### PR 5: Restart into a missing or moved folder

One new test in `restart_with_resume.rs` beside
`a_vanished_working_directory_refuses_the_restart_and_keeps_the_annotation`. That test and
`a_repointed_working_directory_refuses_the_restart` (`restart_under_concurrency.rs`), the model for the symlink case,
both stop the agent first; they stay as they are. Suggested name
`a_missing_or_repointed_folder_refuses_the_restart_and_leaves_the_agent_alone`. Two cases with one body: the folder is
removed; the session was created through a symlink that now points to another folder. In each: create with
`create_resumable_session`, wait for the agent, record process and generation, change the folder,
`restart_session(&id, true, ..)`, require an `InvalidRequest` that names the folder, require the same process and
generation and a live status, then Delete the session.

The checks are `ensure_cwd_usable` and `ensure_cwd_identity` in `restart_session_named`. Break: move both after the
stop. The directly integrated agents' own copy of the checks is not covered; no outcome asks for it. Rules: R-2S528
(missing folder), R-VFWW4, R-75ND8 and R-2S4A6 (a path that now leads elsewhere), R-RASGT (the shared check).

### PR 6: a cancelled download

`paused_download_allows_control_and_abort_allows_a_fresh_read` in `crates/farhelm/tests/e2e/file_downloads.rs` already
proves that channel 7 is parked at its window. After `AbortDownload` for it, send a `DownloadAck` for channel 7 for the
bytes received, which is valid credit, then start channel 8 as today. Read frames through channel 8's start and its
whole first window, and fail on any data or `DownloadEnded` for channel 7. The test's comment says that channel 7's
window was fully received first, since frames already queued may outlive a cancel (R-7K7FY). Break: remove the route
without aborting its task, and separately ignore the abort. Rules: R-99B7G, R-NVBSA, R-YQ1ZW, R-HPH6N, R-5NSZ7, R-M53EJ,
R-7K7FY.

### PR 7: the upload limit during a save

`a_commit_frees_neither_the_channel_nor_the_slot_until_the_transfer_ends` in `attachment_uploads.rs` opens one upload.
Build its harness with `GatedPublicationFs`, as the other gated tests do. Begin channels 1 to 8, send and commit channel
1, and wait until its save is held at the gate. Then require that a ninth upload on channel 9 is refused with the
"uploads in flight" message. Keep the existing checks while the save is held: beginning on channel 1 is refused, now
asserted by its "already in use" message, and so is a second commit. Release the gate and receive the commit's answer.

The existing last step then begins again on channel 1 and checks that transfer's own ack. With seven others still open
it is the eighth live upload, so it also proves that the slot came back. `begin_when_channel_reusable` serves unchanged:
a finished transfer frees its channel and its slot together. Break: leave out committed uploads in `live_uploads`
(`crates/farhelm-supervisor/src/service/channels.rs`). No spec rule states the number eight; it is the constant
`MAX_UPLOADS_PER_CONNECTION`.

### PR 8: Delete with an unreadable host record

One new test in `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs`, with an agent case and a shell-tab
case. Suggested name `delete_refuses_an_unreadable_launch_record_and_keeps_the_session`. It reuses
`terminal_less_unconfirmed_s1`, `delete_s1` and `refusal`. For each case, write bytes that are no launch record to
`LaunchArtifacts::for_launch(..).host()` or `tab_host_record_path(..)`. An unconditional Delete must be refused with an
error naming the record's path; the row, the in-memory entry and the record remain. No stand-in host is started: the
refusal comes while records are read, before any host is contacted. Assert the path and the kept state, not the advice
wording, which a queued plan edits.

The code is the record loop in `crates/farhelm-supervisor/src/service/session_hosts.rs`. Break: skip a record that does
not decode; the Delete then succeeds and would leave a host behind. Rules: R-M9NRD, R-9BG71, R-CKFZJ, R-GPRZM, R-QNMRT,
R-WBJ5C.

### PR 9: the last output before a Restart

One new test in `host_terminals.rs` beside `a_stop_during_a_restarts_seed_refuses_it_promptly`. Suggested name
`a_restart_waits_for_the_stopped_programs_last_output`. Two existing seams are enough: the fault hook `restart_stopped`,
called after the stop and just before `restart_seed`, and `EncodeGate`, which reports when the history starts to be
encoded.

`host_session_with` makes its stand-in exit and refuses later host starts. Give it one optional argument, the
`restart_stopped` hook. With it, the helper sets the hook, leaves the stand-in's program running and does not refuse
host starts; without it, nothing changes for its existing callers. Then:

1. Assert that the stand-in's program runs. Start a consented Restart; its Stop ends that program.
2. When `restart_stopped` fires, the stand-in has sent neither the last output nor the exit notice. Require that no
   encode starts during a short observation (a few hundred milliseconds, well inside the five-second bound).
3. Send the last words, with enough lines after them to move them into history, then the exit notice. Open the gate.
4. Require that the Restart succeeds and that the new terminal's history contains the last words. End the new host.

Step 2 cannot fail a correct build unless the machine stalls for the full five seconds; the failure message should give
the elapsed time. Break: make `restart_seed` skip its wait, and separately let it stop waiting as soon as the process is
dead. If the test turns out to need a new hook in production code, it is discarded as its entry says: settle the outcome
with the bookkeeping alone. If so, its `enforced_by` entry goes too. A real host may report its program dead before its
exit record arrives (`crates/terminal-host/SPEC.md`, the `InfoReply` fields and "Child exit and end of output"), so the
order in steps 2 and 3 is one that occurs. Rules: R-E956A, R-SMVSX, R-PDDWJ, R-TK73X, R-817Q5, R-KTME5.

## PR stack

| # | Bookmark               | Findings                                                                                                                                                                           | Size           | Rule files edited                                                     |
| - | ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------- | --------------------------------------------------------------------- |
| 1 | `create-checks`        | `checkout-retry-tests-miss-duplicate-record`, `oversized-wrapper-restart-test-skips-prefix-check`, `create-fingerprint-test-pins-one-form`, `checkout-dispatch-test-wrong-refusal` | about 50 lines | none                                                                  |
| 2 | `create-retries`       | `create-retry-tests-skip-stored-session`                                                                                                                                           | about 50 lines | none                                                                  |
| 3 | `exit-results`         | `exit-code-classification-untested`, `stop-annotation-race-test-inert`                                                                                                             | about 40 lines | none                                                                  |
| 4 | `restart-with-refusal` | `restart-with-refusal-liveness-untested`                                                                                                                                           | about 20 lines | none                                                                  |
| 5 | `restart-folder`       | `vanished-directory-restart-liveness-untested`                                                                                                                                     | about 80 lines | `CONTRACT/process-cleanup.md`                                         |
| 6 | `download-cancel`      | `download-abort-untested`                                                                                                                                                          | about 30 lines | none                                                                  |
| 7 | `upload-slot`          | `upload-slot-test-never-fills-connection`                                                                                                                                          | about 45 lines | none                                                                  |
| 8 | `delete-record`        | `delete-unreadable-host-record-untested`                                                                                                                                           | about 40 lines | `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`             |
| 9 | `restart-last-output`  | `restart-seed-wait-untested`                                                                                                                                                       | about 75 lines | `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` |

Every PR is type `test` and carries no changelog fragment.

## Dependencies

None. Every behavior tested here is on main, and no queued plan reverses one. These plans touch the same text or nearby
behavior; whichever lands second keeps the other's words and tests that behavior as it then is:

- `restart-finds-the-conversation`: edits `restart_with_resume.rs` and the resume length limit for wrapped commands. The
  folder checks, the refusal order and the wrapper shape check stay.
- `failed-restart-keeps-conversation`: rewrites R-E956A's text about directly integrated agents. PR 9 only adds a test
  name to that rule's `enforced_by`.
- `checkout-spares-never-block`: changes what a refused create retry cleans up afterwards, and nearby checkout code. PR
  2 calls `validate_retry` directly, before that cleanup.
- `status-follows-the-agent`: changes R-158VX's text for directly integrated agents. PR 3 tests terminal agents.
- `agents-start-behind-wrappers`: changes the order of the sweeps in Stop, Restart and Delete. PR 9 relies only on the
  stop coming before the history is read, and PR 8 only on the refusal coming before anything is ended.
- `deletes-finish-or-say-why` and `tab-closes-ask-and-report`: edit refusal wording and tab code around host records. An
  unreadable record still refuses Delete; PR 8 therefore does not assert the advice wording.
- `files-arrive-whole`: edits upload and download messages in the files PRs 6 and 7 test. The two refusals they match
  stay.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-supervisor-sessions`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-supervisor-sessions`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-supervisor-sessions/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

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
`farhelm-plan-tests-supervisor-sessions-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-W1XCE, R-J3J0B, R-MD34X, R-3374B: request fingerprints are frozen, prompt-free ones included (PR 1).
- R-NQHRB, R-75ND8: stored wrapper prefixes over today's limits still restart; launch preparation checks their shape
  only (PR 1).
- R-37AVQ, R-JRGQJ, R-1NYXP: who may create checkouts, and how a root is checked and created (PR 1).
- R-T6ZVQ, R-GQ3YZ: a failure after allocation keeps the session and its checkout (PR 1).
- R-PHCN9, R-QE606: a directory whose ownership was not recorded is never adopted, and a retry reconciles the original
  allocation (PR 1).
- R-6K6BY: the extra instruction comes from the retry and is never stored or fingerprinted (PR 2).
- R-NCDCD, R-KF45V, R-KY4QV, R-452P4: a prompt is part of the request, and a changed one is refused (PR 2).
- R-P62NG: the prompt is not part of the stored launch, so the seeded row holds none (PR 2).
- R-1F0W7: a pending create is relaunched only from its stored row, and only when launch, folder and title agree (PR 2).
- R-HWJTJ, R-158VX, R-0WZW2: Error comes from the launch's own error record, never from exit code 126 or 127 (PR 3).
- R-V9P78, R-ZKTPS: the first committed stop annotation wins, with its two wordings (PR 3).
- R-20VZQ, R-ABQ2M: while a Stop is pending, a dead terminal alone never becomes a launch error (PR 3).
- R-FGV3A: a listing never commits an outcome, though it can show a host's current exit (PR 3, in the corrected
  comments).
- R-8J5JV: a restart without a `resume` offer is refused before anything is stopped (PR 4).
- R-VE4WN: Restart with checks the new launch against the stored launch and the current offer before anything
  destructive (PR 4).
- R-19H3A: Restart with validates the edited launch before stopping anything (PR 4).
- R-2S4A6: Restart never changes the launch kind, agent type, host or folder (PRs 4 and 5).
- R-2S528: a vanished folder refuses Restart with an error naming it; the session remains and Delete works (PR 5).
- R-VFWW4, R-75ND8: a launch starts in the session's own folder or fails naming it, never elsewhere (PR 5).
- R-RASGT: Restart checks search permission on the folder before starting (PR 5).
- R-99B7G, R-NVBSA: download frames share one bulk queue behind terminal and control traffic (PR 6's boundary).
- R-YQ1ZW, R-HPH6N, R-5NSZ7, R-M53EJ, R-7K7FY: download credit is cumulative and never exceeds what was sent; an abort
  needs no reply; a download's channel number is never reused (PR 6).
- R-M9NRD, R-9BG71, R-CKFZJ, R-GPRZM: a record Delete cannot read refuses it before teardown and keeps the session and
  the record (PR 8).
- R-QNMRT, R-WBJ5C, R-1P2ZG: Delete finds hosts by their records, tab hosts included, and a session with an unreadable
  record stays until a person acts (PR 8).
- R-9BG71: a consented Restart passes the consent guard, so PR 5's refusal is the folder's (PR 5).
- R-E956A, R-PDDWJ, R-TK73X, R-SMVSX: Restart reads the old history once the exit record is processed and carries it
  over (PR 9).
- R-817Q5, R-KTME5, R-8Y3CF: when a Restart is refused over its history or starts empty; the existing tests stay (PR 9).
- `crates/terminal-host/SPEC.md`, "Child exit and end of output": the order of last output, child exit and exit record
  (PR 9).
- R-A91E5: unit tests that need a real terminal run on real hosts (PRs 1 and 9).

### Must change

Only the test lists that say what enforces a rule. No summary or detail text changes, and each follows from the outcome;
none needs the maintainer. The new name is appended, before `review` where the list ends with it. If the executor picks
another test name, the list carries that one.

- R-2S528, `CONTRACT/process-cleanup.md`, PR 5. Current: "enforced_by:
  test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_vanished_working_directory_refuses_the_restart_and_keeps_the_annotation,
  test:crates/farhelm/tests/e2e/terminal_tabs.rs::opening_a_tab_after_the_working_directory_vanished_names_it, review".
  Proposed: "enforced_by:
  test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_vanished_working_directory_refuses_the_restart_and_keeps_the_annotation,
  test:crates/farhelm/tests/e2e/terminal_tabs.rs::opening_a_tab_after_the_working_directory_vanished_names_it,
  test:crates/farhelm/tests/e2e/restart_with_resume.rs::a_missing_or_repointed_folder_refuses_the_restart_and_leaves_the_agent_alone,
  review".
- R-M9NRD, `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`, PR 8. Current: "enforced_by:
  test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_launch_record_round_trips_and_refuses_anything_else,
  test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_agent_launch_record_round_trips_and_refuses_other_formats,
  test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down,
  review". Proposed: "enforced_by:
  test:crates/farhelm-supervisor/src/service/core/host_launch.rs::the_launch_record_round_trips_and_refuses_anything_else,
  test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::an_agent_launch_record_round_trips_and_refuses_other_formats,
  test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::delete_refuses_an_unsafe_agent_launch_record_before_tearing_anything_down,
  test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::delete_refuses_an_unreadable_launch_record_and_keeps_the_session,
  review".
- R-E956A, `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`, PR 9. Current: "enforced_by:
  test:crates/farhelm/tests/e2e/host_relaunches.rs::the_seed_can_hold_what_the_old_program_printed_as_it_stopped,
  test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_seed_holds_the_history_and_gives_the_emulator_back".
  Proposed: "enforced_by:
  test:crates/farhelm/tests/e2e/host_relaunches.rs::the_seed_can_hold_what_the_old_program_printed_as_it_stopped,
  test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_seed_holds_the_history_and_gives_the_emulator_back,
  test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_restart_waits_for_the_stopped_programs_last_output".

### Concerns

Concern triggers in root `INTERNALS.md`:

- R-3BX7G (supervisor wire): no. The tests send existing messages; none changes.
- R-6D400 (terminal and agent host wire): no. The stand-in host sends existing frames.
- R-RDJKN (release site and web): no. Nothing is fetched or served.
- R-ZM4W8 (persisted state): no. PR 1 pins a stored form as it is, PR 8 writes a damaged record only in a test
  directory.
- R-QMPWJ (running sessions): no. No path or accepted value changes.
- R-C5698 (installer and updater layout): no.

Path-independent checklist:

- What an older or newer component sees: no. The added literal pins the present encoding.
- What survives a restart or an update: no.
- Installer, updater, bundle, release site: no.
- Command line agents are taught, or what an agent sees in its terminal: no.
- New outbound connection, credential flow, trust decision or destructive action: no.
- Per-harness or per-provider branch in shared code: no.

## Release note

No release note needed.
