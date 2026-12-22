# Canceling a Trash "Delete all" question returns focus right away

## What this was about

In the Trash dialog, **Delete all** and each host's **Delete all on** ask for confirmation. The **Delete** button on a
single checkout does not: it deletes that folder for good right away.

On macOS a click does not move keyboard focus to the button you click. So you could have focus on one checkout's
**Delete** (or **Retry**, after a failed deletion), click **Delete all**, and cancel the question. Focus should have
gone back to that **Delete** at once. It landed somewhere else first, such as **Close**, and then jumped onto **Delete**
by itself 0.7 seconds later. Pressing Enter at that moment permanently deleted the checkout, including any uncommitted
work in it.

The delay came from a safety pause. After rows in the dialog move, or a question opens or closes, every single-checkout
**Delete** is switched off for 0.7 seconds, and a switched-off button cannot take focus. A host's **Delete all on** had
the same problem when its trash was being read again while the question was open.

You decided in triage to keep the button that had focus able to take it back while it is switched off, and to make a
single checkout's **Delete** ignore a press until it has been shown as available.

What changed:

- Canceling or closing the question now returns focus at once to the button that had it. While that button is switched
  off, pressing it does nothing. When it becomes available, focus does not move.
- A single checkout's **Delete** or **Retry** acts only once the screen has shown it as available. A press that arrives
  just before that is dropped, not saved up.

## Things you should know

- **The button that gets focus back looks available while it is switched off, although pressing it does nothing.** That
  is usually just the pause, but lasts longer if its host is still being read. The other checkouts' buttons are dimmed
  as before. A host's **Delete all on** button already looked like this when it had asked the question. It is a leftover
  because the look is shared with the same kind of button in other dialogs, and changing it is a design choice your
  decision did not cover.
- I kept the button able to hold focus a little longer than the plan says. The plan lets go of it when the 0.7 seconds
  are over. If its host is still being read then, letting go would switch off the focused button and move focus away by
  itself, which is the kind of jump this fixes. So it is kept until the button is available again or you move focus
  elsewhere.
- The triage notes call the pause 400 milliseconds. It is 700, and it is unchanged, as the plan asked.
- The plan asked for no release note. This is a fix users can notice, so there is a changelog fragment, which says that
  the problem was mostly a macOS one.
- No wording in the app changed.

## Open questions and possible follow-ups

No question needs an answer. One possible follow-up is to dim the button that gets focus back while pressing it does
nothing (the first point above). It was left out because the look is shared with other dialogs and is a design choice. I
recommend leaving it as it is: a press during that time is harmless, and the state usually lasts under a second.

## The PRs

- [#5950](https://github.com/scode/farhelm/pull/5950/changes): returns focus at once and ignores early presses, with
  tests, and removes the finding from the review queue.

## Checks

Run on the final code, except where noted:

- The desktop app's Trash tests, plus one test of the Trash dialog in the session list: 64 passed (run `1896b5a5`). Five
  of those tests are new. They open the real dialog with a simulated helm and the macOS click behavior, then cancel or
  close questions in different ways and check where focus is and what was sent. Only two comments changed after this
  run.
- Four of the new tests, and an older one, were also run with parts of the fix taken out or weakened, one at a time, in
  five ways. Each time the tests that cover that part failed, as they should. The fifth new test, that focus stays in
  the dialog when the checkout it returned to disappears, was not part of that. Afterwards only a loop in one test was
  tidied, besides the two comments.
- Screenshot comparison of the Trash dialog's scenes: no differences (run `a140448b`, before that same tidying; the
  app's code has not changed since).
- `cargo clippy` for the desktop app, formatting, the check for fixed sleeps in tests, the changelog format check, and
  the check that rule files and citations are well formed: clean.

Skipped:

- The rest of the test suite. The change is confined to the Trash dialog.
- A try in the running app on a Mac. The tests switch on the macOS click behavior directly, so they do not need one.

## Reviews

- Code review (one fresh Opus reviewer at high effort): no defects in the app's code. It made four small points. Two
  were applied (a test loop that could have run forever, and naming three of the new tests under the rules they check;
  the other two concern rules that already name tests). The third was the missing record of the change in the archived
  triage outcome, now filled in. The fourth is the button's look, described above.
- Spec-compliance review: reviewed clean by one reviewer, then corrected locally: two comments used an old name for part
  of the dialog. No rule changed. The reviewer agreed that holding the button longer than the plan says fits the rules.
- User-facing text review: skipped, because no text shown in the app changed.
