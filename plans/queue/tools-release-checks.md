# Tools: release checks and to-do tools

The maintainer's release tests report what really happened, stop getting stuck, and record a lesser check that could not
run without ending the whole test. The introduction's drawing stops naming Cursor, which Farhelm no longer offers for
new sessions.

## Goal

Release tests, for the person running them:

- When the updater writes its startup line late, the release trial waits for it instead of reporting it missing.
- When staging a trial fails before anything ran on the test Mac, the trial can be asked for again or stopped. When the
  staging command failed without leaving its directory on the test Mac, the documented `trial collect` works, records
  every check as blocked, and the pair can then be stopped.
- The trial's two readings of the app's start time agree whatever the time zone or the length of the process line.
- A bonus upgrade check waits for the local supervisor's upgrade before it looks at what survived.
- In the Skydive release test, a tool error in a P1 or P2 check makes that check could not run and leaves P2, ordinary
  cleanup and later bonus passes available. An error in a P0 or bonus check, and any login or permission stop, still
  stops the pair. The guide says the same everywhere.
- The Skydive import follows the app's process through every step, so an unexpected restart or a missing one is refused
  by the importing side as well as by the test Mac.
- A changed, missing or unreadable addendum file on the importing side no longer breaks or misjudges the import: the
  bonus check is judged against the text the test Mac was given.
- The step before Remove stops at once, with a reason, when a session's conversation was not captured.
- An interrupted machine pool is recorded as failed, not left as running.
- When the already started second machine has died, starting a pair fails before the graphical Mac is booted.
- A window that does not zoom and come back is a failed check. A single lost double-click is still a missed gesture when
  the other double-clicks show zoom working.
- The progress table names what stopped a failed pair's remaining checks also before the pair is deleted.

To-do and work tools:

- An effort brief may quote a `Status:` line inside a code block, and a status that exists only inside a code block does
  not count.
- A plan with an unclosed code block is refused by name instead of silently losing its effort link.
- Misplaced plan and effort links written as `**Plan**:` or `**Effort**:` are reported like the other forms.
- A blank line that contains only spaces after a plan link is accepted.
- The landing review page's test tries a misspelled plan field and a misspelled leftover field.
- Renewing a lease on test sandboxes is refused when all its machines became unusable during the renewal.

The introduction, for someone deciding whether to try Farhelm:

- The "Any agent" drawing on the project page and the docs Overview page no longer claims built-in integration for
  Cursor, in the light and the dark version.

## Outcomes

Every outcome is `fix code`. Line counts in the Completion criteria are estimates; no entry states a size gate.

- `trailing-todo-picker-read-efforts-unfenced-status.md` (PR 1): skip fenced lines with the scanner the plan code
  already uses, or read the status only from the header before the first section. Add the two samples as tests.
- `trailing-todo-picker-plan-links-ignores-open-fence.md` (PR 1): raise an error in `plan_links` when the scanner
  reports an open fence, with one test. The entry allows refusing open fences in the queue's own check instead.
- `trailing-todo-picker-bold-before-colon-links.md` (PR 1): allow emphasis marks on both sides of the colon in the two
  detector patterns, and add the two forms to the existing test.
- `trailing-todo-picker-indented-blank-line-plan.md` (PR 1): test for a blank line before testing for indentation, and
  add the input to the parser test.
- `trailing-review-page-unknown-fields-untested.md` (PR 1): add two assertions beside the existing effort case.
- `trailing-boat-tests-renew-toctou-usable-members.md` (PR 2): recompute the usable machines inside the second lock,
  with one test.
- `trailing-trial-override-races-updater-startup-log.md` (PR 3): poll the logs until the line appears, with a deadline
  longer than the login lookup's limit.
- `trailing-trial-staging-failure-wedges-pair.md` (PR 4): clear the pending task when staging fails before the guest has
  started. The entry's alternative is the failed-export escape Skydive has.
- `trailing-trial-ps-lstart-tz-and-width-mismatch.md` (PR 3): use the same fixed environment and full-width option in
  both places.
- `trailing-skydive-bonus-upgrade-skips-supervisor-wait.md` (PR 3): ask the existing wait to include the supervisor for
  this check as well.
