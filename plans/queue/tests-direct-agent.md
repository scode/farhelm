# Tests: the Farhelm interface

A permission request that comes after the agent finished answering no longer leaves out the command it is about, and the
note on shortened text says how much is missing. Six tests of the Farhelm interface now fail when what they guard
breaks.

## Goal

- When a turn ends other than by a prompt sent during it, or output is lost, Farhelm marks the steps still running as
  cancelled and forgets what they do. If the agent later asks permission for such a step, the request is cancelled with
  a warning. It is never shown with only the wording of the question and an Allow. This also holds after a supervisor
  restart or a lost connection to the agent.
- Such a step can be asked about again once the agent starts it again, and then the request shows its action.
- The marker at the end of shortened text, `[N bytes cut]`, gives the number of bytes that this cut left out. An error
  that quotes a long line of the agent's error output counts from the line itself.
- The sideways swipe test fails if a swipe over a table, also one at the table's edge, scrolls the conversation.
- Tests fail if Shift with the wheel stops panning a table, or if a new gesture or a moved pointer no longer lets go of
  the table panned before.
- Tests fail if the app accepts a second snapshot on one connection, or the end of the replay before any snapshot.
- The late-paste test fails if a paste goes on to read the clipboard after the user left the editor.
- The recording test fails if a recording runs a one-second clock of its own.
- The narrow-heading test fails if the count of unfinished steps is cut before the group's name and the failures have
  given way.

## Outcomes

- `permission-after-turn-hides-reported-action.md` (`fix spec+code`), PR 2: every question shows the whole action, or
  says what it can't show; where Farhelm no longer knows what was reported, it withdraws the request and says so.
  Remember which calls Farhelm itself ended with a turn, and cancel a later request about one of them with a warning, or
  show the kept command in it. Keeping it in memory only is the smaller shape. The rule R-2G0T3 states the behavior.
  About 120 lines, tests included.
- `bytes-cut-marker-reports-whole-size.md` (`fix code`), PR 1: work out the kept length first and report the difference,
  reserving room for the widest number, and assert the number in a test (or reword the marker to give the whole size).
  About 30 lines, tests included.
- `trailing-sideways-swipe-test-cannot-scroll.md` (`fix code`), PR 3: add lines above and below, scroll to the middle,
  and assert room both ways before the swipe. About 12 lines.
- `table-pan-wiring-untested.md` (`fix code`), PR 3: two view-level tests through a swipe helper that takes modifiers
  and phase: Shift with a vertical wheel, and a new gesture or pointer move that ends the previous claim. About 45
  lines.
- `catch-up-shape-breaches-untested.md` (`fix code`), PR 4: two short tests modeled on the existing one, a second
  snapshot and an end marker before any snapshot. About 35 lines.
- `late-paste-test-leaves-read-unanswered.md` (`fix code`), PR 4: assert that no clipboard read is outstanding before
  the remount. About 5 lines.
- `recording-clock-test-misses-second-clock.md` (`fix code`), PR 4: also assert that the total number of one-second
  clock holders across all views is one, with a small test-only count. About 15 lines.
- `narrow-heading-test-skips-unfinished-count.md` (`fix code`), PR 4: record in the existing loop whether the trailing
  count is visible, and assert where it goes. About 15 lines.

No entry sets a size gate. The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are
binding.

## Decisions already made

The maintainer's (2026-12-24):

- Every question and card shows the whole action and what it leads to, or says what it can't show. Where Farhelm no
  longer knows what was reported, it withdraws the request and says so.
- Every message that says something untrue gets the smallest correction that makes it true.
- Tests that can't catch what they claim to are fixed where the repair is obvious and they guard real behavior. The
  others are dropped.

The maintainer's answers to this plan's own questions (2026-12-24):

- "When an agent has finished its answer and then asks permission for a step it described earlier, should Farhelm refuse
  the request or show it with the earlier command?" "Refuse it, with a warning".
- "After Farhelm restarts, or loses its connection to the agent for a moment, should it refuse requests about every step
  that had already ended?" "Refuse them, with a warning".
