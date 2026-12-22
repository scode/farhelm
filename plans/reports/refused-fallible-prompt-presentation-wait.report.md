## What this was about

Some confirmations stay open while Farhelm does what you confirmed, so that they can show you the reason if it is
refused. Removing a host, importing a configuration, allowing tunnels, the session launcher's agent setup question, and
the YOLO question that the launcher and Replace ask all work this way. (For the YOLO and agent setup questions, what can
fail is saving the setting.) Their buttons look busy during the attempt, and work again after a refusal.

They used to work again as soon as the refusal arrived, a moment before the reason was on screen and while the buttons
still looked busy. If you pressed Enter or Space at that moment, Farhelm could send the refused host removal again, or
run another answer you had moved to, such as **Remove, don't ask again**, before you could see that anything had been
refused. A code review found this by reading the code, not from a report of it happening.

At triage you chose to make those answers wait until the refusal is on screen and to say so in the spec. On the planning
page of 2026-12-22 you approved the new wording of that rule (R-VMEW7).

After a refusal, every answer except Cancel now does nothing until the reason is on screen. Cancel and Escape work at
once, as before.

## Things you should know

- The wait lasts about one screen redraw. A press in that moment is ignored without a message, and the question stays
  open for the next one.
- The fix is in the part of the app that all these questions share, so it covers all of them, and any later question of
  this kind.
- Where keyboard focus goes after a refusal has not changed. It moves to Cancel unless you pressed a key or clicked
  meanwhile. The YOLO and agent setup questions, which are drawn in place rather than as a dialog, leave it where it
  was. Once the reason is on screen, Enter on the refused answer still tries again.
- The spec rule has exactly the wording you approved, and its history records your decision.
- These questions are in the current stable release, so the change has its own changelog entry as a fix. The plan called
  for no highlighted release note.

## Open questions and possible follow-ups

No questions. One small spec tidy-up was left out: a rule about timers in the app (R-S3PJN) says in passing that the
shared question asks for one screen frame each time it is reworded, and a developer document says the same. That was
already incomplete before this change, because menus and other parts use the same mechanism, and refusals now use it
too. It was left alone because it belongs to a part of the app this plan does not touch, would have needed another spec
review, and does not change what the app does or what the rule forbids.

## The PRs

- [#5941](https://github.com/scode/farhelm/pull/5941/changes): makes refused answers wait until the reason is on screen,
  updates the rule and its history, adds tests, and removes the finding from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run -p farhelm-gui --lib`, filtered to the shared question's tests and the tests of everything that
  asks this kind of question: 1006 of 1006 passed (run `74ef034d-82aa-4661-b17b-fc758c6f6192`). Afterwards only comments
  and one test changed.
- The same command, filtered to the shared question's tests, on the final code: 43 of 43 passed (run
  `3b3ac55e-05eb-481d-8d2e-01481480f97a`). One comment was rewrapped after that run.
- The same command, filtered to the two tests that cover this fix, with the code broken on purpose in two ways. They
  failed as they should: both without the new wait (run `5c71da55-46c1-4693-a335-98f999434b54`), and the new one when
  Cancel was made to wait too (run `eeb4b90f-89cc-464c-bdd7-917f988b8691`).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`,
  `python -B scripts/check-test-sleeps.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/spec-for check` passed.

Reused: nothing.

Skipped:

- The wider test suites, because the change only extends a wait the shared question already had.
- Nobody tried it by hand in the running app. The moment that matters is about one screen redraw long, too short to hit
  reliably by hand. The tests drive the real question in a simulated window, where the early press can be placed
  exactly.

## Review gate

- The code review (a fresh Opus reviewer at high effort): it made two small points, both fixed. The changelog entry now
  also names the YOLO question that Replace asks, and the new test now proves that its early click reaches the button.
- The spec-compliance review of the whole change was clean at the delivered revision: the changed rule matches the text
  you approved word for word, and nothing had to be fixed. Its notes for the record are optional rewordings of rules
  that are already correct, which were not made because the approved rule already covers those cases, and the tidy-up
  above. The spec change was pushed to the draft PR before this review ran; the process asks for the review first.
  Nothing changed as a result.
- The user-facing text review was skipped, because no wording in the app changed.

### Landing

#### What else landed

This was the only plan in its round. Since it branched, main had gained three related fixes that make a question wait
until it is on screen when it first opens: Replace's YOLO question (`plain-replace-yolo-presentation-wait`, #5939), and
suspending several marked sessions, a single session or a host (`async-bulk-env-presentation-wait`, #5937, and
`async-stop-suspend-presentation-wait`, #5938). This plan does the same after a refusal. Both use the same check in the
shared question, and the landing's review found that they work together. The rebase had one conflict, in the archive of
triage decisions, where each plan adds a record at the end. All the records stay.

#### The landing's reviews

The spec review ran again on the rebased change and was clean. It compared the changed rule (R-VMEW7) with the wording
you approved, and they match word for word. A separate review read the code and looked for any way the answers could
stay blocked for good after a refusal. It found none, and no bug.

#### Fixes the landing made

None.

#### Left for later

- **The new wait does not guarantee that you can see the reason in a long question on a short window.** The reason is
  drawn at the end of the question's scrolling text, and nothing scrolls to it. If it is out of view, the other answers
  still work again after the next screen redraw, so an Enter could retry before you have read why it was refused. The
  question for importing a configuration is the likely one. The landing's reviewer noticed this by reading the code and
  did not measure whether it happens at the smallest window size. The reason could already be out of view before this
  plan. The landing monitor left it because how to bring the reason into view is a layout choice that the plan did not
  cover. The approved rule asks for a "frame showing the refusal" and does not say what should happen when the reason is
  scrolled out of view.
- **A second rule could mention the new wait.** The rule about pressing keys while a question is busy (R-53Q3V) says a
  fresh Enter tries again after a refusal, without saying that the reason must be on screen first. The landing monitor
  left it because the changed rule already covers that exact case and points to this one.
- The small tidy-up of the rule about timers that the executor's report mentions was also left out here, for the reasons
  it gives.

The executor's report otherwise still stands. Where it says the answers wait until the reason is on screen, read that
with the first item above.

#### Checks

Checks run now, on Linux, on the rebased change (commit bccad8ce).

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`: 4831 passed and 4 were skipped
  (run bed3199a-d1f9-4602-bae3-2d12368ff29c). The skipped tests are ignored by design.
- `python3 scripts/check-gui-goldens.py` for the scenes named after a question, a confirmation, a refusal, a removal or
  YOLO: all still match their pictures (run b3ea989a-792e-41ea-9b15-cad04b4e9e68).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This plan's entry is clean.

Skipped:

- The other pictures, because this plan changes nothing that is drawn.
- The helm, supervisor and end-to-end tests, because only the desktop app changed.
- A macOS run, because the landing's checks run on Linux only.
- On-demand CI. Landing does not require it.
