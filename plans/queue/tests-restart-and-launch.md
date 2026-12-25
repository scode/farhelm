# Tests: restarts and launches

Nothing changes in the app. Eleven repairs to tests and test tools make a later mistake in restarting, launching or
pasting visible before a release, and keep the tests out of a developer's own Codex folder.

## Goal

- **A developer's Codex folder.** No test in `structured_launches.rs` writes a profile into the Codex folder that the
  developer's shell startup files choose, and the harness's docs promise no more than the harness does.
- **Cleanup after tests on a Mac.** Cleanup keeps a test directory while a process still serves a socket in it, also
  when the process names the socket through the resolved spelling of a symlinked directory.
- **Flooded output.** The test fails for a command runner that reads one output stream to its end before the other.
- **Default launches.** The test fails when a default launch gets the option that turns off permission checks, Codex's
  short model option, or Muse's effort option.
- **An honest name.** The test that refuses restarts no longer claims to restart anything.
- **Create retried after a reboot.** The test fails when the retry returns another session than the stranded one.
- **"Stopped by user" after a Restart.** The test fails when the recorded exit of the new run carries the old note.
- **Failed launch and reboot.** The comments say what the order of the two steps really protects.
- **Cleanup of agent processes.** The test no longer fails when the process ends a moment after cleanup returns.
- **Permission words.** The test checks every permission in the full list, not four of the six.
- **Unfinished paste.** The three tests fail when the parts of a paste are passed on as they arrive.

## Outcomes

All eleven are `fix code`, and all still hold on main. None has a size gate.

- `trailing-e2e-codex-tests-leak-real-codex-home.md`: start the three tests with the fixture's private login shell, and
  qualify the promise in the harness's docs. PR 2.
- `mac-test-sweep-misses-private-tmp-hosts.md`: compare the resolved path as well, or the socket's unique file name as
  the product does, and add a test with a symlinked folder. PR 1.
- `two-stream-flood-test-writes-too-little.md`: write well over 64 KiB to each stream. PR 1.
- `default-launch-flag-test-misses-bypass.md`: add the three missing options to the list. PR 2.
- `structured-launch-test-never-restarts.md`: smallest, rename the test and correct its description and the module
  header; larger, restart real Muse, Grok and Antigravity sessions. PR 2 does the smallest.
- `reboot-retry-identity-unchecked.md`: keep the stranded session's id and require that the retry returns the same one.
  PR 3.
- `restart-annotation-test-never-records-exit.md`: record the second run's exit, then check both the listing and the
  stored outcome. PR 3.
- `reboot-launch-error-test-outdated.md`: correct the test's description and the two product comments to say what the
  order still buys. A test that fails when the order is wrong would be separate and larger. PR 3.
- `agent-host-sweep-test-races-process-exit.md`: wait a bounded time for the process to end instead of checking at once,
  and correct the test's description. PR 1.
- `permission-wire-word-test-skips-two.md`: loop over the full list of permissions. PR 2.
- `half-paste-tests-cancel-before-pump.md`: in the three tests, send a one-off marker through the pump and wait for it
  before cancelling. PR 4.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, both on 2026-12-24:

- "How much should be spent on faults in the maintainer's own tools?": "Fix what gives a wrong result, touches your own
  settings or gets stuck, drop the rest". This settles the first two outcomes above.
- "How much should be spent on tests that can't catch what they claim to?": "Fix the ones with an obvious repair that
  guard real behavior, drop the rest". This settles the other nine.

The planner's:

- **Compare the resolved path too, not the file name alone.** In the product the file name is 40 random bits. Tests give
  their sockets fixed names such as `h` and `aaaaaaaa`, so a match by name would let another test's process, or another
  agent's on the same machine, keep an unrelated directory and make the test of stale sockets flaky.
- **Rename the launch test instead of restarting three more agents.** The outcome offers both. Successful restarts with
  stored choices are covered end to end for Claude and Codex. For Muse, Grok and Antigravity no end-to-end test restarts
  a session with stored choices, and that gap stays. The larger option would need a reported conversation for each of
  the three.
- **The three Codex tests keep the harness's present launch settings** (`scopeless_seams()`), not the defaults the
  review file suggests, so that only the login shell changes.
