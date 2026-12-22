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
