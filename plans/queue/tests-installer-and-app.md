# Tests: installer and Mac app

Nothing changes for someone using Farhelm. Nine places where a test passes although it does not check what it claims get
a test that would fail if the installer, uninstall or the Mac app broke that behavior.

## Goal

Each bullet names what the user relies on, and the mistake that a test must now catch.

- When another install or uninstall gets in the way of an automatic update, Farhelm tries again at its next one-minute
  look. Waiting for the next daily check instead fails a test, both for an installer that finds the lock busy and for
  one that finds the installation changed.
- While an update waits for a restart, an automatic check installs nothing. Installing over it fails the test named for
  that promise.
- When a new check starts, the answer to an earlier check goes away. Leaving it up fails a test, both for a failure that
  still shows and for a finished update that was announced.
- An install that was killed leaves a hidden lock folder, and the next install removes it and goes on. Refusing instead,
  or no longer marking the folder, fails a test.
- An update that was killed leaves old program versions in a hidden folder, and the next install deletes them. Keeping
  them fails a test.
- When a Farhelm program version is still held by an install or uninstall, the command that starts it is told to choose
  again. Any other answer fails a test.
- Uninstall on Linux accepts only the user's own regular files and a small record. Losing the check of the file type,
  the owner or the record's size fails a test for exactly that check.
- The hover on the version says what the build is. Wrong words for a release, a release candidate, a dev release or a
  development build fail a test of the function the app uses, and the unused leftover function is gone.
- What's new stays closed when the user has pressed a key before it arrives. Opening it anyway fails a test.

## Outcomes

- `busy-installer-retry-not-tested.md` (`fix code`, PR 1): for both results (busy installer, changed installation), wake
  again without a manual check and assert that the installer runs a second time before the daily interval.
- `waiting-update-test-cannot-fail.md` (`fix code`, PR 1): assert between the two wakes that nothing was installed.
- `stale-update-answer-tests-cannot-fail.md` (`fix code`, PR 1): make the later check fail or end busy, and leave the
  installed version alone, so that only the clearing code can remove the old message.
- `stale-installer-lock-cleanup-untested.md` (`fix code`, PR 2): in the install test, take the folder, abandon it, check
  that it is marked, then install and check that the folder is gone.
- `installer-trash-folder-cleanup-untested.md` (`fix code`, PR 2): add one trash folder of the right name with a version
  folder in it, and assert that it is gone.
- `version-lock-busy-retry-untested.md` (`fix code`, PR 2): add a case that holds the lock exclusively and expects the
  retry code. The entry leaves open whether the test accepts the helper's fixed wait or passes the wait in, and names
  narrowing the comment and the citation as an alternative.
- `linux-uninstall-ownership-tests-too-loose.md` (`fix code`, PR 3): assert the refusal's reason and path, give the size
  test an otherwise well-formed record past the limit, mark one file as foreign, and check the payload's type directly
  through the payload check.
- `version-hover-tests-check-unused-function.md` (`fix code`, PR 4): delete the unused function and its mismatch test,
  point the remaining cases at the functions the app uses, and correct the three citations.
- `whats-new-over-typing-untested.md` (`fix code`, PR 5): add a variant of the late-answer test that types first and
  expects no window.

All nine still hold on main. None of these entries sets a size gate; the line counts in them are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, 2026-12-24:

- "How much should be spent on tests that can't catch what they claim to?" Answer: "Fix the ones with an obvious repair
  that guard real behavior, drop the rest". What needs new test machinery, repeats another test or guards something
  trivial is dropped.

The planner's:

- Both retry cases go into `a_busy_or_changed_installation_is_retried_quietly`, which R-ZM85R and R-SKPW1 already cite
  for the retry. The busy case moves there from `no_install_without_a_readable_complete_snapshot`, so no citation
  changes.
- The user's own check in that test gets an updater of its own. On main today a busy check by the user cancels the
  pending automatic retry. The planned `app-updates-keep-choices` fixes that, and this test must not depend on it.
