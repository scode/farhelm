# Tests: whole-system runs

Nothing changes for someone using Farhelm. Tests that run a real supervisor, real terminals and scripted agents could
miss the mistake they are named after; this plan makes them able to catch it, and removes a fake agent nothing runs.

## Goal

Each of the first ten bullets names a mistake that must make a test fail afterwards. The product behaves the same before
and after.

- **Uploads.** The log of an upload that Farhelm aborted loses its session, transfer, channel or byte counts, or a log
  line of a transfer contains the file's data.
- **Agent requests.** A request made in another session's name is refused, but still reaches the app first.
- **Relay channels.** A channel number used by a cancelled network relay is accepted again for a terminal or a file.
- **Typing in a tab.** What is typed into a tab also arrives in the agent's terminal.
- **Deleting while a tab opens or closes.** Delete leaves a terminal's host process running.
- **A viewer that lost the session.** Its typing still reaches the terminal, its answer still reaches the agent, or its
  window size still changes the terminal of the viewer that took over.
- **Stop and Delete.** They end the agent but leave its child processes running.
- **Failed start.** A login shell that fails before the agent starts is recorded as something other than an error.
- **An agent below another tab.** Stop spares a process of this session because it carries a tab label from outside.
- **Shell tabs.** A new tab's shell inherits the label that marks a process as the agent's.

And two more things hold:

- Running the supervisor's and the helm's unit tests with tracing on leaves no trace storage occupied by a child process
  that replaced itself, exited early or was killed.
- The unused fake agent that acted out the whole agent-request chain is gone, with the rule that described tests using
  it.

## Outcomes

No entry states a size gate. The line counts are the entries' estimates.

- `launch-test-helpers-leave-trace-slots.md` (`fix code`): remove the trace directory variable in the launchers, or use
  the plain test attribute for the child tests. About 15 lines. PR 1.
- `upload-abort-log-untested.md` (`fix code`): add a third transfer that sends more bytes than declared, check the abort
  line's fields and the channel on the published line, and run the content check over all captured events. About 35
  lines. PR 2.
- `impersonation-test-ignores-forwarding.md` (`fix code`): keep the scripted handler and assert that it was never asked,
  also for a request that changes something. About 15 lines. PR 2.
- `cancelled-relay-channel-test-masks-reuse.md` (`fix code`): also check the refusal's message, which names the relay.
  About 10 lines. PR 2.
- `tab-input-duplicate-delivery-test-gap.md` (`fix code`): also check that the agent's transcript lacks the command as
  it was typed. About 5 lines. PR 2.
- `tab-delete-race-tests-miss-hosts.md` (`fix code`): in both races, also wait until no host process of the state
  directory is left, and require the refusal kind of the losing open. About 20 lines. PR 2.
- `displaced-client-input-test-gap.md` (`fix code`): in the supervisor's suite, let a raw peer that lost a takeover send
  typing on the same connection and on another one, and require that the terminal receives nothing; the same for a
  directly integrated agent; correct the three tests' docs. About 110 lines. PR 3.
- `displaced-client-resize-test-gap.md` (`fix spec+code`, R-0BN45): send the late resize from that raw peer and cite the
  new test in the rule, whose text states the behavior already. About 45 lines. PR 4.
- `process-tree-tests-pass-on-hangup.md` (`fix code`): make the fixture's child ignore the hangup, which strengthens all
  three tests at once, and correct their docs. About 20 lines. PR 5.
- `startup-failure-excerpt-check-inert.md` (`fix code`): run a listing or reconcile before the second check and require
  that the listed and the stored status are still the error. About 12 lines. PR 5.
- `tab-marker-scrub-untested.md` (`fix spec+code`, R-17VA6): in the forwarder test, set the agent label in the child's
  environment and have the stand-in shell report it as unset; cite that test and the unit test in `launch.rs` instead of
  the two helper tests. About 15 lines. PR 5.
- `ambient-tab-marker-test-inert.md` (`fix code`): give the existing decoy process this session's agent label plus a
  foreign tab label, require Stop to end it, and correct the docs of both tests. About 45 lines. PR 6.
- `agent-relay-fixture-unused.md` (`fix spec+code`, R-1W173): remove the `agent-relay` script with its helpers, and the
  rule. About 380 lines, mostly deletion. PR 7.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer, on 2026-12-24:

