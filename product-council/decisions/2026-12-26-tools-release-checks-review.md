# Follow-ups after Mac release-test, script, and overview-illustration fixes

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of tools-release-checks
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes fixed reliability and evidence problems in Farhelm's internal Mac release-testing tools and maintenance
scripts, and removed Cursor from the "Any agent" illustration on the project and documentation overview pages (the only
change directly visible to Farhelm users). Farhelm's Mac release tests check upgrades on disposable test Macs, saving a
report to the maintainer's computer before deleting each disposable Mac. Those tests can run in two modes: the default
user-supervised mode, where the maintainer follows step-by-step instructions and clicks measurement buttons in a helper
panel on the test Mac, and an optional automated mode, where a testing agent drives the test inside the disposable Mac.
Four follow-up questions came out of reviewing these changes:

1. **Automated Mac release test stopping an upgrade run on a lower-priority testing-tool error:** This affects only the
   maintainer's Mac release-testing tools and has no visible effect on Farhelm users. In the default user-supervised Mac
   release test, a testing-tool error other than a missing macOS permission during a lower-priority check (sending test
   feedback or checking release announcements) now marks only that check as "could not run" and finishes the rest of
   that upgrade run. In the optional automated Mac release test, a testing-tool error during one of those lower-priority
   checks still stops that whole upgrade run, skipping the other lower-priority check and ordinary cleanup and requiring
   the maintainer to investigate and discard that disposable test Mac before continuing with later upgrade runs. Should
   Farhelm leave the optional automated test as it is, or plan a small follow-up so testing-tool errors other than
   missing permissions during lower-priority checks also mark only that check as "could not run" and continue the run?
2. **Automated Mac release test misreporting broken title-bar zoom as "could not run":** This affects the maintainer's
   Mac release-testing tools directly, and matters to Farhelm users because accurate release tests keep broken Mac
   window behavior from shipping. The default user-supervised test records window measurements across four title-bar
   double-clicks: two or more double-clicks that fail to zoom and restore the window count as a product failure even if
   Finder also ignores double-clicks, whereas a single missed double-click is excused as a clicking-tool hiccup if a
   follow-up double-click in Finder also fails to show clicks are not reaching the Mac reliably. In the optional
   automated Mac release test, saved window measurements are checked only when the testing agent claims a pass. If a
   broken title bar ignores double-clicks and the agent blames the clicking tool and reports "could not run", the test
   never inspects the saved measurements to turn two or more non-zooming double-clicks into a product failure. Should
   Farhelm leave the optional automated test as it is, or plan a small follow-up so it validates complete saved window
   measurements even when the testing agent reports "could not run", failing broken title-bar zoom while still excusing
   one missed double-click?
3. **Extra upgrade check timeout not naming a stuck local background service:** This affects only the maintainer's Mac
   release-testing tools and has no direct visible effect on Farhelm users. During an extra upgrade check from an older
   release, if the Farhelm desktop app upgrades and reopens but the local background service (supervisor) stays stuck on
   the old version, the test waits until its deadline expires and stops that upgrade run with a generic "could not run"
   timeout error blaming the app, without naming the background service or saving the last observed versions in the
   report kept on the maintainer's computer after the disposable Mac is deleted. Should Farhelm leave this timeout
   report as it is, or plan a small follow-up so the saved timeout report identifies which part stayed behind and keeps
   the expected version, app restart status, and last observed app and local background-service versions?
4. **Anything else needed after these changes:** Beyond questions 1 to 3, does anything else in these release-test,
   maintenance-script, and overview-illustration changes need a fix, follow-up, or decision?

## As the user

1. As someone using Farhelm, I never see this. As the maintainer, I run into it only when I deliberately choose the
   optional automated Mac release test instead of the default supervised one, and a testing-tool error happens late in
   the run during the feedback or announcements check after the critical upgrade checks have already passed. That
   upgrade run stops visibly, so I have to inspect and discard that disposable test Mac before running remaining upgrade
   checks. It is annoying, not misleading, and stopping avoids interfering with a live feedback submission whose status
   is uncertain.
2. As a Mac user, I would notice right away if double-clicking Farhelm's title bar stopped zooming the window, and I
   rely on release checks to catch that before a build ships. As the maintainer reviewing results from the optional
   automated Mac release test, seeing "could not run" makes a broken title bar look like a clicking-tool hiccup; if the
   test already recorded measurements showing the window never zoomed across multiple double-clicks, I want the report
   to mark that check as failed.
3. As a Farhelm user, I never see this test directly. As the maintainer checking an upgrade from an older release, if
   the desktop app comes back updated while the local background service running sessions stays stuck on the old
   version, that is a real upgrade failure. When the wait times out and the disposable Mac is deleted, I want the saved
   report to tell me immediately that the background service stayed behind and show the last versions seen, instead of
   blaming the app and losing those version numbers.
4. As a Farhelm user, the only visible change here is the "Any agent" illustration on the project and documentation
   overview pages, which no longer promises built-in Cursor support. As the maintainer running the default supervised
   Mac release test, two rough spots in the newly changed steps can undermine the test's own verdicts:
   - After one title-bar double-click appears to do nothing, the test instructions tell me to finish the remaining
     gestures, press the final measurement button in the helper panel, and then try a double-click in Finder to confirm
     whether clicks are reaching the Mac so a single missed click can be excused. When one double-click missed, however,
     that final measurement button answers "STOP", while the general instructions tell me to stop immediately on "STOP".
     Obeying "STOP" skips the Finder check, leaving the single missed click unexcused and turning it into a false
     failure on a working release.
   - During the test step that requires quitting Farhelm and reopening it with a test update source, the independent
     check that verifies the saved results still accepts evidence showing the exact same app process kept running
     throughout instead of restarting.

## Decision