- "Farhelm remembers an agent's last 256 steps. If the agent asks about an older one that Farhelm had marked cancelled,
  may the request still be shown with only the agent's wording?" "Yes, as today".

The planner's choices:

- The mark on an ended call is kept in memory and never saved, so no saved format changes. A driver rebuilt from a
  checkpoint, after a supervisor restart, a lost connection to the agent host, or a Restart or Delete that failed and
  left the agent running, can't tell who ended a call, so it treats every ended call it remembers as ended by Farhelm.
  Assuming the opposite would hide the command again after every Farhelm update. The cost: a request that reuses the ID
  of a step the agent had ended, without announcing the new step first, is refused until the agent starts that ID again
  or reports its end. A request already on screen can be withdrawn the same way, when the connection is lost before the
  next checkpoint holds it. The user sees a warning.
- Calls that lost output ended get the same treatment as calls that a turn's end ended. The same function ends both and
  drops both actions, and the later answer that ends the lost-output guard would otherwise expose them the same way.
- A call pushed out by 256 newer ones is no longer recognized, as today. Keeping ended calls longer would cost running
  calls their place, or refuse requests all through a long conversation (`forgetting_an_ended_call_guards_nothing`).
  Evicting calls the agent ended before those Farhelm ended only narrows the gap, and after a restore, when all count as
  Farhelm's, it does nothing for them.
- The marker gives the difference, the first of the two shapes the outcome allows. It answers what the user wants to
  know. Text that is cut a second time gets a marker that counts only the second cut, which the outcome names as the
  drawback of this shape. The one everyday case, the agent's error output quoted in an error, is cut to 512 and then to
  500 bytes today and would always say 32, so PR 1 cuts it once. What remains is text that JSON escaping swells to
  several times its size, and error output saved by an earlier build.
- The two table findings share PR 3 although one is about 45 lines: both change the same helper and the same file, and
  neither changes the app.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-2G0T3,
  R-5B6V2, R-AE47K.

## Implementation outline

**PR 1, the marker.** In `clamp_text` (`crates/farhelm-supervisor/src/direct_agent/transcript.rs`), take the room to
reserve from a marker that holds `text.len()`, which has at least as many digits as any difference. Choose `end` as
today, then write the marker with `text.len() - end`. The kept text stays byte for byte what it is today, and the result
is never longer than before, so no caller's bound changes. That includes `mode_label` in `antigravity.rs`, which decides
from the kept text whether a mode may count as Guarded. Say in the function's comment what the number counts.

In `on_stderr_line` (`runtime.rs`, same directory), cut the line kept for the error from the line itself, to
`EXCERPT_BYTES` (500), instead of cutting the notice's text to 512. `excerpt` then leaves it alone. The bound in
`checkpoint.rs` stays at 512: what this build saves passes it whole.

- Not built: adding up the numbers of repeated cuts, or another wording.
- Test, a unit test beside the function: for ASCII text one byte over the limit, much longer text, and text whose
  characters take several bytes and straddle the cut, the result fits the limit, starts with a prefix of the text, and
  that prefix's length plus the number in the marker is the text's length. Text at the limit comes back unchanged. The
  first case is 1025 bytes at a limit of 1024: 1003 bytes stay and the marker says 22.
- Extend `an_overlong_last_stderr_line_is_cut_into_the_excerpt` (`runtime/tests.rs`) with a line of 3,000 bytes: the
  quoted bytes plus the number in the marker are the line's length. Lines past 4 KiB never get there, since
  `Lines::feed` drops them whole.
- A changelog fragment of kind `fixed`.

**PR 2, requests about a call that Farhelm ended.** All in `crates/farhelm-supervisor/src/direct_agent/acp.rs`.

- Give `CallRef` a field that is never saved, for example `agent_ended: bool` with `#[serde(skip)]`: the agent itself
  reported this call's end. False is right for a new call, for one read from any saved state and for one Farhelm ended,
  so only `update_tool` (when the update gives an outcome) and `start_tool` (when the start does) set it.
  `cancel_running_calls` doesn't change, and a place that forgets the field refuses a request instead of hiding a
  command.
