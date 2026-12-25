# Tests: messages and terminal hosts

Nothing changes on screen. The automated tests that guard typing, long messages to an agent, stopping an agent, and the
messages exchanged between Farhelm's parts start catching mistakes they would miss today.

## Goal

Every outcome repairs or adds a test. Each holds when the named mistake, made on purpose in the product code, turns a
test red, and the unchanged product passes.

- A long message to an agent whose parts were repeated, skipped or swapped, with the total length kept, fails both tests
  of input that outlives its connection.
- A newly connected client whose input was accepted without counting what the previous client left queued fails a test.
- Stopping an agent's host without hanging up a helper in the agent's process group fails a test. So does signaling the
  group after the agent has already exited.
- A greeting whose helm ID, tag or ownership field is invalid or over its limit is refused, and one with every such
  field at its limit is accepted. Removing any one of those checks fails a test.
- The test for an unknown terminal kind fails only because of the kind: the same message with a known kind decodes.
- Removing the 512-byte limit or the 32-type limit on the list of file types to open fails a test.
- Picking YOLO for Codex, switching to Goose, Pi or OpenCode and back to Codex gives Guarded, and a test says so.
- A host that does not wake up to give up on a client that stopped reading fails a test, for both kinds of host.
- The basic typing test passes only when the program itself answers, not on the terminal's own echo.
- The terminal host's limits on snapshot, output, tag and error message sizes, on the journal's size and on the
  terminal's dimensions each fail a test when removed or moved by one.
- The random snapshot tests send emoji selectors and conjoining Korean letters, which edit a neighboring cell.

## Outcomes

All eleven were checked against the code on main and still hold.

- `agent-input-order-tests-use-one-letter.md` (`fix code`): fill the large messages with bytes that depend on their
  position. The lifecycle test compares text, so its filler must stay valid text. PR 1.
- `host-flush-deadline-wakeup-untested.md` (`fix code`): in each of the two existing wakeup tests, add a client with a
  known flush deadline and assert that the computed wait does not pass it. PR 1.
- `typing-test-passes-on-terminal-echo.md` (`fix code`): turn echo off before starting `cat` and wait for a ready line
  before typing. PR 1.
- `agent-input-budget-across-takeover-untested.md` (`fix code`): add a test in which one client fills most of the
  budget, a second takes over, and its input is accepted only up to what is left. PR 2.
- `agent-host-group-hangup-untested.md` (`fix code`): add a test with a background process in the agent's group, and one
  where the agent has already exited but a helper survives. PR 3.
- `terminal-host-decoder-limits-untested.md` (`fix code`): port the agent host's boundary cases for each limit. PR 4.
- `hello-helm-field-checks-untested.md` (`fix code`): add a case per ownership field to the refusing test and one
  at-the-limit case to the accepting test. PR 5.
- `unknown-terminal-kind-test-lacks-stream.md` (`fix code`): add the missing field and check that the same message with
  a known terminal kind is accepted. PR 6.
- `open-extensions-caps-untested.md` (`fix code`): test a too-long text made only of commas, and lists of 32 and 33
  short types. PR 6.
- `yolo-provenance-switch-back-untested.md` (`fix code`): add a test that goes from Codex with explicit YOLO to Goose,
  Pi or OpenCode and back, and expects Guarded. Cite it in the rule. PR 6.
- `snapshot-fuzz-omits-emoji-and-jamo-input.md` (`fix code`): add a few such sequences to both input lists. PR 7.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's:

- Tests that cannot catch what they claim to are repaired when the repair is obvious and they guard real behavior
  (2026-12-24). Those that need new test machinery, repeat another test or guard something trivial are dropped. The
  eleven here are the ones to repair, each as its Completion criteria say.

The planner's:

- Only tests, their docstrings, one sentence of `crates/agent-host/TESTING.md` and `enforced_by` lines change. No
  shipped code does, because every checked behavior is right today. If a new test fails on unchanged product code, that
  is a product fault this plan does not cover: see "Implementation outline", "When a test fails".
- The terminal host's limits get the full port of the agent host's cases, not the smaller alternative the entry names:
  the Completion criteria put it first, and it leaves no limit out.