- `trailing-brick-pool-serve-catches-exception.md` (PR 5): catch `BaseException` there, as the siblings do, and add one
  test.
- `trailing-dead-warmed-peer-boots-mac-guest.md` (PR 5): check the already started machines before the parallel boot.
  Having the pool notice a dead child as well is optional in the entry.
- `trailing-window-geometry-zoom-regression-downgraded.md` (PR 5): treat no size change as a missed gesture only when
  the later toggles show zoom working, and otherwise as a failure. Keep the existing missed-toggle test cases passing.
- `trailing-brick-transition-progress-undeleted-failed.md` (PR 5): show the recorded blocker for failed pairs too, and
  extend the existing test.
- `trailing-skydive-p1-p2-error-latches-automation-failure.md` (PR 6): mark the run failed only for errors in the top
  tier and for permission blocks, record the others as could not run, and align the guide's stop wording.
- `trailing-skydive-validate-addendum-raw-read-text.md` (PR 7): read the file through the existing guarded helper, or
  compare with the copy kept in the pending task, and add a test.
- `trailing-skydive-before-remove-omits-captured-check.md` (PR 7): require captured conversations in the before-remove
  step too, with one test case.
- `trailing-skydive-reconcile-skips-non-common-desktop-track.md` (PR 8): track every action's app process in the host's
  reconciliation, with a test per kind of transition.
- `trailing-overview-pillar-svg-advertises-retired-cursor.md` (PR 9): replace Cursor in that line and regenerate the
  drawings with the script. The maintainer chose to drop it and name nobody instead (see "Decisions already made").

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided on 2026-12-24:

- For the tool findings: "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest". A
  check that passes wrongly counts as corrupt evidence.
- For the review page's test: "Fix the ones with an obvious repair that guard real behavior, drop the rest".
- For the drawing: "Fix them all", each with the smallest correction that makes it true.
- What the "Any agent" drawing says: "Drop Cursor". It reads "Built-in integration for Claude Code, Codex, Pi, and more
  (depth varies by agent), plus any custom command." The Overview page's drawings change only on the maintainer's own
  request. This answer is that request, and it permits exactly those words.

The planner chose:

- Effort status: skip fenced lines rather than stop at the first section. It handles both samples with a function the
  file already uses, and adds no rule about where the line must stand.
- Open code block: refuse it in `plan_links`, not in the queue's own check, which would touch every queue command. No
  plan in the queue had an open fence when this was planned.
- Lost staging: save the assignment only when the staging command is about to be sent, and let the test Mac answer an
  export of a never issued assignment whose directory is missing. The first alone leaves the case the entry describes, a
  failed copy, stuck, because the coordinator cannot know whether a failed command began. Skydive's escape is not
  copied: it needs a new command option, and a stopped trial pair needs saved evidence that the escape does not produce.
- P1 and P2 tool errors: "top tier" is read as P0. Bonus errors keep stopping their pair as today, because the entry is
  about P1 and P2, the finding proposes keeping bonus with P0, and the guest-native runner stops there too.
- The operator's own `automation_failure` mark still stops the pair in every tier, because it is how a login or
  permission stop is reported. The guide now says when to use it.
- Zoom: "zoom working" means the trace shows the window both enlarging and returning to its ordinary frame. A window
  that only ever enlarges, or never does, is a failure, also when a drag had no effect either.
- Dead second machine: check it in the pair's start only. The pool's own detection is optional in the entry and would
  need a new state.
- Process tracking: do not write the restarted app's identity of the P2 step back to the pair. A repeated import checks
  the first P2 step against the stored one.
- Each larger fix has its own PR: the lost staging and the P1 and P2 tool errors are likely to pass 40 lines with their
  tests and guide text.
- No new command, option, saved state or setting anywhere in this plan.

## Implementation outline

Read `releasing/mac-vm-test/BRICK-TEST.md` in full before editing that directory (`releasing/AGENTS.md`), and
`.agents/validation.md` for scripts and tests. PRs 3 to 8 are validated with the recorded portable suite listed there;
no virtual machine, release, trial or Skydive command is run. Tooling assumes one user and no hostile local accounts
(R-JZ3D1), so none of these fixes needs protection against another account. Commit types are `chore` for PRs 1 to 8 and
`docs` for PR 9; none needs a changelog fragment.

