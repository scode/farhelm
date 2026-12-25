# App updates follow the setting

Turning off automatic updates in the Mac app also stops an update that is still downloading. Checks for updates say
truthfully what happened, on screen and to a screen reader, and a busy moment no longer costs a day of automatic checks.

## Goal

- A warning about an interrupted install or uninstall, or about an installation that cannot be read, says that updates
  are paused. A warning that updates can't be verified says that Farhelm can't update itself. None of them claims that
  only automatic updates are affected.
- After automatic updates are turned off, a background update that is still downloading makes no further request and
  installs nothing, and stopping for that reason shows no failure. A request already under way may finish; if it fails,
  or what it brought does not verify, that shows as it does today. An earlier failure that still shows stays. If the
  user asked for a check meanwhile, it goes on. An installer that has already started finishes.
- A check the user asks for after the running app was moved out of `~/Applications` says that this copy can't be updated
  and what to do. An automatic check stays quiet. Neither counts as a success that ends an earlier automatic failure.
- A reinstall warning goes away with the first check that finds nothing newer, also when that check is automatic and an
  installed update (one that was not withdrawn) is waiting for a restart.
- When the user's own check finds another install running, the app's automatic checks go on as they would have without
  it, including the quick retries already under way.
- A screen reader in the Mac app hears Checking…, Installing…, Up to date, Check failed and Update ready for a check the
  user asked for, and Check failed when an automatic failure is shown. Two requests with the same answer are each heard.
  Nothing changes on screen.

## Outcomes

- `trailing-updater-warnings-claim-only-automatic-paused.md` (`fix code`, PR 1): say that updates are paused, or that
  Farhelm can't update itself, without `automatic`, and adjust the strings in the tests. No size gate.
- `reinstall-warning-survives-automatic-check.md` (`fix code`, PR 1): do the nothing-newer check before the hold-back,
  or clear the notice there when nothing newer exists; add a test. Size gate: about 100 lines (code, tests and docs, not
  counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment).
- `busy-user-check-cancels-automatic-retry.md` (`fix code`, PR 1): on a busy result, keep the retry schedule whoever
  started the check; add a test. No size gate.
- `update-check-silent-after-app-moved.md` (`fix code`, PR 2): give this case its own result: a check the user asked for
  says that this copy was moved and can't be updated, an automatic one stays quiet, and neither clears an earlier
  failure. No size gate.
- `update-installs-after-automatic-updates-off.md` (`fix code`, PR 3): pass the permission check into the install step,
  ask it before each request and before starting the installer, and end quietly when it says no. Size gate: about 100
  lines, counted the same way.
- `update-results-not-announced.md` (`fix code`, PR 4): keep a polite live label mounted beside the version, holding the
  status words or the hidden "Update ready" words as its value, renewed per request; test the live property; correct the
  two comments and the parity note. Size gate: about 100 lines, counted the same way.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, all of 2026-12-24:

- "Should every message that says something untrue, or gives advice that can't work, be corrected?" Answer: "Fix them
  all". It covers the warning texts.
- "Should an action that fails, is refused or is dropped always say so where you are looking?" Answer: "Fix them all".
  It covers the check after a move.
- "Should adding, updating, removing and resuming a host work from the host's real state, and never leave you stuck?"
  Answer: "Fix all, and let a container host's address change". It covers the busy check.
- The other three were recorded without a question, because the rules already state the behavior: R-CTYXR for the
  download, R-VJ0SC and R-B4A43 for the reinstall warning, and R-CN3TN, R-2F4JF and R-6JCBQ for the announcements.

The planner's:

- One sentence serves every case where the app finds no installation with a record at its place: "no installation that
  can be updated was found in ~/Applications, so this copy can't be updated — if you moved the app, move it back and
  check again". The app cannot tell a move from a deletion, or from an app that is there without its record, so the move
  is a condition. Moving it back works, because the installation's record travels inside the app. The sentence does not
  advise a reinstall: after a move that would leave two copies, and an app without a record is one the installer
  replaces only when it recognizes it as its own from before records existed.
