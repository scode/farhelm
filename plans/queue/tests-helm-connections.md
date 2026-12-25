# Tests: the helm's connections

Nothing changes in how Farhelm behaves. Twelve checks around the app's connection to its helm, the helm's connections to
hosts, sign-in, tunnels, uploads and alerts start catching the faults they were written for, so a later change is less
likely to break those parts unnoticed.

## Goal

For each of these, a test fails when the protection is taken away. The product itself is not changed.

- The app never follows a redirect while it sends a file, so neither the file nor its sign-in secret goes elsewhere.
- A configuration export that cannot be put in place reports the error, leaves what was there alone and leaves no
  partial file, which could hold credentials, in the folder.
- The app and a real helm agree on SSH sign-in questions, SSH sign-in results, custom agents, and exporting, inspecting
  and importing a configuration. A list added to the live updates later stops the test that compares them from compiling
  until someone names it there.
- The stand-in terminal that the app's tests use reports the end of old output once per attachment, as the real one
  does.
- An agent's approved request to open a web page through a tunnel is refused when the host has reconnected since: no
  tunnel appears and no browser opens.
- An uploaded file's name reaches the host unchanged, also when it holds a space or an accented letter.
- An SSH sign-in question and a finished SSH sign-in reach the app complete, and the finished one under the id of its
  own attempt.
- The rule about a host's state and connection says which part a test checks and which part rests on review.
- A host that was removed, set aside or shut down is not contacted again, and a stopped container is not started again,
  over a stretch of time in which a wrong attempt would happen.
- A leftover "Sign-in needed" mark on a host that is not waiting for sign-in is cleared by its next connection attempt,
  without a press of Retry.
- A session that needed the user only for an instant sends no phone alert, checked after alerts have taken their
  starting picture.
- An agent's ordinary create gets the long wait that allows a sandbox to be built.

## Outcomes

- `transfer-redirect-test-lacks-location.md`, `fix code`, PR 1. Answer with a redirect whose target is a second stub
  server, and assert that the second one never gets a connection. About 30 lines.
- `export-write-failure-cleanup-untested.md`, `fix code`, PR 1. Export a valid body to a destination that is a non-empty
  directory, so the final rename fails, and assert the error, the untouched directory and no leftover file. About 35
  lines.
- `fake-terminal-repeats-replay-complete.md`, `fix code`, PR 2. Make the stand-in ignore a marker once the replay has
  ended, as the real stream does, and add a repeated and a late marker to the parity script. About 20 lines.
- `real-helm-tests-skip-collections-and-config.md`, `fix code`, PR 3. Add the three lists, through an exhaustive match
  so a new one has to be added, and one export, inspect and import round trip against the real helm. About 100 lines.
- `status-pair-test-single-threaded.md`, `fix spec`, PR 4. The governing rule says that the single-snapshot property is
  held by review. No code change.
- `no-further-dial-tests-look-too-early.md`, `fix code`, PR 4. Replace each clock jump and single yield with a
  paused-clock sleep over the window. About 35 lines.
- `stale-sign-in-freeze-repair-untested.md`, `fix code`, PR 4. Reconnect by dropping the test's connections instead of
  pressing Retry. About 8 lines.
- `tunnel-origin-binding-untested.md`, `fix code`, PR 5. Hold the request, reconnect the same host and session, then
  expect the conflict refusal with no tunnel and no browser opened. About 80 lines.
- `ssh-sign-in-collections-round-trip-untested.md`, `fix code`, PR 6. Add one sign-in question and one completion to the
  existing round-trip test. About 40 lines.
- `upload-filename-forwarding-untested.md`, `fix code`, PR 7. Check the received name in the successful-upload test,
  using a name that needs encoding. About 5 lines.
- `flicker-alert-test-uses-quiet-baseline.md`, `fix code`, PR 8. Complete one refresh before the first change. About 3
  lines.
- `environment-launch-wait-untested-for-create.md`, `fix code`, PR 9. Add the ordinary create to the test's positive
  cases. About 15 lines. The entry calls a relay test with a short wait optional.

No entry sets a hard limit on lines; the counts are estimates. The entries in `TRIAGE_OUTCOMES.md` under these headings
hold the decisions in full and are binding.

## Decisions already made

The maintainer decided:

