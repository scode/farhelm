## What this was about

Twelve trailing-review findings, all triaged as "fix code" on 2026-12-12, in the tooling you use to test and release
Farhelm rather than in Farhelm itself. None of them changes what a Farhelm user sees. They fall into five areas:

- **Agent screen fixtures.** If capturing the recorded agent screens was interrupted while publishing, the half-written
  fixtures made every later test run panic, and the capture tool could only repair them for the agent version installed
  right now. After a routine agent upgrade the leftover could not be repaired at all. The capture tool now finds and
  finishes unfinished publications in every recorded version when it starts.
- **Real-agent drift tests** (the opt-in tests that run the installed vendor agents):
  - several cases had time limits shorter than their own steps could take, so slow but healthy runs were killed;
  - a killed Codex case could leave its private Codex background server running until someone noticed;
  - the conversation-rotation case could mistake the slash-command menu's own row for the typed command and press Enter
    on a half-typed command (on Muse, `/clear` and `/new` share a description, which made this easy);
  - the subagent case waited three minutes before noticing an agent that had already exited;
  - the helper that runs an Oh My Pi (OMP) subagent could leave behind a process that ignored the polite stop signal;
  - the screen-status case accepted a session as "at rest" after a turn even while Farhelm still showed the agent asking
    whether to trust the workspace, which the plain at-rest check already refused.
- **Release brick test** (the Mac VM test run before a release):
  - launching the release candidate right after the tester quits it through the app's own Quit could fail the run,
    because the old copy had not finished exiting;
  - the managed tester's startup instructions did not tell it to stay away from Send feedback, so a live run could
    submit real feedback;
  - extra checks added to a fresh pass ran after the window-drag check instead of before it.
- **Docs screenshots.** A shot that failed could leave session marks set, and every later shot showed them.
- **Boat sandbox harness** (the maintainer-only tooling that runs tests on rented sandboxes):
  - the code comments overclaimed what the harness cleans up;
  - several pool and lease paths could leave a paid sandbox running unnoticed, keep a broken one alive, or let a
    malformed count through the budget check;
  - a command whose result never arrived counted as a pass;
  - releasing a lease reported sandboxes as deleted even when boat had not confirmed the deletion.

## Things you should know

- **The Codex drift probe keeps testing Farhelm's real launch; triage's planned switch was dropped, on my own
  decision.** The probe checks that `--no-daemon` keeps Codex's shell commands inside the session. Triage decided to
  move it onto a custom launch, because Farhelm's default (Guarded) Codex launch then carried a configuration override
  that the probe refuses. By the time this ran, main had already removed that override (Guarded now uses
  `--approve-for-me` and a per-session profile), and the probe already checked that shape. Your triage decision said
  dropping the fix was reasonable once that happened, and a custom launch would have broken the probe's profile check.
  What the stack adds instead is an ordinary unit test that pins the probe's launch, so an override or hook flag added
  back to Codex's default launch fails in the normal test run rather than only in the next opt-in drift run. Both the
  code review and the spec-compliance review found no isolation guarantee weakened.
- **Two spec cross-references were added; no rule text changed.** The release tooling's spec now names the desktop app's
  updater, which the brick-test fix relies on, and the Farhelm binary's spec now names the supervisor's session-status
  rules, which the screen-status drift check relies on.
- **Workspace clippy with warnings as errors does not pass, but not because of this stack.** It stops on an unused
  method in the helm's notification settings code (`save_ntfy_config`, used only by tests), which no PR here touches.
  With only the dead-code lint allowed, clippy is clean over the whole workspace, so this stack adds no clippy findings.
- **No live runs.** No real vendor drift run, no live docs-screenshot capture and no Mac VM brick test was made. Every
  fix is covered by unit tests that run without vendor agents, a display or a VM.
- **The OMP helper test runs real processes.** It starts `python3` and `sh` and takes about three seconds. It was
  checked to fail when the old cleanup is put back.

## Open questions and possible follow-ups