- An update that stops because the setting went off, during the download or just before it, ends quietly with a result
  of its own that is not a success. Nothing new is shown, and an earlier automatic failure stays, as R-C5R6A asks. The
  existing stop just before the install counts as a success today and would clear it, so it returns the new result too.
- A request that was under way when the setting went off and then really fails still shows its failure (R-68QRQ). The
  outcome asks for a quiet end when the permission check says no, and hiding real failures would need an exception to
  that rule and another branch near PR 3's gate.
- An installer that has already started is not killed. The outcome asks for a check before starting it, no more.
- The announcement uses `gpui_component::live_region::LiveRegion`, which GPUI Kit (already a dependency) ships for
  exactly this. It writes the live property, the name and the value, and its node can be inspected in a test without
  changing vendored code. The app's two other live labels set the property through `a11y_synthetic_children`, which no
  test can read back without such a change; they stay as they are.
- The announcing label is separate from the visible status and has no size, as the outcome describes. Someone who
  browses the header with a screen reader therefore meets the status words twice while they show. Making the visible
  status itself the live label would lose its hover help and could not hold "Update ready".

## Implementation outline

All updater code and its tests are in `crates/farhelm-desktop/src/updater.rs`.

### PR 1: truthful warnings, the stale reinstall warning and the retry schedule

- **Warnings.** Four strings: in `readout()`, "A previous Farhelm install didn't finish, so updates are paused.", "A
  previous Farhelm uninstall didn't finish, so updates are paused." and "Farhelm can no longer verify updates, so it
  can't update itself."; in `check_and_install`, "couldn't read the Farhelm installation, so updates are paused:
  {problem}". The rest of each text stays. Correct the comments that say the same thing: the one inside `readout()` and
  the doc of `UpdaterState::interrupted`. Adjust the expected string in
  `the_reinstall_notice_keeps_each_activity_and_ends_with_the_command`, and assert the "updates are paused" words in
  `an_interrupted_installation_pauses_updates_with_a_notice`. R-D93D2, R-VJ0SC, R-922JP.
- **Reinstall warning.** In `check_and_install`, move the `!build_is_newer(&latest, &baseline)` block, which clears the
  notice, above the `automatic_should_wait` return. It handles both reasons for the notice (R-BZ2CF). The hold-back
  still comes before any install (R-03PZA), and an automatic run no user joined still shows nothing. New test
  `a_waiting_update_does_not_keep_a_stale_reinstall_notice`: running 1.0.0 with 1.1.0 installed and waiting, a user's
  check of an unverifiable 1.2.0 sets the notice; an automatic check with 1.2.0 still latest keeps it; one with 1.1.0
  latest clears it, and nothing is installed. The last step fails today.
- **Retry schedule.** In `run_check`, keep the previous `last_check` before overwriting it. On `CheckResult::Busy`,
  restore it, whoever started the check; the branch that sets `None` goes. An automatic check ran only because it was
  due by that value, so it is due again at the next tick. New test `a_busy_user_check_keeps_the_automatic_schedule`: an
  automatic check ends busy, then the user's check ends busy, then the lock is free, and the next wake installs without
  the clock moving. A second case has an ordinary check first, then a busy user's check, and the next wake does not
  check again.

### PR 2: a check after the app was moved

- Add a `CheckResult` variant for "nothing installed at the app's place", holding the sentence above.
  `check_and_install` returns it where it now returns `Success(Activity::Idle)` for a snapshot without a record and
  without a `record_problem`. `activity()` maps it to `Activity::Failed`, so a user's check shows Check failed with the
  sentence in the hover. It is not in the `qualifies` match, so an automatic run shows nothing, and it is not `Success`,
  so `retain_failure` survives.