### PR 1: to-do and plan tools

`scripts/todo-picker.py`, `scripts/test-todo-picker.py`, `scripts/plans-landing/test-landing.py`.

- `read_efforts`: collect `Status: ` lines only from the unfenced lines of `plans_queue._scan_fences(text)`. Everything
  after that (exactly one status, known value, title, slug) stays. Tests: a brief with `Status: open` and a later fenced
  `Status: 200 OK` reads as open; a brief whose only status is fenced is refused.
- `plan_links`: when `_scan_fences(text)` reports an open fence, raise `PickerError` naming the file and the unclosed
  code block, before looking for the section. Keep reading only the selected plans. Test: a plan with an unclosed fence
  above its `## Effort` section is refused; today its link is dropped without a word.
- `parse_bucket`: the two detector patterns accept `*` before and after the colon. Add `**Plan**:` and `**Effort**:` to
  `test_provenance_survives_a_second_assignment`, in positions where the link is malformed. Underscore emphasis is not
  covered: nobody asked for it, and the patterns' leading word boundary would not match it.
- `parse_bucket`: move the branch for blank lines before the branch for indented lines. Test: a valid plan link followed
  by a line of two spaces parses as assigned.
- `test_review_page_validation_refuses_legacy_and_malformed_inputs`: assert `landing.Refusal` for an unknown plan field
  ("unknown plan summary field") and for a leftover with `decision-needed` ("has unknown field"). The code already
  refuses both; only the claimed coverage is missing.

### PR 2: sandbox leases

`scripts/boat/boat-tests.ts`. `runRenew` reads the usable machines under the first lock, pushes their deadlines without
the lock, and writes the lease under a second lock without looking again. Move the second lock's body into a small
function that takes the held lock and calls the existing `renewMembers(current, readPool())` before `writeLease`; it
already refuses with "has no usable member left". Update the docstring of `renew`.

Test, in the same file, with a temporary `config.scratch` as the lock tests in `scripts/boat/pool.ts` do: write a lease
and a pool, mark every member dirty as if that happened between the locks, and expect the refusal and an unchanged lease
file. No `boat` command runs. Deadlines already pushed on a refused renewal stay pushed, as today when the lease is
released meanwhile.

### PR 3: release trial observations

All in `releasing/mac-vm-test/`.

- `trial_guest.observe`, action `override`: repeat `ops.perform('update_logs')`, which only reads a file, until the line
  with `FARHELM_DESKTOP_UPDATE_LATEST override is active` appears or 60 seconds pass, with a short pause and an injected
  clock and pause as `wait_for_quit` has. The app's login lookup may take 30 seconds before the updater starts. Keep the
  last reading in the facts and the existing error on timeout. The log may not exist yet, which `update_logs` reports as
  unavailable. Do not repeat the launch. Tests: the line appears on the third reading; it never appears and the same
  error comes at the deadline.
- `trial_commands.desktop` and `trial_monitor.local`: both run `/bin/ps` with `-ww` and with exactly `LC_ALL=C` and
  `TZ=UTC` as environment. Tests: both calls receive the same environment and the full-width option.
- `trial_commands.gate`: the wait after a restart includes the supervisor when `relaunch_checks_app_only(ops.task)` is
  false, the rule the guest-native runner uses. The two P0 upgrade pairs keep judging the app alone. Test: a bonus
  upgrade waits for the supervisor, a P0 upgrade pair does not. The other pairs never restart into an update.

### PR 4: lost staging of a trial

All in `releasing/mac-vm-test/`.

- `trial.transition`, `ask`: keep setting the pending task in memory, but drop the save that follows it.
  `trial_guest.execute`: save the run immediately before `control.mutate`. Every command reloads the run from its file
  under the lock, so a refused source, a stopped guest or a changed SSH binding leaves no assignment, while a crash or a
  failure from that point on still finds it. Nothing else may save the run in between; nothing does today. Skydive keeps
  its own save before staging, and the added one is harmless there. Update the docstring of `transition`: the
  reservation is saved just before the command is sent.