1. **Automated Mac release test stopping an upgrade run on a lower-priority testing-tool error — confident:** Leave the
   optional automated Mac release test as it is. The default user-supervised test (where a human operator can verify
   whether an action finished) already continues past non-permission testing-tool errors on lower-priority checks, while
   the optional automated test fails visibly without corrupting earlier critical results and still lets later upgrade
   runs proceed once the stopped test Mac is inspected and discarded. Aligning the automated test to continue
   automatically was turned down because the next lower-priority check quits Farhelm; when a testing-tool error
   interrupts the live feedback check, confirming that the testing agent stopped does not prove the app finished sending
   feedback, so continuing automatically risks interrupting an unfinished send. Under the maintainer's rule for internal
   tools (fix faults that produce wrong results, touch real settings, or get stuck; drop minor rough edges), this rare,
   visible stop in an opt-in tool is not worth extra churn.
   - _Limits:_ None for Farhelm users. A maintainer who opts into the automated Mac release test and hits a testing-tool
     error during the feedback or announcements check can lose the other lower-priority check and must inspect and
     discard that test Mac before continuing with remaining upgrade runs (avoidable by adding continuation with
     safeguards for unfinished feedback sends; small, because it requires both opting out of the default test and
     hitting a late testing-tool error, hides nothing, and keeps earlier passes intact).
2. **Automated Mac release test misreporting broken title-bar zoom as "could not run" — confident:** Plan a small
   follow-up so the optional automated Mac release test validates complete saved window measurements with the same rule
   as the default supervised test even when the testing agent reports "could not run", marking two or more non-zooming
   double-clicks as a product failure while still excusing a single missed double-click, and updating the agent's
   instructions so it finishes all four double-click measurements after an apparent miss unless a separate failure
   requires stopping. Leaving it as it is was turned down because misreporting a genuinely broken title bar as a
   clicking-tool hiccup is a wrong result that can let a broken Mac build ship, and the release-test guide already
   states that failing to zoom across a complete set of measurements is a failure even if Finder does not respond to
   double-clicks either.
   - _Limits:_ None for Farhelm users. In a release test, if the clicking tool itself genuinely drops two of the four
     double-clicks, a working release is reported as failed (necessary, because window measurements alone cannot
     distinguish dropped synthetic clicks from a broken title bar without a separate way to confirm whether the
     operating system delivered each click; small, matching the default supervised test and inspectable from saved
     evidence). If the testing agent stops before taking all measurements, the incomplete set still ends as "could not
     run" (necessary, because missing measurements cannot prove zoom failed; small).
3. **Extra upgrade check timeout not naming a stuck local background service — confident:** Plan a small follow-up
   (grouped with the Mac release-test fixes in items 2 and 4) so an upgrade-wait timeout records the expected version,
   app restart status, and last observed app and local background-service versions in the report saved on the
   maintainer's computer, and names whether the app or the local background service stayed behind using fixed status
   messages rather than free-form text from the disposable Mac (which the report filters out for safety). Leaving it as
   it is was turned down because the new wait regressed earlier reporting that named a stuck background service
   directly, misleads the maintainer toward the desktop app, and loses the last observed versions when the disposable
   Mac is deleted. Automatically marking every timeout as a confirmed product failure was not chosen because a deadline
   alone cannot prove whether an upgrade is permanently stuck or just slow.
   - _Limits:_ None for Farhelm users. The check still ends as "could not run" and stops that upgrade run for human
     judgment (necessary, because a fixed wait cannot distinguish a slow upgrade from a permanently stuck one; small
     once the saved report names the stuck part and preserves the observed versions). Where the desktop app did not
     restart, checking the version written on disk still cannot prove which version the old app process holds in memory
     (necessary, because only a restarted process is known to run the new files; small once the report records restart
     status separately).
4. **Anything else needed — confident:** Include two small additional fixes in the same Mac release-test follow-up as
   items 2 and 3:
   - Give the default supervised test's final window-measurement button a distinct non-stop prompt asking the operator
     to run the Finder double-click check after a single missed double-click, rather than returning "STOP" and colliding
     with the general rule to stop immediately on "STOP".
   - Make the independent check that verifies saved results reject an unchanged app process across the quit-and-reopen
     test-update-source step, and fix the simulated test case that hid this gap by reusing the same process identity.

   Nothing else in these changes needs follow-up: the "Any agent" overview illustration cleanly removes Cursor, and the
   other release-tool and maintenance-script fixes are covered by automated tests without needing a dedicated manual Mac
   run before the next release test. Leaving the two newly found Mac release-test bugs alone was turned down because
   both sit directly inside the changes that just landed and can corrupt a release-test verdict — either turning an
   excused missed click into a false product failure or letting a failed app relaunch pass verification.
   - _Limits:_ None for Farhelm users. Checking Finder after the window measurements can show whether double-clicks sent
     by the remote-control tool also fail elsewhere on the Mac, but cannot prove with certainty what happened to an
     earlier click (necessary without a separate way to confirm whether the operating system delivered each click;
     small).

## Why

1. **Q1 (guest-native P2 stop):** No Farhelm user is affected and no result is misreported. Under the maintainer's
   2026-12-24 seriousness filter for maintainer tools (`2026-12-24-faults-in-maintainer-tools.md`: fix what gives a
   wrong result, touches real settings, or gets stuck; drop minor rough edges), stopping visibly in an opt-in runner
   falls below the bar. In `releasing/mac-vm-test/brick_test.py`, only `priority == 'P1'` converts a non-permission
   `automation-failure` into `could-not-run`, and `test_native_p2_fault_keeps_p0_but_fences_bonus_and_cleanup` in
   `test_native_coordinator.py` enforces stopping on P2. Earlier P0/P1 passes and any unverified product failure remain
   preserved, and the coordinator permits later pairs once the stopped pair is investigated and discarded. Continuing
   automatically also carries a real hazard: the second P2 checkpoint (`announcements`) quits the running Farhelm app,
   so if a tool error interrupts the `feedback` checkpoint, confirming that the testing agent exited does not prove the
   app finished sending live feedback.
2. **Q2 (guest-native title-bar zoom):** Misreporting a broken Mac title bar as `could-not-run` is a wrong result that
   can hide a real regression, and `releasing/mac-vm-test/BRICK-TEST.md` already promises in its guest-native section
   that failing to zoom and return in at least three of four double-clicks in a complete trace is a failure whatever
   Finder does. Today `releasing/mac-vm-test/guest_tester.py` (`managed_result`) invokes `require_window_trace` only on
   `pass` (and turns even contradictory measurements into a testing error), while the guest-native `window-drag` prompt
   in `checkpoint_contract.py` does not instruct the agent to finish all four double-click measurements after an
   apparent miss and still tells it to report `could-not-run` when Finder does not respond either. Reusing
   `window_geometry.py`'s `require_frame_changes` on complete `managed-window-frames.json` traces for `could-not-run` as
   well as `pass` — excusing `NoGestureEffect` (one missed toggle or lost drag) and converting real zoom failures into a
   product `fail` (matching `skydive.py`) — plus updating the agent prompt is a small fix.