- Tests that can't catch what they claim to: "Fix the ones with an obvious repair that guard real behavior, drop the
  rest". Dropped are those that need new test machinery, repeat another test, or guard something trivial.
- Test helpers that leave trace storage behind: "Fix what gives a wrong result, touches your own settings or gets stuck,
  drop the rest".
- Rules that no longer say what is true: "Correct them all". The triage outcome applies that to the unused fake agent by
  removing the script and R-1W173. It names an end-to-end test that drives the script as the alternative.

Choices of the planner:

- **The four child tests in `launch.rs` get the plain test attribute.** The outcome allows either. The attribute sits in
  one place per child and also covers launchers added later; the variable would have to be removed in six launchers. The
  test in the helm is parent and child in one function, so there the variable is removed instead.
- **The late-input tests live in the supervisor's unit suite and use its raw peers.** The end-to-end client refuses to
  send on a channel it was detached from, so it can't produce the late frame. The raw peers can, without new machinery.
- **Late input is proven absent by order, not by waiting.** Each test first makes a round trip on the losing viewer's
  connection, which shows that the late frame was handled, then lets the winner act and compares the exact result.
- **The end-to-end tests of a displaced viewer stay**, with corrected docs. They show what the losing client does.
- **The end-to-end resize test leaves R-0BN45's list of tests.** It passes without the check, so citing it would claim
  too much.
- **Tests that relied on a hangup to clean up get the existing cleanup guard.** Once the grandchild ignores the hangup,
  a failed test would otherwise leave it running for an hour.
- **`agent-relay` goes alone.** Other scripts of the fake agent, also unused ones, are outside the outcome.
- **No test is renamed**, so the rules that cite them stay true.
- **PR 2 and PR 5 read "the same code" as "the same test suite".** Their small fixes sit in different test files of the
  `farhelm` package. A strict reading would add up to six tiny PRs, which the exception exists to avoid.

## Implementation outline

Update each changed test's doc comment to say what it now proves. For each repaired test, make the mistake it guards
against in a scratch copy, see the test fail, undo it, and record the result in the working log. No product code
changes. If a repaired test fails on product code that looks right to it, the product has a fault: leave the product
alone, keep the evidence, and block for that finding.

### PR 1, trace storage

- `crates/farhelm-supervisor/src/launch.rs`: `protocol_stdio_child`, `exec_failure_child`, `wrapped_launch_child` and
  `prep_failure_child` get `#[test]` instead of `#[farhelm_testtrace::test]`. They end by exec or `_exit`, so the
  capture's cleanup never runs. Add the short reason, as `runs_as_a_sleeper_child_when_asked` in
  `crates/farhelm-supervisor/src/procs.rs` does.
- `crates/farhelm-helm/src/tensorlake/tunnel_process_tests.rs`, `tunnel_and_listener_end_when_the_owning_helm_exits`:
  add `.env_remove("FARHELM_TEST_TRACE_DIR")` to the command that re-runs the test, as the re-run helpers in
  `crates/farhelm-common/src/files.rs` do.
- No permanent test. Validate with recorded runs of the affected tests and look at the retained trace directory: no slot
  is left in use by a child. Compare with a run from before the change.

Rules: R-9WQ9W.

### PR 2, uploads, requests, relays and tabs

All in `crates/farhelm/tests/e2e/`.

- `attachment_uploads.rs`, `the_transfer_trail_carries_identifiers_and_byte_counts`: a third transfer declares 4 bytes
  and sends one longer chunk; `next_outcome` must return `UploadAborted`. Require the event "attachment upload aborted"
  with session, transfer, channel, 0 received bytes, 4 declared bytes and a reason. Require `channel` on the published
  event, and `transfer` and `channel` on the commit failure's event. Run the content check over all of
  `snapshot.events()`, with each transfer's bytes distinct enough to be recognized. The comment that calls the second
  transfer an abort is wrong: it is a failed commit.
- `agent_relay.rs`, `a_peer_may_not_ask_as_another_session`: keep a clone of the scripted handler and require after the
  refusal that `asked` is empty, as `a_deleted_session_cannot_ask_on_a_connection_it_already_opened` does. Send a second
  request in the other session's name that would stop or rename it, with the same two checks. It must be well formed, or
  it is refused for its shape first.
