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
