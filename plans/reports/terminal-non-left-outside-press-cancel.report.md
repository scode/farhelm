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

### Landing

#### What else landed

This plan landed together with nine other small fixes, in this order: interrupted clicks on terminal links
(`terminal-non-left-outside-press-cancel`, #5966), link and file previews that must be on screen first
(`osc8-file-disclosure-presentation-wait`, #5965), the pause before a permission request takes an answer
(`ask-bar-covered-guard`, #5961), the slash menu's pick after a mouse click (`slash-pick-mouse-down-preserve`, #5957),
Tab in the slash menu (`slash-tab-unseen-moved-default`, #5960), hidden carriage returns (`layout-lines-keep-lone-cr`,
#5962), agent commands that share an ID (`acp-duplicate-call-id-isolation`, #5958), malformed diffs
(`acp-diff-non-string-text-reject`, #5959), unreadable command details (`acp-malformed-tool-call-field-parse`, #5963)
and the size of an imported configuration file (`config-bundle-unpack-oom-cap`, #5969). Since the oldest of these
branched, main had also gained tables in agent replies (`direct-agent-reply-tables`, #5922 to #5951) and three fixes to
held clicks and look-alike command names (#5954, #5955, #5956).

The next plan in the round, about previews, builds on the same code. The two agree: a canceled click is over, and the
next click on a link with a preview has to wait for the preview again.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another checked how the ten plans and the
recent changes on main work together. Neither found a problem in the code or the rules. My rebase had left a stray blank
line in this plan's record in the archive of triage decisions, which I removed.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 10eb10f8,
called the landed version below. The commits on main have other IDs.

On the landed version:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4966 passed in all (runs 758880ac-18b5-4d58-ab99-001f1ce7ca22 and 4b456ea0-1723-4337-8029-8090f27dcd47).
  The 4 other tests in the suite are ignored by design.
- The new test for an opened line that becomes a table's heading row, with its fix taken out on purpose: it fails, as it
  should (run 69d18d2b-5de1-4527-bb56-d991ee7784f2).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, on a boat sandbox, passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fixes, which changed the app's code in one place (how an opened line of a table is
remembered) and otherwise only texts:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2557 passed (run e8a91eec-4e6e-4bfa-92b6-f392003fb2ee). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2337 passed (run
  4c7a5a7c-fc8f-4d0b-92e8-e7c7f0ee8802). The 2 others are ignored by design.
- The desktop app library suite as it was then: 4965 passed (runs 4cd4e951-3d52-46c5-8831-31c2fb4efcc8 and
  f844f191-db68-4208-aa2f-6afe59fa7c3d).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py --scene '*direct*'`, which compares every direct session scene with its
  reference picture: all match (run 756c1fbe-2df5-4618-883a-537e30b5b897).

These were not repeated, because the last code change affects only which lines of a reply stay open, and the desktop
suite covers that.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The end-to-end, installer and provisioning tests, because the changes are inside the desktop app, the part that runs
  directly integrated agents and the reading of a configuration file, and the library suites cover those.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to send malformed data on request.
- On-demand CI. Landing does not require it.