- `tcp_relays.rs`, `cancelled_tcp_channel_cannot_become_a_file_or_terminal_stream`: also require "TCP relay" in every
  refusal's message. Without the reservation, other checks refuse with the same kind but don't mention a relay.
- `terminal_tabs.rs`, `input_reaches_only_the_terminal_it_was_sent_to`: after the existing drain, also require that the
  agent's transcript lacks the typed form of the command (with its `%s`), which an echo would show.
- `tab_lifecycle_edges.rs`: `wait_for_tab_race_cleanup` takes the state directory and also waits, within its existing
  deadline, until `host_creates::host_processes_in` finds nothing there. Report which condition failed. Both races pass
  their state directory. The losing open must be a `SupervisorError` of kind `NotFound`, as the losing close already is.

Rules: R-X0VQ2, R-TFNPP, R-N9EVV, R-4TE2D, R-4B8XT, R-DCQ1C, R-E1ZBH.

### PR 3, typing and answers from a displaced viewer

- `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs`, new test
  `typing_from_a_client_that_lost_a_takeover_never_reaches_the_terminal`, modelled on
  `a_pause_from_a_client_that_lost_a_takeover_cannot_silence_the_winner` with `grid_fixture` and `GridPeer`. Two cases:
  - Another connection: both viewers use channel 1, so only the connection tells them apart.
  - The same connection: lease `a` on channel 1, lease `b` on channel 2, so only the channel does.

  In each, wait for the loser's `Detached` with `TakenOver`, send a `text` data frame on the loser's channel, make a
  round trip on that connection, and let the winner type a marker. `received_becomes` must see exactly the marker. A
  host writes its input in order, so late typing would stand before it. Use a fresh fixture for each case.
- `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`, new test
  `an_answer_from_a_viewer_that_lost_a_takeover_never_reaches_the_agent`, with `direct_fixture` and `DirectPeer`, in the
  same two cases. `DirectPeer::attach_session` always uses the lease `viewer`: add a lease parameter to an inner method
  and keep today's calls. Add a small round trip like `GridPeer::round_trip`. The winner prompts "ask" and waits for the
  permission request. The loser answers `yes` with that request's ID, followed by a round trip. The winner answers `no`.
  Its transcript must then say "chose no" and never "chose yes".
- `crates/farhelm/tests/e2e/session_lifecycle.rs`: correct the docs of
  `an_attach_under_a_different_lease_takes_over_and_silences_the_loser`, `kicked_client_cannot_still_send_input` and
  `input_from_a_kicked_connection_is_dropped`. The client refuses their late typing itself, so they show the client's
  side; the new tests pin the supervisor's check.