- In `on_request`, after the check for `tool_state_lost`, a block already cancels a request about a running adopted call
  under a digest-shaped ID, "about a tool call whose earlier details Farhelm did not keep". Add to its condition instead
  of adding a second refusal. Today's check of a running call under the raw ID stays as it is. With no call running
  under the request's key, it also cancels when the newest call under that key (`newest_call`) isn't `agent_ended`, and,
  when no call is remembered under that key, when an ended call kept under the raw ID, its stream ID included, isn't.
  The lost-output check stays first, so its warnings keep their own cause.
- Nothing else needs changing: a new `tool_call` under the ID starts a new call, which is running, and an update that
  doesn't end the call leaves the mark.
- Correct the comments that say otherwise: the one on `tool_state_lost = None` in `on_response` ("The agent is done with
  everything it asked about in this turn"), the module docs' "only a call the agent starts after the loss can be asked
  about", three places in `on_request` ("Without a loss, a call not running here is new", and the two blocks on "The
  call the request is about" and on calls that a format 1 or 2 checkpoint left running), the docs of `CallRef.running`,
  `CallRef.action`, `keep_action`, `cancel_running_calls` and `remember_call`, and the docs of the tests
  `the_agents_answer_to_the_turn_ends_the_lost_output_guard` and `forgetting_an_ended_call_guards_nothing`.
- Not built: showing the kept action, a new saved format, an extra cause in `ToolStateLoss`, a change of what is evicted
  first.
- Tests in `acp/tests.rs`, each of which fails today or guards the edge of the change:
  - A call with a command as its title runs when the agent answers the turn. A request under its ID with a short title
    of its own is answered cancelled with one warning and shown to nobody, between turns and in the next turn, also
    after an update that doesn't end the call. Once the agent reports the call completed, a request under the ID is held
    as one about a new call. In a second run, a new `tool_call` under the ID makes a request show the new command.
  - After the answer that ends the lost-output guard, a request about a call that the loss ended is cancelled.
  - After a save and a restore, requests about a call that the turn's end had ended and about one that the agent had
    ended are both cancelled, and a call started after the restore can be asked about.
  - `a_request_about_an_adopted_call_under_a_digest_shaped_id_is_cancelled`: after the turn's end the request is
    cancelled too, and held once a `tool_call` starts the ID again. Its docs change with it.
  - `a_request_after_its_call_ended_names_a_call_of_its_own` keeps its steps. Its comment now says that it is about a
    call the agent itself reported ended.
- Rules: R-2G0T3, R-5B6V2 and R-AE47K below, with the new tests in the `enforced_by` of R-2G0T3 and the first one also
  in R-5B6V2's. History entries go in `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` (R-2G0T3,
  R-AE47K; the entry says that the eviction sentence replaces the one confirmed on 2026-12-22) and
  `spec-lore/crates/farhelm-proto/HISTORY.md` (R-5B6V2).
- Uncertain: no recorded session shows an agent asking this way. A request that names no step at all can't be tied to
  one, so it still shows only what it says, as R-2G0T3 already has it.
- A changelog fragment of kind `fixed`.

**PR 3, table panning tests.** In `crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs`. No app code changes.

- `a_sideways_swipe_pans_one_table`: put a few lines of prose above the first table and about 80 below the second, as
  the neighboring tests do. Go to the top, then swipe up over prose far enough to leave room above while both tables
  stay in view. Assert that the offset is below zero and above the negative maximum, and that both tables are found.
  Compare the offset after each swipe, not only at the end, since a swipe back could undo a scroll. Add one more swipe
  against the left end.
- Let `swipe` call a helper that also takes the modifiers and the touch phase.
- New test: Shift with a vertical wheel turn over a wide table pans it by that distance and leaves the transcript where
  it is. Premise: there is room to scroll.
- New test, once for each way to let go, each with a fresh harness: pan table A, then send a sideways event over table
  B. B stays put, which is the premise that A still holds the gesture. Then either an event with `TouchPhase::Started`,
  or a pointer move onto B followed by an ordinary event, pans B at once. The clock must not move in between, since a
  pause lets go as well. `table_wheel` reads the test executor's clock.
- Check by hand, without keeping it, that each test fails when its wiring is cut: `false` for Shift, `false` for the
  gesture's start, no `pointer_moved` call, and `table_wheel` returning false for a pan that moved nothing.
