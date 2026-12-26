### What this was about

Save as template showed a mode beside Approvals even when the box was unchecked. It was easy to read Guarded as a
promise about the next launch. The decision was to explain what the checkbox saves and leave its behavior alone.

### Things you should know

A hint beside Approvals now says that leaving it unchecked leaves the mode unspecified. Hover over the checkbox or use a
screen reader for the two cases. New keeps the mode shown unless switching agents resets it. Launching the template
alone by name uses the agent’s default, Guarded where available and YOLO otherwise. Checking the box saves the mode
shown.

### Open questions and possible follow-ups

None. The earlier fix for direct shortcuts is already on main.

### PRs

- [#6927](https://github.com/scode/farhelm/pull/6927/changes) explains the checkbox in Save as template.

### Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui -E 'test(/templates::|launcher::/)'` with four slots and no
  retries passed all 1,468 selected tests (cb450dce-c037-4fb2-92a7-86cccac25ffc). They cover checked and unchecked
  saves, visible New and direct launches.
- On the first run (bb443079-bf8f-42c8-b00e-c3e63e83719e) a paragraph pushed controls out of reach in eight tests. All
  eight passed with the inline hint. In that focused run (1cd656e1-0426-4864-8aed-663e0d514953) the new test counted a
  delayed folder lookup alongside the save. It passed alone after accounting for that read
  (b9e5543f-1db8-421b-8fa0-1279abebcb9a), then in the full selection above.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` captured 822 images (060a12bd-823f-40ca-9d9f-72ee0b1c262c).
  I inspected and refreshed four references showing the hint after undo and a refused launch in both themes.
- I reused the 1,468-test run, screenshot run, `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`,
  workspace Rust formatting, instruction, spec structure, test delay and changelog checks from 9730dff3. They passed
  with existing spec warnings. Only the screenshot references, archive link and tooltip strings in the code and test
  changed. No screenshot shows the tooltip. I checked Markdown formatting on the index, outcomes and archive addition.
- On the final revision, whitespace, formatting of both Rust files and the affected test passed
  (12f5bff2-29b3-4751-b831-6488f11dde2b, four slots, no retries).
  `cargo nextest run --locked -p farhelm-gui -E 'test(=templates::save_tests::approvals_explains_the_omission_and_saves_the_mode_on_request)'`
  I skipped live agent launches because launch behavior is unchanged.

### Review gate

Opus High caught the exception when switching agents and suggested naming the YOLO fallback, testing the omission
wording, updating the comments and refreshing the screenshots. All are covered. Gemini 4 Neon High recommended “session
launcher” to include Clone and Restart with, examples of modes and a reference to direct launches. The tooltip now
includes shortcuts alongside launching by name. Spec review deferred to landing (#6855).
