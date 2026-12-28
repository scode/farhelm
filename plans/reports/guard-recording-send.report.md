### What this was about

Double-clicking Continue on a saved voice recording could send unfinished speech. The recording controls replace
Continue between clicks, so the second click could also cancel the new take.

### Things you should know

The earlier fix protected buttons on saved recordings. The follow-up closes the gap when the microphone opens or is
already listening. Both Send and Cancel ignore later clicks in the same double-click. A fresh click works immediately.
Send combines the takes and Cancel restores the earlier recording. Keyboard and screen reader activation are unchanged.

### Open questions and possible follow-ups

None.

### PRs

- [#7103](https://github.com/scode/farhelm/pull/7103/changes) keeps a double-click on Continue from ending a recording.

### Checks run, reused and skipped

- On Linux, all 119 selected tests passed at `b0bdf72fa1f9` (recorded run `72417307-57a5-4da7-b8d7-b3ea8819fa96`,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(session_pane::tests::voice::)'`). The regression moves each
  live button under the original click in both microphone states, then checks the audio after a fresh click.
- Diff, Rust and Markdown formatting, changelog format and test-delay checks passed. The spec tree check found 370
  warnings and no errors.
- No checks reused. Skipped screenshot comparisons because the controls look the same. The targeted tests exercise the
  shared button behavior, so I skipped the full workspace suite.

### Review gate

Opus high found no issues. Both parts of the full spec review were clean at `b0bdf72fa1f9`. Skipped the wording review
because no in-app text changed.