3. **Q3 (bonus-upgrade timeout versions):** Before `#6395` (`71aada10e`), a stuck local supervisor during a bonus
   upgrade was reported directly as `unexpected local supervisor version`. Now `wait_running` in
   `releasing/mac-vm-test/guest_ui.py` writes `restarted-timeout` only inside the disposable guest Mac and raises before
   `observe()` populates `facts['versions']`. Because `trial_commands.transfer(..., 'export')` exports only
   `sequence.json` steps and monitor metadata, the host's exported step keeps only `wait_seconds` and a generic
   `app did not return a running expected version before native binding` error — pointing at the app and losing the
   observed versions once the disposable Mac is deleted. Storing the last `observed` snapshot in `facts['versions']` on
   timeout (carried safely by `retained(facts)`) and adding fixed reason strings to `trial_commands.failure()`'s `safe`
   allowlist (distinguishing an app that failed to restart, an unchanged bundle/installation, and a stuck
   `running_versions` supervisor) fixes the regression without weakening the output allowlist and travels cleanly in the
   same `releasing/mac-vm-test/` follow-up as Q2.
4. **Q4 (two Skydive bugs in the landed commits):** Both bugs sit directly inside commits from `tools-release-checks`
   and affect release-test verdict reliability:
   - In `#6401` (`a1422a1f1`), `skydive_assignment.py` instructs the operator to continue through `F19` after a missed
     double-click and then run a Finder double-click check, while also requiring an immediate stop on `STOP` or error.
     At `F19`, however, `skydive_commands.py` calls `require_frame_changes(frames)`, which raises `NoGestureEffect` for
     a single missed toggle; `trial_commands.py` turns that into `STOP - frame19 failed (NoGestureEffect)`. Unit tests
     supplied a `blocked` observation directly and bypassed this contradiction. An operator obeying `STOP` skips Finder,
     causing `skydive.py`'s `reconcile` to record an excused single missed click as a product failure. Returning a
     distinct non-`STOP` diagnostic prompt at `F19` resolves the conflict while keeping the general `STOP` rule intact.
   - In `#6413` (`22e335910`), host-side process tracking was extended across all Skydive steps, yet `track_desktop` in
     `trial_guest.py` still accepts an unchanged PID/start identity at `override` (treating it like initial `launch`),
     even though `override` requires quitting and reopening Farhelm with the test update source. `test_skydive.py`
     masked this by using the same `pid = 1` across `launch` and `override`. Requiring a changed complete process
     identity at `override` and fixing the fixture closes the verification hole in a few lines.

   Everything else in `tools-release-checks` (commits `a8bab7851` through `2c2ace523`) is settled: the `Any agent` intro
   SVGs (`website/scripts/render-svgs.mjs`, `website/src/assets/intro/`, `README.md`) remove Cursor cleanly; the landing
   review's progress-table bug was already fixed in `#6401`; automated suites (527 release-tool tests plus to-do,
   review-page, and sandbox-lease suites) cover the changes without justifying a standalone manual Mac pass before the
   next release test; and the `app-updates-keep-choices` updater log-line overlap cannot trigger in the trial setup.

## Where the members differed

- **Q1:** In round 1, A and C chose Option A (`confident`, `small`), while B chose Option B (`confident`, `necessary`),
  arguing that `brick_test.py` already has P1 continuation safeguards so extending them to P2 is modest. In round 2, B
  moved to Option A (`confident`, `small`) after checking that the next P2 checkpoint (`announcements`) quits Farhelm —
  meaning continuing automatically after a `feedback` tool error could interrupt an unfinished send — and noting that
  later upgrade pairs remain runnable once the stopped pair is discarded. Best argument against leaving it alone: P1's
  safe continuation machinery already exists, so if guest-native testing becomes routine rather than opt-in, the
  inconsistency with Skydive would be cheap to remove.
- **Q2:** All three members agreed unanimously and confidently on Option B from round 1, noting both the wrong-result
  risk and the contradiction with `BRICK-TEST.md`'s guest-native promise, as well as the need to update the guest
  agent's `window-drag` prompt to finish all four double-clicks.
- **Q3:** In round 1, A and B chose Option B (`confident`), while C chose Option A (`confident`, `small`) on the belief
  that `restarted-timeout` survived in the host's saved records and out of concern for `trial_commands.failure()`'s
  fixed-string allowlist. In round 2, after the chair's factual note confirmed that `restarted-timeout` stays inside the
  disposable guest Mac and is lost on deletion, C moved to Option B (`confident`, `necessary`), and all three agreed on
  preserving the allowlist via fixed diagnostic reasons while exporting the filtered `observed` version fields alongside
  Q2. Best argument against: a stuck supervisor still fails closed on timeout, so it never produces a false pass.
- **Q4:** In round 1, A and C chose Option A (`confident`, `none`), while B chose Option B (`confident`, `necessary`),
  surfacing the `F19` `NoGestureEffect` -> `STOP` contradiction with the Finder check in Skydive and `track_desktop`
  accepting an unchanged PID at `override`. In round 2, A and C verified both bugs directly in the code and moved to
  Option B (`confident`, `necessary`) to bundle both small fixes with Q2 and Q3. Best argument against: a careful
  operator might still follow the Finder instruction despite `STOP`, and the guest already waits for the old app to exit
  before `override`, making `track_desktop`'s omission secondary — though both are tiny fixes that prevent real
  verdict-verification holes.

## Members' answers

### Q1: A, first answer

#### As the user

I never see this. As the maintainer, I would meet it only after choosing the optional test that an agent runs inside the
Mac. The important checks are finished, then a tool fails while sending test feedback or checking announcements. That
machine pair stops, and I have to clean up and perhaps rerun the bonus work. I'd be annoyed, but not misled.

#### Decision

Leave the optional test as it is. The report still says plainly that the check could not run.