- A user's check still replaces the words of an earlier automatic failure with its own, as any failed user check does
  (R-C5R6A); what the outcome forbids is clearing it as if a check had succeeded.
- The existing test `every_early_stop_still_reads_advisories_and_an_unreadable_record_is_shown` runs its cases as the
  user's check: extend its assertion so that "no installation" also shows its sentence. New test
  `a_check_without_an_installation_keeps_an_earlier_failure`: an automatic install failure is shown, then an automatic
  check finds no installation, and the same failure with the same `notice_id` still shows; from a clean start the same
  automatic check shows nothing. The first part fails today.
- In `docs/install_uninstall.md` (R-GD5AH), after "a build from main never updates itself.", add: "If you move the app
  out of `~/Applications` while it runs, a check you ask for fails and says that this copy can't be updated."
- Not built: watching for the move, or noticing it before a check.

### PR 3: the setting stops a download

- Extend `InstallFn` with a `&dyn Fn() -> bool`, as `AdvisoriesFn` has. `check_and_install` passes a closure over
  `check_allowed`, which already means "a user joined, or automatic updates are on". `run_installer` hands it to
  `install_release`, which asks before each of its three fetches (wrap `fetch` once at the top, so that one place covers
  all three) and once more right before `run`. A refusal is a small typed error, like `StateChanged`.
  `check_and_install` turns it into a new `CheckResult::Stopped` with a log line, and the existing check before
  Installing… is published returns the same. `activity()` maps it to `Activity::Idle`; it is not `Success` and not in
  the `qualifies` match, so nothing new shows and `retain_failure` survives (R-C5R6A).
- New test `turning_automatic_updates_off_stops_an_update_still_downloading`: an engine whose install step calls the
  real `install_release` on the signed fixture release, with a fetch that turns the setting off during the first, second
  or third request. Unjoined, no later request is made, the installer does not run, and an earlier automatic install
  failure still shows with the same `notice_id`; joined by the user at the same moment, everything runs. The third case
  is the one that covers the check before the installer.
- 18 test fakes take the extra closure argument, one line each, which is much of what brings this near its gate. The
  estimate counts a changed line once and includes the rule and document texts. If it goes over, first shorten the new
  test, and never drop one of the four checks.
- Do not capture the permission in the closure that `start` builds to spare the fakes: that would copy `check_allowed`.
- In `docs/install_uninstall.md` (R-GD5AH), after "in the settings dialog (the gear at the foot of the navigation
  rail).", add: "This also stops an update that is still downloading, unless you have asked for a check meanwhile; an
  installer that has already started finishes."
- Not built: cancelling a request in flight (at most 60 seconds, and R-CTYXR lets it finish) or stopping an installer.

### PR 4: screen readers hear the status

- In `crates/gui/farhelm-gui/src/update_readout/view.rs`, add a small function that returns the `LiveRegion` for a
  readout and its shown status: the text is the shown status's `text()`, else "Update ready" when
  `announce_update_ready(readout)` holds, else empty. Its id combines a fixed name with `notice_id`, so a new request is
  a new node and an identical answer is announced again. Style it `.absolute().size_0().overflow_hidden()`. `render`
  always adds it as a child beside `self.status(..)`.
- Correct the module doc in `view.rs` and the doc of `InlineStatus::text` in
  `crates/gui/farhelm-gui/src/update_readout.rs`, and remove the gap from
  `docs/gpui/parity/desktop-integration-and-linux-packaging.md`.
- New test in `crates/gui/farhelm-gui/src/update_readout/view/tests.rs`, `update_answers_are_announced_per_request`: for
  each status, for a user's finished update and for one that arrived without the user, build the region, write its node
  with `Element::write_a11y_info`, and check the polite live property and the value. Then, in a drawn window, the region
  is there while nothing shows, holds the words while they show, is empty after Check failed is dismissed, and has
  another id after a second request with the same answer.
- The test window records clipped text too, so the region's hidden words would satisfy that file's `shows` helper. Make
  the helper count only text with non-empty `visible_bounds`, or the existing tests would stop proving that the words
  are visible. The screenshot goldens must not change.