- `every_early_stop_still_reads_advisories_and_an_unreadable_record_is_shown` stays as it is. The finding suggests a
  newer latest release there, but the completion criteria do not ask for it, and it would prove nothing: the waiting
  update in that test is withdrawn, and Farhelm installs nothing over a withdrawn waiting update anyway (R-DCHSH).
- The helper's wait is passed in through a private function beside `run_helper`. The test then takes no five seconds,
  and the command that calls `run_helper` does not change.
- The hover's idle words lose their "has an updater" switch together with the unused function. That function was the
  only caller that passed `false`, so the switch would be dead code left by this change.
- No test is added for What's new after an announcement was closed first. The outcome asks for one variant.

## Implementation outline

No PR changes what the app, the installer or uninstall does. Before a repaired test counts as done, undo the product
code it guards locally, see the test fail for the stated reason, and restore the code. The PRs name the line to undo.

### PR 1: updater tests

All in the tests of `crates/farhelm-desktop/src/updater.rs`. Rules: R-ZM85R, R-SKPW1, R-S32AJ, R-03PZA, R-A2W40,
R-KQ5YV, R-MEVRJ, R-X71FE.

- `a_busy_or_changed_installation_is_retried_quietly`: replace the second half with a loop over `StateChanged` and
  `InstallerBusy`. In each round, swap the rig's working installer out with `std::mem::replace` for one that records the
  version in `rig.installs` and returns the error. Wake once: one recorded run, nothing shown. Put the working installer
  back and wake again, without moving the clock and without `check_now`: two recorded runs, and Installed names 1.1.0.
  Then a new rig, whose installer returns `StateChanged`, covers what a user's check says, with the assertion that is
  there today. Remove the busy-installer block and its sentence from `no_install_without_a_readable_complete_snapshot`.
  To undo: let either error in `check_and_install` return `CheckResult::Success(Activity::Idle)`.
- `one_update_waits_at_a_time_unless_the_user_asks`: after the automatic wake, assert that `rig.installs` is empty. To
  undo: the `automatic_should_wait` return.
- `an_old_outcome_clears_when_the_next_run_starts`: leave `latest` at `None`, so the automatic check a day later fails
  too. That is the first failure of its streak, so it shows nothing of its own. Assert two probes, so that the second
  check is known to have run, and that nothing shows. To undo: the clearing of `shown_outcome` at the start of
  `run_check`.
- `background_readiness_never_becomes_user_completion`: in its last part, leave Installed at 1.1.0 and set `latest` to
  `None` before the clock moves. Assert that the probe count went up, that the update still waits, that
  `user_update_ready` is false and that nothing shows. To undo: `status.user_update_ready = false` at the start of
  `run_check`.

`app-updates-keep-choices` gives the installer function one more argument. Whichever PR comes second adapts the one new
fake.

### PR 2: tests of the installer's leftovers and the version lock

In `crates/farhelm-supervisor/src/installation/install/tests.rs` and `crates/farhelm-supervisor/src/version_lock.rs`.
Rules: R-3WG6J, R-1172X, R-GQ7VS, R-B7QRR, R-7340V, R-XK559, R-6XA7Y.

- `locks_held_by_others_refuse_before_anything_changes`: after the unmarked case, remove that folder by hand. Take the
  installation lock and then the folder with `take_compat_lock_folder`. Abandon it by setting its private `released`
  field and dropping it, which leaves the folder in place. Assert with `is_marked` that the folder is marked, with a
  message that the test folder's volume must support extended attributes, then drop the lock. The next install succeeds,
  Installed names 1.2.4 and the folder is gone.
  - NOTE: Do not use `std::mem::forget`, as the test in `mod.rs` does. The value holds a duplicate of the lock's
    descriptor, and a duplicate keeps the `flock`, so the install would refuse as busy.
  - To undo: `mark` returning an error, and separately the `Ok(Some(true))` arm of `take_compat_lock_folder`.
  - Uncertain: a temporary folder on a volume without user extended attributes fails this assertion, as the finding
    asks. Do not turn that into a silent skip.
