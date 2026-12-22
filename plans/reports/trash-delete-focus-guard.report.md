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

### Landing

#### What else landed

This plan landed in the same round as the rules for the marked-session questions (`bulk-modal-failed-run-spec`, #5952),
directly above it. That plan changes no code. Since this one branched, main had also gained:

- Settings switches that act only on the value on screen (`settings-consent-switches-presentation`, #5944);
- a **Replace with** question that keeps the failed agent it was asked about (`replace-with-failed-run-pin`, #5945);
- Settings help that says which launches the folder-trust switches cover (`agent-trust-scope-disclosure`, #5946);
- a recipe list that shows hidden characters in recipe summaries (`settings-recipes-summary-escape`, #5947);
- no automatic Enter when you type right after sending a voice prompt (`terminal-voice-drain-guard`, #5948);
- a longer time limit for fetching the agents' own records (#5949).

None of them touches the Trash dialog. #5944 uses the same mechanism as this plan, which makes a control ignore a press
until it has been shown, and did not change it.

The rebase had conflicts only in the triage records and the review queue's index. Every plan's entry was kept.

#### The landing's reviews

The spec review ran again on the rebased change and was clean. A separate code review found one problem, which the
landing fixed.

**A question that disappears by itself could leave focus on a Delete.** Say focus is on one checkout's **Delete**, and
you click **Delete all on** for another host. If that host's trash is then emptied from another window, or the host is
removed, the question goes away. Focus has to move somewhere, and with this plan's change it could land on that
**Delete**, which deletes for good without asking. An Enter meant for the question, pressed after the 0.7-second pause,
would then delete that checkout. Before this plan, focus could not land there. The fix restores that: when a question
disappears by itself, focus moves to another control in the dialog and does not jump to that **Delete** after the pause.
Canceling or closing the question yourself still returns focus at once, as the report says.

A new test covers this for both an emptied and a removed host, and it fails without the fix. A second, smaller review of
the fix was clean.

The executor's report otherwise still stands, except that the plan now adds six tests, not five.

#### Checks

Checks run now, on Linux, on the round's two plans together (commit abf6cd12). The landing's fix to the Trash dialog
came after them, and what was run again for it (commit 253f08ee) is listed below.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves at the same time
  on two boat sandboxes: 4866 passed in all (runs a0bd9de5-5db4-4c7d-a18d-d0f7eab682fa and
  8548458b-eb64-459c-a4a4-5305cdaf336c). The 4 other tests in the suite are ignored by design.
- `python3 scripts/check-gui-goldens.py` for every Trash scene: all still match their pictures (run
  ba82f79b-cac2-4ac1-85ca-63a028156ce1).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a third boat sandbox.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Run again after the landing's fix:

- The Trash tests, the new one included, with the same `cargo nextest` command and the filter `test(trash)`, on a boat
  sandbox: 68 passed (run d7e3e56c-3501-4c13-8539-183971db9193). With the fix taken out, the new test fails, as it
  should (run 1e911b1f-b21d-4734-842e-5e8ab39fa463).
- The workspace clippy command, formatting, the check for fixed sleeps in tests and `scripts/spec-for check`: passed.
- The Trash pictures, one of which shows the dialog after a host with an open question is removed: all still match (run
  161669d4-991a-4089-b5a0-3dbf7c33b2c1).
- Not run again: the rest of the suite, because the fix is one line that only matters when a Trash question disappears
  by itself.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The helm, supervisor and end-to-end tests, because the round's only code change is in the desktop app's Trash dialog.
- A macOS run, because the landing's checks run on Linux only. The Trash tests switch on the macOS click behavior
  directly.
- On-demand CI. Landing does not require it.
