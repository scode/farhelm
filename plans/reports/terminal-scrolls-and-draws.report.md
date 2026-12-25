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
