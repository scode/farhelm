# The terminal scrolls and draws correctly

## What this was about

Reviews of the whole product had found twelve cases where a terminal, or wrapped Hebrew or Arabic text, did not behave
or read as it should. On 2026-12-24 you decided to fix eleven of them. The twelfth, the text size on a disconnected
terminal, was recorded for fixing without asking you, because a rule already requires it (R-KG94Z). For the user, this
is what changed:

- **The wheel on a disconnected terminal.** A terminal that loses its connection keeps its output so that you can still
  read it. If its program had taken the mouse, the wheel did nothing there. It now scrolls that output. Two cases stay
  as they were: a full-screen program's screen has no history to scroll, and a terminal under the card that says its
  host is unreachable takes no wheel at all.
- **The wheel on Linux**, where no app is released yet. One click of an ordinary mouse wheel moved a terminal's history
  three times too far. It now moves one step. Over a program that takes the wheel, a high-resolution wheel, or a
  touchpad under X11, sent a full step for every tiny movement. Those now add up to a whole line first. The same turn
  can still give such a program up to three steps, where an ordinary wheel gives one. The plan left that as it is,
  because your decision asked only for whole lines.
- **Switching tabs.** A program that asked to be told about focus was not told when you went to another tab of its
  session, so it went on as if you were looking at it. It is told now. An agent may react to that: Codex, for example,
  prints a recap after a while without focus. The scrollbar and an underlined link also no longer stay lit after such a
  switch.
- **Text size on a disconnected terminal.** Changing the text size made its kept text unreadable. The text is now drawn
  again at the new size at once.
- **Moving the mouse.** Over a program that follows the pointer, moving the mouse counted as typing. It dropped your
  selection, threw you out of the history, and kept a dictated message from being submitted. It no longer does.
- **A terminal that could not be opened.** A terminal keeps a limited amount of links and combining marks. A keycap
  emoji printed after that limit made the terminal fail each time it was opened. It now opens and shows the bare digit.
- **Deleting past the end of a line.** A program that deleted more characters than were left on the line also lost text
  before the cursor. It now loses only the text from the cursor on. No supported agent is known to do this.
- **Tabs in the screen text.** When Farhelm reads a screen as text, which status detection does, a tab over blank cells
  that kept a link's styling read as spaces. It now reads as a tab. Nobody is known to have hit this.
- **Hebrew and Arabic.** A wrapped paragraph showed its last row first, in replies, dialogs, notices and approval cards.
  Its rows now read from first to last. In the Linux app, such text could also be drawn outside its box, and that is
  fixed too. The message you are typing is wrapped by other code, which this plan did not change or check. A closed chat
  row that was too long kept only a few characters. It now shows as much of its beginning as fits.

## Things you should know

- **Nothing was checked on a Mac, and nobody has looked at real Hebrew or Arabic text.** Every check ran on Linux. This
  matters most for the Hebrew and Arabic changes, because the Mac app is the one people have, and macOS lays out text
  with a different engine. That the Mac showed the rows in the wrong order is an assumption: nobody has seen it there.
  The new code does not depend on how that engine orders its output, and I extended the Mac test for it, but nobody has
  compiled or run that test. The Linux tests use the app's bundled fonts, which have no Hebrew or Arabic letters, so
  they check the order and position of placeholders, not how joined letters look. The release checks run the Mac test at
  the next tag. It covers wrapped paragraphs, not the closed row, so that one needs a look in the app. To know sooner,
  run `cargo test --locked -p farhelm-gui --lib host_text::` on a Mac, and look at one long Hebrew reply and one long
  closed row in a Mac build.
- **Farhelm now presses Enter in one case where it held back before.** After a dictated message it submits the prompt
  even if the mouse moved over the terminal in the meantime. You approved that wording on 2026-12-24 (R-D30DP). The risk
  is the known one, in one more case: if the agent is asking for permission and Farhelm hasn't noticed, that Enter can
  answer the question. When Farhelm knows that the agent is waiting, it still types nothing. Keys, and clicks, drags and
  wheel turns that go to the program, still hold Enter back.