- **Correct one more copy of the outdated claim**, in the description of the store test
  `record_boot_prefers_a_sentinel_override_over_interrupting_that_row`. It repeats what the two named comments say, and
  leaving it would contradict them.
- **Four PRs.** The permission-word test joins PR 2, the other tests of launch choices, because seven lines do not
  deserve a PR of their own. PR 3 likewise joins three small fixes by topic, restarts and reboots, across three test
  files.

## Implementation outline

Every PR has the type `test`. None needs a changelog fragment, since nothing a user could see changes. Bring each
changed test's docstring in line with what it checks.

For the repairs where a test passed for a reason that is easy to miss (the resolved socket path, the flood, the recorded
exit and the paste tests), show once that the test can fail: make the mistake it guards against in the working copy, run
that one test through `scripts/record-test-run.py`, see it fail there, and restore the code. Passing on each paste part
as it arrives serves all three paste tests. Never commit such a change. When a new assertion fails on unchanged code,
look for the reason and never loosen it. A product fault found that way is outside this plan and goes in the report.

### PR 1: `01-test-cleanup-tools`

**Resolved socket path** (`crates/farhelm-teststate/src/hosts.rs`). `confirm_gone` asks `serving_process` whether a
process of this user has a command line ending in `--socket <path>`. The supervisor resolves its state directory before
it starts hosts, and `/tmp` is a symlink on macOS, so the sweep's spelling never matches there.

- `serving_process` resolves the socket's parent directory once (`fs::canonicalize`, then the socket's file name, since
  the socket file itself may be missing) and accepts either spelling, in the Linux and in the macOS branch. When the
  parent does not exist, only the literal spelling is compared, as today. Any other failure to resolve is an `Err`,
  which makes `confirm_gone` keep the directory.
