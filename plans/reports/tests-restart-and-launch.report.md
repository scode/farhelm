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

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and #6345 to
  #6350); `host-uninstall-is-complete` (#6384 and #6386 to #6390); `hosts-reconnect-with-reasons` (#6404 to #6412);
  `host-settings-keep-edits` (#6415 to #6418, #6420, #6422, #6424 and #6426); `app-starts-and-explains` (#6419, #6421,
  #6423, #6425, #6427, #6428 and #6454); `app-updates-keep-choices` (#6397 to #6400); `tools-release-checks` (#6393 to
  #6396, #6401 to #6403, #6413 and #6414).
- After it: `tests-protocol-and-hosts` (#6433 to #6439); `tests-supervisor-store` (#6455 to #6459).

Three of the other plans change code or tests near this plan's: `launch-answers-tell-the-truth`,
`hosts-reconnect-with-reasons` and `tests-supervisor-store`. None of them changes what the repaired tests check.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts: closing
terminal tabs (#6342 to #6344), launch templates (#6292 to #6299), agents started through wrappers (#6358 to #6367),
session status and alerts (#6372 to #6375 and #6377 to #6383) and ready checkouts (#6326 to #6332). All else was
bookkeeping of plans and two decisions noted in TODO.md (#6460).

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule, no bug, and nothing that needs a decision from you. I changed
nothing in this plan. The round's fixes in other plans had a second review, except the last, a change to one test of
`ssh-sign-in-completes`, whose notes say how I checked it. None of them touches this plan's own code. The landing
changed no words on screen in this plan, so the wording review was not repeated for it.

#### What changed in the report

- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. The landing's reviewers added one small
thing, which I left alone because it changes nothing in how Farhelm works and is not among the comments this plan set
out to correct: one more comment, about a launch error that can't be read after a reboot, still suggests that a wrong
status would be permanent. Nothing was run on a Mac here either, so the cleanup's correction for Macs is still tested
only on Linux.

#### Checks

Checks run now, on the twelve plans of this round together. What lands is the content of commit dae87d0e. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe.

On the test worker (Linux on arm64):

- On dae87d0e: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed; the desktop app's unit tests,
  `cargo nextest run --locked -p farhelm-gui --lib`, 5873 passed, and the 19 others are ignored by design (run
  aba155f1-0b11-4f4d-a64d-0fb4a0a87c3a); and the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`,
  2544 passed, and the 2 others need a real Mac (run 2446f9bf-d866-49ae-93dc-86688083ff19).
- On commit 0455a9c5, before the last fixes: the same lint and `cargo clippy --locked -p farhelm --bins -- -D warnings`
  passed. So did the app's unit tests; 5872 passed, and the 19 others are ignored by design (run
  de8aa561-faea-4b70-b205-f0ecc99cb0d5). Of the unit tests of the helm, the supervisor (the part of Farhelm on each
  host), the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`,
  6003 passed, one failed, and 15 are ignored by design (run 68c1dc63-a177-4b7f-9ffe-8fbec4a90060). The failure is the
  test about the checked Tailscale machine, which the notes of `ssh-sign-in-completes` explain. After that commit only
  four things changed: the fix for the launcher's question about setting up Restart for an agent (see the notes of
  `launch-answers-tell-the-truth`), its test, the Tailscale test, and a paragraph in a draft for the release notes. So
  the results of the other parts still count.
- That test again, on dae87d0e, 12 at a time: 600 of 600 passed (run 9c6e348c-73fa-4966-93ef-4abc12ced482). Without the
  fix to the test, 300 of 600 failed (run f16bb541-efa6-47ae-8bed-4f5c11d25e5f). The new test for a host where Farhelm
  is already running passed 300 of 300 times (run 563ae5a2-97af-4003-b2e1-924fac6cd3ae). An earlier count with the fix
  showed 252 failures of 600 (run 0abcc150-cfe0-439d-b724-3cc5680d4f19), because it still used the build that I had made
  without the fix. After a forced rebuild there were none.
- One earlier try of the app's unit tests didn't compile, because a new test of mine had a mistake in it (run
  de7261bd-1aac-4760-95bc-7e30e516244d). The same mistake stopped a run on the rented machine (run
  03b45dd5-4b2d-4b60-813b-83f9564c8e17). I fixed it, and dae87d0e has the fix.
- The first full try, on commit db4861b8 before the fixes: the lints passed, and so did 5870 of the app's unit tests,
  with 19 ignored by design (run 6b841fc2-48e2-4a2e-bb13-73344c3abb38). Of the others 6002 passed and one failed, with
  15 ignored by design (run d7afdc50-4080-4590-97f3-bbcd77965358). That is the test about the size of the configuration,
  which the notes of `hosts-reconnect-with-reasons` explain. It then failed in 90 of 90 repeats, and passes since the
  fix.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on dae87d0e: the
  second, which starts, updates and ends the app, passed (run 951f5e07-f4a3-4b46-9d38-a972d4fd3f92). Of the first, 48 of
  49 steps passed, and the one that pastes is always skipped on Linux (run 89d5aeac-421c-495a-b3c5-bfffd508b51a).

On a rented cloud machine (Linux on x86_64):

- On db4861b8, before the fixes: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 660 passed, and the 114
  others are ignored by design or left out by that selection (run e0b22d64-2d31-45e1-954c-653698fb3ac3). One of the 660
  checked nothing, because it needs zsh and the machine had none. I didn't repeat them after the fixes, because the unit
  tests above cover what those change.
- On 0455a9c5: the end-to-end test that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed (run
  71e222df-e549-49ea-be49-db35b39e9026), and so did 12 unit tests of the helm about forgetting a host (run
  8363e0e1-0aa1-4471-b1ca-8def1574fb13).
- On dae87d0e: all other test programs, among them those of the two small programs that keep agents and terminals
  running, `cargo nextest run --locked --workspace --exclude farhelm-desktop --exclude farhelm-gui` without the
  end-to-end tests and without the unit tests named above; 1018 passed, and the 52 others are ignored by design or left
  out by that selection (run f9fedebd-cfce-4902-b6eb-5d90c9475499).
- With the fixes: the five tests of the landing's fixes up to 0455a9c5 passed (run
  9ebfca7f-e770-4ffe-adbe-e1cd36d4eed6). Then I took the four fixes to the product out, and the four tests for them
  failed as they should (run 8eaa237f-3ebe-4b90-b24a-6abb2f263109). An earlier try of the same tests failed once because
  my new test for Undo was wrong (run 11678b5a-9fc4-4bba-a574-1184574fc261). The test for the question about setting up
  Restart passed on dae87d0e with the 59 tests near it (run 7d84fb8d-cea9-40df-8493-c333ad373dcd), and failed as it
  should with that fix taken out (run 080d9767-f8fe-450f-8def-3ceda57a22f5).
- While I fitted the plans to main, a compile check failed in three tests, because main or another plan had changed the
  code that they use. I fixed the tests.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on db4861b8; nothing differs from the plans' own
  new pictures (run d40d1728-b0f2-4fc6-8a2b-8a1dbe62f0ec). The fixes don't change how anything is drawn.
- These passed on dae87d0e: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- All 527 tests of the release tools for the Mac,
  `python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py'`, passed (run
  2e372470-dbb7-4eae-acf4-716f20dfe08e), and so did the tests of the app's test driver,
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) names one of the files that this round changes, `TRIAGE_OUTCOMES_ARCHIVE.md`. It
  fails on main too, and its old entries are not to be reformatted.

Skipped:

- Anything on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- Real Tailscale machines, a real uninstall of a host and a real release test, for the plans about them. Tests imitate
  these.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- On-demand CI. Landing does not require it.