- **On a Mac, the small movements of a clicking mouse wheel are not added up.** Over a program that takes the wheel,
  each one is still a full step, as before. A trackpad's movements add up, also as before. The instruction recorded with
  your decision names no system, and neither does the plan's outline, though its goal is about Linux. I limited it to
  Linux, which is what the finding was about. According to the source of another terminal, macOS reports a slow click of
  an ordinary wheel as about a tenth of a line, so a program would have missed most slow clicks. I could not measure
  that.
- **Two findings had grown since you decided on them, and only the decided part is done.** Reviews on 2026-12-25 added a
  second problem to each. Both files stay in the review queue, cut down to the new problem, which is described below.
- **Leaving a tab now also ends the check whether a link's file exists.** The plan did not list this. The rules for link
  hover ask for it once leaving a tab ends the hover (R-HDDB6).
- **The vendored code has two more changes of ours:** the delete fix in the terminal code and the row order in GPUI.
  Both are recorded in the patch files, so the next upgrade of either has to carry them.

## Open questions and possible follow-ups

Your decisions for this plan cover none of these. Each entry says who left it out and why.

- **Selecting text on a disconnected terminal.** If its program had taken the mouse, dragging still highlights nothing.
  A notice first suggests the program's own copy command, which cannot work there, and only then what does: holding
  Option (on a Mac) or Shift while dragging. I left it out because a review found it after your decision, which covered
  only the wheel. It is in the review queue (`wheel-dead-on-disconnected-terminal.md`).
- **Scrolling or clicking while a dictated message uploads.** If the wheel turn or click goes to the program, the
  message is still pasted but not submitted, so the user has to press Enter. The review recommends letting the wheel
  through. One case speaks against it: in a full-screen program that doesn't use the mouse, the wheel arrives as arrow
  keys, which can change the prompt. A click can move an agent's choice. I left both out because your decision named
  only motion with no button held. It is in the review queue (`pointer-motion-counts-as-typing.md`).
- **Hebrew sentences with a file name in them.** On the chat view of a directly integrated agent, the parts before and
  after the name still trade places within a row, so "Delete X and not Y" can read as "and not Y, delete X". Approval
  cards do not have this. It was already queued, and the plan left it there without giving a reason
  (`approval-hides-right-to-left-prompt.md`). I did not add it, because the fix changes how all of an agent's prose is
  drawn and needs a change to a rule (R-V21EK). The queue rates it `high`, since the reader can take the opposite
  meaning. It is the leftover I would do first.
- **Colors and underlines inside Hebrew or Arabic text** can still land on the wrong letters. The plan left this out
  because it is a separate fault, in how colors are painted and not in how rows are ordered. It was found while the plan
  was written, and you asked for it to be recorded. From reading the code, it is no worse than before. It is in the
  review queue (`right-to-left-style-runs-misplaced.md`).
- **The same file check in the chat view.** When a shell tab covers an agent's chat, the chat's check whether a link's
  file exists keeps running, as the terminal's did. Nothing wrong is shown, as far as I can tell; the host only does a
  check nobody waits for. The rule that made me fix the terminal asks for the same here (R-HDDB6), so this is a small
  known gap. I left it because it is in the chat view's code, whose tab switching this plan does not touch. Nothing
  tracks it, so it stays as it is unless you ask for it.

## The PRs, one line each