- `cleanup_touches_only_this_modules_own_leftovers`: add a trash folder whose name has another 32 lowercase hex digits
  and which holds `1.2.2/farhelm`. Assert that it is gone after the run. To undo: the contents rule for
  `Leftover::Trash` in `remove_leftovers`.
- `version_lock.rs`: move the body of `run_helper` into a private `run_helper_within(exe, fd, wait)`. `run_helper` calls
  it with `SHARED_WAIT` and keeps its signature and its documentation. New test
  `the_helper_asks_for_a_retry_while_the_version_is_held_exclusively`: one open file holds the exclusive lock, and the
  helper gets a second one with a zero wait and answers `HELPER_RETRY`. After the holder is dropped the same call
  answers `HELPER_HELD`, which shows that the lock and not the identity check caused the first answer. The existing test
  keeps its two cases, and its comment stops claiming the busy one. To undo: the `Shared::Busy` arm answering
  `HELPER_UNSUPPORTED`.

### PR 3: tests of the Linux uninstall checks

All in the tests of `crates/farhelm/src/uninstall/ownership.rs`. Rules: R-FNGF0, R-BEPD8, R-K6457, R-PN6JS, R-6BRNM.
Every new assertion checks the reason and the path as `path_text` prints it. None checks the advice at the end of a
refusal, which `host-uninstall-is-complete` rewrites.

- `malformed_truncated_and_oversized_records_refuse`: the short record is refused for its field layout. For the size,
  start from the valid record and put `RECORD_LIMIT` bytes into its fourth field with `Fixture::replace_field`. The
  record still has four fields, and the refusal names the 64 KiB limit. To undo: both size checks in `read_record`.
- `symlink_and_nonregular_paths_refuse`: the record case also asserts the path. The program case asserts what `inspect`
  really says there, that the program resolves to `outside`, whose basename is not `farhelm`, and the test's comment
  says that this is where a linked program is refused. Compare the path of `outside` in its canonical form: the refusal
  prints that one, and a Mac's temporary folder is itself behind a link.
- `nonregular_record_and_payload_refuse_without_reading`: run the FIFO, folder and dangling-link cases for the program
  too, through `verify_payload` with the digest of the original bytes, and assert "regular file". This is the one place
  that checks the program's type directly. To undo for both tests: the first type check in `open_regular`.
- `foreign_uid_classifier_refuses_a_real_record`: mark one inode as foreign, as `a_foreign_owner_refuses` in
  `crates/farhelm/src/uninstall/app.rs` does, once the record's and once the program's. Assert "not owned by the
  effective user" with that path. To undo: the first owner check in `open_regular`, which both files go through; the
  asserted path shows which file was refused.

A small local classifier like the one in `app.rs` is enough. Do not move that one into shared test code for this.

### PR 4: the version hover

In `crates/gui/farhelm-gui/src/update_readout.rs`, `crates/gui/farhelm-gui/src/sidebar/tests.rs`, the two callers of
`idle_tooltip` (`crates/farhelm-desktop/src/updater.rs` and `crates/gui/farhelm-gui/src/goldens/desktop.rs`) and the
rule files below. Rules: R-YCZ4C, R-WE2S2, R-VCW6N, R-VA304, R-43VDK, R-ABBFH, R-Z7WHP.

- Delete `version_tooltip` and `a_build_mismatch_names_the_helm_and_the_window`. Drop the `has_updater` parameter of
  `idle_tooltip` and the branch only `false` reached, and correct its comment. Its words for a development build stay:
  the golden draws them.
