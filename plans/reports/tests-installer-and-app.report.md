## What this was about

Nine findings from the whole-codebase review, all about tests: how the app updates itself and says which version it is,
when What's new may open, what the installer clears up after an install that was killed, what a `farhelm` command does
when its version is being deleted, and what uninstall accepts on Linux. Nothing changes in Farhelm. It did the right
thing in every case, but these tests would have passed after a later mistake. For one of the nine, another test would
still have caught it. On 2026-12-24 you answered one question for many such findings: fix the tests that have an obvious
repair and guard real behavior, and drop the rest. These nine are among the ones to fix.

## Things you should know

- **What the repaired tests now catch that they missed before:**
  - Another install or uninstall gets in the way just as an automatic update starts to install, and Farhelm tries again
    the next day instead of a minute later.
  - A new check starts, and the answer of an earlier one does not go away.
  - An install was killed and left its hidden lock folder in your Applications folder, and the next install refuses
    until you delete that folder by hand.
  - An install was killed while it deleted old versions, and what it left stays on disk for good.
  - A `farhelm` command starts a version that an install or uninstall is just deleting. It is supposed to choose again.
  - Uninstall on Linux accepts a record that is far too large, something that is not an ordinary file, or a file that
    belongs to another account.
  - In a window that does not update itself, such as a build that was never installed, the hover on the version has the
    wrong words for a release candidate or a dev release. The hover of the app that updates itself is tested with an
    ordinary release and a development build, not with those two.
  - What's new opens over someone who already pressed a key.
  - An update already waits for a restart, and an automatic check installs another one over it. A different test caught
    this one already; the test named for the promise did not, and now does.
- **One leftover function is gone.** The tests of the version's hover checked a function from the old app that nothing
  used any more. It was deleted, and the tests now check the two functions the app uses. No words in the app changed.
- **One small change in the code of the `farhelm` command, with no effect on what it does.** When a `farhelm` command
  starts while an install or uninstall holds that version, it waits up to five seconds. That wait is now passed in, so
  that the new test can use none. The command still waits up to five seconds.
- **The test of the lock folder needs a disk that can store extra attributes on files**, as Mac and ordinary Linux disks
  can. On another disk it fails with a message that says so, instead of passing without checking anything.
- **Rules.** No promise changed. Farhelm's written rules now name the new tests, and the list of rules that a change to
  the app's sidebar header has to respect gained two: how the version behaves there, and when the update reminder shows.

## Open questions and possible follow-ups

- **Two answers to your own update check have no test.** When you check for updates and another install or uninstall
  gets in the way, Farhelm says why it did nothing. A test covers the answer for an installation that changed during the
  check. None covers the answer for one that is still busy, neither at the start of the check nor when the installer
  runs. The app gives the right answer today. It was left out because the gap is older than this plan and your triage
  asked only for the automatic retry. It would be a small addition to an existing test, if you want it.
- **A user's check can still delay the automatic retry.** If you check for updates while another install is running,
  Farhelm does not come back to it a minute later and waits for the next day. This is a known fault that the queued plan
  about update choices (`app-updates-keep-choices`) fixes, so nothing was done here. The repaired test does not depend
  on it either way.
- **One written rule still describes an older hover.** The rule about the version's hover (R-VCW6N) says that it
  explains the red color and the restart menu. The app says that the version highlights when an update is ready, so that
  you can restart. The queued plan `rules-terminal-and-agents` corrects the rule, so this plan left it alone.

## The PRs, one line each

- #6502: the automatic update's quick retry, no install over an update that waits for a restart, and old answers that go
  away when a new check starts.
- #6503: what a killed install leaves behind, and a version that an install or uninstall still holds.
- #6504: what uninstall refuses on Linux.
- #6505: the words of the version's hover, and the unused function that is gone.
- #6506: What's new after a key press.

## Checks run, reused and skipped

Every test ran on Linux on a remote test machine, through the test recorder.

- `cargo nextest run` with the tests of the changed modules, all passing: the updater, 86 (run
  442e88dc-40b0-4bb5-a59b-2ac24ed7af52); the installer and the version lock, 43 (run
  81392a70-2c6f-479d-8330-d18a34a877e0); uninstall, 52 (run 754e07c2-2182-408d-a0b7-78bfbb5d7f31); the version, the
  sidebar and What's new, 60 (run e293aa78-44f3-4810-a511-25af3a70713c).