- Tests with an obvious repair that guard real behavior are fixed; tests that need new machinery, repeat another test or
  guard something trivial are dropped (2026-12-24, one answer for all twelve). So every fix here extends an existing
  test or its helpers.
- For the state and connection pair, the rule says that review holds the property. The alternative, a test that samples
  from several threads and catches the fault only sometimes, is not built.

The planner chose:

- **The stand-in terminal is changed, not only its tests.** Its outcome asks for that. It is compiled for tests only.
- **The idle case gets no test here.** The real stream ends a quiet replay by a timer over real sockets, so a marker
  sent after it would race that timer in the parity script. The outcome does not ask for it, both ends set the flag that
  the repair reads, and `crates/farhelm-helm-client/src/terminal/tests/catch_up.rs` covers the real side.
- **The configuration round trip runs on a helm whose own host has a recorded identity.** `config-transfer-is-safe`
  makes import refuse without one, and the helm in these tests has no supervisor to report it. The test records it in
  the store before the helm starts, which needs only functions that are already public.
- **The finished sign-in goes through the live update's own reader, not through the route.** The helm that the test uses
  has no sign-in service, so serving one would need new test-only code in three files, which the maintainer's answer
  speaks against. The test passes a finished sign-in to the function that production uses to split a served list into
  keyed entries. That checks the key, which the finding is about, and the format. The name of the served field is
  already pinned by `the_snapshot_on_open_holds_every_collection_as_served`, and tests in `provisioning.rs` read
  finished sign-ins from the real route.
- **The optional relay test for create is not built.** It costs about 50 lines, and the case added to the existing test
  covers the classification that the finding is about.
- **Only fixes in the same code share a PR.** The transfer tests share a file, and so do the host connection tests.
  Every other fix has its own PR, also the smallest ones, because the maintainer allowed sharing only for the same code.
- **The comment above the state-pair test is corrected with the rule.** It claims "EVERY instant", which the new rule
  text denies. It cites R-VDBMV for the guarantee and explains only what the test can see. Only the comment changes.

## Implementation outline

Each changed test is shown once to fail with its protection removed locally, and the log records it. That edit is never
committed. When a test then still passes, the repair is wrong, not finished.

If a repaired test fails on unchanged product code, it has found a real fault. That is not fixed inside this plan: the
fix is outside the agreed scope, so that outcome is a block.

### PR 1: client transfers

`crates/farhelm-helm-client/src/transfers/tests.rs`:

- Redirect. Add a `Script` variant that answers 302 with a given `Location`, and point it at a second `Stub` that
  answers 200 with a valid upload answer. A followed redirect then gets its answer at once and the upload succeeds,
  which fails the test without a wait. Assert that the upload is `Refused` with 302 and an unknown outcome
  (`UploadOutcome::Unknown`), and that the second stub got no connection. Take the 302 case and the redirect claim out
  of `a_refusal_carries_the_helms_status_and_words`: its answer has no `Location`, so it proves nothing. Its 4xx and 5xx
  cases stay. The protection is `redirect::Policy::none()` in `serve` in `transfers.rs`.
- Export. Next to `a_failed_export_leaves_the_destination_alone` add
  `an_export_that_cannot_be_put_in_place_leaves_nothing_behind`: a valid body, a destination that is a directory with
  one file in it. Assert the error, the directory and its file unchanged, and `entries` of the parent listing only the
  directory. The protection is the `remove_file` in `write_private_atomically`. `config-transfer-is-safe` gives a failed
  save its own error; assert that one, not the general file error. Add the test to `enforced_by` of R-BX66A.

### PR 2: the stand-in terminal

`crates/farhelm-helm-client/src/fake/terminal.rs` and `src/terminal/tests/parity.rs`:

- `replay_complete` calls `require_socket` and `go_live` as today, then returns when `replay_ended` is set. The check
  comes after `go_live`, which clears the flag for a new attachment: before it, the first marker of every reattachment
  would be lost. The call still panics without a socket. Its doc says why.
- In `script()`, after the first attachment's `ReplayComplete`, add a second `ReplayComplete`, an `Output`, a late
  `ReplayComplete` and another `Output`. Both markers must give no event on either side. The output that follows each
  one on the same socket makes an extra event show as a difference at a fixed place, without a wait. State this beside
  the steps.