- Correct the module comment, which says that which events pan is tested only in `pan.rs`. Add the two new tests to
  `enforced_by` of R-PW8TS.

**PR 4, the other view tests.** No behavior of the app changes. The only edit outside test files is a `#[cfg(test)]`
function in `ticker.rs`.

- `direct_agent/tests.rs`, beside `an_event_before_the_snapshot_restarts_the_stream`: one test sends a second snapshot
  on an attachment that is live, and one opens the attachment and sends `replay_complete` first. Each asserts the
  premise that the view is not reconnecting yet, then that the stream was closed, and calls the existing
  `restart_after(1, RUNGS[0])` for the card and the one new stream. The first also asserts that the text of the second
  snapshot was not taken over. Add both to `enforced_by` of R-48NJ4.
- `a_late_paste_is_dropped_once_the_user_moved_on_and_one_that_lands_is_kept`: before `h.remount()`, assert that
  `answer_clipboard_reads()` returns 0, with a message that a dropped paste reads nothing more. `clipboard_arrives(0)`
  would fail with the wrong words. Say so in the test's Spec.
- `a_recording_beside_reply_ages_shares_the_one_second_clock`: add a test-only count of all live holders of the
  one-second clock beside `clock_holders` in `ticker.rs`. Assert that it is 1 while the recording shows. Correct the
  test's comment: the view must hold that clock and also lend it.
- `a_narrow_heading_keeps_its_failures_and_copies_everything` (`tests/work.rs`): record for each width whether what
  follows the failures is whole, cut or gone, from the texts to the right of the failure or from the `-trail-` debug
  selector that `work_title` already sets, whichever is shorter. Don't look for a leading dot, since a very short
  remainder can be just `…`. For the third heading, expect it whole in all four states listed today, then cut, then
  gone, with only the short name and `1 failed` left beside it. The first two headings never have one. Work the expected
  order out from R-F20D9, not from what the run prints. Uncertain: whether the count is gone by the narrowest width the
  loop reaches, 320 px. If it isn't, take the loop narrower.
- Check by hand that each test fails without what it guards: the snapshot check in `output`, the marker check in
  `replay_ended`, the focus check and the blur count of `PasteTarget`, `clock: None` where the view lends it, and
  `work_title` without its last part.
- If the redesign of the chat view's messages is already on main, `Harness::attach` may send more between the snapshot
  and the end marker. The two catch-up tests stay valid.

## PR stack

| # | Bookmark                                   | Findings                                                                                                                                                                           | Rough size | Rule files edited                                                                                                        |
| - | ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------ |
| 1 | `plan/tests-direct-agent/01-bytes-cut`     | `bytes-cut-marker-reports-whole-size.md`                                                                                                                                           | 40 lines   | None                                                                                                                     |
| 2 | `plan/tests-direct-agent/02-ended-calls`   | `permission-after-turn-hides-reported-action.md`                                                                                                                                   | 120 lines  | `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, histories |
| 3 | `plan/tests-direct-agent/03-table-panning` | `trailing-sideways-swipe-test-cannot-scroll.md`, `table-pan-wiring-untested.md`                                                                                                    | 55 lines   | `CONTRACT/direct-agents.md` (`enforced_by` only)                                                                         |
| 4 | `plan/tests-direct-agent/04-view-tests`    | `catch-up-shape-breaches-untested.md`, `late-paste-test-leaves-read-unanswered.md`, `recording-clock-test-misses-second-clock.md`, `narrow-heading-test-skips-unfinished-count.md` | 70 lines   | `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`enforced_by` only)                                               |

PRs 1 and 2 are `fix`, PRs 3 and 4 are `test`.

## Dependencies

- `direct-approvals-show-the-action.md`: PR 2 changes the same decision, whether a permission request is held, in the
  same function and the same rule. That plan changes what a repeated start keeps, what a damaged message does to running
  calls and what an adopted state keeps. The current texts below are not changed by it, and the proposed ones fit what
  it leaves.

