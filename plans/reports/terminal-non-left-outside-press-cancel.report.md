## What this was about

When you press the mouse on a link in a session's terminal, Farhelm waits for you to let go on the same spot before it
opens the link. If something else happened in between, the terminal could keep waiting for that release. Two things
could cause it: pressing another mouse button somewhere outside the terminal, or, on a Mac, holding Control as you let
go, because the Mac app then sees a right-button release instead of a left one.

While it waited, the box that shows where a link really goes stayed closed. If you later let go of the left button on
that same spot, for example after clicking something drawn over the terminal, the link could still open, or open its
tunnel, with its destination no longer on screen. A code review found this by reading the code, not from a report of it
happening.

At triage you chose to make terminals behave like the conversation view of directly integrated agents, which already
cancels an interrupted click. On the plan's second planning page you also settled what happens to text you were
selecting. Both are done.

## Things you should know

- **Clicks.** Any other mouse press, or letting go of any button other than the left one, now cancels a waiting click on
  a terminal link. It doesn't matter where in the window it happens. A new click on the link works as usual.
- **Dragging over text.** Pressing another button while dragging stops the selection, and nothing is copied. You
  accepted this on the planning page. The highlight goes too. The plan's wording could be read as leaving it on screen,
  but tab switching already removes it, and a highlight that was never copied would look like a finished selection.
- **On a Mac, holding Control as you finish a drag now has the same effect:** nothing is copied, where the text used to
  be copied once you moved the mouse again. This follows from the plan's rule that releasing any other button cancels a
  drag, but the plan didn't spell out this case.
- **Text selected by the press itself.** A double-click, triple-click or Shift-click selects text as soon as you press.
  That text is still copied if the click is interrupted. If you keep holding and drag to select more, it counts as a
  drag and isn't copied. Text selected by the press is now also copied if you switch terminal tabs before letting go.
  Since the previous plan (`terminal-tab-switch-link-press`), a tab switch dropped it.
- **Programs that handle the mouse themselves** still hear about their own presses, moves and releases as before. If
  such a drag is interrupted by another button, Farhelm doesn't show its hint that the drag copied nothing. Before, only
  a press inside the terminal had that effect.
- The behavior is written down as a new rule for the terminal (R-DVRZ1). Its summary is the plan's wording unchanged.
  Its longer explanation also says that a canceled drag's highlight goes and that copied text stays selected, and it
  words the part about switching tabs more clearly.
- The change has a changelog entry as a fix, because it changes what users see. The plan had expected no release note.
  The entry says so, for whoever puts the release notes together.

## Open questions and possible follow-ups

None.

## The PRs

- [#5966](https://github.com/scode/farhelm/pull/5966/changes): cancels interrupted clicks and drags in terminals, copies
  text the press had already selected, adds the rule and five tests, and removes the finding behind this plan from the
  review queue.

## Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm-gui --lib`, filtered to the terminal tests: 474 of 474 passed (run
  `0b20b98e-4265-4004-be18-3f64c60869ba`). Only a comment, the rule's wording, the changelog entry and the triage record
  changed after it.
- The new tests with the fix, or part of it, taken out on purpose. They failed each time, as they should: four tests
  against the old code (run `5b4af9cf-d632-47d3-b952-5019b8f6d13a`), the link test with a deliberate mistake that stops
  a new click from opening a link that must show its destination first (run `c48fc13f-4fd2-4b5b-a49c-7058c3d27718`), and
  the fifth test without the fix it covers (run `e595c124-2181-4e3a-badf-ef934a1c3758`).
- Two earlier runs of the terminal tests failed because of mistakes in the new tests, not in the fix (runs
  `3c734932-c594-4462-b554-6b6a46b370e4` and `cab8dcb9-3eb7-47f9-8158-6e1fa39e74f2`). The tests were corrected.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed.

Reused: nothing.

Skipped:

- The wider test suites and the reference pictures, because the change is only in how terminals handle mouse buttons,
  not in how anything is drawn at rest.
- A Mac, because this work ran on Linux. The Control case was tested there by sending the right-button release that the
  Mac app would see.
- Trying it by hand in the running app, because the tests already press and release the buttons in a simulated window.
  They click web links only. File links and tunnels go through the same waiting press.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found nothing serious and four small things, all fixed. One was
  a rare bug: if new output pushed the start of a double-clicked or Shift-clicked selection out of the scrollback while
  the button was held, canceling didn't copy the rest. That fix has its own test, the fifth. The code review wasn't
  repeated after these fixes, because they are small and tested. The spec-compliance review did cover them.
- The spec-compliance review of the whole change, by a fresh reviewer, was clean. Its optional wording suggestions were
  taken afterwards and checked locally, without another review.
- The user-facing text review was skipped, because no wording in the app changed.
