## What this was about

Eleven review findings about tests and test tools: ten from the whole-codebase review, and the one about the Codex
folder from a trailing review of merged changes. Nothing changes in the app. On 2026-12-24 you decided them through two
answers that each covered many findings. Faults in your own tools are fixed when they give a wrong result, touch your
settings or get stuck (the first two below). Tests that can't catch what they claim to are fixed when the repair is
obvious and they guard real behavior (the other nine).

- Three tests that start a stand-in for Codex could write Farhelm profiles into a developer's real Codex folder. That
  happened when the developer's shell startup files set the folder, because they win over the private one the tests ask
  for. Each run left four small files, which Codex ignores but which pile up.
- On a Mac, the cleanup after tests could delete a test directory while a background process that runs a test's terminal
  or agent (a "host") was still using it. This needed a host that was stopped or stuck and refused connections for three
  seconds. The cleanup then took it for dead and left it running with its files gone. This was found by reading the
  code, not seen on a Mac.
- Of the other nine, most could pass although the behavior they guard was broken. One could fail although it was fine,
  and two had a name or comments that said something untrue.

## Things you should know

- **A developer's Codex folder.** The three tests now start Codex through a private login shell, so none of the
  developer's startup files is read. In a trial with a startup file that sets another Codex folder, the old setup wrote
  the profile there and the new one did not. The shared test setup does not do this by itself: a future test that starts
  Codex with a Farhelm profile has to ask for the private shell too. The setup's description used to promise more, and
  now says this. A look through the other end-to-end tests that start Codex this way found none without such a shell.
  The opt-in tests with real agents use your own Codex on purpose. Files left by earlier runs are not removed.
- **Cleanup on a Mac.** The cleanup now also recognizes a running host when its directory is written with its symlinks
  resolved, as it always is on a Mac, where the temporary folder is a symlink. This was tested on Linux with a symlinked
  folder. It was not run on a Mac.
- **What the repaired tests now catch:**
  - A command runner that reads all of one output stream before the other, and so gets stuck on a flood of output.
  - A launch that adds an option for a model, effort or permission nobody chose: the option of Claude and Antigravity
    for skipping permission checks, Codex's short model option, or Muse's effort option.
  - A create that is retried after a reboot and returns another session than the one the reboot stranded.
  - A "stopped by user" note stored with the exit of a run that ended by itself after a Restart.
  - A permission whose saved name differs from the name that a launch records, so that Farhelm would no longer recognize
    a remembered choice. The test now covers all six; Guarded and Custom were left out before.
  - A paste that never finished and still reached the program in part (three tests).
- **One test could fail for no reason.** It asked whether an agent's host process was gone at the very moment cleanup
  returned, and the process may end just after. It now waits up to ten seconds.
- **Two corrections of words only.**
  - A test's name said that sessions survive a restart, but the only restarts it tries are refused ones, because the
    agent has reported no conversation. Its name now says that.
  - Several comments were about an agent that never started, followed by a reboot. They said that once the session was
    marked as interrupted, it could never be corrected to show the launch error. A later check does correct it. Farhelm
    still looks for the launch error before it marks sessions as interrupted, and the comments now give the real reason:
    otherwise the session could show as interrupted until that later check.
- **One rule about test tools changed**, as the plan listed (R-B7SE2): the cleanup recognizes a host's directory by
  either spelling.
- **One small addition to the plan.** The test of a failed launch and a reboot now also checks that the session was
  still recorded as running before the reboot, because its corrected description relies on that.

## Open questions and possible follow-ups

- **Restarts of Muse, Grok and Antigravity with the choices made at launch.** No end-to-end test restarts these three
  with a stored model, effort or permission choice. Claude and Codex have one. Triage offered such tests as the larger
  alternative to renaming the misnamed one. The plan took the smaller option, because each of the three would first need
  a simulated conversation, so this gap is as it was.
- **A failed launch followed by a reboot.** At startup after a reboot, Farhelm looks for launches that failed and
  records them as errors in the same step that marks the other sessions as interrupted. Tests of the database cover that
  step. The end-to-end test would still pass if startup stopped handing the failed launches to it, because it checks
  only the final status, which a later check corrects. Its description now says so. A test that catches this mistake is
  missing. This was left out because triage called it separate, larger work, and the mistake would show a wrong status
  only until that later check.
- **A leftover process when one test fails.** One test checks that the cleanup ends the background process that runs an
  agent. The test ends that process itself when it fails, but it finds the process through its socket file. If the
  cleanup removed that file and the process did not end, the process keeps running until someone ends it. The gap is
  older than this plan and shows only when that test fails, so it was left alone.

## The PRs, one line each

- #6450: the Mac cleanup, the test with a flood of output, and the test that could fail for no reason.
- #6451: the Codex folder, options nobody chose, the misnamed test, and the six permissions.
- #6452: a create retried after a reboot, the note on a restarted run's exit, and the comments about failed launches.
- #6453: the three tests of an unfinished paste.

## Checks run, reused and skipped

Every test ran on Linux on a remote test machine, through the test recorder.

- `cargo nextest run` with the changed tests and their neighbors, per PR: 56 of 56 for the first (run
  2413c406-b1ef-4277-a928-b592a6319a7f), 33 of 33 for the second (run 8284897a-eb6b-41f9-aa46-0fb700532e53), 62 of 62
  for the third and fourth (run dde5a2a1-7c33-46df-8e4a-45cc179b7c68). After the review fixes, 40 of 40 over all four
  (run fb2e0215-5fe5-475c-8bc1-00f7d9804766). None was skipped.
- The trial with another Codex folder passed (run 4e8a6425-1b8f-4515-ba7d-d319c2d11cf6). It is not part of the PRs.
- Four repairs were tried against the mistake they should catch, and failed as they should: a host known only by the
  unresolved path (run ec6ec5fe-7bdd-478b-bb4d-11b49e2fce1e), one stream read to its end first (run
  d82d13f6-52f6-4d40-82ac-9fedce851675), a paste passed on in parts (all three paste tests failed, run
  5ae6791b-2a76-4570-ade4-0fd4a63ccfbe), and a natural exit stored with the note (run
  1659640a-9a82-4bec-88bc-cb0307b185ef). The added launch options, the retried create and the two added permissions were
  not tried this way, because the plan asked for it only where the reason a test passed was easy to miss.
- With startup changed to mark the session as interrupted before looking for the launch error, the end-to-end test still
  passed, as its description now says (run 896d164c-af2b-4b81-bf85-4f2563f36432).
- The first attempt at two of these trials, the host known only by the unresolved path and the stream read to its end
  first, did not start, because the test was named to the recorder in a form it refuses. They were repeated correctly.
- Clippy on the changed crates, the check of delays in tests, the check of rules and their citations, and formatting: no
  findings. After the last test and Clippy runs only comments changed, in four files.
- Skipped: a run on a Mac, since this machine and the remote one are Linux. The full test suite, the GUI and the
  website, since only tests, test tools and comments changed. The review of user-facing text, since no such text
  changed.

## The review gate's outcome

- Each PR had an independent code review. None found a serious problem. All smaller findings were fixed, except the
  leftover process named above.
- The review against Farhelm's written rules ran on the first PR, which changes a rule, and was clean. It then ran on
  all four together. It asked for one correction: a test's description of what "interrupted" means did not match the
  rule. That was corrected locally with the reviewer's own text, together with two optional wordings, and not reviewed
  again. Nothing needs your decision.
