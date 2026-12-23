## What this was about

In a session with a directly integrated agent, typing `/` opens a menu of commands above the editor: Farhelm's own, such
as `/clear`, and the ones the agent offers. The menu grows upward from the editor, so when the agent withdraws a
command, the rows above it move down.

The app can work out a new picture of the window when you press a key, a moment before that picture reaches the screen.
A click in that moment was matched against the new picture, not the one you were looking at. So if the agent withdrew a
command just as you pressed a key, a click aimed at one of the agent's commands could land on Farhelm's `/clear`. That
started a new conversation and threw away the prompts you had queued.

A code review found this by reading the code, not from a report of it happening. At triage you decided to fix it along
with four other problems with this menu. For this one, you decided that a click should act only on a menu that is on
screen. Each of the five has its own plan.

A click on a menu row now does nothing if the rows have moved, or the menu was hidden, since the picture on screen.

## Things you should know

- A refused click says nothing and leaves the menu open with your text in place. Clicking again once the change is on
  screen works. The moment in question is about one frame, so this should almost never be noticed.
- The plan asked for the rows and the scroll position to match. Execution also compares where the menu stands in the
  window, because a permission request arriving pushes the whole menu up without changing either of the others.
- The reviews found two more ways in, both by reading the code, and both are fixed with a test each. When the window is
  too short the menu is hidden, and it could take a click just before it was back on screen. And if the rows moved and
  moved straight back, a click could land while the screen still showed them moved.
- The fix only covers the menu itself moving or being hidden. Two cases it does not cover, a click right after a
  reconnect and a click on a card that covers the menu, are described under possible follow-ups.
- The change has a changelog entry as a fix, because it changes what users can see. The plan had expected no release
  note. A comment in the changelog entry points out that difference for whoever puts the release notes together.
- The written rule for the slash-command menu (R-51AQN) now says that a click does nothing if the rows, the scroll
  position or the menu's place in the window have changed, or the menu was hidden, since the picture on screen. The plan
  asked for that change, except for the menu's place in the window and the hidden menu, which execution added for the
  reasons above. Execution also added a clause to the general rule about acting only on what has been shown (R-TS3VJ),
  saying when the menu's position is checked. That clause was not in the plan. It describes this change and alters
  nothing else.

## Open questions and possible follow-ups

No questions. Two things remain:

- One part of your triage decision is still to come: right after a reconnect, a click can still act on the menu before
  the reconnected conversation is on screen, if the menu itself has not moved. Execution left it alone because it has
  its own queued plan, `slash-click-reconnect-presentation`, which can start once this one has landed.
- The card Farhelm shows when an agent asks to run a `farhelm` command that needs your approval hangs from the top of
  the window, and in a short window it can cover part of this menu. (It is not the agent's own permission request, which
  pushes the menu up.) If the card goes away in the same moment, a click aimed at it could run the menu row beneath,
  which could be `/clear`, because the menu itself has not moved. The second code review noted this from reading the
  code, and nobody has seen it happen. It was like that before this change. Execution left it alone because it applies
  to anything under such a card, not only this menu, and so is outside this plan. Nothing in the review queue covers it
  yet.

## The PRs