- The background-process case extends `ending_the_host_hangs_up_the_child` instead of adding a second test beside it. A
  group of two checks everything the group of one does, for both ways of ending a host.
- The switch-back test covers Goose, Pi and OpenCode in one loop. It costs one line and each has its own entry in the
  table of defaults.
- The surviving-helper case is a test of its own. `the_exit_is_reported_while_a_descendant_holds_the_pipes` has a
  similar helper, but it is about when the exit is reported, and a second contract in it would blur what a failure
  means.
- The take-over case is a test of its own, although `frames_held_back_by_the_input_bound_are_handled_once_it_drains`
  sets up the same numbers for one client. The outcome asks for a test, and a failure then names the take-over. It stops
  at the budget: other tests already check the acknowledgements after a take-over.
- PR 2 and PR 3 also cite their new tests in the rules they check (R-2EFTN, R-QKWRB). The rule text stays as it is.
- Seven PRs. "The same code" is read as one crate, or the two host crates, whose event loops and tests are copies of
  each other: the small fixes to the hosts' tests share one PR, as do the three small ones in `crates/farhelm-proto`.
  The three larger ones in the hosts and the one for the greeting are over the size for sharing. The snapshot tests are
  in a crate of their own.

## Implementation outline

### For every PR

- The two `src/host.rs` files are edited only inside their test modules. Changes to either host crate need a written
  justification in the PR (`crates/terminal-host/SPEC.md`, "Change policy"; R-D5JYH): say which promise to the host's
  clients the test guards, that only a test in this crate can hold the host to it, which regression it now catches, and
  that no shipped behavior or byte changes. No golden fixture is added or edited.
- Show once per repaired or added check that it can fail: make the named mistake locally, watch the test go red, and
  undo it. Keep the mistake out of every commit and record the result in the working log. For PR 3 this sends signals,
  so read its safety note first.
- Update a test's docstring ("Why" and "Spec") where the test now checks more. In the terminal host, cite sections of
  `crates/terminal-host/SPEC.md` and no Farhelm rule IDs (R-65S99). Elsewhere cite the rule instead of repeating its
  numbers.
- For PRs 1 to 3, read `crates/agent-host/CONTRACT.md` whole, as it asks of anyone changing the crate.
- No new helper is needed beyond those named below. Waiting uses the existing bounded polls.

**When a test fails** on unchanged product code, do not weaken it and do not fix the product here. Block that finding
with the failing case (for PR 7 the seed), and go on with the rest.

### PR 1: small host test repairs

- `crates/agent-host/src/host.rs`, `accepted_input_outlives_its_connection`: the 1 MiB filler becomes bytes computed
  from their index with a prime period (for example `index % 251`), so no shift by a pipe page or a write size lands on
  equal bytes. The comparison `got == filler` stays. `Host::write_input` resumes at `segment.data[segment.written..]`,
  and a wrong offset there that keeps the length passes today.
- `crates/agent-host/tests/host_lifecycle.rs`, the test of the same name: the 256 KiB filler becomes printable ASCII
  with a prime period, for example `b'!' + index % 89`. It stays valid text and cannot hold "first second third",
  because it has no space. The rest of the test is unchanged. Rule R-2EFTN.
- `poll_waits_until_the_nearest_deadline_or_indefinitely` in both `crates/agent-host/src/host.rs` and
  `crates/terminal-host/src/host.rs`: after the last case, clear `accept_paused_until`, install the existing
  `bare_client()` with `flush_deadline` about 50 ms ahead, and assert that `poll_timeout` returns at most 50 and at
  least what was left when the call returned, rounded up. Without the client's deadline the call returns -1. Compute the
  lower bound after the call, as the agent host's pause case does with `millis_up`, so a stalled machine cannot fail it;
  the terminal host's test does the same arithmetic inline. Do not step the host after installing that client: with a
  fake signal pipe, a wrong timeout of -1 would block the test for good, as the agent host's docstring explains. Rules:
  R-QKWRB and R-WK4CM for the agent host, `crates/terminal-host/SPEC.md`, "Ending", for the other.
- `crates/terminal-host/tests/host_lifecycle.rs`, `input_is_written_acknowledged_and_echoed`: start
  `/bin/sh -c "stty -echo; echo ready; exec cat"` and wait for `ready` with `output_until` before typing. The file's
  `a_new_client_starts_from_the_accepted_snapshot` already does this. The acknowledged totals (10, then 11) stay.