Shared text only, no need to wait: `direct-transcript-reads-right` changes how long edits are cut in `transcript.rs` and
calls `clamp_text`, which it leaves alone, and edits R-PW8TS. `direct-composer-keys` changes the prompt editor's paste,
not the test step that PR 4 extends. The plans for the redesign of the chat view's messages (`stop-first-then-clear`,
`keep-typed-messages` and `slash-menu-keeps-the-pick`) edit other sentences of R-2G0T3 and R-48NJ4, and cover none of
these findings. `hosts-reconnect-with-reasons` shortens overlong error lines to the error's 500 bytes before they reach
`on_stderr_line`, which PR 1's single cut leaves as they are. The executor keeps the other plan's words and adds only
this plan's change.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-direct-agent`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-direct-agent`, then invoke the `agent-resumeable` skill with that file's absolute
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-direct-agent/<nn>-<short-name>`. Never mark a PR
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
`farhelm-plan-tests-direct-agent-watchdog.json` in the parent directory of the executing checkout, never in the record.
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

- R-2G0T3 (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), its unchanged parts: the lost-tool-state guard,
  when it ends and what it says; evicting an ended call starts no guard; a request that was held keeps its action.
- R-AE47K, R-HADPJ, R-FTVTY: a saved format's fields never change, and unknown fields are refused. The new mark is never
  written and never read.
- R-5B6V2: every call keeps an ID of its own, and late updates still reach the call they are about.
- R-N40W8, R-CGZ9J: the user sees the whole action an Allow approves; a session is Waiting only while something waits.
- R-RRTQ6, R-650Q4: a turn and its waiting requests go on through a supervisor restart, and a runtime rebuilt after a
  lost connection starts from the stored checkpoint. The one exception is the cost written into R-2G0T3.
- R-MG4R6, R-6A50T: a call that Farhelm ended has no finish time, and a snapshot lists every request still held.
- R-0GZCQ: a refusal says why.
- R-F64VS, R-SMCM7: a changed text that the maintainer had confirmed is confirmed again and recorded.
- R-5519D, R-QMPWJ, R-A2BX8: running sessions carry on across the update.
- R-HCKBW, R-S4ME6, R-7SXR6: what a turn's end, a cancel and a prompt during a turn do to requests and running calls,
  and which commands carry into the next turn.
- R-A6JEC, R-BWGME: the calls that a load replays or a `/clear` leaves behind are forgotten and never refused for this.
- R-PS4ZX, R-8SQ2T, R-XSS0B, R-77XBE, R-7KWMV: every cut text still fits its bound, the 500 bytes of an error's excerpt
  included.
- R-3CZP5: a mode's name is judged on the same kept text as before.
- R-PW8TS (`CONTRACT/direct-agents.md`): what pans a table and when a pan ends.
- R-48NJ4, R-F20D9 (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): the breaches of the catch-up, and the order
  in which a narrow heading gives way.
- R-5W6NH (`CONTRACT/terminal-links.md`): a paste is dropped once its field was left.
- R-43P5B, R-S3PJN, R-6JJR1 (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): one shared one-second clock, one
  handle for each view.
- R-RQX27, R-VE9DD: the test-only count adds nothing to a production path, and the narrow-heading test keeps using the
  real text system.

### Must change

The maintainer's three answers settle the texts of PR 2, and the maintainer approved them as quoted here.

- **R-2G0T3**, summary, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (PR 2). An approval rule made stricter.
  - Current: "cancel oversize, unshowable, or lost-tool-state/gap-invalidated requests with a notice"
  - Proposed: "cancel oversize, unshowable, or lost-tool-state/gap-invalidated requests, and requests about a call that
    counts as ended by Farhelm, with a notice"
- **R-2G0T3**, detail, a new paragraph after the one that begins "A call's own title is the one" (PR 2).
  - Current: no rule on requests about a call that Farhelm ended.
  - Proposed: "When a turn ends other than by a prompt sent during it (R-S4ME6), or output is lost, Farhelm ends the
    calls still running and drops what it kept of them, but the agent may still be working on one. While such a call is
    remembered, a request about it is answered cancelled with a warning, with or without a turn open, whatever fields it
    gives. That lasts until the agent itself ends the call or starts it again; any other update changes nothing."
- **R-2G0T3**, detail, the end of that new paragraph (PR 2). Settled by the answer about a restart or a lost connection.
  - Current: no rule.
  - Proposed: "Who ended a call is not saved, so once the driver is rebuilt from a checkpoint (after a supervisor
    restart, a lost connection to the agent host, or a Restart or Delete that failed and left the agent running), every
    ended call it remembers counts as ended by Farhelm. Accepted cost: a request under the ID of a call the agent had
    ended is then cancelled in the same way, also one that was already waiting if the checkpoint does not hold it yet."
- **R-2G0T3**, detail (PR 2). Settled by the answer about steps more than 256 back.
  - Current: "Evicting an ended call does not engage the guard, since a request under its agent ID is about a new call."
  - Proposed: "Evicting an ended call does not engage the guard: a request under its agent ID is then taken as one about
    a new call. Accepted gap: if Farhelm had ended that call, such a request shows only what the request gives."
- **R-2G0T3**, detail, the list of causes (PR 2).
  - Current: "a running call whose action was not kept (told apart from one with an earlier report Farhelm could not
    read or show), or an unestablished call while the lost-tool-state guard is active"
  - Proposed: "a running call whose action was not kept (told apart from one with an earlier report Farhelm could not
    read or show), a call that counts as ended by Farhelm, or an unestablished call while the lost-tool-state guard is
    active"
- **R-5B6V2**, detail, `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (PR 2). Follows R-2G0T3.
  - Current: "a request that comes before its call's start names the `id` that start then joins, and one about a call
    that already ended names a call of its own."
  - Proposed: "a request that comes before its call's start names the `id` that start then joins, and one about a call
    that already ended names a call of its own, except that one about a call Farhelm still remembers and counts as ended
    by itself rather than by the agent is cancelled (R-2G0T3)."