- [#5971](https://github.com/scode/farhelm/pull/5971/changes): makes the slash-command menu ignore a click when the menu
  has moved or been hidden since the picture on screen, adds five tests, updates the two rules, and removes the finding
  behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run -p farhelm-gui --lib`, filtered to the tests for directly integrated agents: 595 of 595 passed (run
  `879dc45e-cb2c-4e95-beca-370f2aa86d3b`). Only the PR's link in the triage record was added after it.
- An earlier run of the same command, before the fix was finished, failed 7 of 593 (run
  `6655c823-ca92-468c-9a4e-3672697ac526`). Six older tests clicked a menu that had never been shown, which is exactly
  what is now refused, so they now show it first. One new test named the wrong row.
- The same command, filtered to the new tests, with one part of the check taken out on purpose each time. The matching
  tests failed each time, as they should: no check at all (run `19abcabe-1124-413f-ad71-5421241d55c2`), scrolling
  ignored (run `69fcc126-9e3b-403c-8d9c-e93230a6a115`), the menu's position ignored (run
  `df743ebb-b51c-4fb6-9c4d-cd06aff2541e`), moving and moving back ignored (run `9ad2c04b-e370-4774-b081-b03543ec4e9a`)
  and hiding ignored (run `82d141c4-14dd-4b74-ac18-23aebd3eb846`). The runs were not all on the same code. The only code
  that changed between them was how the app notices that the menu was hidden. The rest was comments and records.
- Farhelm already refuses some clicks during a reconnect, and four older tests cover that. The new check could have
  refused those clicks first and hidden a broken reconnect check, so the tests were run with the reconnect check taken
  out on purpose. All four failed, as they should (run `c3f1f125-1c2e-4878-851c-9d8370a50b4f`).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed.

Reused: nothing.

Skipped:

- The wider test suites, because the change touches only clicks on this one menu.
- Nobody tried this by hand in the running app, because the moment is about one frame long and cannot be hit reliably by
  hand. The tests stop a simulated window between working out the picture and showing it.
- Nothing was built or run on a Mac, because this change has no Mac-only code.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found the main fix correct. It found the hidden-menu case
  described above, and four smaller points about comments, wording and older tests. All are fixed.
- A second code review of the same kind ran because the way the check works changed after the first. It found nothing
  blocking. It raised four small points, all fixed, and also noted the approval card case under possible follow-ups. One
  of the four was a flaw in the fix for the hidden menu: the app could miss that the menu had been hidden when a Linux
  window left fullscreen and went back. That case has no test of its own, because the simulated test window has no Linux
  title bar. The hidden-menu test covers the same check with a shorter window area.
- The spec-compliance review of the whole change, by a fresh reviewer, found that the rule promised more than the code
  kept: the rows moving and moving back. The code was changed to keep the promise. A second fresh reviewer then checked
  everything changed since and found it clean. Only the commit message and the PR's link in the triage record changed
  after that.
- The user-facing text review was skipped, because no wording in the app changed.

### Landing

#### What else landed

This plan was one of ten small changes that landed together, in this order: clicks on a slash menu that has just moved
(`slash-menu-click-unshown-frame`, #5971), `/clear` in a guarded session when output is lost
(`guarded-clear-gap-fail-closed`, #5964), bulk Replace (`bulk-replace-direct-agent-snapshot`, #5967), sessions being
deleted while their agent can't be reached (`refused-direct-agent-closed-ended`, #5973), failed launches whose agent may
still run (`direct-agent-failed-before-host-column`, #5977), importing an SSH host that is this machine
(`import-colliding-ssh-host-clear-trust`, #5972), the export choices in Settings
(`config-export-lock-opt-in-checkboxes`, #5984), and three changes to written rules only: approval cards for launches
(`restore-launch-card-spec-requirements`, #5974), and what skipping the sandbox question allows in the launcher
(`launcher-sandbox-skip-live-state-spec`, #5975) and in Add host (`add-host-sandbox-skip-size-spec`, #5979).

Main had meanwhile changed the same menu in several ways: a click elsewhere keeps your pick, Tab waits for the picture
on screen, and a held click is dropped when you switch sessions. The rebase had one real conflict, in the paragraph of
the menu's spec that describes clicks. I merged it by hand, and it now has both main's rules and this plan's. The
reviewers compared the merged paragraph with the code and found it correct.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs, and another reviewer checked how the ten plans
and the recent changes on main work together. They found nothing to fix here.

The executor's report still stands, except that its test runs were made before the rebase. The runs under Checks replace
them.

#### Leftover

**A click aimed at Farhelm's own approval card can still land on the menu underneath when the card goes away at that
moment.** This is the second open point in the executor's report. I left it for the executor's reason: it applies to
everything under such a card, so it is wider than this plan. Nothing in the review queue tracks it yet.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 340ff123,
called the landed version below. The commits on main have other IDs.

On the landed version:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2565 passed (run 839bbfa2-f64e-4abb-9800-9a4cce64fd2d). The 13 others are ignored by design.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fix, which makes bulk Replace refuse a session whose agent may still be running:

- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2339 passed (run
  550d0f8a-2aae-4390-9d39-c546b1db6b73). The 2 others are ignored by design.
- The end-to-end tests of directly run agents and of a session's life,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^(direct_agents|session_lifecycle)::/)'`, on a boat
  sandbox: 112 passed (run b046db89-5003-445f-91d9-5d1b5eca32a1). In one of them, the step that needs zsh was skipped,
  because the sandbox has none.
- The test for the session list, with the landing's fix to the list taken out on purpose: it fails, as it should (run
  037717c8-9da7-4632-8305-10efc571eac5).

Before the landing's fixes, which changed only the supervisor and the text of rules:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4976 passed in all (runs 3c260946-45d2-4c5a-bdf3-086896996855 and 8e670956-10b0-47ac-aa2b-3003e0773b72).
  The 4 other tests in the suite are ignored by design.
- `python3 scripts/check-gui-goldens.py` for every scene of direct sessions and of settings export and import, which
  compares each with its reference picture: all match (run d905b5fc-0a55-4da4-9c90-ff5c146d1bfc).

These were not repeated, because the later fixes don't change the helm or the desktop app, and the supervisor suite
covers the last one.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The rest of the end-to-end tests, and the installer and provisioning tests, because nothing they cover changed.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to lose output or fail a launch at the
  right moment.
- On-demand CI. Landing does not require it.