### PR 2: the input budget across a take-over

One test in `crates/agent-host/src/host.rs`, `a_newcomers_input_shares_the_budget_with_its_predecessors`. It follows
`frames_held_back_by_the_input_bound_are_handled_once_it_drains`, with the same parts (`Stepped`, `Peer`,
`fill_the_pipe`, `top_up`) and the same single write, wait and step, but the frames at the limit come from another
client:

1. Assert the premise `MAX_INPUT + 3 * INPUT_COST + 1 < MAX_PENDING_INPUT` by name, as that test does. A first client
   fills the stdin pipe and tops the pending cost up to `MAX_PENDING_INPUT - INPUT_COST - 1`.
2. A second connects with take-over. Assert that the pending cost has not moved, which is the premise.
3. The second sends a 1-byte `Input`, which fits exactly, and a 4-byte one in one write. After `wait_for_client(POLLIN)`
   and one step, the first is accepted, the pending cost is exactly `MAX_PENDING_INPUT`, and the host's buffer holds
   exactly the second frame.

A budget counted per connection accepts the 4-byte `Input` in step 3 and fails. `act_on_buffered` holds the check.

The docstring of `accepted_input_outlives_its_connection` in the same file says the newcomer "sees its room under the
bound", which that test never checks. Drop those words there; the new test is what checks it. Add the new test to
R-2EFTN's `enforced_by`. Rules: R-2EFTN, R-P9XSW, R-WK4CM, R-1V0H3, R-44FSA.

### PR 3: hanging up the agent's process group

`crates/agent-host/tests/host_lifecycle.rs`:

- `ending_the_host_hangs_up_the_child`: the child shell first starts `/bin/sleep 1000 &`, with its output sent to
  `/dev/null`, records both pids by the test's existing write-then-rename, and then execs its own sleep. A shell without
  job control keeps the job in its own group; assert that with `getpgid` as a premise, as
  `src/spawn.rs::an_abandoned_start_ends_the_childs_process_group` does. Both processes must end after `Shutdown` and
  after SIGTERM.
- A new test beside it, `ending_the_host_spares_the_group_of_a_reaped_child`: the child shell starts a helper shell in
  the background, with its output sent to `/dev/null`, and exits. The helper records its pid, waits on a FIFO
  (`read x < go`) and then writes a marker file. Once the client has the child's exit record and the helper has recorded
  its pid, assert that the helper's group is still the child's pid. Send `Shutdown` and wait for the host to exit. Then
  `release` the FIFO and wait for the marker. A hangup signal sent before the host exited would have killed the helper
  before it could write. Checking only that the helper still runs right after the exit would race with the signal, so
  the marker is what counts.

Record each pid in a file of its own, so that the existing `KillByPidFile` guard cleans up every process if a test
fails. `make_fifo`, `release`, `eventually` and `running` exist in `tests/common/mod.rs`.

Safety note for the deliberate mistakes: dropping the minus sign in `Host::hang_up` signals the child, which the host
has not reaped, so the pid is its own. Dropping the `child_exit` guard signals a group in which the test's helper still
lives, so its number cannot have been reused. Try these two by hand in these two tests only. The mutation run keeps its
exclusion.

`crates/agent-host/TESTING.md`, "Running it", says of the two excluded mutants "Whether the tests would catch them is
not known." By reading, the second is already caught by the `src/spawn.rs` test named above. Replace that sentence with:
"`ending_the_host_hangs_up_the_child` is there to catch the one in `Host::hang_up`, and
`an_abandoned_start_ends_the_childs_process_group` the one in `kill_child_group`: each needs a second process in the
child's group to end. The exclusion stays because of what such a mutant could signal, not because a test is missing."
Add the new test to R-QKWRB's `enforced_by`. Rules: R-QKWRB, R-W8GJX, R-1JM4B, R-TWWZA, R-JZ3D1.

### PR 4: the terminal host's decoder limits

`crates/terminal-host/tests/protocol_codec.rs`, following the cases in `crates/agent-host/tests/protocol_codec.rs`:

