## What this was about

When you mark several sessions and choose **Suspend** or **Stop and suspend**, Farhelm first checks what is running in
each of their sandboxes or containers. It then asks if something would be interrupted, if it can't tell what is running,
or if some marked sessions can't be included, so the question can appear a moment after you asked for it.

That question used to appear with keyboard focus on its confirming button, and it accepted an answer before it had been
on screen. If you pressed Enter or Space for some other reason at that moment, Farhelm could stop the agents, close
their open terminal tabs and suspend every listed environment without you ever seeing the question. A code review found
this by reading the code, not from a report of it happening.

You were not asked about this one. Triage recorded it as a plain code fix, because the existing rules already say that a
question that arrives late starts on its harmless answer and that a destructive one acts only on what was shown
(R-DJG9G, R-XRNS6, R-MSEN9).

The question now starts on Cancel, and its confirming button does nothing until the question has been on screen. Cancel
and Escape work at once, and dismissing the question keeps your marks. The marked-sessions bar and the right-click menu
open the same question, so both are covered.

## Things you should know

- Confirming with the keyboard takes one more step: Enter on a freshly opened question now cancels it, so you have to
  move to the confirming button first. Other late questions, such as taking over a host, already work this way.
- An early click on the confirming button is ignored without a message. The question stays open, and a second click
  works.
- Marked-session suspend has only been in release candidates so far. The change is therefore a curator note in that
  feature's existing changelog entry, and there is no separate release note.
- Suspending a single session still has the same problem. It was a separate review finding with its own plan,
  `async-stop-suspend-presentation-wait`, which is in progress. That plan also covers suspending from a host, where the
  question already starts on Cancel but can still accept an answer before it is on screen.

## Open questions and possible follow-ups

No questions. Two small spec tidy-ups were left out, because the plan called for no spec changes, the rules are already
correct without them, and neither affects what the app does:

- The rule listing which confirmations start on the confirming button, such as Stop and Delete (R-YNKQ8), does not
  mention that a question arriving late starts on Cancel instead. That is stated in its own rule (R-DJG9G), so the two
  do not conflict.
- The two rules this fix follows (R-DJG9G, R-XRNS6) list the tests that check them, and could also list the new one.

## The PRs

- [#5937](https://github.com/scode/farhelm/pull/5937/changes): the question starts on Cancel and waits until it is
  shown, with tests, and the finding leaves the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run -p farhelm-gui --lib`, filtered to the tests for marked environment actions and for the right-click
  menu: 46 of 46 passed (run `fa12a10b-c890-4f5e-8479-8c59eee27eb0`).
- The same command, filtered to the new test, with each half of the fix removed in turn. It failed both times, as it
  should: without the wait until the question is shown (run `a65f7664-da0c-4aa7-9a8b-576187106361`) and without the
  start on Cancel (run `93f83c68-642e-4fe9-ad4a-922b8793bbb5`).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed.

Reused: nothing.

Not a clean pass: `dprint check` on the changed Markdown files reports older entries in the archived triage decisions
file. Those lines are from before this change and that file's records are not edited, so they were left alone. The entry
this plan added is clean.

Skipped:

- The wider test suites, because the change only turns on two existing options for one question.
- Nobody tried it by hand in the running app. The tests drive the real question and session list in a simulated window.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found nothing to fix.
- The spec-compliance review of the whole change was clean at the delivered revision: no rule had to change, and nothing
  had to be fixed. Its notes for the record are the last item under "Things you should know" and the two possible
  follow-ups above.
- The user-facing text review was skipped, because no wording in the app changed.