- Uncertain: nothing here was heard with VoiceOver. From the accessibility library's source, macOS announces a live node
  that appears with a value or whose value changes. When the header is redrawn elsewhere (a narrow window, a
  reconnection), a status that still shows may be announced once more; that is accepted.

## PR stack

| # | Bookmark                    | Findings                                                                                                                                         | Rough size         | Rule files edited                                                                                                                                             |
| - | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-warnings-and-retries`   | `trailing-updater-warnings-claim-only-automatic-paused`, `reinstall-warning-survives-automatic-check`, `busy-user-check-cancels-automatic-retry` | 15 + 30 + 35 lines | `crates/farhelm-desktop/src/updater/INTERNALS.md`, `crates/farhelm-desktop/src/updater/CONTRACT.md`, `SHARED/updater-installer.md`, `CONTRACT/app-updates.md` |
| 2 | `02-moved-app`              | `update-check-silent-after-app-moved`                                                                                                            | 60 lines           | `CONTRACT/app-updates.md`, `SHARED/updater-installer.md` (and `docs/install_uninstall.md`)                                                                    |
| 3 | `03-setting-stops-download` | `update-installs-after-automatic-updates-off`                                                                                                    | 90 lines           | `CONTRACT/app-updates.md`, `crates/farhelm-desktop/src/updater/INTERNALS.md` (and `docs/install_uninstall.md`)                                                |
| 4 | `04-announce-status`        | `update-results-not-announced`                                                                                                                   | 85 lines           | `crates/gui/farhelm-gui/src/desktop/INTERNALS.md`, `CONTRACT/app-updates.md`                                                                                  |

## Dependencies

None. No queued plan changes the app's updater or its readout. Shared text only: the planned `tests-installer-and-app`
work edits other tests in `crates/farhelm-desktop/src/updater.rs`, and `host-updates-land-safely` edits other sentences
of `docs/install_uninstall.md`.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/app-updates-keep-choices`: after claiming the plan, find its directory with
`cargo xtask records path plan/app-updates-keep-choices`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/app-updates-keep-choices/<nn>-<short-name>`. Never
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
`farhelm-plan-app-updates-keep-choices-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-CTYXR: an automatic check starts no further request once automatic updates are off; one under way may finish.
- R-K3NRV: no background advisory request with the setting off.
- R-GD5AH: `docs/install_uninstall.md` changes with the update behavior.
- R-NBFN5: a setting that cannot be read counts as off, for the download too.
- R-6F174, R-YSM2V, R-XW4KD, R-5FG5M, R-SQN3A, R-YPVHK: verify first, then run; leave a started installer alone; the
  Installed record decides success.
- R-DCHSH, R-F3P3A: nothing withdrawn is installed, and nothing over a withdrawn waiting update.
- R-K3BGZ, R-YNAR0: every early stop still reads the advisories, the moved app included.
- R-VJ0SC, R-B4A43, R-BZ2CF: the reinstall warning ends when a check finds nothing newer, whichever refusal set it (a
  withdrawn waiting update still stops the check first, as today).
- R-ZYV1J, R-AXW72, R-E5MAA: verification and upgrade-floor refusals keep their own warning.
- R-03PZA: with an update waiting, an automatic check installs nothing.
- R-SKPW1, R-S32AJ, R-E56Z2: a busy or changed installation is no failure; automatic checks retry quietly.
- R-T6ZEB, R-MYEV3: a daily check on the wall clock, with the last check's time in memory only.
- R-D93D2, R-NS21G, R-922JP, R-YFVCG: the interrupted and unverifiable warnings keep their mark and command.
- R-1FC7C: another account that holds the lock is accepted, without a notice.
- R-YYY18, R-MGK8H, R-G364H: the locked read comes first, and nothing is installed without a readable, complete
  installation.