- Move `a_window_without_an_updater_names_its_build_without_update_advice` to `sidebar/tests.rs`, where `version_help`
  is in reach. It checks the same three releases and two development builds against `version_help`. That covers the two
  literal checks at the end of `the_header_shows_the_wordmark_and_the_build_with_its_hover_help`, so delete those, and
  the two quoted wordings from that test's comment. The rest of that test stays: it draws the real header without an
  updater and looks up the plain version element, so it fails if the check button is drawn there.
- Replace `an_updater_readout_supplies_the_release_windows_hover` and
  `a_build_stamp_is_escaped_and_never_shown_as_nothing` with one test,
  `the_idle_hover_escapes_the_build_and_explains_updates`, that calls `idle_tooltip` with the stamps the second one uses
  and compares the whole sentence.
- Point the three citations at these tests ("Must change"). R-VCW6N also cites
  `the_readout_is_red_exactly_when_a_newer_version_is_installed`, which already checks these words through the updater's
  own `readout`.
- Pin R-VA304 in the manifest of `crates/gui/farhelm-gui/CONTRACT.md`. The sidebar header draws the plain version there,
  but today a change to the header does not route to that rule.
- No screenshot golden may change.

### PR 5: What's new after a key press

In `crates/gui/farhelm-gui/src/whats_new/tests.rs`. Rules: R-8863Y, R-0MQQJ, R-T7BJX.

- `late_answer_after_prompt` takes a flag today. Turn the flag into a small enum with three cases (prompt open, prompt
  closed, key pressed) and rename the helper to `late_answer`. In the new case no prompt opens: take a mark, press `a`
  with `keys`, and assert that `has_moved_on` holds for that mark and that no layer is open. The held answer and the
  final assertions stay shared: no What's new, unchanged focus, no command to the helm.
- New test `a_late_highlights_answer_stays_hidden_once_the_user_typed`.
- To undo: pass `&Mark::take(cx)` instead of `&mark` to `open` in `check` in `crates/gui/farhelm-gui/src/whats_new.rs`.

## PR stack

| # | Bookmark                       | Findings                                                                                                               | Rough size                | Rule files edited                                                                                                  |
| - | ------------------------------ | ---------------------------------------------------------------------------------------------------------------------- | ------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| 1 | `01-updater-tests`             | `busy-installer-retry-not-tested`, `waiting-update-test-cannot-fail`, `stale-update-answer-tests-cannot-fail`          | 35 + 5 + 20 lines         | none                                                                                                               |
| 2 | `02-installation-tests`        | `stale-installer-lock-cleanup-untested`, `installer-trash-folder-cleanup-untested`, `version-lock-busy-retry-untested` | 20 + 10 + 30 lines        | `SHARED/mac-bundle-layout.md`                                                                                      |
| 3 | `03-uninstall-ownership-tests` | `linux-uninstall-ownership-tests-too-loose`                                                                            | 60 lines                  | none                                                                                                               |
| 4 | `04-version-hover`             | `version-hover-tests-check-unused-function`                                                                            | 110 lines, mostly removed | `CONTRACT/app-updates.md`, `crates/gui/farhelm-gui/src/desktop/INTERNALS.md`, `crates/gui/farhelm-gui/CONTRACT.md` |
| 5 | `05-whats-new-typing`          | `whats-new-over-typing-untested`                                                                                       | 35 lines                  | `CONTRACT/app-updates.md`                                                                                          |

The three fixes in PR 2 share the module that owns the local installation, `version_lock.rs` included. All five PRs are
`test:` changes without a user-facing effect, so none needs a changelog fragment.

## Dependencies

None. No other plan changes a behavior these tests check in a way that the new assertions would contradict.

Shared text and code, in either order. Start from what is on main and keep the other plan's words:

- `app-updates-keep-choices` edits other tests and the installer function's type in
  `crates/farhelm-desktop/src/updater.rs`, the summary, detail and tests of R-ZM85R and R-SKPW1, and
  `crates/gui/farhelm-gui/src/update_readout.rs`. Its retry change keeps what PR 1 tests.