- The brick test has an optional extra checkpoint that reopens the app after the main pass; its instructions to the
  tester have no "stay off Send feedback" line like the startup instructions now have. It was outside this outcome's
  scope.
- The brick test's operations notes (`releasing/mac-vm-test/OPERATIONS.md` and `BRICK-TEST.md`) say only read-only
  operations ever wait for the app to be ready. That was already not quite true before this stack, and the brick-test
  fix here adds another operation that waits (the release-candidate launch after Quit), so the notes now understate what
  may wait. A possible follow-up is to update them.
- The docs-screenshot reset assumes no shot both marks sessions and opens the Hosts panel. The assumption is now written
  next to the code; a shot that does both would need the reset to change.
- The Codex probe's copy of Guarded's per-session profile lines is still only checked during a live drift run. Tying it
  to the supervisor's own list would let the normal test run catch a change there too.
- `save_ntfy_config` in the helm could become test-only or be removed, which would make workspace clippy pass again.

## PRs

Bottom of the stack first:

- #5590: recover unfinished screen-fixture publications in every recorded agent version.
- #5592: size drift case time limits to their own steps.
- #5593: end the drift Codex server with the case's own time limit.
- #5594: let the brick test's release-candidate launch wait for the app to exit after Quit.
- #5595: keep the managed brick-test tester off Send feedback at every startup.
- #5599: run a fresh pass's extra checks before the window drag.
- #5600: clear session marks a failed docs shot left behind.
- #5601: stop the boat harness comments overclaiming.
- #5602: close boat pool and lease accounting gaps.
- #5603: pin the Codex drift probe's launch.
- #5604: stop the rotation driver taking a menu row for the typed command.
- #5606: close the drift wait, cleanup and idle gaps.

## Checks