- Run the GUI tests that use the stand-in. One that relied on a second marker checked something that cannot happen, and
  is corrected here.

### PR 3: the client against a real helm

`crates/farhelm-helm-client/tests/real_helm.rs`:

- `a_command_s_changes_are_applied_before_its_reply_resolves` lists 10 of 13 collections. Add `SshQuestions`,
  `SshSignInCompletions` and `CustomAgents`. Beside the list, a `match` over `Collection` without a `_` arm makes a new
  variant a compile error, with a comment that says to extend the list as well. Correct "all ten" in the doc.
- New test `a_configuration_survives_export_inspection_and_import`, on one helm: save a launch template through the
  channel, export without credentials or tunnels, delete the template, inspect the file (one template, no blockers,
  matching versions), import it with the digest from the inspection, and wait until the template is back in the pushed
  templates with the same prompt. No SSH host is added, because the helm would dial it.
- `Helm::start` gets a sibling that takes a prepared state directory. The round trip creates that directory with mode
  0700, opens `farhelm_helm::store::HelmStore` on `helm.db` there, records an identity for the one existing row with
  `record_first_contact` and `DialedAs::of`, asserts that it was recorded, and drops the store before the helm starts.
  The local host stays unreachable, which import allows.
- Correct the descriptions at the top of this file and in `transfers/tests.rs` that say what the real-helm tests cover.

Not built: a helm with a supervisor, or a bundle with credentials.

### PR 4: the helm's host connections

`crates/farhelm-helm/src/manager.rs`, tests only, and `crates/farhelm-helm/src/manager/CONTRACT.md`:

- **No further dial.** Each of these moves the paused clock with `advance`, yields once and looks. A timed attempt first
  reads its row on a blocking thread, so the look comes before the dial. A paused-clock `sleep` over the same span lets
  the blocking read and the dial finish, because the clock does not move by itself while a blocking task runs. Replace
  the pair in `an_identity_mismatch_freezes_the_host_and_writes_nothing`,
  `a_frozen_duplicate_never_dials_again_on_its_own`,
  `sync_registry_starts_and_stops_the_actors_work_not_just_their_entries`,
  `dropping_the_manager_stops_every_actor_and_closes_its_connections`,
  `a_panicking_actor_is_retired_rather_than_left_claiming_its_host` (also assert that the host is still retired at the
  end), `a_shutdown_beats_a_reconciliation_that_is_already_running`, and at the end of
  `attach_retry_connects_when_the_host_comes_back_mid_ladder`.
- The spans stay as they are: each covers at least two `REPROBE_INTERVAL`s. Use one small helper that holds the sleep,
  the explanation and the `// sleep-ok:` note, so it is written once. `a_held_connection_dials_nothing_until_released`
  already does this and is the model. Leave every `advance` alone that moves the clock to an event the test then waits
  for.
- **No further start.** `stopped_container_waits_for_its_place_connection_before_starting` and
  `stopped_autostart_is_owned_once_and_retains_failure_across_unanswered_reads` count starts at the moment the state
  appears. Put the same window before the counts that claim "exactly one" and "status retries cannot become start
  retries". The host's actor reads the status again every `REPROBE_INTERVAL`, and each such read is the chance for a
  wrong start, so also assert that the scripted provider was asked again within the window.
  `containers-leave-nothing-behind` rewrites the first test so that the start no longer waits for the container host's
  supervisor; keep its version and add the window to it. That also removes the count "another Stopped observation cannot
  bypass the place gate", which the finding names as unsound. If any count that claims that no start happens is left on
  `main`, put the window before it too: a start wrongly made there is the only one of its stop, so a later count of one
  would still pass.
- **The saved sign-in mark.** In `a_stale_persisted_freeze_is_cleared_on_the_next_pass`, `retry_now` clears the mark by
  itself, so the repair has nothing to do. Close the connection with `kill_connections` on the scripted transport, wait
  for one more dial, then wait for the mark to be gone. Correct the doc, which speaks of a pass that a retry starts. The
  protection is `lift_stale_sign_in_freeze`.
- **The rule.** Change R-VDBMV as listed under "Must change". The comment above
  `the_status_pair_is_coherent_across_a_transition` cites it and says only what this test can see: it samples on one
  thread, so it catches a wrong pair only when that pair is left published across an await.

