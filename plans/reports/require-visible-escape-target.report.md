### What this was about

If a permission question first appeared behind an approval card, pressing Escape just as the card closed could refuse
the request before you saw it.

### Things you should know

Escape now leaves the question alone until you see it uncovered. That keypress also leaves help open. Holding the key
through the change does nothing. A fresh press can refuse the visible request immediately. Choosing an answer still
takes the usual 400 ms wait.

Escape can still stop a running turn while the card is up. Clearing a draft leaves a visible question available to
Escape. A different question or a reconnect needs a fresh appearance even if the request ID stays the same.

### Open questions and possible follow-ups

None.

### PRs

- [#7082](https://github.com/scode/farhelm/pull/7082/changes) Prevent Escape from refusing an unseen permission request.

### Checks run, reused and skipped

- On Linux x86-64, all 975 tests selected by
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::tests::)'` passed at `c97e5b246a6e` (recorded
  run `7eb1d803-e001-4bfe-8cd7-ae5f1b417fa1`). This covered key routing, focus, reconnects and answer timing. Only stop
  tests changed afterward, so the other results still apply.
- All 22 tests with the filter narrowed to `test(direct_agent::tests::stopping::)` passed at `9d230509b445` (run
  `5ff8c6a2-b955-4eb3-a0d7-0c4b497c1866`). Both runs used four slots and no retries.
- Formatting, whitespace, changelog, spec structure and test-delay checks passed. Skipped screenshots and the full
  workspace suite because only keyboard handling changed and the simulated window tests exercise the timing between
  drawing and presentation.

### Review gate

Opus high review led to testing replacement requests, reconnects, tooltip retention and clearing a draft before another
card arrives. It also caught that the original change has yet to ship, so the existing release note covers both. No
in-app wording changed, so the wording review did not apply.

Full spec review found no issues at `9d230509b445`.
