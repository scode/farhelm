# Replace with keeps the failed agent its question was asked about

## What this was about

**Replace with** starts a new session and deletes the one it replaces. When the old session is an Antigravity (ACP) one
whose agent has failed but may still be running, deleting it also stops that agent. So Farhelm warns you first, and your
answer names the exact failed agent it may stop.

Before launching, **Replace with** may ask a question inside the launcher: whether to start in YOLO mode, or whether to
set up Restart for the agent you picked for the new session. If the old session was restarted from another window or the
command line while the question was open, and then failed again, the warning read exactly the same but your answer now
named the newer agent. Answering could stop and delete an agent you had never been told about. The plain **Replace**
question already refused that.

You decided in triage to make **Replace with** match plain **Replace** here, and to document that the launcher itself
still follows the session until you submit it.

What changed:

- Once one of those two questions is open, its answer only covers one failed agent. For YOLO that is the one there was
  when you pressed **Launch**, and for Restart the one there was when the question opened. If the session has a newer
  failed agent by the time you answer, Farhelm refuses, nothing is stopped or deleted, and the launcher comes back so
  you can look and press **Launch** again.
- If there was no failed agent at that point and one appears while the question is open, the answer covers the first one
  the question showed.
- The rest of the warning still updates while the question is open: that the session is running, that it has ended, or
  how many terminal tabs would close. Your answer goes by the updated warning. If the session is running again and the
  launcher says so, answering stops the running agent.

## Things you should know

- **The launcher is not protected before you press Launch.** If the session is restarted and fails again while the
  launcher is open, the warning looks the same and pressing **Launch** covers the newer agent. This is the gap you
  accepted in triage, and the rules now say so.
- Pressing the main **Launch** button while the YOLO question is open, instead of answering it, also covers the newer
  agent. It already worked that way, and the triage decision does not mention it. I treated it as a new submission under
  the same accepted gap, and wrote that into the rule with a test.
- The rules for **Replace with**, for the launcher's questions, and for what a destructive confirmation covers were
  updated (R-2PHC8, R-6DWQA, R-MSEN9). Their one-line summaries are the text the plan proposed. I wrote the longer
  explanations of the first two from the plan's outline.
- This needs the same session to be restarted somewhere else and to fail again while the question waits, so it should be
  rare. The bug was in released versions, so there is a changelog fragment, with a note that it probably belongs only in
  the release notes' folded list of all changes. The plan itself asked for no release note.
- No wording in the app changed.

## Open questions and possible follow-ups

There are no open questions. The same triage decision also covers the questions that ask about several marked sessions
at once. There you chose to keep the current behavior, where the answer moves to the newer failed agent, and to write it
down as a rule. That is left out here because it has its own plan in the queue (`bulk-modal-failed-run-spec`), which
waits for this one to land.

## The PRs

- [#5945](https://github.com/scode/farhelm/pull/5945/changes): holds the failed agent the question was asked about, with
  tests and the rule changes, and removes the finding from the review queue.

## Checks

Run on the final code, except where noted:

- The desktop app's launcher tests, plus the test of plain **Replace** that this now matches: 732 passed (run
  `ffb473fd`). After that only two rule sentences changed and one test was added, and the **Replace with** tests ran
  again: 38 passed (run `c539d171`).
- Thirteen of those 38 are new. They open the real launcher with a simulated helm, change the old session while it or a
  question is open, launch or answer, and check which failed agent the request names.
- Before the last test was added, the new tests were also run with each protection taken out, one at a time. Each time,
  every test that covers that protection failed, as it should. One line has no test of its own: it takes hold of the
  failed agent the moment the Restart question opens, before it is first drawn. The test setup draws at once, so it
  cannot show the difference.
- `cargo clippy` for the desktop app, formatting, the check for fixed sleeps in tests, the changelog format check, and
  the check that rule files and citations are well formed: clean.

Skipped:

- Screenshot comparison. Nothing drawn on screen changed.
- The rest of the test suite. The change is confined to the launcher. The helm's and supervisor's own refusal of an
  outdated answer is existing behavior and was not touched.
- A try in the running app with a real failed agent. The fix is only in which failed agent the launcher names in its
  request, and the tests check that request directly.

## Reviews

- Code review (one fresh Opus reviewer at high effort): no defects. It made four small points about the tests and the
  order of a history entry, and all four were applied.
- Spec-compliance review: reviewed clean by two reviewers who split the rules between them, then corrected locally. The
  corrections took up two of their optional points: more exact wording in two rules, and a new test that pressing
  **Launch** beside an open YOLO question counts as a new submission. The reviewers judged that your triage decision
  covers the rule changes, including the **Launch** case above.
- User-facing text review: skipped, because no text shown in the app changed.

### Landing

#### What else landed

One other plan landed in the same round, right after this one: `agent-trust-scope-disclosure` (#5946), which corrects
help text in Settings. The two don't affect each other.

Since this plan branched, main had gained seven fixes about presses that arrive before a question or a warning is on
screen, or about help text. One of them, `restart-with-presentation-guards` (#5942), changed the same part of the
launcher: **Launch** in Replace with and Restart with now ignores a press until the warning it would act on is on
screen. The landing's reviews checked the two together and found no conflict. That fix only follows the session as it is
now, and the failed agent this plan holds is used only by the answers to the YOLO and Restart setup questions.

The rebase had conflicts in the triage records, in a comment in the launcher's code, and in the history of the rules
about questions. Both sides were kept.

#### The landing's reviews

The spec review ran again on the rebased change and was clean. A separate code review followed every way an answer can
reach the request that deletes the old session, and found none that still uses a newer failed agent. It also confirmed
that Farhelm refuses an answer that names an outdated one before anything is stopped or deleted.

The landing's only fix was to wrap one long line in this plan's archived triage entry.

#### One case where Farhelm refuses although nothing failed again

If the Restart setup question opens while Farhelm is still reconnecting to the failed agent, Farhelm may not know yet
which run it is. The session already shows as failed then, so this isn't the report's case of a failed agent that first
appears while the question is open, which the answer does cover. If Farhelm finds out which run it is while the question
is open, your answer is refused, even though it is the same failed agent. Nothing is stopped or deleted, and pressing
**Launch** again works. This comes from the plan's design. The landing monitor left it, because accepting whichever run
turns up first could accept a newer one you were never told about.

The executor's report otherwise still stands.

#### Checks

Checks run now, on Linux, on both plans of the round together (commit 88c6148d). The landing's own fixes came after them
and changed only text: the wrapping of one line in the triage archive, and one rule's summary (commit f10f9394).
`dprint check` on the rule's file, `python3 -B scripts/spec-for check` and `python3 scripts/check-agents-md.py` ran
again and passed.

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4855 passed and 4 were skipped
  (run 1fd48fcf-c568-4a74-9cf6-2cfa53564175). The skipped tests are ignored by design.
- `python3 scripts/check-gui-goldens.py` for the Settings, YOLO, Replace with, Restart with and Restart setup scenes:
  all match their pictures (run 8199556e-fc33-472d-a549-dac65a9e4b27).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The other pictures, because neither plan changes what they draw.
- The helm, supervisor and end-to-end tests, because only the desktop app changed.
- A macOS run, because the landing's checks run on Linux only.
- On-demand CI. Landing does not require it.
