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