- Update the module docs and the function's docs, and the rule R-B7SE2 as given below.
- New test `a_process_serving_through_the_resolved_directory_keeps_the_socket`: a directory `real`, whose path the test
  resolves with `fs::canonicalize` before using it (on macOS the temporary directory itself lies behind a symlink, and a
  supervisor's hosts carry the fully resolved path), and a symlink `link` to it. A stand-in process runs
  `/bin/sh -c 'read _' host --socket <real>/<name>` with a piped stdin; `read` is a shell builtin, so the shell keeps
  its own command line and ends when killed or when stdin closes. Wait, bounded, until `serving_process` finds it under
  the `real` spelling; that is the premise. Leave a stale socket file by binding a listener and dropping it. Then
  `confirm_gone` on `<link>/<name>` with `stale` set is `Unconfirmed` and the file stays. Calling `confirm_gone`
  directly avoids the three-second window. The symlink makes the test meaningful on Linux too. Kill and reap the
  stand-in on every path, a failed assertion included. `StandIn` in `crates/farhelm-supervisor/src/hosts/process.rs` is
  the model for it.
- Not built: matching by file name, any signal to a process found this way, and a second check that the file goes once
  the process has ended, which `a_stale_socket_is_gone_and_removed_after_the_window` covers.

**Flood** (`crates/farhelm-teststate/src/process.rs`). In `bounds_stdout_and_stderr_floods`, have the shell loop print a
1 KiB chunk to stdout and then to stderr, 256 times, so 256 KiB to each. Make the chunk with `printf '%01024d' 0`. Whole
chunks matter: the runner's limits allow two seconds, too little for that many single bytes. A runner that reads one
stream to its end first now blocks the child and runs into its time limit, so the assertion on success fails. Do not
assert full byte counts, because the drain after the exit has its own budget. Say in the docstring why the amount must
exceed a pipe's capacity.

**Process end** (`crates/farhelm/tests/agent_host_entry.rs`). `the_test_state_sweep_ends_agent_hosts` asserts right
after `stop_hosts_within` returns that the process is gone. The sweep waits only for the end of the connection and for
the socket file to go (R-B7SE2); the process ends just after.

- Poll with `terminal_host_support::eventually` (ten seconds at most), including that module as the `terminal_host_*.rs`
  tests do, and correct the file header, which says the helpers are repeated instead of shared. The other repeated
  helpers stay.
- The docstring says what the sweep promises, and that the process ends within a bounded time afterwards. It also says
  that the sweep uses the terminal host's codec; it writes fixed bytes (R-B7SE2), so correct that sentence as well.
- Keep the immediate assertion that the socket file is gone.

### PR 2: `02-launch-choice-tests`

In `crates/farhelm/tests/e2e/structured_launches.rs` and `harness.rs`:

- **Codex folder.** The three tests (the renamed one below,
  `explicit_spawn_inheritance_relays_the_parents_stored_launch` and `restricted_raw_data_is_refused`) create the fixture
  first and then the harness, with
  `harness_with_seams(SupervisorTimeouts::default(), fixture.login_shell_seams(scopeless_seams()))`. `scopeless_seams()`
  is what `harness()` uses. `codex_profile_seams` in the same file is the precedent.
- Qualify the docs of `new_supervisor`, `with_private_codex_home` and `harness_with_seams`: the launch environment holds
  only until the login shell's startup files set `CODEX_HOME` again, so a test that starts a Codex session with a
  profile also needs `FakeHarness::login_shell_seams`, whose docs say who needs it.
- Not built: a check that some developer's startup files are ignored. To see the repair work, run one of the tests in
  the working copy with a login home whose profile exports another scratch folder as `CODEX_HOME`, never by changing
  real startup files or the environment of the test process.
- **Default options.** Add `--dangerously-skip-permissions`, `-m` and `--reasoning-effort` to the `matches!` list.
- **Name.** Rename `structured_launches_forward_to_ready_processes_and_survive_a_fresh_generation` to
  `structured_launches_forward_choices_and_refuse_restart_without_a_conversation`. Its docstring says that the choices
  reach the process and the stored session, that a choice left at its default adds no option of its own, and that
  Restart is refused while no conversation was reported (R-8J5JV). The module header says that a successful Restart is
  covered here for Codex only (`restart_onto_codex_thread`) and names `restart_with_resume.rs` and `wrapper_launch.rs`
  for Claude. Neither text claims that restarts of the other agents are covered elsewhere. No rule or other file cites
  the old name.

In `crates/farhelm-proto/src/launch.rs`, `permission_wire_words_match_serde` loops over `LaunchPermission::ALL`, which
adds Guarded and Custom (R-BCYZQ). `all_permissions_lists_every_variant_once` fails to compile when a permission is
added, which is the reminder to extend that list.

### PR 3: `03-restart-and-reboot-tests`

- **Same session after a reboot** (`crates/farhelm/tests/e2e/create_idempotency.rs`). In
  `a_reboot_does_not_turn_a_never_launched_intent_into_a_created_one`, keep the stored session's id before the retry and
  assert that the returned session has it, as `retry_after_a_crash_at` does. Rules: R-1F0W7, R-ZEPEX.
- **Recorded exit** (`crates/farhelm/tests/e2e/restart_under_concurrency.rs`). This harness has no background pass, so
  nothing records the second run's exit. In `stop_then_restart_then_natural_exit_carries_no_stale_annotation`, call
  `h.sup.reconcile_for_test()` after `wait_for_exit_code`, then assert the listing's annotation and, through
  `host_terminals::stored_outcome`, that the stored outcome is an exit with code 0 and no annotation.
  `host_terminals.rs` has this same sequence. The docstring says that a late report from the first run is covered by the
  store test `a_stale_generations_observation_is_dropped`, not here. Rule: R-ZKTPS.
- **What the order buys** (comments only). Three texts say that a session recorded as Interrupted can never be corrected
  later: the docstring of `a_reboot_never_interrupts_a_row_a_sentinel_already_claims_as_error`
  (`crates/farhelm/tests/e2e/launch_sentinel_error_status.rs`), the comment in `reload_sessions`
  (`crates/farhelm-supervisor/src/service/core.rs`) and the docs of `record_boot`
  (`crates/farhelm-supervisor/src/store.rs`), with the store test named under the planner's decisions as a fourth. A
  launch failure found later does correct it: for a terminal agent the same reload reads the launch failure again
  (`sentinel_could_still_apply`, and the store test
  `a_sentinel_reclassifies_a_row_already_recorded_as_inferred_exited_or_interrupted`), and for a directly integrated
  agent, whose rows that loop skips, the background observer does. What the order buys is that Error and the new boot id
  are written together. A crash cannot leave the session stored as Interrupted until a later startup or background pass
  reads the launch failure, and a directly integrated agent never lists as Interrupted between the reload and the first
  background pass. Confirm each of these statements against the code when writing the comments. The end-to-end test's
  docstring must also say that it checks the final status and would pass with the order reversed; try that once in the
  working copy before writing it down. Rules: R-158VX, R-NDD3T, R-RATX7.
- Not built: a test that fails when the order is wrong.

### PR 4: `04-unfinished-paste-tests`

In `crates/farhelm-supervisor/src/service/grid_stream/tests.rs`, `a_paste_past_the_backlog_writes_nothing` already sends
a marker through the attachment's pump and waits until the host has received it. Move those lines into a small helper
that takes the attachment, the test host, the marker byte and everything expected so far, and use it there and in:

- `a_paste_whose_last_part_never_arrives_writes_nothing`: marker `f` after the two parts, then `fafter` at the end.
- `a_takeover_writes_nothing_of_a_half_collected_paste`: marker through the old attachment before the new one starts,
  then `fa`.
- `broken_input_is_refused`: marker after the refused key, before the attachment ends, then `fafter`. A refused message
  leaves the pump running until the caller ends the attachment, so the marker still arrives.

If the parts were queued one by one, their bytes would arrive before the marker and the wait would fail. State this in
the helper's docstring. The helper stays in this test module. Rules: R-FV73M, R-JK0YV, R-CR6XP, R-25WX5; they keep
citing these tests under the same names.

## PR stack

| # | Bookmark                      | Findings                                                                                                                                                                  | Rough size | Rule files edited     |
| - | ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | --------------------- |
| 1 | `01-test-cleanup-tools`       | `mac-test-sweep-misses-private-tmp-hosts`, `two-stream-flood-test-writes-too-little`, `agent-host-sweep-test-races-process-exit`                                          | 65 lines   | `crates/INTERNALS.md` |
| 2 | `02-launch-choice-tests`      | `trailing-e2e-codex-tests-leak-real-codex-home`, `default-launch-flag-test-misses-bypass`, `structured-launch-test-never-restarts`, `permission-wire-word-test-skips-two` | 60 lines   | none                  |
| 3 | `03-restart-and-reboot-tests` | `reboot-retry-identity-unchecked`, `restart-annotation-test-never-records-exit`, `reboot-launch-error-test-outdated`                                                      | 60 lines   | none                  |
| 4 | `04-unfinished-paste-tests`   | `half-paste-tests-cancel-before-pump`                                                                                                                                     | 30 lines   | none                  |

The PRs do not depend on each other.

## Dependencies

None.

Shared text only, where whichever plan lands second rebases:

- `tests-supervisor-sessions`: other tests in `structured_launches.rs`, `restart_under_concurrency.rs` and
  `launch_sentinel_error_status.rs`. It may also use `reconcile_for_test` for exits that nothing records.
- `tests-supervisor-stops` and `tests-end-to-end`: `grid_stream/tests.rs`, `create_idempotency.rs`, `harness.rs` and
  `farhelm-teststate`.
- `tests-real-agents` and `tests-protocol-and-hosts`: `structured_launches.rs` and the agent host tests.
- `hosts-reconnect-with-reasons`: adds tests to `grid_stream/tests.rs`.
- `restart-finds-the-conversation`, `failed-restart-keeps-conversation`, `agents-start-behind-wrappers` and
  `status-follows-the-agent` change restarts, launches and status, but not what these tests check. If one of them has
  changed such behavior when this plan runs, the test follows the rule as it then stands.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-restart-and-launch`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-restart-and-launch`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-restart-and-launch/<nn>-<short-name>`. Never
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
`farhelm-plan-tests-restart-and-launch-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-B7SE2: the sweep keeps a directory it cannot confirm, waits three seconds of refusals, and sends fixed bytes.
- R-JZ3D1, R-AZJV7: test tools may recognize their own processes by a path in the command line, and what they may assume
  about a process number they recorded.
- R-HQRVS, R-BXHPM: the product's own search stays as it is, by file name, and never signals on such a match.
- R-B3W16, R-6Z86Z, R-QKWRB: a host's command line ends in `--socket <path>`, which the sweep's search relies on;
  version 1's lifecycle frames; how a host ends.
- R-1W173, R-TPVZ8, R-A91E5: tests keep the one stand-in agent and real terminal hosts.
- R-WKWRY: Clippy stays clean.
- R-48XTJ: no comparison of individual agents in shared code; the list of options stays one list for all.
- R-T7RS3, R-JNRYZ, R-R2YMX: a Codex launch asks the program for its home and writes the profile there, so the fixture's
  Codex must see a private one.
- R-8J5JV, R-S249S: Restart is refused without a reported conversation.
- R-65SFS: an omitted model or effort adds no option, which the extended list in the renamed test checks.
- R-RS4TZ, R-N7W3Q: the two spawn tests keep every assertion about who asks and which launch is relayed.
- R-BCYZQ: the six permission words, whose two cited tests keep their names.
- R-1F0W7, R-ZEPEX: a retry relaunches the pending create from its stored row and returns that session.
- R-ZKTPS, R-CZ0W6: a stop is an annotated exit; a natural exit keeps its code.
- R-158VX, R-NDD3T, R-HWJTJ, R-20VZQ, R-RATX7: a launch that never started shows Error, also while a stop is pending;
  Interrupted is a lost-track state.
- R-FV73M, R-JK0YV, R-CR6XP, R-25WX5: a paste is written whole or not at all, and the pump ends with the attachment.

### Must change

**R-B7SE2**, `crates/INTERNALS.md`, PR 1. A routine edit of a rule about test tools; follows from the outcome. The
summary line stays:

> R-B7SE2: `farhelm-teststate` ends the terminal and agent hosts of owned run directories with version 1's lifecycle
> frames as fixed bytes, and keeps a directory it cannot confirm (refusal window and which suites use it in detail).

Current text in the detail:

> A socket that only refuses connections counts as left by a killed host after three seconds of refusals, never sooner,
> and then only when no process of the same user still serves that socket by its command line. The e2e fixtures and the
> supervisor's own unit tests keep their state in such directories.

Proposed:

> A socket that only refuses connections counts as left by a killed host after three seconds of refusals, never sooner,
> and then only when no process of the same user still serves that socket by its command line. The command line may name
> the socket's directory as the sweep found it or with its symlinks resolved: a supervisor resolves its state directory
> before it starts hosts, and `/tmp` is a symlink on macOS. The e2e fixtures and the supervisor's own unit tests keep
> their state in such directories.

Current coverage text:

> Coverage: the tests pin ending a host, the refusal window, keeping the socket on brief refusals, finding sockets in
> both directories, and the sweep ending a real agent host; which suites use owned run directories is review.

Proposed:

> Coverage: the tests pin ending a host, the refusal window, keeping the socket on brief refusals and while a process
> serves it under its resolved directory, finding sockets in both directories, and the sweep ending a real agent host;
> which suites use owned run directories is review.

`enforced_by` gains
`test:crates/farhelm-teststate/src/hosts.rs::a_process_serving_through_the_resolved_directory_keeps_the_socket`.

### Concerns

- R-3BX7G, supervisor wire: no. No message, field or protocol number changes; the change in the protocol crate is in a
  test.
- R-6D400, terminal and agent host wire: no. The sweep sends the same bytes.
- R-RDJKN, release site and web: no.
- R-ZM4W8, persisted state: no. Only comments change in the store.
- R-QMPWJ, running sessions: no.
- R-C5698, installer and updater layout: no.
- What an older or newer component sees: no change.
- What survives a restart: no change.
- Installer, updater, Mac app bundle or release site: no.
- Command line or an agent's terminal: no.
- Outbound connection, credential, trust or destructive action: no in the product. The test sweep deletes a directory in
  fewer cases than before.
- A branch per agent or provider: no.

## Release note

No release note needed.