- Every repaired or new test was tried against the mistake it should catch, and failed as it should:
  - no quick retry after a busy installer, and after a changed installation (runs e2fd1f88-2af1-4abc-9602-b231989d3ce9
    and 39b64a1a-8f67-4192-bec9-f4762ca591e5); an install over a waiting update (run
    e578e0e6-dc8b-4c4c-8583-f5088fd5b772); an old failure that stays, and an old success that stays (runs
    5dd26256-d100-4716-9e2e-68f69c769e2f and febcfc86-7cf6-43f9-8b00-f04b62cf13e8);
  - a lock folder that is not marked as Farhelm's, and a marked one that is refused (runs
    c8875c7b-9484-4f72-b029-7b1f5ac5abdb and bdcba0e1-ac7a-4d39-945e-8d20b07de2d6); old versions that stay on disk (run
    e22e1f42-08f4-4d3c-bb74-b246ce00484f); a wrong answer for a version that is held (run
    e9c1e2a8-9994-41b1-b685-1cde23d5404b);
  - uninstall without the size limit, without the check of the file type, and without the check of the owner (runs
    67dc6c76-b75a-45da-b6bc-5bef7dd5c9a7, c099400a-67b9-49a4-9a63-bc8fbaae0765 and
    ae908938-9652-4dc1-8cb1-fdf7209ed82a);
  - wrong words for a release candidate, and a version shown without making odd characters visible (runs
    15e928ec-0d35-4bde-b556-730a8ff11313 and df9e0f98-fcc9-43b3-8fd8-2eb886eb84fb); What's new that ignores a key press
    (run fe2b2b24-8cd4-4f6d-b622-8930b24072c3).
- Clippy on the four changed crates with their tests, the check of delays in tests, the check of rules and their
  citations, and formatting: no findings. After the last test and Clippy runs, only comments, one module's list of rules
  and the PR numbers in the triage archive changed.
- Skipped: a run on a Mac. The updater, the installer's file handling and the hover are the same code there, and the
  tests that ran cover it on Linux. The Mac-specific parts did not change. The rest of the four crates' tests and the
  full test suite, since the app's behavior did not change. The comparison of the app's drawn screens with their
  reference pictures, since no drawn word or shape changed. The review of user-facing text, for the same reason.

## The review gate's outcome

- Each PR had an independent code review. None found a fault in the app. The findings were small: comments, one message,
  how one test is written, and one more check for a test. All were taken.