- **R-AE47K**, detail, the first accepted gap, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (PR 2). Follows
  R-2G0T3 and the answer about a restart or a lost connection.
  - Current: "a permission request about it is cancelled, as one about any call whose action was not kept is (R-2G0T3),
    and the call is reported cancelled when its turn ends."
  - Proposed: "a permission request about it is cancelled, as one about any call whose action was not kept is (R-2G0T3),
    also after its turn ended, as R-2G0T3 says of a call that Farhelm ended (an end the agent reports does not reach it,
    so only a new start lifts that), and the call is reported cancelled when its turn ends."
- `enforced_by` only, routine: R-2G0T3 and R-5B6V2 (PR 2), R-PW8TS (PR 3) and R-48NJ4 (PR 4) gain the new tests.
- The two history files named in PR 2 gain an entry with the maintainer's answers.

### Concerns

- R-3BX7G (what the helm and supervisor send): no. No message or field changes. A cancelled request uses the events that
  exist.
- R-6D400 (running hosts, adoption, checkpoints read across builds): yes, for adoption only. The bytes written stay the
  same and an older build reads them as before. What this build concludes from a saved ended call changes, on every
  adoption, reconnects included. Contracts: R-AE47K, `crates/agent-host/CONTRACT.md`.
- R-RDJKN (what the app fetches from the release site or the website): no.
- R-ZM4W8 (what survives a restart): yes, as above. The mark doesn't survive a restart or a lost connection, and the
  restored state errs towards refusing.
- R-QMPWJ (a session started by an older Farhelm): yes. Its ended calls count as ended by Farhelm. Formats 1 and 2 saved
  no ended calls; a call they left running under a digest-shaped ID is refused after its turn too. No path moves.
- R-C5698 (installer, updater, release): no.
- Older or newer components: no message, protocol version or saved field changes, so no snapshot fixture changes.
- What survives a restart, or what a running session needs after an update: see R-ZM4W8.
- Installer, updater, Mac bundle, release site: no.
- The commands agents are taught, or what an agent sees: the agent gets the answer `cancelled`, which it already
  handles, for requests that were shown before. No command changes.
- Outbound connection, credentials, trust, destructive action: yes, approvals (R-2G0T3, R-N40W8). Fewer requests can be
  approved and none more.
- A branch for one agent or provider outside its place: no.

## Release note

No release note needed.