#### Why

The maintainer's rule is to fix tools that give wrong results, touch real settings or get stuck, and to drop lesser
faults. This one stops visibly after the P0 and P1 checks have settled, and no result is wrong. The guide states the
difference from Skydive.

Stopping also has some value here. One P2 check sends live feedback, and after a tool error it may be unclear whether it
was sent. Continuing safely needs care around unfinished actions, which Skydive needed a separate rule for. That isn't
worth it for the lesser checks of an opt-in test.

#### What the user would still run into

Farhelm users: nothing. The maintainer may lose the other P2 check, ordinary cleanup and the remaining bonus pairs of a
run. Nothing fundamental requires this. Removing it would mean recording the P2 error and continuing, as P1 already
does. It is small because it needs the optional test and a tool failure late in the run, and it is visible.

#### Doubts

If the optional test becomes the usual one, this deserves fixing.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I never see this. As the maintainer, I've chosen the optional test that runs inside the Mac. The important checks have
passed when a tool fails during the feedback or announcement check. That pair stops, and I have to look into it and
discard it before going on. That's annoying, but the report tells me what happened.

#### Decision

Leave the optional test as it is.

#### Why

The rule for these tools is to fix wrong results, changes to real settings and tests that get stuck. This is none of
those. The failed check says "could not run", the earlier passes stand, and a product failure the tester claimed is kept
for review. The guide describes the stop.

Stopping also suits this tier. One of its two checks sends live feedback, and after a tool error somebody should find
out whether it went out before the machines are cleaned up.

#### What the user would still run into

Farhelm users: nothing. The maintainer may lose the other P2 check and must discard the pair by hand before bonus work
continues. Nothing fundamental requires that. Removing it would mean treating P2 errors as P1 errors are treated now. It
is small because it needs the opt-in test and a late tool failure, and it is visible.

#### Doubts

The change would be modest. If the optional test becomes routine, I'd make it.

#### What changed

Nothing in my choice. Member B is right that the safe handling already exists for P1, so I give less weight to
difficulty. But B also points out that later pairs can run once the failed one is discarded. That makes the loss smaller
than I had said, which weakens the case for changing it.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

As the maintainer, I ask for a full release test inside the Mac. The important upgrade checks pass. The testing agent
then has trouble sending feedback, and I have to investigate and discard the machines before continuing. I would want
the announcement check to run if it still can, and the feedback result to remain visibly unresolved.

#### Decision

Handle non-permission tool errors in P2 the same way in both runners. Preserve the failed attempt, continue independent
checks once the tester has stopped safely, and never repeat a possibly successful feedback send.

#### Why

The brief overstates the consequences. The coordinator allows later pairs after the failed installer pair is
investigated and discarded, provided the critical checks still pass. The interruption can nevertheless cost the other P2
check and requires special cleanup.

The guest runner already handles this distinction for P1. It verifies termination, retains evidence and preserves any
unverified claim of a product failure for review. Extending that handling to P2 is a modest change with a concrete
benefit. The existing test demanding a stop should instead establish that continuing preserves those safeguards.

#### What the user would still run into

A permission refusal, uncertain tester termination or missing evidence can still prevent ordinary cleanup. The runner
cannot safely assume that an outstanding action has finished or that lost evidence established a result. An uncertain
feedback send must remain unresolved because repeating it could send twice.

#### Doubts

The existing recovery procedure makes leaving this alone defensible. I favor the change because the machinery for safe
continuation already exists.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

As the maintainer, I choose the optional test that runs inside the Mac. The important upgrade checks pass, then the
testing agent encounters an error while sending feedback. I want to know whether the message went out, and I would
prefer to keep the remaining coverage. I would accept an interruption if proceeding could interfere with an unfinished
send.

#### Decision

Leave the guest-native runner's existing P2 stop in place. Preserve the evidence and use the existing recovery
procedure.

#### Why

The interruption is less costly than the brief suggests. Once the failed installer pair has been investigated and
discarded, the coordinator permits later pairs if the critical checks passed.

There is also a concrete complication with continuing. The announcements check starts by checking the feed, then quits
the running app. Confirmation that the testing agent stopped does not establish whether the app finished sending
feedback. Automatically continuing could interrupt that operation.

The maintainer's seriousness filter favors leaving a visible, recoverable interruption alone in an optional workflow
that preserves the results already established.

#### What the user would still run into

A maintainer choosing guest-native testing could lose the announcement check after a feedback tool error and have to
discard the pair. A tool error during announcements also requires special cleanup. These are avoidable through more
selective continuation, but require both the optional runner and a late tool error. Neither invalidates earlier passes.

#### Doubts

Frequent guest-native use would change the cost calculation.

#### What changed

A's concern about unfinished feedback prompted me to check what the next checkpoint actually does. Its instruction to
quit Farhelm changes my assessment. My earlier recommendation gave too much weight to the tester's termination
acknowledgment.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

Someone using Farhelm never sees this tool. As the maintainer running a Mac release test, I almost always use the
default supervised test, which already lets a lower-priority check fail without ending the whole pair. If I explicitly
choose the alternative automated-agent test inside the Mac and a tool glitch hits a lower-priority check, the pair stops
early and I have to discard it before continuing—annoying, though obvious and never hiding a broken release.

#### Decision

Leave the opt-in automated-agent Mac release test as it is. The default supervised test already continues past
lower-priority tool errors, and the opt-in test fails loudly without corrupting results.

#### Why