- `BOOTSTRAP` in `trial_guest.py`: for `export` and `inspect` of a task that was never issued, when its directory does
  not exist, print an empty record and exit: the action, the three identity fields, `ok`, no steps, and an unhealthy
  monitor with no events and no gaps. `trial_commands.transfer` already accepts a never issued task without history, but
  the bootstrap fails before reaching it. An issued task keeps failing there, since its history is lost. `collect` then
  blocks every check, and its saved evidence satisfies `trial_lifecycle.stop`. Skydive uses the same bootstrap and gets
  the same answer.
- `TRIAL.md`, the recovery paragraph: a refusal before anything was sent leaves no assignment, so `trial ask` can be
  repeated or the pair stopped; after that, use `trial collect` as now.

Tests, reading the state back from its file: a refused source, a stopped guest and a changed SSH binding each leave no
pending task; a failed command keeps it, and a following collect with the missing directory blocks every check and lets
the pair stop; an issued task with a missing directory still fails.

### PR 5: machine pool, pair start and result reading

All in `releasing/mac-vm-test/`.

- `brick_pool.serve`: catch `BaseException`. Recording, message and re-raise stay. Test: `run.pause` raises
  `KeyboardInterrupt`; the pool is recorded as failed and the interrupt still leaves the function.
- `control.start_pair`: check the state of every already started role before `_parallel`, with the same refusal, and
  drop the check inside `boot`. The readiness wait stays. Test beside
  `test_pair_rechecks_warm_peer_without_a_second_start`: a stopped peer refuses and `start` is never called.
- `window_geometry.require_frame_changes`: replace the zoom loop. The third frame is the ordinary one. Each of the four
  zoom frames must be the ordinary frame or one single enlarged frame with a larger area; anything else is the existing
  zoom failure. The four toggles must show at least one enlargement and one return, else the same failure. When both
  were seen but some toggle changed nothing, it is a missed gesture as today. Drag checks, the later control samples and
  the order "real faults before missed gestures" stay. Tests: shrunk and shifted frames that stay put, a window that
  never zooms, and one that enlarges and never returns are plain failures, also with the operator's blocked mark; the
  existing cases in `test_skydive.py` and `test_window_geometry.py` pass unchanged.
- `BRICK-TEST.md`, the paragraph on gestures without effect: keep the unavailable result when Finder also stays
  stationary for a lost drag or a missed double-click, and say that a window that never zooms and returns is a failure.
- `brick_transition.progress`: for a check without a result on a pair that has been prepared, compute the block and
  cause first. Show **Could not run** when the pair failed or was deleted, when it carries a preparation error or an
  automation failure, or when a block exists; the existing wording applies, and "pair closed before check" stays for a
  deleted pair. A pair that is pending or being prepared, and a ready pair without a block, keep **Not yet run**. Extend
  `test_deleted_pair_keeps_the_blocker` with the ready and failed states and a preparation error;
  `test_progress_distinguishes_scope_from_chain_skips` stays as it is. Align `BRICK-TEST.md`, which says to leave a
  blocked check's pending dependents **Not yet run**: that holds only for checks that can still run.

### PR 6: tool errors in P1 and P2

All in `releasing/mac-vm-test/`.

- `skydive.record`: the two places that turn a missing or contradictory check into an automation failure do so only when
  `tier(entry, key)` is P0 or bonus. For P1 and P2 the check is recorded as could not run and the loop goes on;
  `run.settle()` already skips later P1 checks. An explicit `automation_failure` in the reply stops as today.
  `skydive.collect`: the made-up reply for an interrupted staging names an `automation_failure` only when the first
  check is P0 or bonus. Failures from a lost owner or a lost export stay. `brick_test.py` around its P1 handling shows
  the behavior to match. Tests: a P1 command error with its row omitted leaves no automation failure, skips later P1
  checks and allows the P2 request; a P2 announcement timeout allows ordinary cleanup; a rejected P1 result does not
  latch; an interrupted P2 staging does not latch; the same error at P0 and at bonus still does;
  `test_dispatched_send_and_independent_failure` keeps its explicit mark.
