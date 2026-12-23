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

### Landing

#### What else landed

This plan was one of five that landed together, in this order: Escape after switching back to an agent session
(`parked-direct-agent-escape-disarm`, #5992), Delete of a session whose terminal hangs
(`readoption-placeholder-adopted-process`, #5983), recipe work during a configuration import
(`config-import-recipe-build-generation`, #5987), old credentials on recipe hosts
(`recipe-claude-legacy-credential-cleanup`, #5986), and questions and switches that wait until they are on screen
(`act-on-shown-frame`, #5988, #5991 and #5994).

A change to when a click on the slash menu counts (#5971) reached main after this plan was built. It touches the same
view of the agent session, but not Escape. The rebase had conflicts only in the triage records.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs. Another reviewer checked how the five plans and
the recent changes on main work together. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Leftover

**Escape can still act too early after a dropped connection comes back, or when the card for an unavailable host goes
away.** This is the open point in the executor's report. I left it for the executor's reason: it is outside this plan,
and it is still in the review feedback queue, waiting for triage.

#### Checks

Checks run now, on Linux, on the round's five plans together. The code that landed is the same as in commit 908f5e10.
The commits on main have other IDs. The builds and tests ran just before the landing's fixes, on commit c1be2194, whose
code is identical: the fixes changed only one rule's short form, one TODO entry and a line break in the triage archive.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4991 passed in all (runs e049850c-5628-4d93-8f7d-091821c12159 and 9e17bf44-257b-4904-a167-011401d67964).
  The 4 other tests in the suite are ignored by design.
- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2567 passed (run b14a1732-2372-45c7-bf3d-48b36a943136). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2345 passed (run
  4099e507-ce37-44cc-9ae5-ad0607f2be39). The 2 others are ignored by design.
- The end-to-end tests of terminals and of a session's life,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(host_terminals|session_lifecycle)::/)'`, on a boat
  sandbox: 96 passed (run 329ed5be-02d5-46e3-a600-ecdda472fb9c).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py` for every scene of hosts, questions, confirmations, settings and direct
  sessions, which compares each with its reference picture: all match (run e3c9c34f-6c71-4b4a-8dd2-50fef361c2e6).
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 scripts/check-agents-md.py` and
  `python3 -B scripts/test-gui-agent.py` passed.

On the landed version: `python3 -B scripts/todo-picker.py check` and `python3 -B scripts/spec-for check` passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's older records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The smoke test that drives the real app. The executor ran it for the questions and switches, and nothing that reached
  main since then changes how a question is answered.
- The rest of the end-to-end tests, and the installer and provisioning tests, because nothing they cover changed.
- Real recipe hosts, the Tensorlake service and a Mac. The landing has none of them.
- On-demand CI. Landing does not require it.