No Farhelm user is affected, and the test never produces a wrong verdict: when a lower-priority tool error stops the
pair, higher-priority passes stay recorded, any unverified product failure is preserved, and the maintainer can inspect
and discard the pair. Under the 2026-12-24 seriousness filter for maintainer tools ("fix what gives a wrong result,
touches real settings, or gets stuck; drop minor rough edges"), a loud fail-closed stop in an opt-in runner falls below
the bar. Changing it requires modifying `releasing/mac-vm-test/brick_test.py` (extending the P1-only
`automation-failure` branch to P2), rewriting `test_native_p2_fault_keeps_p0_but_fences_bonus_and_cleanup` in
`test_native_coordinator.py`, and updating `BRICK-TEST.md`—small code, but unnecessary churn for a path that isn't the
default and hides nothing.

#### What the user would still run into

Farhelm users see nothing. A maintainer who opts into the automated-agent Mac test and hits a tool error during feedback
or announcements checks will still have that pair stop early and require discarding before remaining upgrade pairs run.
Nothing fundamental requires this—aligning `brick_test.py` with `skydive.py` would remove it—but it is visible,
fail-closed, and rare enough to be small.

#### Doubts

If the maintainer starts running the automated-agent Mac test regularly instead of the default supervised test, this
inconsistency could become worth aligning.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

Someone using Farhelm never sees this tool. As the maintainer running a Mac release test, I almost always use the
default supervised test, which already lets a lower-priority check fail without ending the pair. If I explicitly choose
the opt-in automated-agent test inside the Mac and a tool glitch hits feedback or announcements, that pair stops after
the critical checks have passed and I have to discard it before continuing—an annoyance, never a misleading verdict.

#### Decision

Leave the opt-in automated-agent Mac release test as it is. It fails visibly, preserves earlier verdicts, and leaves
remaining pairs runnable after discarding the stopped pair.

#### Why

No Farhelm user is affected and no result is wrong. Under the 2026-12-24 seriousness filter for maintainer tools ("fix
what gives a wrong result, touches real settings, or gets stuck; drop minor rough edges"), a loud fail-closed stop late
in an opt-in runner falls below the bar. As Member B notes, the coordinator already allows later pairs once the failed
installer pair is investigated and discarded, provided P0 passed—which further shrinks the cost of leaving this alone.
Extending `brick_test.py`'s P1-only `automation-failure` branch to P2 and updating
`test_native_p2_fault_keeps_p0_but_fences_bonus_and_cleanup` and `BRICK-TEST.md` is modest code, but modest code size
alone isn't enough reason to spend a follow-up on a rare, visible rough edge in a non-default runner.

#### What the user would still run into

Farhelm users see nothing. A maintainer who opts into the automated-agent Mac test and hits a tool error during P2
checks may lose the second P2 check and have to discard the pair before continuing. Nothing fundamental requires
this—reusing P1's continuation branch in `brick_test.py` would remove it—but it is visible, fail-closed, and rare enough
to be small.

#### Doubts

If the automated-agent runner becomes the default or is used routinely, aligning P2 with Skydive would be worth doing.

#### What changed

Held Option A. Member B's strongest point—that P1's safe continuation machinery already exists in `brick_test.py`—makes
the fix modest, not necessary; and Member B's own clarification that later pairs remain runnable after discarding the
failed pair makes the consequence even smaller under the 2026-12-24 seriousness filter.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I don't see the test, but I'd notice a Mac window that ignores double-clicks on its title bar. As the maintainer, I'd
read "could not run" as a problem with the clicking tool and might ship the release. If the test had already measured a
window that never zoomed, I'd want it to say "failed".

#### Decision

Make the optional test follow the same rule as Skydive. When all the measurements were taken and two or more
double-clicks did nothing, the check fails. One lost double-click is still excused.

#### Why

The maintainer already chose to fix this fault as a wrong result, and the fix reached only one of the two tests.

The guide's section on the optional test now says that such a window "is a failure whatever Finder does". Nothing
enforces that, and the instructions given to the testing agent say the opposite: report "could not run" when Finder
doesn't respond either. So the guide currently promises something untrue.

The shared measurement rule exists. The work is to apply it to complete measurements when the agent reports "could not
run", and to correct the agent's instructions so it finishes all the gestures. That is small.

#### What the user would still run into

- If the measurements are incomplete, the check still ends as "could not run". That is honest, because the evidence is
  missing.
- If the clicking tool loses two double-clicks, a working release is reported as failed. Measurements alone can't tell
  the two apart. Skydive accepts the same risk, and the maintainer can look at the evidence.

Both are small.

#### Doubts

If the optional test is effectively retired, correcting the guide would be enough.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I am reviewing a release whose window stopped responding to double-clicks on one side of its title bar. The test tried
both sides twice. I would expect the report to flag the broken side even if the testing agent suspects its clicking
tool. I would be particularly concerned if the other release-testing method would have caught it.

#### Decision

Apply the same zoom verdict in both runners whenever the recorded measurements establish what happened. Have the guest
agent finish measuring the four double-clicks after an apparent miss, when safe, so the test can make that judgment.

#### Why

The guest runner checks window geometry only for a claimed pass. Even then, a contradictory measurement currently
becomes a testing error. The guest's actual instructions also describe the expected zoomed and restored states without
clearly telling it to finish the sequence after a miss.

Both need attention. Once the measurements are complete and attributable to the intended window and gestures, use the
existing shared comparison. Two missed toggles can mean an entire part of the title bar is broken. One missed toggle
with the other three demonstrating enlargement and restoration merits the existing delivery check.

Missing or unreliable measurements must remain distinct from evidence of a product failure.

#### What the user would still run into

Two genuinely lost double-clicks could fail a working release check. The recorded window positions alone cannot
distinguish that from a broken title bar. The report should describe the measured failure without claiming certainty
about its cause. An incomplete attempt can still be inconclusive.

#### Doubts

None about using the same evidence standard in both runners.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I never run release tests myself, but I rely on them so a release with a broken Mac title bar—one that ignores
double-clicks to zoom—doesn't ship to me. As the maintainer running the optional automated-agent release test, if the
window genuinely refuses to zoom, I want that reported as a failed release check, not waved off as a clicking-tool
hiccup.

#### Decision

Plan a small follow-up so the automated-agent Mac release test checks saved window measurements even when the test
runner reports "could not run", turning a broken title bar into a product failure while still excusing one missed
double-click.

#### Why

Reporting a real title-bar zoom regression as "could not run" is a wrong result—the exact class of fault the 2026-12-24
ruling requires fixing because it can let a broken release slip past review. Worse,
`releasing/mac-vm-test/BRICK-TEST.md` already promises in its guest-native section that failing to zoom and return in at
least three of four double-clicks in a complete trace is a failure whatever Finder does, so the tool contradicts its own
procedure. The fix is small and reuses existing logic: in `guest_tester.py` (`managed_result`), run
`require_window_trace` when `managed-window-frames.json` holds a complete trace on `could-not-run` as well as `pass`,
excuse `NoGestureEffect` (one missed toggle or lost drag) on `could-not-run`, and convert real frame-change failures
into a product `fail` (matching `remote-host-remove`'s `EffectFailure` handling and `skydive.py`). Also verify the
guest-native `window-drag` prompt in `checkpoint_contract.py` tells the runner to finish all four double-click
measurements rather than stopping after the first unchanged one.

#### What the user would still run into

Farhelm users see nothing. In a release test, if the clicking tool itself genuinely drops two of the four double-clicks,
a working release will be reported as failed; and if the runner aborts before taking all ten measurements, an incomplete
trace cannot prove zoom broke. Both limits are fundamental without a separate ground-truth oracle for synthetic click
delivery.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I don't see this directly. As the maintainer, I'm testing an upgrade from an older release. The app returns, but the
part that runs my sessions stays on the old version. That is a real upgrade failure. I'd want the report to say so, not
that something timed out.

#### Decision

Do the small follow-up. When this wait times out, the saved report should say whether the app or the supervisor was
still on the old version, and which versions were last seen.

#### Why

The brief says the operator can inspect the saved version records. That is only partly true. In the default Skydive
test, the last observation is written to a file inside the disposable Mac. The step's exported record contains only how
long it waited, so the versions are lost once that Mac is deleted.

Before this plan, the same situation was reported as "unexpected local supervisor version". The new wait is right, but
it made a genuine product failure harder to recognize.

The fix is a few lines: keep the last observed versions in the exported record and use a fixed message for each case.
Changing only the exception's text would not work, because the tool replaces messages it doesn't recognize with a
generic one.

#### What the user would still run into

The check still ends as "could not run" and stops the pair, unless the operator reports a failure. A slow upgrade and a
stuck one look alike after a time limit, so a person has to judge. This is small once the report names the version.

#### Doubts

The P0 checks already test the supervisor's upgrade from the previous release, so this matters mainly for older ones.

Option: B Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

As the maintainer, I'm testing an upgrade from an older release. The app comes back, but the part that runs my sessions
stays on the old version. The report says that the app did not return as expected, so I look in the wrong place. I'd
want it to name the part that is stuck.

#### Decision

When this wait times out, the saved report should name what was still wrong (the app or the local supervisor) and give
the expected and last seen versions.

#### Why

A supervisor that doesn't upgrade is a real product failure. Before this plan, the report named it. Now the message
points to the app, and the versions are saved only inside a disposable Mac. In the default test they are gone once that
Mac is deleted, so "look at the saved record" works only for someone who already suspects the problem.

The repair fits the existing safeguards. The report accepts only fixed messages, so it needs one fixed message per case.
The version fields already have a filtered way into the report. No free text from the test Mac has to pass through.

#### What the user would still run into

The check still ends as "could not run", because a time limit can't show whether an upgrade is stuck or merely slow.
That uncertainty is fundamental. The maintainer can judge it once the versions are in the report.

#### Doubts

None about the change. It should travel with the other release-test fixes, not become a plan of its own.

#### What changed

My choice stands. Member C's main reason was that the versions are saved, but they don't survive the deletion of the
Mac. C's point about fixed messages is correct and shapes the fix. C also calls a fixed message reasonable if these
tools are being edited anyway, which Q2 would do.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

The updated app has reopened, but the upgrade check times out saying the expected app did not return. I want to know
whether the app failed to restart, the installation still shows the old version, or the local supervisor stayed behind.
Those lead me to investigate quite different problems.

#### Decision

Include the expected version, the last observed installed and bundle versions, whether the app restarted, and the
observed local supervisor versions in the timeout report. Keep that information with the exported results.

#### Why

The current message can direct the maintainer toward the wrong component. There is also less durable evidence than the
brief suggests. The wait saves its final reading inside the guest, but it raises before the ordinary version observation
is added to the exported step. The background monitor sees other processes running Farhelm binaries too, so its
observations cannot reliably substitute for the supervisor reading.

The wait already has the facts. Exporting the selected version fields through the existing filtered reporting mechanism
is a small repair. It should preserve the distinction between the version installed on disk and the version actually
running in the app.

#### What the user would still run into

A timeout cannot establish that the upgrade will never finish. It can establish which conditions were still unmet at the
deadline. The installed bundle alone also cannot prove which version an existing app process has in memory. Reporting
those observations accurately is sufficient.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

The upgraded app has reopened, but the release test says it never returned. I want to know whether the application
failed to restart or the supervisor that runs my sessions stayed on the old version. I also want that information
available when I review the results after cleanup.

#### Decision

Include the expected version, the last observed installation and supervisor versions, and the app's restart status in
the saved timeout report. Identify which condition was still unmet.

#### Why

The final observation exists inside the disposable Mac. The wait raises before the ordinary observation reaches the
exported step, so the maintainer can lose the useful evidence when the machine is discarded.

The existing reporting mechanism deliberately limits what guest output reaches the host. Preserve that restriction. Use
fixed diagnostic reasons and retain the selected version fields through the existing filtered export. The upcoming work
on the Mac release tools is a reasonable opportunity to include this.

The result can remain inconclusive while accurately identifying a supervisor still running the previous version.

#### What the user would still run into

A deadline cannot distinguish an upgrade that will finish shortly from one that will never finish. The installed bundle
also cannot establish the running application's version on its own. The report should distinguish those observations.

#### Doubts

None.

#### What changed

C's concern about the error-message allowlist is well founded. It affects how the diagnostic should be carried, but the
guest-only receipt makes leaving the current behavior substantially less attractive.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

Someone using Farhelm never sees this tool. As the maintainer running a Mac release test, if the local background
service stays stuck on an old version during a bonus upgrade check, the test stops after a timeout with a generic wait
error that blames the app rather than naming the service. I'd have to open the saved timeout record to see which version
didn't update—a minor diagnostic annoyance, not a missed failure.

#### Decision

Leave the bonus-upgrade timeout message as it is. The test still fails closed, stops the pair, and saves the exact
observed app and background-service versions in the timeout record.

#### Why

A stuck local supervisor never passes the check: the 60-second wait times out, stops the pair, and saves the full
observed version snapshot (`installed`, `bundle`, `desktop_pids`, `running_versions`) in the `restarted-timeout`
receipt. Under the 2026-12-24 seriousness filter, a less specific error string on a fail-closed timeout in a maintainer
tool does not warrant a standalone follow-up plan. Furthermore, `trial_commands.failure()` intentionally filters error
messages through a fixed-string allowlist (`safe`) so arbitrary guest output cannot leak into host summaries;
interpolating version strings directly into the exception message in `guest_ui.py`'s `wait_running` would break that
allowlist unless `failure()` or `retained(facts)` were redesigned too.

#### What the user would still run into

Farhelm users see nothing. When a bonus upgrade's local service genuinely fails to upgrade, the maintainer sees a
generic "app did not return a running expected version" timeout and has to inspect the saved `restarted-timeout` receipt
to confirm it was the service version. Nothing fundamental requires that—`wait_running` could raise a second fixed
reason string when only `running_versions` mismatches—but it only appears on a real failed upgrade that already stops
the pair for investigation.

#### Doubts

If a follow-up plan already edits `releasing/mac-vm-test/` (for Q2), adding one fixed reason string for a stuck
supervisor to `guest_ui.py` and `trial_commands.failure()` would be tiny and reasonable to piggyback without changing
the allowlist design.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

Someone using Farhelm never sees this tool. As the maintainer running a Mac release test, when a bonus upgrade times out
after the app reopens because the local background service stayed on the old version, I want the saved release report to
tell me that the service stayed behind and show the last observed versions—not blame the app and lose those version
numbers when the disposable Mac is deleted.

#### Decision

Plan a small follow-up so a bonus-upgrade wait timeout records the last observed app and local background-service
versions in the exported report and names the stuck component directly.

#### Why

Before `#6395`, a stuck local supervisor during a bonus upgrade was reported directly as
`unexpected local supervisor version`. Now `wait_running` in `releasing/mac-vm-test/guest_ui.py` writes
`restarted-timeout` only to a file inside the disposable Mac and raises before `observe()` populates
`facts['versions']`. Because `trial_commands.transfer(..., 'export')` exports only `sequence.json` steps and monitor
metadata, the host's exported step records only `wait_seconds` and a generic
`app did not return a running expected version before native binding` error—losing the observed versions once the Mac is
discarded and pointing the maintainer at the wrong component.

The fix is small and rides naturally with Q2 in `releasing/mac-vm-test/`: store the last `observed` version snapshot in
`facts['versions']` on timeout (so `retained(facts)` exports the filtered version fields safely without leaking
arbitrary guest output), and have `wait_running` raise a second fixed reason string (added to
`trial_commands.failure()`'s `safe` allowlist) when the app itself returned and only `running_versions` still
mismatches.

#### What the user would still run into

Farhelm users see nothing. A fixed timeout still cannot prove whether a background service is permanently stuck or
merely slower than 60 seconds, so the check still ends as "could not run" and stops the pair for human judgment. That
ambiguity is fundamental to any deadline-based wait.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Members A and B caught a factual mistake in my first answer: `restarted-timeout`
stays inside the disposable Mac rather than entering the host's exported report, so `#6395` actually loses the observed
supervisor version once the VM is deleted. Recording `observed` through `retained(facts)` and adding one fixed reason
string to `failure()` fixes the regression cleanly without weakening the allowlist.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

The only visible change is the "Any agent" drawing, which no longer promises Cursor. That is what I'd want. I can't
think of anything else here that I would notice.

#### Decision

Nothing else needs to happen beyond the answers to Q2 and Q3.

#### Why

I looked through the plan, its report and landing notes, and the main code changes. The remaining points are settled or
not worth work:

- **Two lost double-clicks count as a failure.** This is stricter than planned, but it follows the maintainer's
  decision, and the report explains it.
- **An unfinished action blocks the pair.** This is the safe choice, because nobody knows what the action still does.
  The pair can still be discarded.
- **A reworded update message could be mistaken for proof of an installation in the short trial.** It appears only when
  something newer than the tested release is out, which the trial doesn't set up.
- **The tools have not run against a real Mac since the changes.** The automated tests cover them, and the next release
  test will use them anyway. A special manual run isn't justified.

#### What the user would still run into

None beyond the limits in Q1 to Q3.

#### Doubts

I read the code and reports but ran no tests.

Option: A Confidence: confident Limits: none

### Q4: A, final answer

#### As the user

As the person running the default Mac test, I double-click a title bar and nothing happens. I'm told to carry on, press
the last button and then try a double-click in Finder. But the last button answers "STOP", and I've been told to stop at
once when I see that. If I obey, I never do the Finder check, and a working release can be reported as broken.

#### Decision

Make two small corrections along with the other release-test fixes:

- Tell the operator that after a double-click without effect, the last button may say STOP, and that the Finder check
  should still be done.
- Refuse results in which the app was supposedly quit and reopened for the update test, but is still the same process.

#### Why

The first comes from this plan's own change. One lost double-click is meant to be excused, but only if the operator
reports that Finder failed too. Otherwise it counts as a product failure. The instructions do allow "explicit branches",
but they never say that this is one. A sentence or a distinct final message fixes it.

The second is weaker. The test Mac already waits for the old app to quit before it reopens it, so a wrong result is
unlikely. But the maintainer chose to have the second check cover every step, and the report says it does. This step is
an exception, and closing it takes about one line and a test. I wouldn't plan it alone.

#### What the user would still run into

A failed Finder check can't prove what happened to the earlier click. That is inherent.

#### Doubts

A careful operator may already read the instructions correctly. I only read the code.

#### What changed

I missed both points. I checked them in the code, and Member B is right about each, so I move from A to B.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I follow the default Mac test's instructions after one double-click apparently does nothing. I finish the remaining
gestures as instructed. The last measurement tells me to stop, but I am also supposed to try a double-click in Finder
afterward to establish whether input was reaching the Mac. I cannot confidently follow both instructions.

#### Decision

Give Skydive an explicit way to complete the Finder comparison after a single missed double-click, without overriding a
general stop. Also reject evidence claiming that quitting and reopening the app with the special update source left the
same app process running.

#### Why

The first problem is in the landed zoom change. At F19, `require_frame_changes` raises `NoGestureEffect` for one missed
toggle. The guest helper turns that into `STOP`. The assignment requires the Finder comparison after the last button,
while also requiring an immediate stop on `STOP`. The import tests supply a blocked observation directly, bypassing this
conflict. A distinct final instruction requesting the diagnostic would resolve it.

The second concerns the independent check of app restarts. `track_desktop` unconditionally accepts the identity at
`override`, just as it does at initial launch. The override actually requires quitting and launching again. An unchanged
identity contradicts that procedure and should be rejected.

I found no further decision needed for the other tools or the introduction drawing.

#### What the user would still run into

Finder can show that input also failed elsewhere, but cannot establish exactly what happened to an earlier click. That
uncertainty is inherent.

#### Doubts

These conclusions come from the instruction and execution paths. No Mac test was run.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

During the supervised Mac test, one double-click apparently does nothing. I finish the remaining gestures as instructed.
The last measurement tells me to stop, although the instructions also tell me to check whether double-clicks work in
Finder afterward.

I also expect a check that requires quitting and reopening Farhelm to reject evidence that the original app kept
running.

#### Decision

Give the operator an explicit Finder diagnostic instruction when a single missed double-click requires it. Reject an
unchanged app process identity when reopening with the special update source.

#### Why

Both findings concern the reliability of release evidence.

At F19, `require_frame_changes` raises `NoGestureEffect` for a single missed toggle. The guest helper translates that
into `STOP`. The assignment requires immediate cessation on `STOP`, and separately requires the Finder comparison after
the last button. The import tests provide a blocked observation directly, bypassing the contradiction. A distinct
diagnostic outcome would preserve the general stop rule.

For `override`, the guest checks that the previous app exited, but the independent importer accepts an unchanged
identity. The simulated successful Skydive sequence even supplies the same PID and start time before and after this
relaunch. Compare the complete process identity and correct that fixture.

#### What the user would still run into

Finder can establish whether a subsequent gesture reached the guest. It cannot establish with certainty what happened to
the earlier gesture.

#### Doubts

Neither issue was reproduced on a Mac. Both follow from the written instructions and execution paths.

#### What changed

The other members' evidence about the extensive passing tests does not resolve these specific gaps. Reading the
successful override fixture strengthened the second finding. I retain both recommendations.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

The only part of this work a Farhelm user ever sees is the "Any agent" illustration on the project page and docs
Overview page, which now stops claiming built-in Cursor integration—matching what Farhelm actually offers. The rest only
affects the maintainer's own release, sandbox, and to-do scripts.

#### Decision

Nothing else needs to happen after `tools-release-checks` beyond the decisions on Q1–Q3.

#### Why

All nineteen findings landed cleanly across the nine PRs with 527 release-tool tests and the to-do, review-page, and
sandbox-lease suites passing, plus code, spec-compliance, and landing reviews. The one bug landing review found—the
progress table showing "Not yet run" instead of "Could not run" after an unfinished guest action—was already fixed and
tested in `#6401`. The intro drawings match the exact wording the maintainer chose, and no other Cursor reference
remains in `website/scripts/render-svgs.mjs`, `website/src/assets/intro/`, or `README.md`. The report notes that the
release-tool fixes have not run on a real Mac yet, but Principle 15 rules out scheduling a manual pass when the changes
have thorough offline coverage and will naturally run during the next release test. The updater log-line overlap noted
at landing (`"updater: {baseline} is installed and waits for a restart; not installing {latest}"` in
`app-updates-keep-choices`) cannot trigger in the trial's setup (where the candidate is not pre-installed and nothing
newer exists) and belongs with that plan's leftovers if ever revisited.

#### What the user would still run into

None beyond the limits already covered in Q1–Q3.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q4: C, final answer

#### As the user

Someone using Farhelm relies on the default Mac release test to catch real regressions without false alarms. As the
maintainer driving that test, if one title-bar double-click misses, I shouldn't be told both to check Finder after the
last measurement and to stop immediately because that last measurement returned `STOP`. And when the test requires
quitting and reopening the app with a test update source, the independent result check should reject records claiming
the exact same app process stayed running.

#### Decision

Plan two small fixes alongside Q2 and Q3 in the Mac release tools: give the final window-measurement step a distinct
signal to run the Finder comparison on a single missed double-click without colliding with the immediate-stop rule, and
reject an unchanged app process across the update-override relaunch.

#### Why

Both of Member B's findings are real bugs directly inside `tools-release-checks`'s commits:

1. `#6401` updated `skydive_assignment.py` so that after a missed double-click the operator continues through F19 and
   then checks Finder. At F19, however, `skydive_commands.py` calls `require_frame_changes(frames)`, which raises
   `NoGestureEffect`; `trial_commands.py` turns that into `STOP - frame19 failed (NoGestureEffect)`, directly
   contradicting `skydive_assignment.py`'s rule to stop immediately on `STOP` or error. An operator who obeys `STOP`
   skips Finder and never marks the row `blocked`, causing `skydive.py`'s `reconcile` to record a single missed
   double-click as a false product failure. Returning a distinct non-`STOP` prompt (e.g., asking for the Finder check)
   while still letting `reconcile` validate `facts['frames']` resolves the contradiction cleanly.
2. `#6413` extended host-side process tracking across all Skydive steps, yet `track_desktop` in `trial_guest.py` still
   treats `override` like initial `launch`—unconditionally overwriting `trial_desktop` instead of requiring a new
   PID/start identity after quitting and reopening. `test_skydive.py` masked this by giving `launch` and `override` the
   same `pid = 1`. Requiring a changed identity at `override` closes that host-side verification hole.

#### What the user would still run into

Farhelm users see nothing. Checking Finder after F19 can show that synthetic double-clicks also failed elsewhere, but
cannot prove with certainty what happened to an earlier click—an inherent limit without a ground-truth input oracle.

#### Doubts

None.

#### What changed

Changed from Option A to Option B after verifying both of Member B's findings directly in `skydive_assignment.py`,
`skydive_commands.py`, `trial_commands.py`, `trial_guest.py`, and `test_skydive.py`. Both are concrete faults introduced
or left open by `#6401` and `#6413` that can corrupt a release-test verdict, and both are small fixes in the same
`releasing/mac-vm-test/` follow-up as Q2 and Q3.

Option: B Confidence: confident Limits: necessary