The checks under test are in `service/connection.rs` (the data frame's arm) and `service/direct_stream.rs`
(`route_input`). A scratch copy removes the channel half and the connection half separately; each must fail its case.

Rules: R-CQ5K5, R-HCKBW, R-ZE9PQ, R-2G0T3, R-QRXHP.

### PR 4, a displaced viewer's window size

- `host_terminals.rs`, new test `a_resize_from_a_client_that_lost_a_takeover_never_reaches_the_terminal`, in PR 3's two
  cases. The loser sends `ControlMsg::Resize` with a size of its own, followed by a round trip. The winner types a
  marker and the host receives it. The winner then resizes to a third size. Wait until `HostTerminal::size` reports it,
  and require that `resizes()`, read through `HostTerminal::read` before the loser's message and now, rose by exactly
  one.
- Uncertain: resizes that arrive together are merged to the latest, so a wrongly accepted resize could in rare timing
  disappear behind the winner's. The marker in between makes that unlikely. The effect is only a missed regression,
  never a false failure. Don't add a hook to the product to close it.
- `session_lifecycle.rs`: correct the docs of `resize_from_a_kicked_connection_is_ignored` and
  `resize_from_a_stale_channel_on_the_same_connection_is_ignored`, which wrongly say that they fail without the check.
- `CONTRACT/session-view.md`: R-0BN45's list of tests, below.

Rules: R-0BN45, R-CQ5K5.

### PR 5, process trees, a failed start and a tab's shell

- `crates/farhelm-fixtures/src/fake_agent.rs`, `Script::Spawner`: the child runs `trap '' HUP; sleep 3600; exit $?`. It
  and its `sleep` still end on SIGTERM. Correct the docs that describe the script, also where `SpawnerStubborn` is
  contrasted with it and above `children_of` in `harness.rs`. A fourth user of the script, in `restart_with_resume.rs`,
  already has the cleanup guard and needs no change.
- `crates/farhelm/tests/e2e/`: `stop_kills_the_whole_process_tree`, `delete_kills_the_whole_process_tree`
  (`session_lifecycle.rs`) and `stopping_a_wrapper_session_reaps_the_wrapper_and_the_agent` (`wrapper_launch.rs`) assert
  before the action, with the existing `host_tabs::ignores_hangup`, that the grandchild ignores SIGHUP. It inherits that
  from the child, so this covers both. Leave the suite's other readers of that state alone. Give the three tests a
  `MarkerCleanupGuard`, as other tests with the script have. The Delete test's doc says "once delete returns" where the
  test polls: say what it does.
- `session_lifecycle.rs`, `an_unscoped_login_shell_startup_failure_classifies_as_error`: after the terminal is ended,
  run `reconcile_for_test`, then require that the listed status and the stored outcome are the error with the same
  detail.
- `crates/farhelm/tests/version_lock_forwarder.rs`,
  `a_tab_started_through_the_forwarder_hands_a_clean_shell_its_folder`: set `FARHELM_AGENT_ID` on the child and add
  `${FARHELM_AGENT_ID:-unset}` to what the stand-in shell reports. The forwarder doesn't touch that variable, so only
  the tab helper can have removed it.
- `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`: R-17VA6's list of tests, below. The two helper tests stay
  in the code.

Rules: R-5FYAM, R-6EZDQ, R-B6ZV0, R-W1MDY, R-W2K13, R-HWJTJ, R-J7NRA, R-17VA6, R-KEMQY.

### PR 6, a foreign tab label on the agent's side

- `crates/farhelm/tests/e2e/harness.rs`: a second constructor of `MarkedDecoy` that also sets `FARHELM_AGENT_ID` to the
  session's value and `FARHELM_TAB_ID` to an ID that is no tab of the session.
- `marker_model.rs`, `an_agent_wearing_an_ambient_tab_marker_and_its_own_tab_are_stopped`: start that decoy beside the
  agent and require that it runs and carries the session's label, as the neighboring decoy test does. Stop must end it.
  A selection that skips every process with a tab label would miss it. Stop also closes tabs, which select by their own
  tab's ID, so the foreign ID keeps that path from ending the decoy.
- Docs: the launch step removes the tab label, so this test's agent never carries it. The wrapper test's doc must say
  that the sweep finds processes by label as well as by descent, so that test doesn't isolate the walk.

Rules: R-2YZEB, R-17VA6, R-5FYAM.

### PR 7, the unused `agent-relay` script

- `crates/farhelm-fixtures/src/fake_agent.rs`: remove `Script::AgentRelay` with its dispatch, the `AGENT_RELAY_*`
  constants, `agent_relay`, `run_checkout_create`, `run_injected_hook`, `clone_request`, `run_clone`,
  `listing_names_host`, and the two unit tests of the grammar and the listing. Keep `injected_hook_command`,
  `wait_bounded`, `HOOK_CHILD_DEADLINE`, `TEST_HOOK_BUDGET_MS` and `shell_words`, which other scripts use, and correct
  the doc of `HOOK_CHILD_DEADLINE`. Drop the paragraph about the script in `crates/farhelm-fixtures/src/main.rs`.
- First confirm by search that nothing names the script. Let the compiler's unused-code warnings find leftovers.
- `crates/INTERNALS.md` and `spec-lore/crates/HISTORY.md`: below. The frozen specs, the ledger and `docs/gpui/parity/`
  stay.

Rules: R-20YJ5, R-WKWRY.

## PR stack

Every PR is of type `test`, so none needs a changelog fragment.

| # | Bookmark                       | Findings                                                                                                                                                                                      | Rough size                 | Rule files edited                                          |
| - | ------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------- | ---------------------------------------------------------- |
| 1 | `01-trace-slots`               | `launch-test-helpers-leave-trace-slots`                                                                                                                                                       | 15 lines                   | none                                                       |
| 2 | `02-transfers-and-tabs`        | `upload-abort-log-untested`, `impersonation-test-ignores-forwarding`, `cancelled-relay-channel-test-masks-reuse`, `tab-input-duplicate-delivery-test-gap`, `tab-delete-race-tests-miss-hosts` | 85 lines                   | none                                                       |
| 3 | `03-displaced-input`           | `displaced-client-input-test-gap`                                                                                                                                                             | 110 lines                  | none                                                       |
| 4 | `04-displaced-resize`          | `displaced-client-resize-test-gap`                                                                                                                                                            | 45 lines                   | `CONTRACT/session-view.md`                                 |
| 5 | `05-process-trees`             | `process-tree-tests-pass-on-hangup`, `startup-failure-excerpt-check-inert`, `tab-marker-scrub-untested`                                                                                       | 50 lines                   | `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md` |
| 6 | `06-foreign-tab-label`         | `ambient-tab-marker-test-inert`                                                                                                                                                               | 45 lines                   | none                                                       |
| 7 | `07-remove-agent-relay-script` | `agent-relay-fixture-unused`                                                                                                                                                                  | 380 lines, mostly deletion | `crates/INTERNALS.md`, `spec-lore/crates/HISTORY.md`       |

PR 4 uses PR 3's pattern, and PR 6 corrects the doc of a test that PR 5 strengthens.

## Dependencies

None.

Shared text only, in either order; the executor starts from what is on main and keeps the other plan's words:

- `deletes-finish-or-say-why`: how Delete deals with terminals that hang. In the two races nothing hangs, so what they
  require stays true.
- `chat-answers-match-the-screen`: also refuses input from an attachment made before the supervisor rebuilt its state,
  in the function PR 3 tests. The test rebuilds nothing.
- `keep-typed-messages`: tests a prompt and a retraction that race a takeover. PR 3 tests an answer sent after one.
- `tab-closes-ask-and-report`, `hosts-reconnect-with-reasons`: other code and tests around tabs and agent requests, and
  other rules in `CONTRACT/session-view.md`.
- `agents-start-behind-wrappers`: the detail of R-5FYAM, which this plan leaves alone, and other code of the sweep.
- `host-uninstall-is-complete`: other tests in `version_lock_forwarder.rs`.
- `tests-supervisor-sessions`, `tests-supervisor-stops`, `tests-restart-and-launch`: other tests in the same files, and
  shared helpers in `harness.rs`. Use a helper that one of them already added.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-end-to-end`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-end-to-end`, then invoke the `agent-resumeable` skill with that file's absolute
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-end-to-end/<nn>-<short-name>`. Never mark a PR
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
`farhelm-plan-tests-end-to-end-watchdog.json` in the parent directory of the executing checkout, never in the record.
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

- R-CQ5K5: one viewer per session; another view's attach detaches the previous view's terminals.
- R-HCKBW: ownership is checked and the input delivered under one hold of the attachments lock.
- R-ZE9PQ: a takeover of a directly integrated agent works as for a terminal.
- R-2G0T3: a pending permission request survives a change of viewer, so the winner can answer it.
- R-QRXHP: state stays per connection, and the guards for overlapping connections stay.
- R-4B8XT: a channel number stays reserved after a relay is cancelled.
- R-N9EVV: the supervisor refuses a request made in another session's name, because the helm can't check it. PR 2 makes
  the test show that such a request never reaches the helm.
- R-4TE2D: a request that changes something takes the asking session's fence before its credential is checked. PR 2's
  second request goes through that path, and the order stays.
- R-TFNPP: the helm decides by connection. Its list of tests stays as it is.
- R-9WQ9W: the test that kills the owning helm keeps proving that the tunnel and its listener end. Only the child's
  trace directory variable goes.
- R-0BN45: the attached client alone owns input and size. Only its list of tests changes.
- R-E1ZBH: Stop's claim covers its tab closes, and a tab close owns its cleanup, so a caller that goes away can't strand
  it.
- R-X0VQ2: logs of attachment transfers are available.
- R-DCQ1C, R-DCCV6: Delete ends every host of the session; only the healthy case is tested.
- R-5FYAM, R-6EZDQ, R-B6ZV0, R-W1MDY: Stop and Delete end the whole process tree. Texts and cited tests stay.
- R-W2K13: the sweep sends SIGTERM, plus SIGHUP for tab shells and Bash or Zsh sessions. The fixture still ends on
  SIGTERM.
- R-2YZEB: Stop selects the agent's label, also when a process carries a foreign tab label.
- R-HWJTJ, R-J7NRA: how a login shell that dies early is recognized as an error.
- R-KEMQY: a tab's helper removes the agent's labels before the shell starts.
- R-20YJ5: fixtures stay in a package that is never shipped.
- R-TPVZ8: the end-to-end tests keep running on real terminal hosts.
- R-A91E5: a supervisor unit test that needs a real terminal runs on a real host. The new takeover tests in
  `host_terminals.rs` need none: they check what the supervisor passes on, and use the existing stand-in host.
- R-JZ3D1, R-AZJV7: tests may signal processes they started and recorded within one run.
- R-9T9EZ, R-WEVKW: tests give a child its browser state and its watchdog budget explicitly. This plan does the same for
  every variable it sets or removes.
- R-WKWRY: clippy stays green for all targets.

### Must change

No rule changes what Farhelm does, and none needs the maintainer.

**R-0BN45**, `CONTRACT/session-view.md`, PR 4. Follows from the outcome. Summary and heading stay; the rule has no
detail text.

Current:

> enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::attach_replay_uses_the_requested_geometry,
> test:crates/farhelm/tests/e2e/session_lifecycle.rs::resize_from_a_kicked_connection_is_ignored, review

Proposed:

> enforced_by: test:crates/farhelm/tests/e2e/session_lifecycle.rs::attach_replay_uses_the_requested_geometry,
> test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::a_resize_from_a_client_that_lost_a_takeover_never_reaches_the_terminal,
> review

**R-17VA6**, `crates/farhelm-supervisor/src/service/sweep/INTERNALS.md`, PR 5. Follows from the outcome. Summary and
detail stay.

Current:

> enforced_by:
> test:crates/farhelm/tests/e2e/marker_model.rs::the_marked_decoy_scrubs_inherited_kind_markers_from_its_child,
> test:crates/farhelm-supervisor/src/procs.rs::sleeper_command_scrubs_ambient_markers_but_keeps_declared_ones

Proposed:

> enforced_by:
> test:crates/farhelm/tests/version_lock_forwarder.rs::a_tab_started_through_the_forwarder_hands_a_clean_shell_its_folder,
> test:crates/farhelm-supervisor/src/launch.rs::agent_command_injects_the_spawn_contract

**R-1W173**, `crates/INTERNALS.md`, PR 7. Follows from the outcome, which removes the rule. It describes test support
and allows or forbids nothing in the product.

Current summary:

> R-1W173: In agent-relay tests everything on either side of one link is the real product; the only stand-in is the fake
> agent, which decides that a conversation started.

Current detail, "R-1W173: One stand-in in relay tests":

> The fake agent's `agent-relay` script stands in for a vendor agent: deciding that a conversation started is the part
> CI cannot have.
>
> enforced_by: review

Proposed: both are removed. `spec-lore/crates/HISTORY.md`, "Test support", keeps its entry about the rule and gains at
its end, with the date of the change:

> - <date> (R-1W173): the rule described relay tests driven by the fake agent's `agent-relay` script. The browser spec
>   that ran the script went with the browser interface, and nothing has run it since. The script and the rule were
>   removed. The alternative, one Rust end-to-end test that drives the script, was more work, and the separate steps
>   have tests of their own. Source: triage outcome `agent-relay-fixture-unused.md`, under the maintainer's 2026-12-24
>   answer to correct every rule that is wrong.
>
> retired: R-1W173

### Concerns

- R-3BX7G (what an older or newer helm or supervisor sends or accepts): no. No message changes.
- R-6D400 (running hosts, tags, adoption, stored snapshots): no. Tests use hosts as they are.
- R-RDJKN (what is fetched from farhelm.io): no.
- R-ZM4W8 (what survives a restart, formats read back): no.
- R-QMPWJ (sessions started by an older Farhelm): no. The removed script exists only in the test binary.
- R-C5698 (installer, updater, releases): no. The forwarder is only run by a test.
- Changes what an older or newer component sees: no.
- Changes what survives a restart: no.
- Changes the installer's or updater's layout, the Mac bundle or the release site: no.
- Changes the commands agents are taught, or what an agent sees in its terminal: no.
- Adds an outbound connection, a credential flow, a trust decision or a destructive action: no. Tests end only processes
  they started.
- Adds a branch for one agent or provider outside its place: no.

## Release note

No release note needed.
