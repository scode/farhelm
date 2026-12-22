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
