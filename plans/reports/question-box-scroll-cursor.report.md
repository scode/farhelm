# Keep the typing line in view

### What this was about

A long answer to an agent's question could wrap without gaining a newline. The line you were typing could disappear
below the form, especially when a copy spelling out hidden characters wrapped above the answer. Scrolling to the top of
a tall answer could still leave the cursor out of sight.

### Things you should know

As requested, editing scrolls the surrounding panel just far enough to show the typing line. The same behavior applies
in New session, Templates, Settings and Feedback. For a single-line field the whole field comes into view. Once a
growing box reaches its height limit it can still scroll internally. The main conversation prompt stays as it was.

You can scroll away to read earlier lines. Clicking, moving the cursor with the arrows, idle redraws and background
refreshes leave the panel alone until the next edit. An input method can add or remove the escaped copy even before you
commit text. Cancelling that composition now keeps the typing line visible too.

### Open questions and possible follow-ups

None.

### PRs

- [#6765](https://github.com/scode/farhelm/pull/6765/changes) keeps the typing line in view across scrolling forms.

### Checks run, reused and skipped

- Ran recorded `cargo nextest run --locked -p farhelm-gui --lib` selections on Linux with four slots and no retries. The
  first focus, components and questions run (533a4a75-88ca-47d4-9b39-4ff02a22227e) passed 321 of 323. Both new dialog
  tests tried to locate the field by an element ID unavailable to the test. After switching to the field's registered
  position, both and the composition cancellation test passed (ffc375b7-6c32-4074-abab-6696233e105b). All 324 selected
  tests passed twice (22085d64-fc7b-4f1b-8f36-06284e7cb529 and 5b3d53c2-f21b-40cb-99ed-82c7836fa437).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed after removing two unnecessary test
  allocations. Reused this and the last test run from ee7a2940 because only rustfmt's layout of one test expression
  changed afterwards.
- The full recorded `scripts/check-gui-goldens.py` comparison passed (71999794-13d9-43ae-957d-481ef091ff8b), checking
  for unintended visual changes across the shared controls.
- Cargo fmt, dprint, diff whitespace, the changelog format check, test delay check and spec structure check passed.
  These cover the changed Rust, Markdown, fragment and contract references. No new spec warnings.
- Skipped the full workspace and desktop end-to-end suites. The change is local to scrolling and the real-text GUI tests
  exercise the layout, focus and input events directly.

### Review gate

Opus High identified the cancellation case. The fix includes tests for cancellation and a paste whose hidden characters
the dialog spells out. The component documentation and changelog now explain the wider scope. The combined PR and
whole-plan spec review found no behavior violations. I corrected and verified the summaries locally to spell out which
edits count and which frame supplies the coordinates. No in-app wording changed, so the user-facing text review did not
apply.