Run `scripts/check-test-sleeps.py` as `docs/test-sleep-check.md` describes.

### PR 5: a tunnel request belongs to its connection

`crates/farhelm-helm/src/tunnels.rs`, a sibling of
`agent_origin_cannot_follow_session_reassignment_while_waiting_for_admission`, which only ever gets "not found":

- `FleetBuilder` with one SSH host that lists the session, tunnel consent given, and an opener that counts its calls.
- Take the origin from the live connection. Hold `state.tunnels.mutation`, poll the request once and see it waiting.
- Note the host's incarnation, close its connection with `kill_connection`, and wait with `await_refreshed_after`.
- Assert the premise: the session is routable again, on the same host, with a different connection id. Without it, the
  test could pass on "not found" again.
- Release the lock. Expect `ErrorKind::Conflict`, no tunnel for the session, and no opener call.

The protection is the comparison of host and connection in `open_from`. Assert the refusal's text too, since `open_from`
has other conflicts. Name the test `agent_origin_cannot_follow_a_reconnect_while_waiting_for_admission` and add it to
`enforced_by` of R-GR4N4.

### PR 6: SSH sign-in in the live updates

`crates/farhelm-helm/src/ui_channel_tests.rs`, `every_pushed_collection_round_trips_through_its_proto_type`:

- Question: open one through `harness.state.ssh_questions`, as `ssh_answers_reach_only_the_waiting_attempt` does, with
  every optional field set, also the link that `ssh-sign-in-completes` adds. Read `/api/ssh-questions` and round-trip
  the entry.
- Completion: build a failed `SshSignInCompletion` with a made-up reason, which covers every field. Wrap it as the route
  does (`{"completions": [...]}`) and pass it to the `split` of the `SshSignInCompletions` entry in
  `production_collections()`. Assert exactly one entry, filed under the attempt id, and round-trip its value. With a
  wrong key, `split` fails or files the entry elsewhere.
- Correct the test's doc, which says that keys need no check: a key that names no field of the entry makes the whole
  list unavailable in the app, but only once it holds an entry.

Not built: a sign-in service in the test helm, or a real SSH process.

### PR 7: an uploaded file's name

- `crates/farhelm-helm/src/uploads.rs`, `upload_attachment_happy_path_streams_chunks_and_returns_the_path`: use a name
  with a space and an accented letter, percent-encoded in the request, and assert the decoded `filename` in the
  `BeginUpload` that the scripted supervisor receives.

### PR 8: the alert test's starting picture

- `crates/farhelm-helm/src/ntfy_tests.rs`, `manager_observations_settle_without_flicker_or_unknown_alerts`: call
  `refresh_to_completion` once between turning alerts on and the first change to waiting. The first look after turning
  alerts on is only a starting picture and never alerts (R-VVY0N, R-5NC2X), so today the wait the test makes is part of
  it. Say so in a comment, as the neighboring test does.

### PR 9: the wait for an ordinary create

- `crates/farhelm-proto/src/lib.rs`, `create_environment_has_its_own_tag_and_the_launch_wait`: assert that an ordinary
  `AgentVerb::Create` answers true for `may_launch_environment`.

### Uncertain

- Everything here was read, not run. That each repaired test fails without its protection is shown when it is built.

## PR stack

| # | Bookmark                    | Findings                                                                                                           | Rough size | Rule files edited                                              |
| - | --------------------------- | ------------------------------------------------------------------------------------------------------------------ | ---------- | -------------------------------------------------------------- |
| 1 | `transfer-failures`         | `transfer-redirect-test-lacks-location`, `export-write-failure-cleanup-untested`                                   | 65         | `crates/farhelm-helm-client/CONTRACT.md` (`enforced_by`)       |
| 2 | `stand-in-replay-end`       | `fake-terminal-repeats-replay-complete`                                                                            | 20         | none                                                           |
| 3 | `real-helm-coverage`        | `real-helm-tests-skip-collections-and-config`                                                                      | 110        | none                                                           |
| 4 | `no-dial-windows`           | `status-pair-test-single-threaded`, `no-further-dial-tests-look-too-early`, `stale-sign-in-freeze-repair-untested` | 55         | `crates/farhelm-helm/src/manager/CONTRACT.md`                  |
| 5 | `tunnel-connection-binding` | `tunnel-origin-binding-untested`                                                                                   | 80         | `crates/farhelm-helm/src/sessions/CONTRACT.md` (`enforced_by`) |
| 6 | `sign-in-round-trip`        | `ssh-sign-in-collections-round-trip-untested`                                                                      | 40         | none                                                           |
| 7 | `upload-name-check`         | `upload-filename-forwarding-untested`                                                                              | 5          | none                                                           |
| 8 | `flicker-alert-baseline`    | `flicker-alert-test-uses-quiet-baseline`                                                                           | 3          | none                                                           |
| 9 | `create-launch-wait`        | `environment-launch-wait-untested-for-create`                                                                      | 15         | none                                                           |