- `host-uninstall-is-complete` changes the advice in the Linux refusals in `ownership.rs`, may give `read_record` and
  `repair_refusal` one more argument, and rewrites the text of R-7340V. PR 2 only adds a test to that rule.
- `rules-terminal-and-agents` carries the outcome of `trailing-spec-rules-stale-after-5669-wording.md` and corrects the
  summary of R-VCW6N. PR 4 changes only that rule's `enforced_by`.
- `app-starts-and-explains` and `host-updates-land-safely` touch neither these tests nor these rules.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-installer-and-app`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-installer-and-app`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-installer-and-app/<nn>-<short-name>`. Never mark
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
`farhelm-plan-tests-installer-and-app-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-ZM85R, R-SKPW1, R-S32AJ: a busy lock or a changed installation is retried quietly at the next tick.
- R-G364H, R-MF6M5, R-MGK8H, R-YYY18: the locked read comes first, and nothing installs without a complete snapshot.
- R-K3BGZ, R-0711V: every early stop still reads advisories, and an unreadable record shows.
- R-T6ZEB, R-HYJF9: otherwise the automatic check waits a day.
- R-03PZA, R-A2W40: with an update waiting, only the user's own check installs.
- R-DCHSH: nothing is installed over a withdrawn waiting update.
- R-KQ5YV, R-2M1X2: automatic work is quiet, and a first failed probe shows nothing.
- R-MEVRJ, R-X71FE, R-C5R6A: which answers clear with the next run and which stay.
- R-3WG6J, R-GQ7VS, R-1172X, R-R02EY, R-B7QRR, R-5GHFY: a marked lock folder and a killed run's folders are cleared, and
  busy locks refuse, under the installation lock.
- R-7NVTN, R-CH45P: no start-up sweep, lock or ownership marker is added or widened. A killed run's leftovers are the
  next run's to remove.
- R-7340V, R-XK559, R-6XA7Y: the helper's exit statuses and the five-second wait stay as they are.
- R-FNGF0, R-BEPD8, R-K6457, R-PN6JS: what uninstall accepts on Linux, and what a refusal names.
- R-6BRNM: a refusal test checks the evidence against the fixture that caused it.
- R-0GZCQ: refusals stay concrete and actionable. The tests do not change their words.
- R-YCZ4C, R-WE2S2, R-VCW6N, R-VA304, R-43VDK, R-Z7WHP: what the version and its hover say, and where the words come
  from.
- R-NCGJ2, R-PHEPN: the version is plain text without an updater and a check button with one.
- R-BN9KY: a build stamp shown in the hover stays escaped.
- R-ABBFH: `version_help` and `idle_tooltip` keep using the one development-build test in `farhelm-proto`.
- R-8863Y, R-0MQQJ: What's new never interrupts the user.
- R-T7BJX, R-HSMRA: how GUI tests are built. A test lets the app settle and draws a frame before it looks, and the held
  answer stays in the process.
- R-RQX27: no `cfg(test)` branch in product code. The rule governs the GUI; `version_lock.rs` follows it by analogy.
- R-WKWRY: clippy stays green, `farhelm-desktop` included, which has its own `-p farhelm-desktop` run.

### Must change

Five `enforced_by` lists and one manifest line change. This plan changes no summary and no other detail text. All of it
follows from the outcomes, and none needs the maintainer.

**R-7340V**, `SHARED/mac-bundle-layout.md`, PR 2. Current:

> enforced_by: test:crates/farhelm-supervisor/src/version_lock.rs::the_helper_asks_for_a_retry_when_the_version_is_gone,
> check:scripts/test-install-sh.sh

Proposed:

> enforced_by: test:crates/farhelm-supervisor/src/version_lock.rs::the_helper_asks_for_a_retry_when_the_version_is_gone,
> test:crates/farhelm-supervisor/src/version_lock.rs::the_helper_asks_for_a_retry_while_the_version_is_held_exclusively,
> check:scripts/test-install-sh.sh

