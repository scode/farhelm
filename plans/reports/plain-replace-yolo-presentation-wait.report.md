### What this was about

A host can be set to ask before it starts a session in YOLO mode (the agent runs without asking for permission). When
you use Replace on a session there, the helm refuses the first attempt and the app then shows a question where you
replaced the session (its row, the top of the open session, or the card shown when it was interrupted): Cancel, start
guarded instead (where the agent offers it), start and don't ask again on this host, or start the YOLO session anyway.

That question appears when the helm's refusal comes back, which can be while you are typing. Cancel has the focus, but a
Tab and an Enter that were already on their way could reach one of the other answers before the question was on screen.
That could replace the session, or turn the question off for the whole host, without you having seen it.

Triage recorded this as a code fix without asking you, because the existing rules already say that a confirmation only
acts once it has been shown.

The question now ignores every answer except Cancel until it has been on screen. Cancel and Escape still work
immediately, because they start nothing. The wording, the order of the answers and the starting focus are unchanged.

### Things you should know

- The session launcher asks the same question, and it already waited, as a side effect of how it keeps the question up
  to date while drawing it. The wait is now part of the question itself, so the launcher keeps its behavior and no
  longer depends on that side effect.
- The plan named a test file that does not exist. The new tests are next to the existing tests for Replace's YOLO
  question instead.

### Open questions and possible follow-ups

None.

### PRs

- [#5939](https://github.com/scode/farhelm/pull/5939/changes): Replace's YOLO question ignores answers until it is on
  screen. It also removes the review finding from the queue and archives its triage record.

### Checks

- Run: 1,258 desktop app tests covering the YOLO question, the session list's lifecycle and bulk actions, the session
  pane, the launcher, template launches and the shared prompt code, all passing (recorder run
  `3099b278-0f54-4a91-8d65-7a98db635a68`). The code review then led to small changes in the tests. The 100 YOLO and
  session lifecycle tests passed again after them (recorder run `76edba29-a07f-4cb6-96fd-024361abf0bc`), and only the
  wording of one code comment changed since.
- Run: the two new tests with the fix taken out. The one that tries the other answers early fails at the first answer,
  as it should (recorder run `f463dfd4-334c-430e-a986-b323f270d059`).
- Run, all passing: `cargo fmt --all --check`, `cargo clippy -p farhelm-gui --all-targets --locked -- -D warnings`,
  `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format`, `scripts/spec-for check` and
  `scripts/todo-picker.py check`. The tests ran with `cargo nextest run -p farhelm-gui --lib --locked`, filtered to the
  areas named above.
- Skipped: the desktop app's picture comparisons, because nothing drawn changed; the helm, supervisor, browser and
  installer tests, because nothing outside the desktop app changed.

### Review gate

- Code review (opus, high): no defect in the fix. It asked for one new test to prove that the question was still off
  screen when it pressed Cancel and Escape, and suggested smaller improvements to the tests and the changelog entry. All
  were made.
- Spec-compliance review: reviewed, then corrected locally. The change agrees with every rule it touches, and no rule
  needed editing. The one finding was a comment on a new test that quoted a product rule instead of pointing to it. That
  was reworded, which needed no second review.
- User-facing text review: skipped, because no text in the app changed.

### Landing

#### What else landed

This landed together with the same kind of fix for the marked-session **Suspend** and **Stop and suspend** question
(`async-bulk-env-presentation-wait`, #5937). The two turn on the same existing wait for two different questions, and the
landing found no interaction between them. Main had gained only queue bookkeeping since this plan branched, and the
rebase had no conflicts.

#### The landing's reviews

The spec review ran again on the rebased change and was clean: no rule had to change. A separate review read the code
and looked for any place the YOLO question is asked where the new wait could trap you or refuse an answer. It found
none. Only plain Replace behaves differently, as the executor's report says.

#### Fixes the landing made

None.

#### Left for later

Nothing that affects the app. The spec reviewer noted that the rules this fix follows (R-G9KB0, R-XRNS6) could also name
the new test in their list of tests. The landing monitor left that out because the rules are correct without it and the
plan called for no spec changes.

The executor's report still stands.

#### Checks

Checks run now, on Linux, on this round's two plans rebased and stacked together (commit 11672abd).

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4828 passed and 4 were skipped
  (run b5ce6d55-da49-4125-a6d3-169201694d74). The skipped tests are ignored by design.
- `python3 scripts/check-gui-goldens.py --scene '*yolo*' --scene '*suspend*'`: every scene that shows a YOLO question or
  suspending still matches its picture (run da374268-bb15-4b77-b9a6-7f8a0dc501ea). None of these scenes shows the
  marked-session suspend question.
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. The two entries added in this round are clean.

Skipped:

- The other pictures, because nothing else these plans change is drawn.
- The helm, supervisor and end-to-end tests, because only the desktop app changed.
- A macOS run, because the landing's checks run on Linux only.
- On-demand CI. Landing does not require it.