Run now, at the top of the stack (#5606) unless stated; all passed unless noted:

- Drift unit tests, `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'`, through the
  recorder, 100 passed: run `e1a47819-9398-489c-95cd-d85f791f054e`. Only a spec cross-reference and archive links
  changed after it.
- The OMP helper test with the old cleanup put back, through the recorder: it failed as expected, run
  `0fd1f540-f4e7-4d9e-87bb-d6d37b9f113d`.
- Screen-capture tool tests, `python3 -B scripts/test-capture-agent-screens.py`, run directly: 17 passed. Its new test
  was checked to fail against the old recovery behavior when it was written.
- `scripts/check-test-sleeps.py`: no test delay lacks a rationale.
- `cargo clippy --all-targets -- -D warnings -A dead-code`: clean (the plain command fails as described above).
- `scripts/check-agents-md.py`: 0 errors (three warnings about other plans' citations).
- `scripts/spec-for check`: 0 errors.
- `dprint check` on each PR's changed Markdown: clean.

Reused from lower in the stack, still covering the top because no later PR touches the code they test:

- Brick-test harness suite, `python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py'`, through the
  recorder at #5599, the last PR that changes the brick test: run `3c0da0dc-b993-4677-a6a0-bff7bb114054`.
- Drift runner tests, `python3 -B scripts/test-run-harness-drift.py`, run directly at #5593, the last PR that changes
  the drift runner: 33 passed.
- Docs-screenshot tests, `python3 -B scripts/test-docs-shots.py`, run directly at #5600, the only PR that changes the
  screenshot tooling: 32 passed.
- Boat harness, `deno check` and `deno test -A` on `scripts/boat/boat-tests.ts` (23 passed) and `shellcheck` on the
  sandbox scripts, run directly at #5602, the last PR that changes the harness.

Skipped: real vendor drift runs (opt-in, spend vendor turns and upgrade agents), live docs-screenshot capture (needs a
display and a staged fleet; the change is unit-level), the Mac VM brick test (release-time only), and the full test
battery (nothing outside maintainer tooling and its tests changed).

## Review gate

Each PR had a fresh-context code review, and every finding was fixed by amending the PR it was raised on; none was
blocking. The whole stack then had a spec-compliance review. It found one missing spec cross-reference (the
session-status rules above), which was added to #5606 and verified by a second, narrower review; every other rule was
reviewed clean at this revision.

### Landing

#### What else landed, and how it met this plan

Since this plan's stack was based, main gained two plans besides bookkeeping:

- delete-leftover-agent-runs: Delete and Replace end a leftover agent run in a host no runtime holds, instead of
  refusing over it.
- direct-agent-test-gaps: tests, fake-agent fixtures and spec citations around directly integrated agents, the agent
  host and the `/clear` checkpoint.

This plan was the only one in the round. The rebase conflicted only in the shared triage bookkeeping files, resolved by
keeping both sides, and each PR's own changes were identical before and after it.

The cross-plan review, the monitor's and an independent one, found no interaction. The drift tests delete only sessions
they created, and always unconditionally, so the new Delete rules cannot change what they see. They use none of the test
helpers or fake agents main changed. The Codex drift probe still matches how Farhelm launches Codex after the rebase.
The only other file both sides edit is the validation inventory, in different entries.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in two shards. Both found every rule the stack touches still true
and asked for the same one fix in this work: the plan's new unit test pins what the helm compiles a launch to, but
nothing routed the helm's launch rules to reviews of the `farhelm` crate, so a later change to that test alone would not
have brought those rules into view. The landing added that link to the two module manifests, in the top PR (#5606),
which already edited the same line. The fix went through a delta review, which came back clean. So: reviewed, then
verified via delta review.

The landing accepted one departure the executor made from a triage decision. Triage had decided to move the Codex drift
probe onto a custom launch, because Farhelm's default Codex launch then carried a configuration override the probe
refuses. Main had removed that override before this plan ran, and triage's own recommendation said dropping the change
was reasonable once that happened, so the probe keeps testing Farhelm's real launch and the new unit test pins that
launch instead. The executor's report explains this. If you want the probe on a custom launch after all, that is a
follow-up.

The reviews recorded points that need nothing now: the validation inventory's drift, screen-capture and docs-screenshot
entries do not name the new unit tests (they stay true), and the new launch unit test could be added to the list of
tests that enforce the Guarded Codex launch rule.

Nothing in the executor's report was made untrue by the landing.

#### Checks

Checks run now, on the plan's rebased stack before the landing's fix:

- On the arm64 Linux test worker: `cargo clippy --workspace --all-targets`, clean apart from one warning already on main
  (the unused helm method the executor's report names); `cargo build -p farhelm --bins`; and through
  `python3 scripts/record-test-run.py`, the drift test module
  (`cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'`, d458549a: 100 passed, the
  real-agent cases opt-in and not selected), which includes the plan's four new unit tests.
- Locally, through `python3 scripts/record-test-run.py`: the screen-capture tool's tests
  (`python3 -B scripts/test-capture-agent-screens.py`, a90256bc: 17 passed), the docs screenshot engine's
  (`python3 -B scripts/test-docs-shots.py`, c25b280e: 32 passed), the drift runner's
  (`python3 -B scripts/test-run-harness-drift.py`, 5f0ce0b3: 33 passed), the brick-test harness's
  (`python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py'`, 12ae230d: 338 passed) and the boat
  harness's (`deno test -A scripts/boat/boat-tests.ts`, 0f5cc47a: 23 passed).
- Locally: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the changed files; the
  changelog lint; `python -B scripts/check-test-sleeps.py` (0 unexplained); `python3 scripts/check-agents-md.py`;
  `deno check scripts/boat/boat-tests.ts`; `shellcheck` on the boat sandbox scripts.

Checks run now, after the fix: `dprint check` and `python3 -B scripts/spec-for check` (0 errors) on the two edited
manifests.

Reused: nothing from before this round. The fix changed only two module manifests, which no test reads.

Skipped: real vendor drift runs, a live docs-screenshot capture and the Mac VM brick test, which are opt-in or
release-time and spend vendor turns or need a display or a VM; the full test battery, because the plan changes
maintainer tooling and its tests only and the runs above cover every suite it edits.
