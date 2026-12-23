### What this was about

A key or click aimed at the old screen could confirm something you had never seen. For example, an Enter pressed just as
the Uninstall question arrived could uninstall Farhelm from a host. Six of Farhelm's questions already ignored an answer
until they had been on screen; the others didn't. The switches in a host's own settings had a similar problem: if the
value changed just as you pressed, you could save the opposite of what you meant, such as letting agents start YOLO
sessions there without asking.

Separately, Stop and suspend on marked sessions could suspend a host while a session you had chosen to stop was still
running there, so it was frozen instead of stopped. That happened when the session left a filtered list, or was
unmarked, while Farhelm was still checking the host.

You decided three things on the planning pages: every question waits until it is on screen, the three questions that
open after a host check start on Cancel, and a host is left alone when a session that was going to be stopped drops out.
All three are built.

### Things you should know

- **Questions.** Every question now ignores its answers, except Cancel and Escape, until it has been on screen. An
  ignored press isn't replayed. No question can opt out. A small gap remains for the mouse, described below.
- **Starting on Cancel.** This covers uninstalling Farhelm from a host, setting up a host and creating a sandbox in Add
  host. Re-run on a failed setup opens the same questions, so it starts on Cancel too. That was the plan's addition, not
  something you were asked about.
- **Host switches.** The five permission switches (YOLO sessions, managing sessions, running `farhelm` commands, opening
  links and opening local-network links) and the Tailscale switch ignore a press until their current value is on screen.
  The same small gap remains for the mouse.
- **Stop and suspend.** If a session that was going to be stopped drops out before the request goes out, its host is
  left alone, and the other marked sessions there say that the selection changed. Other hosts still go ahead, after a
  question that lists the skipped sessions. If the session was its host's only marked one, there is nothing to list, and
  the other hosts go ahead as if it had never been marked.
- **The exception is a question that is already open.** If a session is deleted then, the question updates its list, and
  confirming it goes ahead with the shorter list.
- **Unmarking a session by click or key during the check usually holds back the other hosts too.** The skipped sessions
  need a question, and Farhelm doesn't open one once you have moved on. The rows on the other hosts say that they were
  not started.
- **Rule wording.** Four rules carry the wording you approved. Two smaller ones had to change to match your decision
  about Cancel, and you haven't seen their new words: both now say that the question for a new sandbox starts on Cancel
  instead of Create (R-HW2HV, R-A4B89). A third rule's description of the wait was out of date and was corrected
  (R-S3PJN).

### Open questions and possible follow-ups

None of these held up the work.

- **Is it all right that the first Tab lands on "Set up, don't ask again"?** You accepted starting on Cancel at the cost
  of one Tab. That holds for Uninstall. Setting up a host and creating a sandbox take two, because **Set up, don't ask
  again** and **Back** come before the confirming button. In the first case, someone who presses Tab and Enter out of
  habit sets up the host and also turns on **Set up new hosts without asking** in Settings. The alternative is to put
  **Set up** first. I left the order alone because the plan didn't cover it. I recommend keeping it: the button in use
  is outlined and says what it does, and the setting can be turned off again.
- **A mouse press that starts too early and is released later still counts.** Farhelm judges a click when the button is
  released. If you press the button down just before a question or a switch's new value shows, and release it after, the
  click counts. On a question it could confirm it. On a permission switch it could turn on a permission you meant to
  turn off. The change has to land within the length of one click, and keys don't have this gap. It was there before.
  Closing it means remembering what was on screen at each press, for every question and switch, which goes beyond this
  plan. I recommend a separate small plan if you want it closed.
- **The app's own automatic update switch still has the early-press problem.** The plan left it out, because a wrong
  flip is undone with one press and gives no agent or host any permission.
- **An answer that goes from unavailable to available can be pressed before that shows**, if the question's words stay
  the same. It was like this before, and the plan put it out of scope.
- **When an action fails and its question shows why, the reason can be scrolled out of view in a long question.** The
  other answers work again once the question has been redrawn with the reason, even if you would have to scroll to read
  it. This too was there before, and the plan put it out of scope.

### PRs

- [#5988](https://github.com/scode/farhelm/pull/5988/changes): questions wait until they are on screen, and the three
  host questions start on Cancel.
- [#5991](https://github.com/scode/farhelm/pull/5991/changes): the switches in a host's settings wait for their value.
- [#5994](https://github.com/scode/farhelm/pull/5994/changes): Stop and suspend leaves a host alone when a session it
  was going to stop drops out. It also removes the TODO entry and the review finding behind it.

### Checks

- Run: the desktop interface's whole test suite on all three PRs together, 4948 tests, all passing (recorder run
  `16de484f-5ce4-492d-a557-5f110c76fb66`). One more test came after it, along with changes to comments, rule text and
  notes. The 106 tests of actions on marked sessions passed again with the new test (recorder run
  `37d1fa0b-8dc1-41fe-a5e2-4b808c28d728`).
- Run: the new tests against the old code (recorder runs `fd8e5091-5f52-4a0e-9638-7a7fb28944af`,
  `768fde81-f92f-4edb-be40-66b27581ad09` and `d960c164-0562-4431-8056-fbc08134d75b`). Each failed as it should, except
  the two that the plan says pin today's behavior. The test added last was checked by breaking the new code in two ways
  instead (recorder runs `78e9a4ea-8c15-4d13-87ec-6b57194af984` and `1239c0a2-0ccb-4e55-9f62-187e40a8d48d`).
- Run: the end-to-end smoke test, which drives the real app and answers its questions, on all three PRs together. 48
  steps passed, and the paste step was skipped, as always on Linux (recorder run
  `22bfc4bf-af9c-4b7b-82c1-d5b71d59ee59`). Two earlier attempts never started the app, because system packages it needs
  were missing. They were supplied for the third.
- Run: the app's screenshots after the first PR, and the settings screenshots after the second. No picture changed. The
  plan expected that a focus ring might move in three of them, but the ring only shows after a key press, and those
  pictures are taken without one.
- Run, all passing: `cargo clippy` and `cargo fmt`, the interface lints, the test delay check, `scripts/spec-for check`
  and the changelog format check.
- Reused: none.
- Skipped: the helm, supervisor, installer and provisioning tests, because nothing there changed.

### Review gate

- Code review (opus, high) of each PR: no serious findings. The first review found that two existing tests about
  reworded questions would have passed even with that protection broken, because the new wait on opening already blocked
  their early key press. The third asked for the extra test mentioned above. The rest were comments. All are fixed,
  except the mouse press described under "Open questions", which is now documented.
- Spec-compliance review: reviewed, then verified via delta review and corrected locally. Each PR was reviewed and found
  clean. The review of all three PRs together asked for one fix: a rule still said that a question waits for the screen
  only after its words change. A second review confirmed the corrected rule and asked for better wording of the same
  sentence in a developer document. That was changed and checked locally. No finding needed a decision from you.
- User-facing text review: skipped, because no wording in the app was added or changed.