- The review against Farhelm's written rules ran on the three PRs that edit rule files. One was clean. In one it asked
  for a comment that repeated another rule to be replaced, which was corrected without another review. In the third it
  asked for the update reminder in the list of rules mentioned above, and a second, smaller review of that was clean.
  The review of all five PRs together was clean.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488); `voice-stops-and-sends` (#6477
  to #6482); `keyboards-type-their-letters` (#6497 to #6501); `terminal-scrolls-and-draws` (#6512 to #6520);
  `tests-real-agents` (#6489 to #6496).
- After it: `tests-host-setup` (#6522 to #6528); `tests-gui-hosts-and-settings` (#6507 to #6511);
  `tests-launcher-and-templates` (#6529 to #6535); `tests-helm-store` (#6536 to #6539, #6541, #6543 and #6545).

`keyboards-type-their-letters` meets this plan. The test that What's new doesn't open over someone who has pressed a key
relies on what counts as a key. That plan adds the keys an input method takes. None of the other plans changes what this
plan's tests check.

Main had also gained work since this plan was built, and I read it against this plan. One part met it:
`app-updates-keep-choices` changes when the app tries an update again, and stops a background update when automatic
updates are switched off. I fitted one test to the second change (#6502), and all of them agree with the new behavior.
The rest doesn't conflict. Main had gained the twelve plans of the round before this one, on what launches say, the
message box, SSH sign-in, uninstalling, reconnecting, host settings, how the app starts, app updates, the release tools
and three sets of tests (#6301 to #6459, with gaps). Otherwise main gained only bookkeeping: plans, and entries in the
TODO.md list of decisions to revisit.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. I corrected one comment in a test (#6504). Three more
reviewers, who had not seen the first reviews, read the fixes of the whole round. They found two mistakes, both in fixes
of other plans, which I corrected. No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "A user's check can still delay the automatic retry" is settled. `app-updates-keep-choices` fixed it (#6397), with a
  test.
- "Two answers to your own update check have no test" is now true for one. Main now tests the answer for another install
  that is already running when your check starts. The answer for one that only the installer runs into still has no
  test.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

Two of the executor's follow-ups still stand:

- When you check for updates and the installer itself finds another install or uninstall running, the app says so, but
  no test checks that answer. The executor left it out because the gap is older than this plan and your triage asked
  only for the automatic retry. It would be a small addition to an existing test, if you want it.
- The rule about the version's hover is out of date (R-VCW6N). The executor left it because the queued plan
  `rules-terminal-and-agents` corrects it.

The landing's reviewers added none.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 4c05e318. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe. They change
tests, comments, a note for developers about key mapping, the text of two rules and six open review findings, and
nothing that the product does.

On the test worker (Linux on arm64):

- On commit 4c05e318: the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`; 2615 passed, and 2 are
  ignored by design (run f1775559-e625-4229-a3fd-d70027a0a030). The corrected test of leftover Tensorlake machines also
  passed by itself (run 5b8bd20e-d721-4c7b-ac16-da474a0d2bc9).
  `cargo clippy --locked -p farhelm-helm -p farhelm-gui --all-targets -- -D warnings` passed.
- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm:
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed. So did all unit tests of the desktop app,
  `cargo nextest run --locked -p farhelm-gui --lib`; 5929 passed, and the 19 others are ignored by design (run
  8d54142b-2b49-4050-add9-f85bd370827b). The tests around most of the fixes outside the app passed as well, 69 of 69
  (run fe7de3b8-4094-4bf4-aad7-bbdaab9b0e78). That selection was meant to include the corrected test of leftover
  Tensorlake machines and missed it, which the reviewers noticed. The run above covers it.
- On commit abd4010b, before the last fixes: the app's unit tests; 5928 passed and one failed, with 19 ignored by design
  (run 15f9c514-993c-48c5-b190-efffb6f9f57c). That is the test about the two forms for the Tensorlake key, which the
  notes of `host-commands-do-not-wait` explain. I corrected the test, and it passed in the later run above.
- Also on abd4010b: the unit tests of the supervisor (the part of Farhelm on each host) and of the code they share; 3101
  passed, and 13 are ignored by design (run c9e4076b-f8b1-496a-b3e9-f9abf2a34b05).
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed. These results still count: in this code the later
  fixes change only comments and one test, which is among the 69 above.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 6cf66b85,
  before the last fixes: of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  930e6a37-426f-478c-98d8-21c19a566307). Every step of the second passed (run 89721dee-3135-40e3-afb5-490033be0b37).

On a rented cloud machine (Linux on x86_64), before the last fixes. The end-to-end tests and "all other test programs"
ran on commit abd4010b, the first run of the helm's tests on an earlier state, and the rest on commit 6cf66b85. The
later changes to what these runs cover are only to tests, comments, documentation and the text of rules, so the results
still count:

- All end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 665 passed, and the 114
  others are ignored by design or left out by that selection (run 3a6d1425-0b54-4c78-9c19-f4fa3df2d106). One of the 665
  checked nothing, because it needs zsh and the machine had none.
- That container test, `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed
  (run ac2c4a0b-6d89-4c39-80a2-6c381dededa1).
- All other test programs, among them those of the two small programs that keep agents and terminals running:
  `cargo nextest run --locked --workspace` without the end-to-end tests, the app, the desktop program and the unit tests
  of the helm, the supervisor and the shared code; 1022 passed, and the 52 others are ignored by design or left out on
  purpose, as said (run 9dd0e115-a568-4c9e-a873-576dc650aa62).
- The desktop program around the app, `cargo nextest run --locked -p farhelm-desktop`, 202 of 202 (run
  f9f9302f-2336-42a2-ac0e-4f47045efaf4), and its lints, with and without the feature that lets agents drive it.
- The tests of the outside code that Farhelm carries with changes of its own, the terminal emulator and the window
  toolkit, all passed (runs 5276e7bb-2607-428a-97b1-7e89c7a7b397, 12da6ab7-e0be-4829-8941-8e73a54a9bfc,
  44ab9b1c-b477-479f-b281-d4c85f56224b, fa96bc3b-8c0d-4d92-904f-32766f8a9d44 and f0e668ad-14f6-462a-99ef-de90eb2a3cc6).
- While I fitted the plans to main, a first run of 121 of the helm's tests had one failure (run
  7e196384-fb7f-48c0-92fd-9a652d6562ff). I had written the wrong word into a test that I adapted. It is fixed, and
  passed in the later run of the helm's tests.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit fa623a29, which differs from 4c05e318 only in comments, open review findings and one test of the helm: the
  tests of the app, of the desktop program around it, of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6299
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51847653919.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 2c911ec3, before the last fixes.
  Nothing differs from the plans' own new pictures (run cd2b2ffd-cffa-4c0f-a31d-d451bafd135c). The fixes don't change
  how anything is drawn.
- These passed on 4c05e318: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- The tests of the project's own tools that this round changes: the rule lookup, `python3 scripts/test-spec-for.py`, 234
  passed (run 5fb5f8a9-7ad5-444b-879b-f7ff37f0dbad); the runner of the checks with real agents,
  `python3 scripts/test-run-harness-drift.py`, 35 passed (run 2050201d-a661-4018-a8bb-c44d6ce62c49); and
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) on the changed files names only files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account and a Mac that can be restarted, for the plans about them. Tests imitate the first.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
