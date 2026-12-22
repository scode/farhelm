### What this was about

In a direct agent session, typing `/` opens a menu of slash commands that you can click. If you held the mouse button
down on a command, and Farhelm switched to a shell tab or another session just before you let go, it could still run the
command. On `/clear` that discarded the conversation you had just left. On `/model` or `/effort` it rewrote that
session's draft.

This needed quick timing: the button had to come up before the app drew its next frame, because the menu only closes
then.

You had this recorded in triage as a plain code fix, since the rules already say that a hidden or dimmed session sends
nothing. Farhelm now forgets the held click as soon as the session is hidden or dimmed, so letting go does nothing.

### Things you should know

- The triage note also said a session dimmed because its host is unavailable would run the command. It mostly didn't: a
  dimmed session has no prompt editor, and the menu already ignored clicks without one. The exception was a host that
  went away and came back within the same frame. That case is fixed too.
- The triage decision also asked for an explicit "do nothing while dimmed" check on menu clicks. I added it as decided,
  but it repeats the existing editor check and changes nothing by itself.
- The slash menu's rule now says that hiding or dimming the session cancels a held click, even if the session is back
  before the menu closes (R-51AQN). The plan expected no rule change. The spec review asked for this one because the
  rule listed what cancels a click and left this case out.
- Your size limit for this fix was about 100 lines. It came to about 107 new lines of code, tests and docs, plus one
  rule paragraph that the formatter rewrapped. I took that as within the limit.

### Open questions and possible follow-ups

None.

### PRs

