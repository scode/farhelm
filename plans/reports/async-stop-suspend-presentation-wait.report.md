# Suspend questions wait until they are on screen

## What this was about

When you suspend a sandbox or container from one of its sessions, or stop its agent and suspend it, Farhelm first checks
what is running there. If something is still active, or the check is inconclusive, it asks you to confirm. Stop and
suspend also asks when it would close open terminal tabs, unless you skip session confirmations. That question opens
whenever the check comes back, which can be a moment after your click.

Two things were wrong with it. The keyboard started on the confirming answer, and the question accepted that answer
before it had appeared on screen. An Enter or a click that arrived in that gap froze the environment before you saw
anything. With **Stop and suspend** it also stopped the agent and closed the session's terminal tabs, which cannot be
undone. The Hosts panel's own Suspend question already started on **Cancel**, but a click, or Tab and Enter, could still
confirm it before it appeared.

Triage recorded this as a fix without asking you, because the existing rules already settled it, and set a limit of
about 100 changed lines. The code, tests and comments come to 96.

What changed:

- The question a session asks for **Suspend** or **Stop and suspend** now starts on **Cancel**. This holds from the
  session's row menu, from the buttons above an open session, and from the **Suspend** button offered when an earlier
  Stop and suspend did not finish.
- That question and the Hosts panel's ignore the confirming answer until they have been on screen. **Cancel** and Escape
  still work at once.

## Things you should know

- If you are used to pressing Enter to confirm one of these questions from a session, Enter now cancels. Press Tab
  first, or click the answer. The Hosts panel's question already worked this way.
- An Enter that arrives just before a question appears now cancels it. The question can then close before you see it,
  and nothing is suspended or stopped.
- A session's plain **Stop** question still starts on its confirming answer. It opens straight from your click, so the
  existing rule that lets Enter confirm it still applies.
- No wording and no rule changed. The rules already asked for this behavior.

## Open questions and possible follow-ups

There are no open questions. The question for several marked sessions at once still has both problems. It is left out
here because it already has its own plan in the queue (`async-bulk-env-presentation-wait`).

## The PRs

- [#5938](https://github.com/scode/farhelm/pull/5938/changes): makes the Suspend questions start on Cancel and wait
  until they are on screen, with tests, and removes the finding from the review queue.

## Checks

Run on the final code:

- The desktop app's tests for environments, the open session, the row menu and questions: 155 passed (run `e357a3d6`).
  Two are new and one was extended. They send a key press or a click before the question has been shown, and check that
  nothing is sent, that Cancel works, and that the confirming answer works once the question is on screen.
- The two new tests and the extended one were also run with each protection taken out. Without the wait, all three
  failed as they should (run `21d4965e`). Without the start on Cancel, the two session tests failed, and the Hosts
  panel's still passed, as expected, since that part did not change there (run `67207468`).
- `cargo clippy` for the desktop app, formatting, the check for fixed sleeps in tests, the changelog format check, and
  the check that rule files and citations are well formed: clean.

Skipped:

- Screenshot comparison. The change affects which button starts focused in the session's question, and no existing
  screenshot scene shows that question. The Hosts panel's scene already starts on Cancel and draws the same.
- The rest of the test suite. Only these two questions changed, and the shared question code did not.
- A try in the running app on a real sandbox or container. The fix is only in how the question handles input, and the
  tests cover that by driving the real window code with a simulated helm.

## Reviews

- Code review (one fresh Opus reviewer at high effort): no defects. It made five small points about wording and test
  coverage, and all five were applied.
- Spec-compliance review: reviewed clean at the delivered revision, by two reviewers who split the rules between them.
  No rule needed changing. They suggested listing the new tests as evidence under the two rules they check. I left that
  out because this work edits no rule file, and both rules already list other tests.
- User-facing text review: skipped, because no text shown in the app changed.

### Landing

#### What else landed

This was the only plan in its round. Just before it, main gained the same kind of fix for two other questions: the one
for several marked sessions (`async-bulk-env-presentation-wait`, #5937) and Replace's YOLO question
(`plain-replace-yolo-presentation-wait`, #5939). All three turn on the same existing options for different questions,
and the landing found no interaction between them. The rebase had conflicts only in the triage and review-queue lists,
where all three plans remove their own entry. All the removals stay.

One thing in the executor's report is out of date. It says the question for several marked sessions still has both
problems. That fix has landed, so none of the Suspend questions has them any more.

#### The landing's reviews

The spec review ran again on the rebased change, split between two reviewers. Both were clean: no rule had to change. A
separate review read the code and checked that every way to suspend from a session or from Hosts asks one of the two
fixed questions, and that the wait can't trap you. It found no bug in this change.

#### Fixes the landing made

None.

#### Left for later

The landing's review looked for other questions that open from a late reply, and found several with the same kind of
gap. All were there before this plan. None is in the review queue or has a plan of its own, but the TODO entry "Act only
on what the window has shown" already asks for every confirmation dialog to wait until it is on screen, which would
close the early-answer gap in all of them. The landing monitor left them because they belong to other features, that
entry covers the wait, and this plan is already at its size limit.

- **Deleting a whole environment.** You confirm deleting one session of a sandbox or container, and the helm finds it
  can't reach the environment to do that. The app then asks again, this time about deleting the whole environment. That
  second question starts on **Cancel**, so a stray Enter is safe. A click, or Tab and Enter, that lands just before it
  appears could still delete the environment and its sessions unseen.
- **Importing a configuration.** The question opens once the chosen file has been checked. It starts on **Cancel** but
  accepts a click, or Tab and Enter, before it is on screen. An early answer would replace this Farhelm's configuration,
  which cannot be undone.
- **Uninstalling Farhelm from a host.** The question opens once the helm has worked out what will be removed, and the
  keyboard starts on **Uninstall**. One stray Enter at that moment could uninstall Farhelm from the host unseen. The
  TODO entry covers the wait but not where the keyboard should start, and that needs your decision because the rules
  disagree: one names uninstall among the questions that start on the confirming button (R-YNKQ8), and another says
  questions that arrive late start on Cancel (R-DJG9G). Starting on **Cancel** also protects against an Enter pressed
  just after the question appears, and costs one Tab for people who confirm by keyboard. Keeping **Uninstall** is
  quicker but leaves that risk. The landing monitor recommends **Cancel**.
- **Setting up a host and creating a sandbox.** These questions also open from a late reply, start on the confirming
  button and accept it before they are on screen. They delete nothing, but one installs Farhelm on a host and the other
  creates a sandbox that can cost money. The decision about Uninstall affects where they should start too.

The spec reviewers again suggested naming the new tests under the rules they check. The landing monitor left that out
for the reason the executor gives.

#### Checks

Checks run now, on Linux, on the rebased change (commit 7b7648ee).

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4830 passed and 4 were skipped
  (run 8ae1c8ac-d2df-4abe-8460-1d20a5bea8df). The skipped tests are ignored by design.
- `python3 scripts/check-gui-goldens.py --scene '*yolo*' --scene '*suspend*'`: every scene that shows suspending, the
  Hosts panel's question included, still matches its picture (run 008e5417-971b-47f5-bc67-b3666d4a7b44). No scene shows
  the question a session asks.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This plan's entry is clean.

Skipped:

- The other pictures, because nothing else this plan changes is drawn.
- The helm, supervisor and end-to-end tests, because only the desktop app changed.
- A macOS run, because the landing's checks run on Linux only.
- On-demand CI. Landing does not require it.
