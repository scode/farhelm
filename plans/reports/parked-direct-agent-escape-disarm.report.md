### What this was about

In an Antigravity (ACP) session, Escape in an empty prompt box takes back the newest queued prompt, or stops the running
turn when nothing is queued. It should only act on what the user has seen, so a press that comes before the screen has
caught up is meant to do nothing.

That protection was lost when the user switched to a shell tab or another session and came back. Farhelm still counted
the old picture as being on screen. An Escape pressed during the switch back could stop the agent's turn, or take back a
queued prompt, before the session was visible again.

At triage you chose to fix this together with four similar early-press problems.

Farhelm now forgets what Escape was shown as soon as the session or its Agent tab goes out of view. After the switch
back, Escape does nothing until the session has been on screen. A press after that works as usual.

### Things you should know

- An early press is ignored, not saved for later. It also does not close a tooltip or do anything else in its place.
- The plan expected no release note. The PR adds a short changelog entry anyway, because the change is visible to users.
- No documented rule changed.

### Open questions and possible follow-ups

- Escape can still act too early after a dropped connection comes back, or when the card for an unavailable host goes
  away: it could stop a turn, or take back a queued prompt, that you have not seen. I left this because this plan covers
  only switching away and back, and the rest was already a separate item in the review feedback queue. That item has a
  proposed fix but is still waiting for triage. The PR updates it to say the switching half is done
  (`trailing-escape-frame-reuse-across-reconnect-and-overlays.md`).

### PRs

- [#5992](https://github.com/scode/farhelm/pull/5992/changes): Escape waits until a session you return to is on screen.

### Checks

- Run: `cargo nextest run --locked -p farhelm-gui --lib`, limited to the agent view, terminal tab and session pane
  tests, 892 tests, all passing (recorder run `0672b9d3-9717-4d5a-b719-cfd87784f028`).
- Run after the code review's fixes to tests and comments: the 37 Escape tests of the agent view and terminal tabs, all
  passing (`0e7b3986-dd58-401e-922e-9277ac61688b`).
- Run with the fix removed, to show that the tests catch it: both new tests fail, one for switching tabs and one for
  switching sessions (`3a7792c2-232f-4bf0-89e9-b3e381b3a895`). This was before the code review's fixes, which only added
  checks to one of them.
- Run, all passing: `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/spec-for check`, and `dprint check` on the changed Markdown files it covers.
- Reused: the 892-test run, for the final version. After it, only tests, comments, the changelog entry and the feedback
  queue and triage records changed, none of which affects how the app behaves. The Escape tests were run again.
- Skipped: the rest of the desktop app's tests, because the change is confined to the agent view and the tests for it
  and the places that hide it were run; and the screenshot comparisons, because nothing drawn on screen changed.

### Review gate

- Code review (opus, high effort): no problems in the fix itself. It raised four small points, all fixed: a test's
  preconditions, two references in the feedback queue, the changelog note, and line lengths.
- Spec-compliance review of the whole change: reviewed, with no problems to fix. Afterwards one comment and one
  changelog line were rewrapped, and the pull request number and change id were filled in in the triage record.
- User-facing text review: skipped, because no text in the app changed.
