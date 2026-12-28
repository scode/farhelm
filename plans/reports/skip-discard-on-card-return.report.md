### What this was about

If you moved from Discard to an approval card, pressing Escape or losing the card could put focus back on Discard. A
fresh Enter could then erase unsaved edits or a recording.

### Things you should know

Farhelm now skips Discard when returning focus, even when the button looks like an ordinary action. In the Settings
close question, focus returns to Keep editing. On a recording it goes home to the session. Other safe controls such as
Continue still get focus back. Deliberate Discard, ordinary dialog dismissal and Mac Tab order are unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#7108](https://github.com/scode/farhelm/pull/7108/changes) keeps focus off Discard when leaving an approval card.

### Checks run, reused and skipped

- On Linux at `84ff973ea080`, the Settings regression passed alone (run `8d960204-9057-4967-872e-dee2e3bcd5f9`), then
  all 355 selected tests passed (run `6a6830fa-f6de-41a2-b79b-91ae7372cb7a`,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(a_card_) | test(discard) | test(approvals::region_tests::) | test(focus_tests::) | test(prompt_tests::) | test(layers_tests::)'`).
  Both isolated Settings runs used the same command with
  `-E 'test(=settings::tests::a_card_skips_discard_in_settings)'`.
- The first 355-test run (`8d498a79-af81-4922-9e24-b0f602982472`, same selection) exposed a wrong expectation about
  initial focus. The isolated rerun (`051cbe70-4f03-4b62-9aa8-b45fb9f241ad`) exposed another about which footer button
  was nearest. I corrected the test and positioned the card beside Close.
- The new tests check the Settings footer and close question, the recording bar and a recording notice. Review covered
  the other notice variants, custom agents, recipes, templates, checkout fields and host settings because they use the
  same button or question logic.
- Diff, formatting, changelog and test-delay checks passed. The spec checker reported 370 warnings and no errors.
- No checks reused. Skipped screenshot comparisons because appearance is unchanged and the full suite because the
  selected tests cover focus and activation.

### Review gate

Opus high found no behavior issue. I tightened the Settings assertion, clarified the changelog and comments and checked
each Discard action. Both parts of the full spec review were clean at `84ff973ea080`. No in-app text changed, so I
skipped wording review.
