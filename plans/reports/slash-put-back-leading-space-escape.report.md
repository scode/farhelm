## What this was about

In an Antigravity (ACP) session you talk to the agent through Farhelm's own prompt box, and the agent offers commands
you can run by typing `/` and a name. The agent chooses those names, so two of them can be made to look alike: one can
hold an invisible or direction-changing character, and another can spell out that character's code, such as `<U+202E>`,
in plain letters. Farhelm shows the hidden character as that same code, so it adds an extra escape to the plain-letter
name to keep the two apart.

When you bring back a prompt you sent earlier, with Up or because Farhelm returned it after a lost connection, that
extra escape was missing in one case: the command's name started with a space, and the prompt was an older one that
Farhelm no longer had a sending record for (sent before the app was restarted, for example). The two names then looked
the same in the prompt box, and you could not tell which command you were about to send again. A code review found this
by reading the code. Whether any real agent offers such names is not known.

At triage this was recorded as a fix without a question to you, because the existing rules already say how such a name
must be shown.

Farhelm now checks an older prompt against the agent's commands even when a space follows the slash, and shows the
plain-letter name with its extra escape. Sending the prompt again still sends exactly what was sent before, as long as
the agent still offers that command. If the agent withdraws it after you bring the prompt back, the prompt goes out as
shown, with the extra escape. Names that do not start with a space already behaved this way.

## Things you should know

- A prompt that only happens to have a space after the slash, such as `/ x`, still comes back exactly as you wrote it,
  unless the agent really offers a command by that name. (As before, a hidden character in such an old prompt is shown
  as its code.)
- The plan expected no release note. The change instead adds one sentence to the changelog entry for the earlier fix it
  completes (#5617), because that fix has only been in release candidates, not in a stable release.
- No spec rule changed. The rule about reading back old prompts (R-51AQN) now lists the new test among the tests that
  enforce it.
- The change is well under the 100-line limit set at triage: 59 changed lines of code, tests and the rule's test list.

## Open questions and possible follow-ups

None.

## The PRs

- [#5955](https://github.com/scode/farhelm/pull/5955/changes): shows look-alike command names that start with a space
  apart in older prompts, adds a test, and removes the finding behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm-gui --lib`, filtered to the tests of the agent conversation view: 591 of 591
  passed (run `2ec1280b-1231-448f-bfe1-7c7612837894`). Only the PR's number in the triage record changed after it.
- The same command, filtered to the new test, with the old check put back on purpose. It failed, as it should (run
  `e796b424-211e-4529-95fa-a36dc5be156c`).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check` and `python3 -B scripts/spec-for check` passed.

Not a clean pass: `dprint check` reports older entries in the archive of triage decisions. This plan's entry is clean.
The older ones were left alone because that file's records are not edited.

Reused: nothing.

Skipped:

- The wider test suites and the stored pictures of the app, because the change affects only how an old prompt's text is
  read back, not how anything is drawn.
- Nobody tried it by hand in the running app, because it needs an agent that offers two such names.
- Nothing was built or run on a Mac, because this change has no Mac-only code.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found no bugs. Two of its optional suggestions were taken: the
  entry in the rule's test list, and one more case in the test. It also noted that the remaining check for a lone `/` is
  not strictly needed; it stays because the plan asks for it.
- The spec-compliance review: reviewed clean, covering the whole change. Only the PR's number in the triage record
  changed afterwards.
- The user-facing text review was skipped, because no wording in the app changed.

### Landing

#### What else landed

This plan landed in the same round as tables in direct agent replies (`direct-agent-reply-tables`, #5922 to #5951) and a
fix that cancels a held click on the slash menu when its session is hidden (`slash-menu-tab-inert-release`, #5956), both
directly below it. Since it branched, main had also gained a fix for clicks held on terminal links during a tab switch
(`terminal-tab-switch-link-press`, #5954), a fix to where focus goes after a canceled question in the Trash (#5950) and
new wording in the rules for marked sessions (#5952). None of these changes how an older prompt is read back or how a
command's name is shown.

The rebase had conflicts only in the triage records and the review queue's index. Every plan's entry was kept.

#### The landing's review

One reviewer checked the rebased change against the specs and for bugs. It was clean, and the landing made no fixes to
this plan. The executor's report still stands.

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