- `BRICK-TEST.md`: the reply instructions reserve `automation_failure` for a login or permission stop in any tier and
  for another tool failure in a P0 or bonus check, and have a P1 or P2 tool error reported as a blocked row. The
  sentences "Model, tool or permission failures stop the current attempt" and "Other failed or incomplete checks, and
  any automation failure, use the procedure below" name the same division, so they agree with the guide's opening rules
  on P1 and P2. The guest-native runner's description of a single stopped attempt is correct and stays.
- `RECIPE.md`, the sentence that a permission, login or tool refusal during a check stops and retains the failed
  attempt: add that `BRICK-TEST.md` says which checks such a failure stops.

### PR 7: Skydive evidence

All in `releasing/mac-vm-test/`.

- `skydive_commands.validate`, action `extra`: compare the digest with `entry['pending_task']['addendum']`, the text the
  test Mac received, and stop reading `addendum.md`. Tests: the file is changed or gone after dispatch and the check
  still imports; a digest of another text is refused.
- `skydive_commands.menu`, `before-remove`: after recording the original conversations, refuse when a row has no
  `captured_conversation`, with one fixed sentence added to the safe reasons in `trial_commands.failure`. It is a tool
  refusal, not a product failure. Test: one of the two sessions has no captured conversation.
- `releasing/CONTRACT.md`, front matter only: declare that the release tools read the app's and the supervisor's
  databases, which they already do and this check relies on. Directly after the `depends` line add
  `wire_depends = ["crates/farhelm-helm/src/store","crates/farhelm-supervisor/src/store"]`, and run
  `python3 -B scripts/spec-for check`. No rule text changes.

### PR 8: the app's process in the Skydive import

`releasing/mac-vm-test/skydive.py`, `reconcile`. Mirror what `skydive_commands.probe` does on the test Mac, with the
same `track_desktop`: track every action except `installed` and the ordinary `stage`; for the P2 assignment, whose
`stage` observes the app, start from the identity stored for the pair; treat `bell`, `normal` and `launch-again` as
`restarted`. Require `reopen`'s `transition` to name the tracked process. Only the common actions keep updating the
pair's stored identity. Remove `cross_check`'s comparison of a frame's app with the one at launch, which the tracking
now covers; its window comparison stays. The frame samples' process is already checked by
`window_geometry.require_samples`, so nothing is added there.

`test_skydive.py`'s `observe` helper gives every step the same process and has to give a new one after each relaunch.
Tests: an unexpected change in an ordinary later step (a window frame among them), a missing change at `bell`, `normal`
and `launch-again`, a P2 `feed` with another process than the stored one, and a `reopen` whose transition names another
process are each refused; a complete P0/P1, P2 and bonus run imports; a repeated P2 import gives the same answer.

### PR 9: the introduction's drawing

Before editing, read `website/AGENTS.md`, `website/EDITORIAL_RULES.md` and `.agents/docs-media.md` in full.

In `website/scripts/render-svgs.mjs`, the "Any agent" block, change the line `Codex, Cursor, Pi, and more (depth varies`
to `Codex, Pi, and more (depth varies`. The lines before and after it stay, so the drawing reads "Built-in integration
for Claude Code, Codex, Pi, and more (depth varies by agent), plus any custom command." Run
`node website/scripts/render-svgs.mjs` and commit what it writes. Run on an unchanged copy, the script reproduced every
checked-in file; with this edit only `website/src/assets/intro/pillars-dark.svg` and `pillars-light.svg` changed. Any
other changed file means the drawings drifted: stop and find out why, and never edit an SVG by hand. The README and the
Overview page show the files and need no edit; their text does not name Cursor. Start no preview server.

There is no test that would fail without this; the check is the diff and a look at both drawings.

## PR stack