- [#6512](https://github.com/scode/farhelm/pull/6512/changes): The wheel: whole lines and the right distance on Linux,
  and scrolling on a disconnected terminal.
- [#6513](https://github.com/scode/farhelm/pull/6513/changes): Leaving a tab tells the program about the lost focus and
  ends the hover.
- [#6514](https://github.com/scode/farhelm/pull/6514/changes): A disconnected terminal is drawn again at a new text
  size.
- [#6515](https://github.com/scode/farhelm/pull/6515/changes): Moving the mouse no longer counts as typing.
- [#6516](https://github.com/scode/farhelm/pull/6516/changes): A keycap emoji after the limit no longer keeps a terminal
  from opening.
- [#6517](https://github.com/scode/farhelm/pull/6517/changes): A tab over styled blank cells reads as a tab.
- [#6518](https://github.com/scode/farhelm/pull/6518/changes): Deleting past the end of a line keeps the text before the
  cursor.
- [#6519](https://github.com/scode/farhelm/pull/6519/changes): Wrapped Hebrew and Arabic rows stand in reading order.
- [#6520](https://github.com/scode/farhelm/pull/6520/changes): A closed chat row in Hebrew or Arabic shows as much as
  fits.

## Checks run, reused and skipped

Run on a rented Linux machine:

- `cargo nextest run --locked -p farhelm-gui`: all 5,754 tests of the desktop app that run by default passed (run
  `47ca6c37-ca25-468f-bb57-0035c3f5e201`). Only tests and comments changed after that. I ran the 693 tests of the areas
  this plan changed again on the final code (run `e0c31032-7c87-4d3e-b569-af3f41d16d3d`).
- The tests of our own changes to GPUI, including the new one for right-to-left wrapping: 17 passed (run
  `3aeca330-39d0-4475-9ff8-c80c9deaab10`). GPUI's own tests of its text code: 55 passed (run
  `085359bd-b14e-4370-93ef-367e64986a27`). They need two font files that GPUI's published package leaves out, so I put
  other fonts in their place for that run.
- The supervisor's tests of how screens are kept and sent, and of the screens that status detection reads: 99 passed
  (run `6f8b3ac3-1e4d-4150-8ce7-4763a496fdc4`).
- The terminal emulator: 118 passed (run `b3d2d7dc-5039-443e-a1d0-f3231d5f7da8`). The wheel arithmetic: 21 passed (run
  `74deef24-4364-410c-af3d-d5dfa4ee6dc7`).
- `cargo clippy` for the app, the supervisor, the emulator and the wheel arithmetic was clean.

For two of the reported problems, the focus report and the delete, I also took the fix out once and saw the test fail. I
did the same for four details added along the way: a late mouse move over a hidden tab, the link's file check, a
rounding error in the wrapping, and a cut in the middle of a flag. The tests for the other problems, the Hebrew row
order included, were not tried without their fix.

Run on the machine this plan ran on: `scripts/check-gui-goldens.py`, the app's full screenshot comparison, with no
difference (run `dd19f31c-956d-4f05-95a9-dae895f15eda`). No picture in it shows Hebrew or Arabic. Formatting, the rules
checker, the changelog format and the check on waits in tests passed too.

Reused from earlier in this plan, because the code they cover did not change afterwards: the vendored terminal code, 167
passed (run `5ef9fea7-5b99-48c5-a2d6-b2caf22a518a`), and 3 that test its two parts together (run
`4c3c89a8-41d0-47e6-a7c1-16156b8c617c`).

Earlier runs failed on mistakes in this work's own new tests, on four older download tests whose setup did not hide a
tab the way the app does, and on one new test whose link was longer than its row. All were fixed before the final runs.

Skipped:

- **Anything on a Mac.** The repository's check list asks for the Mac test after a change like this one, on the shared
  test Mac. It doesn't say how to reach that Mac, and nothing I was given does, so I did not run it. The plan expected
  that and left the test to whoever next runs the app's tests on a Mac.
- **A real touchpad or high-resolution wheel.** The tests send the amounts that the Linux code is known to send.
- **The rest of the test suite.** Nothing in the helm, the installer or the website changed. The supervisor changed in
  three small places: packing one kind of character, deleting past the end of a line, and reading a tab. I ran the tests
  of those places, not the supervisor's others.

## The review gate's outcome

- **Code review:** each PR had one review by a fresh Opus agent at high effort. Everything found was fixed, except that
  the test for links in wrapped Hebrew checks where a link can be clicked, not the painted underline. A second review by
  the same kind of agent covered the code and tests changed after the first ones (#6513, #6514, #6519 and #6520). It
  found no bug, only two tests whose premise was not checked and a few unclear comments, which I fixed. Those last
  changes had no further review. The most useful findings: a late mouse move could light the scrollbar of a hidden tab
  again, two findings in the queue had grown since you decided on them, and a rounding error could wrap a line that fits
  exactly.
- **Rules review, PR by PR:** the PRs that edit rules were reviewed (the wheel, the tabs, the text size, the mouse and
  the wrapping). It found that leaving a tab did not end the check of a link's file, which is fixed. The other findings
  were missing entries in the lists that say which rules a part of the code must keep. Shorter reviews after the fixes
  found one more such missing entry. I added it, and the review of the whole stack checked it.
- **Rules review of the whole stack:** run in two parts on all nine PRs together, before they were pushed. It was clean.
  Afterwards only tests, comments, the description of one test and the PR links in the triage archive changed. I checked
  that none of it touches a rule, without another review.
- **Review of the texts users read:** skipped, because no text in the app changed.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `replaced-key-keeps-sandboxes` (#6351 to #6357 and #6432); `host-commands-do-not-wait` (#6441 to
  #6449 and #6521); `tools-spec-lookup` (#6429 to #6431); `tests-end-to-end` (#6461 to #6467);
  `tests-supervisor-sessions` (#6468 to #6476); `tests-agent-requests` (#6483 to #6488); `voice-stops-and-sends` (#6477
  to #6482); `keyboards-type-their-letters` (#6497 to #6501).
- After it: `tests-real-agents` (#6489 to #6496); `tests-installer-and-app` (#6502 to #6506); `tests-host-setup` (#6522
  to #6528); `tests-gui-hosts-and-settings` (#6507 to #6511); `tests-launcher-and-templates` (#6529 to #6535);
  `tests-helm-store` (#6536 to #6539, #6541, #6543 and #6545).

Three of the other plans meet this one:

- `voice-stops-and-sends` changes the same rule about pressing Enter after a dictated message (R-D30DP). Both changes
  are in. Together they made the rule's summary too long, so I shortened it (#6515). Two reviewers compared it with the
  wording you approved, and it says the same.
- `keyboards-type-their-letters` changes the keys in the same part of the code. Both had also added to the same two
  lists of the written rules that a part of the code must keep. I joined them, with nothing lost (#6512 and #6519).
- `tests-launcher-and-templates` changes one test of shortcuts in a terminal.

Main had also gained work since this plan was built, and I read it against this plan. One part comes close:
`hosts-reconnect-with-reasons` changes the card over a terminal whose host is gone, and connects a hidden session again
when you return to it. The wheel still scrolls the kept output, and a hidden terminal still tells its program that it
has no focus. The rest doesn't conflict. Main had gained the twelve plans of the round before this one, on what launches
say, the message box, SSH sign-in, uninstalling, reconnecting, host settings, how the app starts, app updates, the
release tools and three sets of tests (#6301 to #6459, with gaps). Otherwise main gained only bookkeeping: plans, and
entries in the TODO.md list of decisions to revisit.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other. They worked by reading. They found no
broken rule, no bug, and nothing that needs a decision from you. I corrected one comment (#6513) and the summary
described above. Three more reviewers, who had not seen the first reviews, read the fixes of the whole round. They found
that a sentence I had added to that comment was not true, and I took it out again. No words on screen changed at
landing, so the wording review was not repeated.

#### What changed in the report

- "Nothing was checked on a Mac": the app's tests now ran on a hosted Mac and passed, among them the one for wrapped
  Hebrew and Arabic rows that nobody had compiled or run (the run is under Checks). It doesn't cover the closed chat
  row, and still nobody has looked at real Hebrew or Arabic text on a Mac.
- "You approved that wording on 2026-12-24 (R-D30DP)" is still true for the details of the rule. Its summary is the
  shorter one now.
- "When Farhelm knows that the agent is waiting, it still types nothing": the same now holds for a session that reads as
  ended.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. The report would do the mixed Hebrew
sentences first, because a reader can take the opposite meaning (`approval-hides-right-to-left-prompt.md`). One
follow-up is recorded only in the report: the chat view goes on checking whether a link's file exists while a shell tab
covers it.

From the landing's reviewers. I left it alone:

- **One docs page doesn't say that clicks, drags and the wheel hold Enter back** after a dictated message. That was so
  before. A plan like this one may not edit the page.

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
