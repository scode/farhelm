## What this was about

Six findings from reviewing the code had one theme: a click or key could answer a question it was never meant for. As
far as is known, nobody has run into any of them. You decided on 2026-12-24 that a press counts only for what it began
on, and that the second half of a double-click never answers a question. The day before, you had agreed that a click on
a switch that changes by itself midway is ignored.

What could go wrong, and what happens now:

- **Double-clicking Launch** could also accept the warning that came up in the same place, and so start a billed sandbox
  or a YOLO session. Now the warning stays open and waits for a separate click.
- **Double-clicking Delete session** could go on to delete the whole sandbox, if the first click made Farhelm offer that
  instead. Now that offer stays open, and nothing is deleted until you answer it.
- **Double-clicking a shell tab's close button**, with "Skip session confirmations" on, could also close the next tab,
  which moves under the pointer. Now one double-click closes at most one tab. Slower, separate clicks still close tab
  after tab.
- **Holding the mouse button down while a question changed its words** could confirm the new words, for example when a
  session you were about to stop opened a terminal tab. Now letting go does nothing and the question stays. Cancel still
  works.
- **Holding the mouse button down on a switch that changed by itself** could turn on what you wanted off. That can
  happen in Settings or a host's settings, when a save fails and the switch goes back. Now the click does nothing.
- **Enter in Trash** could confirm a permanent delete while its button was scrolled out of view. Now the first Enter or
  Space brings the button back into view, and the next one deletes. Two very quick presses can still get through (see
  the leftovers).

## Things you should know

- **The second click of a double-click gives no answer at all, not even Cancel.** The plan chose this, so that a warning
  you have not read yet stays up. A slower second click answers as before. A second click that lands beside a small
  question attached to a button still closes that question (see the leftovers).
- **The double-click check sits in the button itself, not where the plan put it.** The plan wanted each place that
  reacts to a click to look at how many clicks came in a row. Review found two gaps in that. macOS can report no click
  count when the button is let go late. On Linux the ignored click still moved the keyboard focus to the button, so the
  next Enter did what the click was kept from doing. Now the button refuses the second press outright. Only two kinds of
  button do that: the ones that answer a question, and a shell tab's close button while "Skip session confirmations" is
  on. Every other button takes quick repeated clicks as before.
- **The out-of-view check now covers every question drawn inside a scrolling page.** Before, only the question about
  creating a sandbox had it. That includes the question a session's row in the sidebar asks before Replace starts a YOLO
  session, which the plan did not name. The sidebar scrolls its rows itself, so that question needed its own version of
  the check. There, a row that is wholly out of view comes back at the top of the list.
- **For anything in view, keyboard and screen readers work as before.** Enter, Space and a screen reader's press answer
  a question that is in view, and flip a switch, at once. The plan mentions flipping a switch with Enter, but Farhelm's
  switches have only ever taken Space, and that has not changed.
- **Four of Farhelm's written rules changed, as you approved with the plan.** They now also say:
  - A later click of a double-click answers no question, Cancel included. A click that began before the question showed
    its current words gives no answer but Cancel (R-45WFZ).
  - A double-click on a tab's close button closes at most the tab it began on (R-Z8SP5).
  - A click right after you answer or dismiss something counts as ordinary input, except that the later clicks of a
    double-click answer no question and close no further tab (R-6V6DF).
  - A click on a switch that saves at once does nothing if the switch changed by itself after the press began (R-2743Q).

  One sentence is new since your approval. The explanation of the switch rule now opens with: "A click on a switch that
  saves at once is ignored if the switch changed by itself after the mouse button went down." It repeats what the rule
  already says, because the approved text started with "The next click" and had nothing to refer back to. It changes no
  behavior.
- **One more queued finding is fixed along the way.** Double-clicking Delete on a recipe could also accept its second
  warning, that an unfinished container image may be left behind on a host. The first PR's check covers that question
  too. So that PR also tests this case and removes the item from the review feedback queue
  (`double-click-recipe-delete-skips-second-warning.md`). You had not triaged it.
- **None of this was tried by hand on a Mac.** The case where macOS reports no click count is covered by a test that
  sends the same events. A reviewer pointed the behavior out from reading code, and nobody has watched it happen.

## Open questions and possible follow-ups

There are no open questions. These are left over:

- **Two very quick Enters, or a button with only a sliver showing, can still confirm.** This is an item already in the
  review feedback queue (`trailing-scrollable-question-drawn-bounds-clipping.md`), written about the sandbox question.
  The plan left it out of scope on purpose. With this work the item also applies to Trash and the other questions inside
  scrolling pages, which had no check at all before. Its text still names the old place in the code. I left it as it is,
  because items there describe the code they were reviewed against. Whoever triages it should read it as being about all
  of these questions.
- **Questions in a dialog of their own have no out-of-view check.** Their buttons sit below the part that scrolls. Only
  in a window too short for the dialog does the whole dialog scroll, and then a button can be hidden and still take
  Enter. That was so before, and this plan covers only questions drawn inside a page. As far as I know, the queue has no
  item about it.
