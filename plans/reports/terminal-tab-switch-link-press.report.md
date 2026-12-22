## What this was about

In a session, you can press the mouse button on a link in the terminal and, while still holding it, switch to another
terminal tab with the keyboard. The tab you left stopped seeing the mouse, but it still remembered the press. If you
came back and released the button on the link, the link opened, even if you had dragged away, or let go of the button on
the other tab, in the meantime. A web link opened in the browser, a link to a local port on a remote host could open its
tunnel, and a file link could download its file. The box that shows where a link really goes was not on screen at that
moment.

A code review found this by reading the code, not from a report of it happening. At triage it was recorded as a fix
without a question to you, because the rules for terminal links already say that dragging never opens a link and that a
click needs its destination to be visible.

Switching tabs now cancels the press. This works for the session's main terminal and for its shell tabs. The
conversation view of directly integrated agents already did this.

## Things you should know

- If you were selecting text when you switched tabs, that selection is cancelled and its highlight goes. It was never
  copied, so leaving the highlight would have looked like a finished, copied selection. That was execution's choice. The
  conversation view does the same. Text you had finished selecting stays selected.
- A mouse press that the program in the terminal has taken for itself (as full-screen programs with mouse support do) is
  not cancelled. The program still hears about the release once you are back on its tab, as before. The plan did not ask
  for a change there.
- The code review found that a press landing in the single frame right after the switch could still prepare a file
  download or replace a finished selection. That is fixed too.
- The change has a changelog entry as a fix, because it changes what users can see. The plan had expected no release
  note. A comment in the changelog entry points out that difference for whoever puts the release notes together.
- No spec rule changed its meaning. The rule that dragging never opens a link (R-Y6G4A) now also names the new test. No
  rule says in so many words that leaving a tab cancels a held press. The next queued plan on terminal clicks
  (`terminal-non-left-outside-press-cancel`) is already set to add that rule, so execution did not add it here.
- The triage record and the plan said to stop and ask you if the change grew past about 100 lines, not counting the
  changelog entry and the review records. It comes to 110 added and 10 removed lines, about half of them the test. The
  fix for the late press accounts for the last few. Execution judged that to be close enough to "about 100" and went on,
  because the alternative was to leave a rare version of the same bug in place.

## Open questions and possible follow-ups

No questions. One possible follow-up: the same problem remains in one case when you switch sessions rather than tabs.
When you leave a session with a directly integrated agent that still has unsent or running work, Farhelm keeps that
session's tabs in the background. If a shell tab was showing, and you held a press on one of its links while switching
sessions with the keyboard, the press is still remembered when you come back, so releasing on the link can still open
it. It was like that before this change. Execution left it alone because the plan covers switching tabs only, and
session switching is handled in another part of the app. Nothing in the review queue covers it yet.

## The PRs

- [#5954](https://github.com/scode/farhelm/pull/5954/changes): cancels the press when a terminal tab is hidden, adds a
  test, and removes the finding behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run -p farhelm-gui --lib`, filtered to the terminal tests: 469 of 469 passed (run
  `a8a9ecf9-94c6-41da-9330-c732b089eccf`). Only a comment, the changelog entry, review records and the rule's list of
  tests changed after it.
- The same command, filtered to the new test, with parts of the fix taken out on purpose. It failed both times, as it
  should: without the cancelling (run `42526c93-ba1b-4f2e-84f9-901a39998177`) and without the guard for the late press
  (run `6c129886-ac5e-4fd4-ba2e-fc8a8754d31c`).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed.

Reused: nothing.

Skipped:

- The wider test suites, because the change touches only how terminal tabs handle the mouse when they are switched.
- Nobody tried this by hand in the running app, because the new test covers the same steps. The new test presses, drags
  and releases the mouse in a simulated window with a main terminal and a shell tab. It uses a plain web link. File
  links and tunnels go through the same remembered press, but the test does not click those. It switches tabs through
  the same step the keyboard shortcut uses, not by pressing the keys.
- Nothing was built or run on a Mac, because this change has no Mac-only code.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found no problem with the main fix. It found the late press
  described above, and asked for a stronger test. Both are done. It also pointed out the session-switching case.
- The spec-compliance review, of the whole change by a fresh reviewer, was clean: the change follows every rule it
  touches. It also confirmed the session-switching case by reading the code.
- The user-facing text review was skipped, because no wording in the app changed.

### Landing

#### What else landed

This was the only plan in its round. Since it branched, main had gained six other plans' changes and one chore. Only one
of them touches the terminal: no automatic Enter when you type right after sending a voice prompt
(`terminal-voice-drain-guard`, #5948). The two work together: switching tabs still stops that Enter, as it did before.

The rebase had conflicts only in the archive of triage decisions and the review queue's index. Every plan's entry was
kept.

#### The landing's reviews

The spec review ran again on the rebased change and was clean. A separate code review found no new bugs. It checked in
particular that a tab you come back to always accepts clicks again, and that dictation is stopped in the same cases as
before. The landing made no fixes.

#### Left for later

- **Selecting a word or line and switching tabs before letting go.** If you double-click, triple-click or Shift-click
  text and switch tabs before releasing the button, the text is not copied, and its highlight now goes too. Before this
  plan the highlight stayed, so you could still copy it when you came back. The executor's report doesn't mention this
  case. The landing monitor left it because the queued plan `terminal-non-left-outside-press-cancel` already covers it:
  it will copy such a selection when the tab is switched. That plan's text expects the highlight to still be there, so
  its executor has to copy before the highlight is cleared. The plan already asks for a test of this case, which would
  catch a mistake.
- **Switching sessions, rather than tabs.** If you hold a press on a link in a shell tab and switch sessions, releasing
  when you come back can still open that link. This is the follow-up in the executor's report, and the spec reviewer
  confirmed it by reading the code. No TODO entry, queued plan or review item covers it, so it needs a TODO entry if you
  want it fixed. The executor left it because this plan covers tabs only.

The rest of the executor's report still stands.

#### Checks

Checks run now, on Linux, on the rebased change (commit 9986a73f), which is what landed.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves at the same time
  on two boat sandboxes: 4868 passed in all (runs afe21c13-ef42-4bfc-9c4f-b92b45bf57dc and
  e220f8ee-8116-4cb3-87f9-bba8d11a2dcb). The 4 other tests in the suite are ignored by design. The executor had run only
  the terminal tests.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a third boat sandbox.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This plan's entry is clean.

Skipped:

- The reference pictures, because the change is in how mouse presses are handled, not in how anything is drawn at rest.
- The helm, supervisor and end-to-end tests, because only the desktop app changed.
- A macOS run, because the landing's checks run on Linux only.
- On-demand CI. Landing does not require it.