| PR | Bookmark                | Findings                                                            | Rough size | Rule files edited                      |
| -- | ----------------------- | ------------------------------------------------------------------- | ---------- | -------------------------------------- |
| 1  | `01-todo-tools`         | effort status, open fence, bold links, blank line, review page test | 75 lines   | none                                   |
| 2  | `02-lease-renewal`      | renewal recheck                                                     | 30 lines   | none                                   |
| 3  | `03-trial-observations` | updater line, process start time, supervisor wait                   | 60 lines   | none                                   |
| 4  | `04-lost-staging`       | lost staging                                                        | 50 lines   | none                                   |
| 5  | `05-pool-and-results`   | pool interrupt, dead peer, zoom, progress table                     | 110 lines  | none                                   |
| 6  | `06-lesser-tool-errors` | P1/P2 tool errors                                                   | 60 lines   | none                                   |
| 7  | `07-skydive-evidence`   | addendum, captured conversations                                    | 30 lines   | `releasing/CONTRACT.md`, manifest only |
| 8  | `08-skydive-process`    | app process in the import                                           | 60 lines   | none                                   |
| 9  | `09-overview-drawing`   | Cursor in the drawing                                               | 6 lines    | none                                   |

## Dependencies

None. No plan in the queue changes these scripts or the drawing. PRs 3 to 8 edit neighboring code, tests and guides in
one directory, which the stack's order settles.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tools-release-checks`: after claiming the plan, find its directory with
`cargo xtask records path plan/tools-release-checks`, then invoke the `agent-resumeable` skill with that file's absolute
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tools-release-checks/<nn>-<short-name>`. Never mark a
PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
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
`farhelm-plan-tools-release-checks-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-JZ3D1: the tooling assumes a single-user machine; no defence against other local accounts is added.
- R-JZ3D1, R-AZJV7: process numbers are compared only within one run, which the tooling rule allows; the app's stored
  identity stays its number together with its start time.
- R-6HKFY: a checkout runs one tooling command at a time; the lease recheck adds no support for overlapping runs in one
  checkout.
- R-WVX02: startup logs that the update override is active; the trial waits for that line and does not change it.
- R-EDQ5V: the override stays with one launch; the check that it is gone after the restart stays.
- R-K6TGZ: after Restart to update the new version replaces the old supervisor in order; the bonus check waits for that
  and still fails when it does not happen.
- R-PZE0Q: the announcement test launch keeps its exact file name and stays a launch of its own.
- R-N25GD: on the Mac, double-clicking the title band's empty background zooms the window and repeating it restores the
  prior frame; the release test fails a window that does not do both, and changes nothing in the window itself.
- R-WQSFF: Cursor is not offered for new sessions, while existing sessions stay readable; the drawing stops
  contradicting the first half.
- R-9BQA6: Cursor has no conversation tracking, automatic Resume, hooks or instruction injection, so the drawing must
  not list it as a built-in integration.
- R-VY0JW: the introduction's artwork is a short hook; the drawing gets no qualification.
- R-T9XA9: published release notes and their screenshots stay as published.
- R-KP123, R-RKPP6: no release tool here signs, publishes or reads a signing key.
- R-12NBF: nothing here touches the test automation bridge or puts it in a build.

### Must change

No rule. PR 7 adds one manifest line to `releasing/CONTRACT.md`. No rule describes these tools' behavior, and the
drawing is brought in line with the rules above.

### Concerns

- R-3BX7G: no. No message between the desktop app and a supervisor changes. The guest records the release tools exchange
  are private to one checkout's run.
- R-6D400: no. Terminal and agent hosts are only observed.
- R-RDJKN: no. No fetched file or feedback format changes.
- R-ZM4W8: no. No product data changes, and the release tools' own run files keep their format.
- R-QMPWJ: no. No session launch or resume path changes.
- R-C5698: no. The installer, the updater and what a release publishes are untouched; only tests of them change.
- Does it change what an older or newer component sees? No.
- Does it change what survives a restart, or what a running session needs after an update? No.
- Does it change the installer's or updater's layout, the Mac bundle, or what the release site serves? No.
- Does it change the CLI surface agents are taught, or what an agent sees in its terminal? No.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? No. A P1 or P2 tool
  error now permits ordinary cleanup of the test machines. That still requires passed P0 checks where the pair has them,
  a result for every P1 and P2 check in scope, and retained evidence for every result except a recorded skip.
- Does it add a per-harness or per-provider branch in shared code? No.

## Release note

No release note needed.