- `malformed_frames_are_refused`: a `Snapshot` blob of `MAX_SNAPSHOT + 1` bytes, and the largest one a frame holds,
  decode whole. Refusing a too large snapshot is the journal's job, with a rejection, not the decoder's. `Resize` at
  10,000 is accepted and at 10,001 refused, for each dimension, with "size out of range".
- `invalid_child_specs_are_refused`: a tag of `MAX_TAG + 1` and an initial snapshot of `MAX_SNAPSHOT + 1` bytes ("field
  too long"), a journal cap one below 64 KiB and one above 1 GiB, and 10,001 columns or rows. Each at its limit is
  accepted.
- `invalid_bodies_are_refused`: a `SnapshotRecord` blob, `Output` data, an `InfoReply` tag and an `Error` message, each
  at its limit and one byte over ("field too long"). The encoder cuts an `Error` message, so that frame is built by
  hand, as the agent host's test does.

Use the public constants of `terminal_host::protocol`; `tests/spec_bounds.rs` already ties them to the spec's numbers.
Failure messages name the field and the size and never print a megabyte value. The docstring of
`invalid_bodies_are_refused` lists "a list over its byte limit", but the oversized environment there is refused for the
length of its frame. Say that instead, and assert the reason, "frame too long". Rules: `crates/terminal-host/SPEC.md`,
"Framing", "Messages" and "Change policy"; R-66XZH, R-ZKG1R.

### PR 5: the greeting's ownership fields

`crates/farhelm-proto/src/io.rs`, tests of `read_hello`:

- `handshake_refuses_over_long_hello_fields` gains the `helm` and `helm_owner_refusal` values in its case table and one
  expected text per case. New cases: a helm ID of the wrong length and one with a character that is not hexadecimal
  ("invalid helm id in hello"); a tag of the wrong length and one with a wrong character, in `helm.identity` ("invalid
  helm tag in hello"); a wrong tag in `helm_owner_refusal`; and `helm.expected_host_identity`, `helm.take_over` and
  `helm_owner_refusal.owner_revision` one byte over `MAX_HOST_IDENTITY_BYTES`, each named in the refusal with "limit".
  Every other field of each case is valid, since both tags give the same text. The test's docstring says that nothing
  there inspects a field's shape; that stays true of the free-text fields only, so say so and cite R-GC02T for the ID
  and tags.
- `handshake_accepts_ordinary_hello_field_lengths` sends a valid ID and tags, and the three bounded fields at exactly
  `MAX_HOST_IDENTITY_BYTES`.

The checks run only when both sides have the same protocol version, which these tests already use. R-GC02T, whose
`enforced_by` names both tests already.

### PR 6: three message and launcher tests

- `crates/farhelm-proto/src/lib.rs`, `unknown_terminal_selector_kind_fails_decode`: add `"stream": "grid"` to the body,
  and build it from the kind, so that `"agent"` must decode and `"holo"` must not.
- `crates/farhelm-proto/src/open_extensions.rs`, `refuses_unmatchable_or_oversized_entries`: `MAX_TEXT_BYTES` commas
  parse as an empty list and one more is refused with the text naming the byte limit. 32 different short types parse and
  33 are refused with the text naming the type limit. The existing 513-letter case cannot tell the text limit from the
  entry limit; the comma case replaces it.
- `crates/farhelm-proto/src/launcher.rs`: one new test,
  `explicit_yolo_does_not_survive_a_switch_through_a_default_yolo_harness`. Starting from Codex with explicit YOLO, call
  `reconcile_harness_selection` to Goose, Pi and OpenCode in turn, assert YOLO there, then back to Codex and assert
  `Some(LaunchPermission::Guarded)`. The function drops a permission equal to the source's default, and the destination
  fills in its own. Add the test to R-05AM3's `enforced_by` in `crates/farhelm-proto/src/launch/CONTRACT.md`. Rules:
  R-05AM3, R-RMC2Y, R-8RFZD.

### PR 7: neighbor-editing input in the snapshot tests

Add the same entries to `OPS` in `crates/farhelm-terminal-emulator/tests/snapshot_fuzz.rs` and to `OPS` in
`short_scripts` in `crates/farhelm-terminal-emulator/tests/snapshot.rs`: `"❤\u{fe0f}"` (widens its cell), `"⌚\u{fe0e}"`
(narrows it), each selector alone, `"\u{1100}\u{1161}\u{11a8}"` (conjoining Korean letters) and `"\u{1161}"` alone
(joins or stands by itself, depending on the cell before it). The lone ones matter because the random order then puts
them after cursor moves, wraps and erases.

A longer list changes every random sequence the two tests draw. So besides the ordinary run, run the two ignored
review-size tests of these files once in release mode (`hostile_blobs_never_panic_at_review_size`,
`short_scripts_round_trip_at_review_size`; their docstrings say minutes). Rules: R-4QTDA, R-N3SAM, R-GPT7A, R-2YXHK. The
vendored emulator code that handles this input is not edited.

### Uncertain

- Nothing was run while planning. That the new tests pass on today's code is from reading it. PR 7 is the least certain.
  The generated round-trip test already uses such characters (`tests/common/synthetic.rs`), but neither the short
  scripts nor the hostile snapshots have.

## PR stack

| # | Bookmark                     | Findings                                                                                                                        | Rough size | Rule files edited                                             |
| - | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------- |
| 1 | `host-test-repairs`          | `agent-input-order-tests-use-one-letter.md`, `host-flush-deadline-wakeup-untested.md`, `typing-test-passes-on-terminal-echo.md` | 50 lines   | none                                                          |
| 2 | `input-budget-takeover`      | `agent-input-budget-across-takeover-untested.md`                                                                                | 45 lines   | `crates/agent-host/CONTRACT.md` (`enforced_by`)               |
| 3 | `group-hangup`               | `agent-host-group-hangup-untested.md`                                                                                           | 90 lines   | `crates/agent-host/CONTRACT.md` (`enforced_by`)               |
| 4 | `terminal-decoder-limits`    | `terminal-host-decoder-limits-untested.md`                                                                                      | 70 lines   | none                                                          |
| 5 | `hello-ownership-fields`     | `hello-helm-field-checks-untested.md`                                                                                           | 60 lines   | none                                                          |
| 6 | `message-and-launcher-tests` | `unknown-terminal-kind-test-lacks-stream.md`, `open-extensions-caps-untested.md`, `yolo-provenance-switch-back-untested.md`     | 45 lines   | `crates/farhelm-proto/src/launch/CONTRACT.md` (`enforced_by`) |
| 7 | `snapshot-neighbor-input`    | `snapshot-fuzz-omits-emoji-and-jamo-input.md`                                                                                   | 10 lines   | none                                                          |

## Dependencies

None. These plans touch the same text or neighboring behavior, and either order works:

- `hosts-reconnect-with-reasons` rewrites R-GC02T and the checks in `read_hello`: when the protocol versions differ, a
  bad ownership value counts as absent. With equal versions it stays refused, and PR 5's cases all use equal versions.
  Whichever lands second keeps the other's text.
- `terminal-scrolls-and-draws` may change how the terminal draws and what its snapshot tests hold. PR 7 only adds input.
  If that plan lands first and changes how selectors or joined letters behave, the tests follow its behavior.
- `tests-helm-connections` repairs tests on the helm's side of the same connections. No test is in both plans.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-protocol-and-hosts`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-protocol-and-hosts`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-protocol-and-hosts/<nn>-<short-name>`. Never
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
`farhelm-plan-tests-protocol-and-hosts-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-2EFTN: accepted input is written whole and in order whoever sent it, and one budget is shared by every connection.
- R-P9XSW: a take-over closes the old client, drops its frames not acted on yet, and keeps its accepted input.
- R-WK4CM: the budget, the charge per `Input` and the flush time are tunable, so tests use the constants and assert the
  relation they rely on by name.
- R-1V0H3: PR 2 looks at this build's accounting, which a later build may change.
- R-44FSA: what a host holds stays bounded.
- R-QKWRB: ending a host hangs up the child's group, only while the child is not reaped, and waits for nothing.
- R-W8GJX: the child's exit and the end of its output are separate, and neither ends the host.
- R-JZ3D1: tests signal only process numbers recorded in the same run.
- R-D5JYH, R-66XZH and `crates/terminal-host/SPEC.md`, "Change policy": no wire change, no fixture change, and a written
  justification in every PR that touches a host crate.
- `crates/terminal-host/SPEC.md`, "Framing", "Client messages", "Host messages", "Input", "Ending" and "Resource
  bounds": what the terminal host's tests assert.
- R-ZKG1R: the terminal host's test bar.
- R-65S99: the terminal host crate stays self-contained, with no Farhelm concepts in its code.
- R-1JM4B, R-TWWZA: how the agent host's tests run and what the step-driven ones may assume.
- R-GC02T: which greeting fields are bounded and checked.
- R-JS9B1, R-5V0X2: past the greeting, only the current protocol version is spoken, so tests use no other.
- R-GHG95, R-62WE3: an older decoder refuses a new tagged variant and never reads it as a default.
- R-05AM3, R-RMC2Y, R-8RFZD: a default YOLO never follows a switch of agent.
- R-4W7XQ, R-53JY9, R-BFYED, R-53A55: one table of defaults and one shared switch function; Goose, Pi and OpenCode
  default to YOLO, Codex to Guarded.
- R-4QTDA, R-N3SAM, R-3TAKK, R-HJRFR, R-57NB0: snapshots are untrusted, stay readable and are held by property tests;
  golden fixtures are never regenerated.
- R-GPT7A, R-Q2MW7, R-TGVGK, R-2YXHK: how selectors and joining characters are stored, and what a snapshot may repair.

### Must change

No rule's meaning or wording changes. Only `enforced_by` lines gain a test, each in the PR that adds it:

- R-05AM3, `crates/farhelm-proto/src/launch/CONTRACT.md`, PR 6. Follows from the outcome ("Cite it in the rule").
  Current: "enforced_by:
  test:crates/farhelm-proto/src/launcher.rs::custom_templates_and_harness_switches_preserve_the_permission_contract".
  Proposed: "enforced_by:
  test:crates/farhelm-proto/src/launcher.rs::custom_templates_and_harness_switches_preserve_the_permission_contract,
  test:crates/farhelm-proto/src/launcher.rs::explicit_yolo_does_not_survive_a_switch_through_a_default_yolo_harness".
- R-2EFTN, `crates/agent-host/CONTRACT.md`, PR 2. A planner's choice, a routine citation. Current, the end of
  `enforced_by`: "test:src/host.rs::shutdown_cuts_off_input_not_yet_written, review". Proposed:
  "test:src/host.rs::shutdown_cuts_off_input_not_yet_written,
  test:src/host.rs::a_newcomers_input_shares_the_budget_with_its_predecessors, review".
- R-QKWRB, `crates/agent-host/CONTRACT.md`, PR 3. A planner's choice, a routine citation. Current, the end of
  `enforced_by`: "test:tests/host_lifecycle.rs::a_host_killed_with_sigkill_closes_its_childs_pipes, review". Proposed:
  "test:tests/host_lifecycle.rs::a_host_killed_with_sigkill_closes_its_childs_pipes,
  test:tests/host_lifecycle.rs::ending_the_host_spares_the_group_of_a_reaped_child, review".

### Concerns

- R-3BX7G (supervisor wire): no. PRs 5 and 6 test what is accepted today; no message changes.
- R-6D400 (terminal and agent host wire): no. PRs 1 to 4 and 7 touch tests of these contracts only; the contracts of
  both hosts and of the terminal emulator were opened to check the tests against them.
- R-RDJKN (release site and web): no. Nothing is fetched or served differently.
- R-ZM4W8 (persisted state): no. No stored format or default changes.
- R-QMPWJ (running sessions): no. No shipped code changes, so a running session sees the same build behavior.
- R-C5698 (installer and updater layout): no.
- Changes what an older or newer component sees: no. No fixture that pins a format changes.
- Changes what survives a restart, or what a running session needs after an update: no.
- Changes the installer's or updater's layout, the Mac bundle or the release site: no.
- Changes the CLI surface agents are taught, or what an agent sees in its terminal: no.
- Adds an outbound connection, a credential flow, a trust decision or a destructive action: no. PR 3's tests signal only
  processes they started.
- Adds a per-harness or per-provider branch: no. PR 6's test names agents as test data.

## Release note

No release note needed.
