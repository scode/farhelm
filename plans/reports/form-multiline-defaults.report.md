### What this was about

Farhelm declined an entire Antigravity (Farhelm) question form if a suggested answer contained a line break, even when
the text box could show several lines. You can now review, edit or submit that answer with its blank lines intact,
including after a supervisor restart.

### Things you should know

As agreed, Windows line endings in incoming multi-line suggestions count as one line break for both length limits.
Farhelm saves and submits each as a single newline. A saved suggestion containing a carriage return still fails the
restore check. Tabs, standalone carriage returns, hidden formatting controls and line breaks in date, date-time, email
and URI suggestions still cause Farhelm to decline the form.

### Open questions and possible follow-ups

None.

### PRs

- [#6745](https://github.com/scode/farhelm/pull/6745/changes) allows ordinary line breaks in multi-line suggested
  answers.

### Checks run, reused and skipped

The recorder ran `cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib` with
`-E "test(/direct_agent::.*questions::/) | test(/direct_agent::checkpoint::/)"` for the focused suite and
`-E "test(=direct_agent::tests::questions::a_suggested_answer_keeps_its_blank_line)"` for the isolated run.

- Recorded Linux nextest runs for the supervisor and GUI question tests and supervisor checkpoint tests, four slots and
  no retries. The first run (`26a103b5-fff2-4ad3-9fc9-c079b704c2bc`) exposed a new test reading the answer before moving
  focus to it. The corrected test passed alone (`6af7d655-c514-4d2d-bad3-ab2cdb6bfbad`) and all 121 passed together
  (`a0cc3de6-12d5-43d4-9708-3559e697ce1e`).
- Clippy with warnings denied for both crates, Rust formatting, dprint, whitespace, changelog format and spec checks
  passed. The only spec warning naming a touched file concerned an unrelated link in the task list. The test delay check
  passed on retry after a timeout.
- No earlier evidence reused. Skipped the full suite and screenshot comparisons because only form validation changed,
  with no change to drawing, the protocol or the saved format.

### Review gate

Opus High found one changelog issue. Question forms had reached release candidates only, so I updated the existing
feature entry under the unreleased follow-up rule instead of adding the separate fix entry the plan assumed. Both spec
reviewers checked the change. One flagged the same test focus issue, and an independent delta review verified the
correction. Skipped wording review because no in-app wording changed.