**R-VA304**, `CONTRACT/app-updates.md`, PR 4. The last entry of its list. Current:

> test:crates/gui/farhelm-gui/src/update_readout.rs::a_window_without_an_updater_names_its_build_without_update_advice

Proposed:

> test:crates/gui/farhelm-gui/src/sidebar/tests.rs::the_header_shows_the_wordmark_and_the_build_with_its_hover_help

The rule says that the version is plain text where no updater runs. That test draws the header; the moved test compares
only words, which is what R-WE2S2 is about.

**Manifest of `crates/gui/farhelm-gui/CONTRACT.md`**, PR 4. Current:

> implements_rules = ["R-EF4P7","R-2P4J5","R-GP73S","R-MQ7CY","R-ZQ22V","R-9BKQW","R-E34JP"]

Proposed:

> implements_rules = ["R-EF4P7","R-2P4J5","R-GP73S","R-MQ7CY","R-ZQ22V","R-9BKQW","R-E34JP","R-VA304"]

**R-WE2S2**, `crates/gui/farhelm-gui/src/desktop/INTERNALS.md`, PR 4. Current:

> enforced_by:
> test:crates/gui/farhelm-gui/src/update_readout.rs::a_window_without_an_updater_names_its_build_without_update_advice,
> review

Proposed:

> enforced_by:
> test:crates/gui/farhelm-gui/src/sidebar/tests.rs::a_window_without_an_updater_names_its_build_without_update_advice,
> review

**R-VCW6N**, `crates/gui/farhelm-gui/src/desktop/INTERNALS.md`, PR 4. Current:

> enforced_by: test:crates/gui/farhelm-gui/src/update_readout.rs::an_updater_readout_supplies_the_release_windows_hover,
> review

Proposed:

> enforced_by: test:crates/gui/farhelm-gui/src/update_readout.rs::the_idle_hover_escapes_the_build_and_explains_updates,
> test:crates/farhelm-desktop/src/updater.rs::the_readout_is_red_exactly_when_a_newer_version_is_installed, review

NOTE: The summary of R-VCW6N is out of date on main: it says the hover explains the red color and the restart menu, and
the app says that the version highlights so you can restart to update. `rules-terminal-and-agents` corrects it. Do not
change the hover's words to match the old summary.

**R-8863Y**, `CONTRACT/app-updates.md`, PR 5. Current:

> enforced_by:
> test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_leaves_a_newly_focused_prompt_alone,
> test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_stays_hidden_after_the_prompt_closes

Proposed:

> enforced_by:
> test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_leaves_a_newly_focused_prompt_alone,
> test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_stays_hidden_after_the_prompt_closes,
> test:crates/gui/farhelm-gui/src/whats_new/tests.rs::a_late_highlights_answer_stays_hidden_once_the_user_typed

### Concerns

- R-3BX7G (what an older or newer helm or supervisor sends or accepts): no. Tests, one private helper and one unused
  function.
- R-6D400 (running terminal or agent hosts, stored snapshots): no.
- R-RDJKN (what is fetched from the release site or website): no. The update checks in the tests use fakes.
- R-ZM4W8 (what survives a restart or is read back): no.
- R-QMPWJ (running or resumed sessions): no. `farhelm internal version-lock` keeps its arguments, wait and exit
  statuses.
- R-C5698 (what the installer writes, or the updater or uninstall reads): no. The tests read and write the same layout;
  `SHARED/mac-bundle-layout.md` and `SHARED/updater-installer.md` were read for it.
- Older or newer component, wire or file format: no.
- Restart of the helm, the supervisor or the app: no.
- Installer or updater layout, the Mac bundle, the release site: no.
- The CLI surface agents are taught, or what an agent sees in its terminal: no.
- Outbound connection, credential flow, trust decision, destructive action: no. The uninstall checks are tested, not
  changed.
- Branch per harness or provider: no.

## Release note

No release note needed.