- R-C5R6A, R-X71FE: only a successful check, a newer version or a dismissal ends an automatic failure.
- R-0Z1WY, R-KQ5YV, R-68QRQ, R-2M1X2, R-J3YS3, R-MEVRJ: which failures show, for whom, and under which identity.
- R-BYZY5, R-A2W40: a user who joins a run gets that run's outcome.
- R-0GZCQ: a failed check the user asked for gives a concrete reason.
- R-X654M: no new outbound connection.
- R-CN3TN, R-ZD7S5, R-NC66B, R-M0TFZ, R-H7RFS: what the status says and when; the announcement never shows on screen.
- R-BN6N3: GPUI Kit only for `Root`, text inputs and named primitives, in the app crate; `LiveRegion` is such a
  primitive.
- R-SAMRN: the region's id is a component name with a domain id.
- R-R6TZG: status text is available to assistive technology.

### Must change

All of these are feature-level or module rules and follow from the outcomes. None needs the maintainer. Where a rule
only gains a test, its text stays: R-CN3TN's `enforced_by` gains
`test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::update_answers_are_announced_per_request` (PR 4),
R-VJ0SC's and R-B4A43's `enforced_by` gain
`test:crates/farhelm-desktop/src/updater.rs::a_waiting_update_does_not_keep_a_stale_reinstall_notice` (PR 1), and
R-CTYXR's gains
`test:crates/farhelm-desktop/src/updater.rs::turning_automatic_updates_off_stops_an_update_still_downloading` (PR 3).

**R-HYJF9**, `crates/farhelm-desktop/src/updater/INTERNALS.md`, PR 1, follows from the outcome. Current summary:

> - R-HYJF9: The automatic check runs only when automatic updates are on and either 24 hours of wall-clock time have
>   passed since the last check or the clock reads earlier than the last check.

Current detail:

> Beyond R-T6ZEB (a check again once a wall-clock day has passed since the last): a clock that now reads earlier than
> the last check also makes the check due (still only with automatic updates on), so a corrected clock cannot postpone
> checks.

Proposed summary:

> - R-HYJF9: The automatic check runs only when automatic updates are on and either 24 hours of wall-clock time have
>   passed since the last check or the clock reads earlier than the last check; a check that ended busy does not count
>   as the last check (R-ZM85R).

Proposed detail (its Why stays):

> Beyond R-T6ZEB (a check again once a wall-clock day has passed since the last): a clock that now reads earlier than
> the last check also makes the check due (still only with automatic updates on), so a corrected clock cannot postpone
> checks. A check that ended busy, whoever asked for it, leaves the time of the last check as it was.

`enforced_by` gains `test:crates/farhelm-desktop/src/updater.rs::a_busy_user_check_keeps_the_automatic_schedule`.

**R-ZM85R**, `SHARED/updater-installer.md`, PR 1, follows from the outcome. Its history records that the maintainer
accepted another account holding the lock; that stays as it is. Current summary:

> - R-ZM85R: A busy installation lock (or installer exit 74) ends the check as busy: nothing installed; automatic checks
>   retry at the next minute tick silently; a user's check shows why.

Current detail:

> Beyond R-SKPW1 (a concurrent install or uninstall is not a failure; automatic checks retry about a minute later
> silently, and a user's check says why it did nothing): a busy lock ends the check as "busy". Nothing is installed; an
> automatic check shows no failure notice and runs again at the next one-minute tick instead of the next day; a user's
> check shows the reason. An installer that finds the lock busy past its own wait exits 74 (`BUSY`) and is treated the
> same. Automatic checks keep retrying quietly for as long as the lock stays busy, including while another local account
> holds it (R-1FC7C).

Proposed summary:

> - R-ZM85R: A busy installation lock (or installer exit 74) ends the check as busy: nothing installed; automatic checks
>   retry at the next minute tick silently; a user's check shows why and leaves the automatic schedule as it was.

Proposed detail:

> Beyond R-SKPW1 (a concurrent install or uninstall is not a failure; automatic checks retry about a minute later
> silently, and a user's check says why it did nothing): a busy lock ends the check as "busy". Nothing is installed; an
> automatic check shows no failure notice and runs again at the next one-minute tick instead of the next day; a user's
> check shows the reason and leaves the automatic schedule as it was, quick retries included. An installer that finds
> the lock busy past its own wait exits 74 (`BUSY`) and is treated the same. Automatic checks keep retrying quietly for
> as long as the lock stays busy, including while another local account holds it (R-1FC7C).

`enforced_by` gains `test:crates/farhelm-desktop/src/updater.rs::a_busy_user_check_keeps_the_automatic_schedule`.

**R-SKPW1**, `CONTRACT/app-updates.md`, PR 1, follows from the outcome. Current summary (the detail has only its test):

> - R-SKPW1: A concurrent install/uninstall, or one changing the installation mid-update, is not a failure: automatic
>   checks retry about a minute later silently; a user's check says why it did nothing.

Proposed summary:

> - R-SKPW1: A concurrent install/uninstall, or one changing the installation mid-update, is not a failure: automatic
>   checks retry about a minute later silently; a user's check says why it did nothing and leaves the automatic schedule
>   as it was.

Proposed detail:

> Such a check does not count as the last check that R-T6ZEB's day runs from, whoever asked for it.

`enforced_by` gains `test:crates/farhelm-desktop/src/updater.rs::a_busy_user_check_keeps_the_automatic_schedule`.

**R-0711V**, `CONTRACT/app-updates.md`, PR 2, follows from the outcome. The heading becomes "An unreadable or missing
installation". Current summary (the detail has only its tests):

> - R-0711V: An installation record that exists but cannot be read is shown as a failed check.

Proposed summary:

> - R-0711V: An installation record that exists but cannot be read is shown as a failed check. When the app's place
>   holds no installation with a record, a user's check says that this copy can't be updated; an automatic one stays
>   quiet.

Proposed detail:

> The second case is mostly an app that was moved or deleted while it ran; an app there without a record counts too. In
> that case, neither a user's check nor an automatic one ends an earlier automatic failure (R-C5R6A), since nothing was
> checked successfully.

`enforced_by` gains
`test:crates/farhelm-desktop/src/updater.rs::a_check_without_an_installation_keeps_an_earlier_failure`.

**R-MF6M5**, `SHARED/updater-installer.md`, PR 2, follows from the outcome. Current summary:

> - R-MF6M5: An unreadable snapshot, or a record present but unreadable or in an unknown shape, is a failed check; no
>   installation at the app's place installs nothing.

Current detail:

> Beyond R-0711V (an installation record that exists but cannot be read is shown as a failed check): a snapshot that
> cannot be read is a failed check too, and so is a record in a shape this release does not read. Neither is taken for
> "no installation". No installation at the app's place installs nothing.

Proposed summary:

> - R-MF6M5: An unreadable snapshot, or a record present but unreadable or in an unknown shape, is a failed check; no
>   installation at the app's place installs nothing, and only a user's check says so.

Proposed detail (its Why stays):

> Beyond R-0711V (an installation record that exists but cannot be read is shown as a failed check, and a user's check
> says so when the app's place holds no installation with a record): a snapshot that cannot be read is a failed check
> too, and so is a record in a shape this release does not read. Neither is taken for "no installation", which means
> that there is no app at its place or that the app has no record; then nothing is installed.

`enforced_by` gains
`test:crates/farhelm-desktop/src/updater.rs::a_check_without_an_installation_keeps_an_earlier_failure`.

**R-0HWDW**, `CONTRACT/app-updates.md`, PR 3, follows from the outcome. Current summary:

> - R-0HWDW: A desktop setting, on by default, installs updates automatically; off stops startup/daily checks and
>   background installs, while on-demand checks and the red readout still work.

Current detail:

> The switch is in the desktop settings dialog. With it off, the red readout still appears for a version installed by
> hand, and the user updates through an on-demand check or by running the installer.

Proposed summary:

> - R-0HWDW: A desktop setting, on by default, installs updates automatically; off stops startup/daily checks and
>   background installs (one already under way: see detail), while on-demand checks and the red readout still work.

Proposed detail:

> The switch is in the desktop settings dialog. With it off, the red readout still appears for a version installed by
> hand, and the user updates through an on-demand check or by running the installer. Turning it off also stops a
> background update that is still downloading, unless the user has asked for a check meanwhile; an installer that has
> already started finishes.

`enforced_by` gains
`test:crates/farhelm-desktop/src/updater.rs::turning_automatic_updates_off_stops_an_update_still_downloading`.

**R-6JCBQ**, `crates/gui/farhelm-gui/src/desktop/INTERNALS.md`, PR 4, follows from the outcome. Current summary:

> - R-6JCBQ: Successful readiness has hidden "Update ready" words in the live region while the red toggle owns the
>   visible outcome; the live-region child is keyed by request.

Current detail:

> Keying the child by request makes an identical later phrase still replace its text-bearing node.

Proposed summary:

> - R-6JCBQ: Successful readiness has hidden "Update ready" words in the live region while the red toggle owns the
>   visible outcome; the live region is keyed by request.

Proposed detail:

> Keying the region by request makes an identical later phrase a new node, which is announced again.

`enforced_by` becomes
`test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::update_answers_are_announced_per_request, review`.

**R-2F4JF**, `crates/gui/farhelm-gui/src/desktop/INTERNALS.md`, PR 4, follows from the outcome. Current summary:

> - R-2F4JF: The inline status is a persistently mounted polite live region beside either version rendering, with
>   bounded ellipsized text, the reduced-motion-aware spinner and a keyboard-accessible dismiss button for failures.

Current detail:

> Beyond R-CN3TN (inline progress and outcomes are announced; spinners stop under reduced motion), the region is mounted
> beside either version rendering, persistently. It exists only in the desktop app, where an updater runs.

Proposed summary:

> - R-2F4JF: The inline status has a persistently mounted polite live region beside either version rendering; what it
>   shows is bounded ellipsized text, the reduced-motion-aware spinner and a keyboard-accessible dismiss button for
>   failures.

Proposed detail:

> Beyond R-CN3TN (inline progress and outcomes are announced; spinners stop under reduced motion), the region is mounted
> beside either version rendering, persistently. It repeats the words that show, holds R-6JCBQ's hidden words when those
> apply, and is otherwise there but empty. It takes no room itself. It exists only in the desktop app, where an updater
> runs.

`enforced_by` gains
`test:crates/gui/farhelm-gui/src/update_readout/view/tests.rs::update_answers_are_announced_per_request`.

### Concerns

- R-3BX7G (supervisor wire): no. Nothing between helm and supervisor changes.
- R-6D400 (terminal and agent hosts): no. No host or stream is touched.
- R-RDJKN (release site and web): no. The same files are fetched in the same way; some requests are left out once the
  setting is off.
- R-ZM4W8 (persisted state): no. The last check's time and the failure notice live in memory only.
- R-QMPWJ (running sessions): no. No session or conversation is involved.
- R-C5698 (installer and updater layout): no. What the installer writes and what the updater reads stay the same; only
  the answer to an absent installation changes.
- Does it change what an older or newer component sees? No.
- Does it change what survives a restart, or what a running session needs after an update? No.
- Does it change the installer's or updater's layout, the Mac bundle, or what the release site serves? No.
- Does it change the CLI surface agents are taught, or what an agent sees in its terminal? No.
- Does it add an outbound connection, a credential flow, a trust decision or a destructive action? No. It ends some
  requests and installs earlier; the verification of a release is untouched.
- Does it add a per-harness or per-provider branch? No.

## Release note

No release note needed.