No PR needs a changelog fragment: the titles are `test:`, and nothing changes for users.

## Dependencies

- `config-transfer-is-safe`: it decides when an import is refused and which error a failed save gives. PR 1's export
  test and PR 3's round trip check both.
- `ssh-sign-in-completes`: it adds a field to the sign-in question that PR 6 round-trips.
- `containers-leave-nothing-behind`: it changes when a stopped container is started, which two tests in PR 4 check, and
  rewrites one of them.

Shared text only, in either order:

- `hosts-reconnect-with-reasons`: the stand-in terminal, its parity script, and tests in `manager.rs`.
- `host-commands-do-not-wait`: the opener in `tunnels.rs`, and `manager.rs`.
- `files-arrive-whole`: `uploads.rs`, `transfers.rs` and its tests.
- `replies-match-session-changes`: `uploads.rs` and tests in `tunnels.rs`.
- `status-follows-the-agent`: the alert code whose test PR 8 repairs.
- `launch-answers-tell-the-truth`, `template-editor-refuses-bad-values`: `ui_channel_tests.rs`.
- `direct-agent-antigravity-questions`: the stand-in terminal.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-helm-connections`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-helm-connections`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-helm-connections/<nn>-<short-name>`. Never mark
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
`farhelm-plan-tests-helm-connections-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-BX66A: an export that fails removes its private temporary file and leaves the destination as it was.
- R-GTD84: a bundle may hold credentials unencrypted; the round trip exports none.
- R-D49ES: an import carries the digest that its inspection reported.
- R-NBRS5: file transfers do not use the UI channel's command path.
- R-GR4N4: an agent's tunnel approval counts only for the host and connection that asked.
- R-N6T5H: the tunnel gate orders the creation of listeners; the test holds it only for the waiting request.
- R-SHJD9, R-ZE775: which lists are pushed, and the key of each entry.
- R-9AFPY: SSH answers are not logged; the sign-in tests use made-up text and print no reason.
- R-SKZ9H, R-VHDXM: a set-aside host and a retired one keep their own states; a retired one has no client.
- R-2K0SM: no timer revives a retired host; Retry does.
- R-Y54PP: identity-mismatch, duplicate, ownership refusal and sign-in needed are never dialed again on a timer.
- R-W3F3H: an identity mismatch writes nothing.
- R-VW8GB, R-0H7FC: after shutdown no connection actor runs, and a late registry sync adds none.
- R-542A7, R-DG7E9: the retry waits, the 45-second re-probe and the fresh window after a lost connection stay as they
  are; only the tests' windows change.
- R-VDBMV: a client exists exactly while the state is connected, read in one borrow.
- R-MX1T3, R-K0SBY: a sign-in that failed after a question waits for an explicit retry, also after a restart.
- R-3B3G0, R-JXX48: a stopped container is started automatically once per stop, as `containers-leave-nothing-behind`
  leaves the condition.
- R-VVY0N, R-5NC2X, R-XZV0T, R-JT5RA, R-DR9YC: waiting alerts come from fresh accepted listings, the first look after
  alerts are turned on or after a reconnect never sends one, and tests alert only through the loopback client.
- R-5M4P1: one alert per waiting spell, after 3 seconds of waiting.
- R-J2P84, R-VG710: a create that may build an environment gets the thirty-minute wait.
- R-EKDXV, R-632BV: a failed upload is its own visible outcome, and one whose outcome is unknown is not reported as
  unpublished.