- [#5956](https://github.com/scode/farhelm/pull/5956/changes): the fix, its test and a changelog entry. It also removes
  the review finding from the queue and archives its triage record.

### Checks

- Run: all 591 direct agent unit tests of the desktop app, passing on the final code apart from comment wrapping changed
  afterwards (recorder run `5e061268-84fc-4229-abbd-b00dddad7ffc`). The command was
  `cargo nextest run -p farhelm-gui --lib`, filtered to direct agent tests. The new test tries `/clear` and `/model`
  with the session left alone, behind a shell tab, put away for another session, dimmed, and dimmed and back.
- Run: the new test with the fix taken out. It failed as it should, because `/clear` ran after a tab switch (recorder
  run `42876ca4-6c6a-44aa-8297-1885abf54d6c`).
- Run: an earlier version of the tests failed (recorder run `e1f7c142-3f7e-465c-ade3-a686d317dbdc`). A second test I had
  written assumed that a dimmed session's menu takes clicks, which it doesn't, so I removed that test.
- Run, all passing: `cargo fmt --all -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
  `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format` and `scripts/spec-for check`.
- Not a clean pass: `dprint check` reports formatting in older entries of the triage archive. Those records are not
  edited, so I left them alone.
- Reused: none.
- Skipped: the reference pictures, because nothing the app draws changed. Also the rest of the desktop app's tests and
  the helm, supervisor, browser and installer tests, because the change is limited to the slash menu of a direct agent
  session.

### Review gate

- Code review (opus, high): no bugs in the app's behavior. It had six findings, one medium and five low, about the test
  and about comments and records. Five are fixed. The sixth was the PR link missing from the archived triage record,
  which could only be added once the PR existed, and now is.
- Spec-compliance review: reviewed, then corrected locally. The code broke no rule. The one finding was the missing case
  in the slash menu's rule, described above. I added it without another review, since only that text changed.
- User-facing text review: skipped, because no text in the app changed.

### Landing

#### What else landed

This plan landed in the same round as tables in direct agent replies (`direct-agent-reply-tables`, #5922 to #5951),
directly below it, and a fix to look-alike command names (`slash-put-back-leading-space-escape`, #5955), directly above
it. Since it branched, main had also gained a fix for clicks held on terminal links during a tab switch
(`terminal-tab-switch-link-press`, #5954), a fix to where focus goes after a canceled question in the Trash (#5950) and
new wording in the rules for marked sessions (#5952). #5954 changed the code that switches tabs, but it still tells this
view when it goes out of sight, which is what this plan relies on.

The tables plan changes the same two places in the code, where a session is hidden or dimmed: it lets go of a table
scrollbar there, and this plan lets go of a held click on the slash menu. The rebase had a conflict there, and I kept
both. The other conflicts were in the triage records, where every plan's entry was kept.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs. It was clean, and the landing made no fixes to
this plan. The executor's report still stands, the added sentence in the slash menu's rule included: it records what
your triage decision asked for.

#### Leftover

**A whole new click made just after switching to a shell tab, before the app draws its next frame, can still run a
command.** This plan covers a button already held down when the switch happens. I left the other case alone because it
was there before this plan and is outside what your triage decision covered. No plan covers it yet. The plan
`slash-menu-click-unshown-frame`, now being built, is related, but as written it only stops clicks on a menu that has
changed and isn't on screen yet, not clicks on a session that was just hidden. This case needs the same quick timing as
the original problem.

#### Checks

Checks run now, on Linux, on the round's three plans together: `direct-agent-reply-tables`,
`slash-menu-tab-inert-release` and `slash-put-back-leading-space-escape`. What landed is commit 7ddb938c. The landing
changed only the tables plan, so every "landing's fix" below is about tables, and that plan's landing notes describe
them. Checks that ran on an earlier version of those fixes say so.

On the version that landed:

- The tests of the direct session view, the shared controls and the shared text code,
  `cargo nextest run --locked -p farhelm-gui --lib` with a filter, on a boat sandbox: 842 passed (run
  b066a3fa-0e4b-4da2-af0a-74a1956fb0ed).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py`
  and `python3 -B scripts/test-gui-agent.py` passed.

Just before the last change to the app's code, which took one of the landing's fixes out again (commit e2bb6016):

- The whole desktop app library suite, with the same `cargo nextest` command, in two halves on two boat sandboxes: 4937
  passed in all (runs fa09cd5b-87e3-42db-9f27-0cf2a52030b6 and fea4550e-3fca-46ed-9f70-d3f5affd7b08). The 4 other tests
  in the suite are ignored by design. It was not run again, because the last change only put one text function back to
  what the executor had delivered.
- The tests of the shared code that finds links in text, `cargo nextest run --locked -p farhelm-grid-model`: 139 passed
  (run 16bc14ed-e7ba-4400-aec2-53b5a7b2b596).
- `python3 scripts/check-gui-goldens.py` for every direct session scene, the tables included: all match their pictures
  (run df078f07-0c38-4ec4-b5da-77388c42bc7d). Before the landing's fixes, every scene of the app matched (run
  60e4b30b-474d-4ac4-a158-a702c046f987).

The link tests and the pictures were not repeated either, because the last change touched only the column title that
screen readers hear for each cell.

After that last change to the app's code, but before a change to one test (commit a70d1ab7):
`cargo clippy --locked --workspace --all-targets -- -D warnings` and
`cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox. They were not repeated, because only
that test changed afterwards, and the desktop app's own clippy run above covers it.

Two of the landing's fixes to the tables taken out on purpose, to see their tests fail:

- The fix for a scrollbar still being dragged when the session is dimmed: its test fails, as it should (run
  a65a881d-3df0-4476-8ac9-50621dab795c).
- The fix for links at a fractional display scale: my first test passed without it (run
  6bc3482b-e979-4a59-8171-ec7d05f38a2d), so it proved nothing. I rewrote it to try tables at several places, at 150%.
  The new one never finishes without the fix and is ended by the test runner's time limit (run
  8515f9ba-c2fc-4a38-9c7a-a29479234b98), and passes with it (run bb3606f9-c9bb-4537-b5d6-f189e2063b1f). The same happens
  at 125% and 175%.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The helm, supervisor and end-to-end tests, because only the desktop app and the link code it uses changed.
- A real trackpad, a Mac and a real screen reader, because the landing has none of them.
- On-demand CI. Landing does not require it.