- **With confirmations on, double-clicking a tab's close button can put two copies of the same question on screen.** No
  tab closes unasked, but you would have to answer twice. The close button refuses the second press only while
  confirmations are skipped, which is the case this plan covers. This one is an older problem with its own item in the
  queue (`second-press-on-tab-close-stacks-question.md`), so I left it.
- **A second click that lands beside a small question attached to a button still closes that question.** Clicking
  outside such a question has always closed it, and that answers nothing. It is outside this plan, which is about
  answers, and I don't consider it a problem, so I queued nothing.

## The PRs

Each one also closes its finding in the triage records and the review feedback queue.

- [#6120](https://github.com/scode/farhelm/pull/6120/changes): a double-click no longer answers the question it opens.
  It also closes the recipe finding.
- [#6121](https://github.com/scode/farhelm/pull/6121/changes): tests only: a double-clicked **Delete session** leaves
  the sandbox alone. The first PR's check is what protects it.
- [#6122](https://github.com/scode/farhelm/pull/6122/changes): a double-clicked tab close button closes at most one tab.
- [#6123](https://github.com/scode/farhelm/pull/6123/changes): a click held down while a question changes its words does
  not confirm it.
- [#6124](https://github.com/scode/farhelm/pull/6124/changes): a click held down on a switch that changed by itself does
  nothing.
- [#6125](https://github.com/scode/farhelm/pull/6125/changes): Enter brings an out-of-view answer back into view before
  it can confirm, in Trash, other questions on a page and the sidebar.

## Checks

Builds and tests ran on a rented Linux machine, through the test recorder, whose run ids are given. The light checks ran
in this plan's own checkout.

Run:

- **All of the app's own tests and the linter, on the final code:** 5263 passed
  (`b04904d6-6576-4dd7-aea9-5f99270f26d5`), linter clean. The four skipped are the picture comparison and three tools
  that only run on request. This run includes every change to code and tests. After it, only the links to the PRs and a
  line break in one changelog entry changed. Command: `cargo nextest run --locked -p farhelm-gui --lib`, then
  `cargo clippy` with warnings as errors.
- **The new and extended tests, with the old behavior put back:** each one has to fail, or it proves nothing. All eleven
  tests that existed at that point failed (`a52ebe88-6fcc-49e8-98ed-2ff2a96ce736`). So did the two sidebar tests added
  later and the extended recipe test (`7ec946e3-aa94-4c72-8771-a35c89ad87a0`). That second run came after the fix to how
  one sidebar test finds its row (below), and all three failed at the check they exist for.
- **The first PR alone, all app tests and the linter:** 5256 passed (`2ee13af2-76a5-45d4-aab2-aaaf18b321a2`), linter
  clean. That was before its recipe test was extended, which the final run covers. The other five were run only as part
  of the whole stack.
- **Earlier full runs of all six PRs:** three, while the work was still changing. One passed
  (`4833f3e5-62db-46b7-8902-34eec7b72206`). The other two had one failure each, and both were mistakes in a new test of
  this plan, not in the app: one test expected the wrong thing (`ab67c440-725b-4942-b1f8-5b90aad11667`), one sidebar
  test looked up a row by a name the test tools do not record (`f10cc1a4-5a38-46a2-b8a8-57455f4c1f75`). Both are fixed.
- **Sidebar question and recipe tests after those fixes:** 103 passed (`755d3a2a-e672-42af-a44d-9fbfe9cf4d1e`).
- **Light checks on the final code:** spec files, agent instructions, test delays, TODO list, changelog fragments, code
  formatting and Markdown formatting. All pass, except that the Markdown check still names eight files whose formatting
  was already off before this plan.

Reused: none.

Skipped:

- The pictures of the app that tests compare pixel by pixel: nothing that is drawn changes, and none of the pictures
  shows a question whose surroundings were touched.
- The tests that drive the whole app from outside: the changes are in how single buttons, switches and questions take a
  press, which the app's own tests send as real mouse and keyboard events.
- The other parts of Farhelm (helm, supervisor, installer, website): no code of theirs changed.
- A check on a real Mac: none was available to this run.

## Review gate

Each of the six PRs had a code review by a separate Opus agent at high effort.

- **First PR:** the missing click count on macOS, described above.
- **Third PR:** the keyboard focus moving to the close button on Linux, described above.
- **Sixth PR:** the sidebar question had no check, and one assertion in a new test was wrong.
- **Fourth and fifth PRs:** the findings were about comments and formatting only.
- **Second PR:** no findings.

Two more Opus reviews covered the corrections, and the second reviewer then checked the fix for its own findings. They
found that a hidden answer in the sidebar could need one press too many to come into view, which is why its row now goes
to the top of the list. All findings are fixed. After the last of these reviews I changed only comments, texts, two
notes in the rule files (below), the recipe test, and how one sidebar test finds its row.

Each PR also had a separate check against Farhelm's written rules. Four PRs passed unchanged. The third lacked a note in
the rule files saying which code carries out a rule, and passed a second check with it. The sixth passed, and passed
again after its later code changes. The check of the whole stack then asked for two more such notes. They change no
behavior. With those and the recipe test added, a last check of what had changed found nothing more to fix. After it, I
changed only line breaks in one comment and one changelog entry, two PR descriptions, the links to the PRs, and how one
sidebar test finds its row. The final test run came after that last fix. The rule changes are listed above.

The review of in-app wording was skipped, because no text in the app changed.

### Landing

#### What else landed

This plan landed right after `held-keys-stay-put` (#6126 to #6129), in the same round. That plan makes a held key count
only where it was first pressed, and pauses a permission request's answers when the message box empties. Until just
before the landing, main had otherwise gained only planning files since this plan was built. Then the triage of the rest
of the review queue landed, along with a change to the debug information in test builds. Neither touches the app's code,
and the code of both plans came through unchanged. That triage recorded a decision to fix the double-click on a recipe's
Delete, which this plan already fixes. I marked it as done in #6120, so that nobody plans it again.

The two plans met in the code that records where a key or mouse button was last pressed, in one written rule, in one
list of the rules that this code carries out, in one test file's imports and in the triage records. I kept both sides
everywhere. The rule is the one about input right after you answer or dismiss something (R-6V6DF). It now names both
exceptions, the pause before a permission request takes an answer and the later clicks of a double-click.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan on top of the other one and read its code and
tests for bugs. They found no bug that the plan introduces, and nothing in the rules that needs you. One of them also
compared my combined versions with both originals, and walked through mixed sequences: a mouse button held while a key
is pressed, a refused second click, and an Enter that only scrolls an answer into view and is then held. They found no
case where one plan breaks the other. They worked by reading and ran no tests.

The landing changed nothing else in this plan. It made three small fixes in the other one, each with a test. That plan's
notes describe them.

#### What changed in the report

- The report's summary of the rule about input right after an answer names only this plan's exception. The rule that
  landed has both, as described above.
- The report's test results "on the final code" are from before the two plans were combined. The results below replace
  them.

#### Leftovers

The landing leaves one thing behind, which the review found:

- **A slow double-click can still answer a permission request that appears under the pointer.** If a request appears
  just after the first click and the second click comes more than 0.4 seconds after that, the second click counts. That
  was so before. This plan's double-click check covers Farhelm's own questions, not agents' permission requests.
  Extending it is a product decision, so I left it alone.

The executor's leftovers still stand. The reviewers came across the first four too, and say that none is new with this
plan:

- Two very quick presses of Enter, or an answer with only a sliver showing, can still confirm. The plan left it out on
  purpose, because it was its own item in the review queue. You have since decided to fix it, and it waits to be
  planned.
- In a window too short for a question's own dialog, a hidden button still takes Enter. The plan covers only questions
  drawn inside a page.
- With confirmations on, a double-click on a tab's close button asks the question twice. No tab closes. It is an older
  problem, and the plan covers only the case where confirmations are skipped. You have since decided to fix it too, and
  it waits to be planned.
- The second click of a double-click can close a small question attached to a button when it lands beside it. That
  answers nothing. The executor doesn't consider it a problem, and the rules allow it.
- Nobody has tried this on a real Mac, because none was available.

#### Checks

Checks run now, on the two plans of this round together. They ran on commit f2c4deaa, except where a line names another
one. Commit 1e6bfa2a has both plans but not yet the landing's fixes and their three tests. Commit f62c3c49 is what
landed: f2c4deaa moved onto main as it was just before the landing, with three triage records closed. The results on
f2c4deaa still count for it, because the app's code is the same in both. Main's only change to the build in between
shortens the debug information in debug and test builds.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 5287 passed, and the 4 others
  are ignored by design (run 704a7e93-859f-4cc1-a798-c61961f0f119). Each plan's report gives a smaller total, because
  the executor ran them without the other plan's tests and without the landing's three.
- The landing's three new tests with the fixes taken out; all three failed, as they should (run
  0b0b62d1-b40c-4820-ab7f-0e6e27dd6718).
- The tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  dc7da0ef-e64f-4f8b-910e-da4afa3e9fd7).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- The real app, driven from outside, on commit 1e6bfa2a. In the smoke run 48 of 49 steps passed, and the paste step was
  skipped, as it always is on Linux (run 560e12a5-e87b-4648-925c-6689e539ca56). In the lifecycle run, which quits and
  reopens the app, every step passed (run becaad20-4e33-4b59-acc2-a637d4f003be). I didn't repeat them after the fixes,
  because they don't use an input method or answer a permission request.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 1e6bfa2a; all matched (run
  0ffcc88d-e413-4da8-87b4-b94b305af56e). They still count, because the fixes draw nothing new.
- These passed on commit f2c4deaa: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, and `dprint check` (Markdown formatting) on
  the documents that the fixes changed.
- These passed on commit f62c3c49: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/todo-picker.py check`.
- `dprint check` passed on commit 1e6bfa2a on the plans' other documents, except the archive of triage decisions, which
  fails on main too.

Skipped:

- The tests of the helm, the supervisor and the `farhelm` command, and the end-to-end tests that go with them. The plans
  change only the desktop app.
- The review of user-facing text. The landing changed no wording in the app.
- Anything on a Mac, because none was available. Tests stand in for the Mac's input method and its clicks.
- On-demand CI. Landing does not require it.
