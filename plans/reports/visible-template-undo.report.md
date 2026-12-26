### What this was about

Deleting a template returned focus to the top of the list. On a long list, the Undo button could spend all ten seconds
below the last visible row. The decision was to keep ordinary deletion immediate and make Undo visible.

### Things you should know

Undo stays below the scrolling list. Both the notice and Delete's hover help explain that you have about ten seconds.
Closing Templates ends the offer and another deletion replaces it. Review also caught that if another template takes the
name, the refusal could be out of view. The reason now appears beside Undo while it is available. The timing explanation
has a screen reader label.

### Open questions and possible follow-ups

None.

### PRs

- [#6947](https://github.com/scode/farhelm/pull/6947/changes) keeps Undo in view after deleting a template.

### Checks run, reused and skipped

- On Linux the recorder rejected a bare filter before execution (no run ID). All recorded runs used four slots and
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(FILTER)'`.
  - `templates::leave_tests` (138faf5c-dd7c-4506-93f1-340119b9c5ec) passed 38 of 39. The new test saw no request, likely
    because the editor did not fit for the first click.
  - With more room for Delete before resizing to 720 × 560,
    `templates::leave_tests::undo_stays_in_view_above_the_fold_of_a_long_list` (fe75321e-3bf5-42b4-88c1-e04a8874fce3)
    passed alone. It checks the offer, refusal and accessible explanation.
  - `templates::` (c888b9c1-8b05-4d3a-9893-4e4e638a7ef2) passed all 492 tests, including replacement, closing and
    expiry. Both passing runs used `ba5f5f16414b`. Only the archive link changed afterward, so those results still
    apply.
- Rust formatting, whitespace, test delay rationales, instruction links, changelog format and spec structure passed with
  382 spec warnings. Markdown formatting passed for the changed material. The full archive check found older formatting
  differences outside this entry, which the archive rules preserve.
- Skipped unrelated suites and screenshot comparisons because the change is confined to Templates and no saved scene
  shows the offer or Delete tooltip.

### Review

Addressed all six Opus High findings, including keeping long names readable and exposing the deadline to screen readers.
The Antigravity wording review found no issues. Spec review deferred to landing (#6855).