- R-VJ8GN, R-89PE4: the client sends no `Origin`, and the real-helm tests run the helm through `run_embedded` with the
  credential it returns. The tests that these rules cite keep their names.
- R-GTBE3, R-HJEGZ: the stand-in keeps the real stream's rules for each attachment.
- R-TV26A, R-DRTZS, R-CC2S1: import checks the confirmed digest first, refuses while other work is in flight, and keeps
  this machine's own host identity.
- R-YQD2C, R-YDKKK, R-XQSR9: the configuration routes, what a bundle holds and what an import replaces.
- R-S5F87, R-JPS6M, R-FMHRZ, R-FXRS8, R-2CQ24: an identity is recorded over an empty one, on the one local row, together
  with the configuration it was dialed under, the test's store is closed before the helm takes the directory, and that
  directory is private.
- R-5MTN3, R-X423Y, R-07KG1, R-C3KTG, R-9ET1B: shared types exist once, in the proto crate, and only the client crate's
  tests use the helm crate.

### Must change

- R-VDBMV, `crates/farhelm-helm/src/manager/CONTRACT.md`, PR 4. Follows from the outcome. The behavior it demands stays
  the same.
  - Summary, unchanged:

    > - R-VDBMV: A host's state and its live client are read together, from one borrow; a client exists exactly while
    >   the state is connected.

  - Current detail:

    > ### R-VDBMV: State and client are read together
    >
    > The pair comes from one borrow of the actor's published status, and session routing is built on the invariant:
    > routing reads the host's state and its live connection from that single borrow.
    >
    > Why: two separate reads straddling a transition would let a caller refuse an operation against a host that is up,
    > or route one onto a connection that is already gone (a fresh connected state paired with a dead connection).
    >
    > enforced_by: test:crates/farhelm-helm/src/manager.rs::the_status_pair_is_coherent_across_a_transition

  - Proposed detail:

    > ### R-VDBMV: State and client are read together
    >
    > The pair comes from one borrow of the actor's published status, and session routing is built on the invariant:
    > routing reads the host's state and its live connection from that single borrow.
    >
    > Why: two separate reads straddling a transition would let a caller refuse an operation against a host that is up,
    > or route one onto a connection that is already gone (a fresh connected state paired with a dead connection).
    >
    > Coverage: the test samples on one thread, so it catches a wrong pair only when the pair is left published while
    > the actor waits. That the pair is published in one update and read in one borrow is held by review.
    >
    > enforced_by: test:crates/farhelm-helm/src/manager.rs::the_status_pair_is_coherent_across_a_transition, review

- R-BX66A, `crates/farhelm-helm-client/CONTRACT.md`, PR 1. Follows from the outcome. Only `enforced_by` gains
  `test:crates/farhelm-helm-client/src/transfers/tests.rs::an_export_that_cannot_be_put_in_place_leaves_nothing_behind`.
- R-GR4N4, `crates/farhelm-helm/src/sessions/CONTRACT.md`, PR 5. Follows from the outcome. Only `enforced_by` gains
  `test:crates/farhelm-helm/src/tunnels.rs::agent_origin_cannot_follow_a_reconnect_while_waiting_for_admission`. What
  the rule allows does not change.

### Concerns

- R-3BX7G, supervisor wire: no. `crates/farhelm-proto/src/lib.rs` changes only inside a test.
- R-6D400, terminal and agent host wire: no. The stand-in terminal plays the app's side in tests.
- R-RDJKN, release site and web: no. Nothing that is fetched changes.
- R-ZM4W8, persisted state: no. A test writes a database in its own temporary directory through existing functions.
- R-QMPWJ, running sessions: no. No product path changes.
- R-C5698, installer and updater layout: no.

The path-independent checklist:

- What an older or newer component sees: no. No message, version, stored row or default changes.
- What survives a restart, or what a running session needs after an update: no.
- The installer's or updater's layout, the Mac bundle, the release site: no.
- The commands agents are taught, or what an agent sees in its terminal: no. One classification of an agent command gets
  a further test.
- An outbound connection, a credential flow, a trust decision or a destructive action: no. The tests use loopback stubs
  and scripted hosts, and two of them check existing guards.
- A per-harness or per-provider branch: no.

## Release note

No release note needed.
