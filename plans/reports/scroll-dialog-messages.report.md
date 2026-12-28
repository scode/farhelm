### What this was about

A long refusal could leave the explanation or the remedy below the bottom of the dialog with no way to read it from the
keyboard. This affected recipe, credential and custom agent saves in Settings, recipe creation in Add host and refused
deletions in Checkout Trash.

Tab now reaches a message with no controls of its own. A screen reader announces it as “Dialog messages” unless the
dialog supplies a more specific name. Page Up, Page Down, Home and End scroll the message. If it contains a button, you
can scroll from the button. A field keeps its own editing keys.

### Things you should know

A new message leaves focus where it was. Clicking the message itself can now take focus from an editor because the
message accepts keyboard input. Clicking empty space in Settings or Add host still leaves the field focused.

In Add host, Cancel and Save stay visible while you scroll the recipe error. Otherwise Home could hide Save while Enter
would still activate it. On a Mac with Keyboard navigation off, plain Tab reaches the message. Use Option-Tab to reach
ordinary buttons.

### Open questions and possible follow-ups

No decision needed. The session list guide says deleting a single checkout from Trash takes effect immediately. Farhelm
asks for confirmation. The guide needs a correction at the next docs refresh because regular code plans leave those
pages to that process. This change leaves the confirmation in place.

### PRs

- [#7079 Let the keyboard scroll long dialog messages](https://github.com/scode/farhelm/pull/7079/changes)

### Checks run, reused and skipped

- All 960 selected tests passed at 2726a33b (run 4b549925-7f11-426d-8e9b-fe38a4f227ed). The filter excluded 6,224 tests.
  No selected test reported a runtime skip. Ran
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Dialog keyboard scrolling and editor, prompt, Trash regressions' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(components::tests::dialog::) | test(settings::) | test(hosts::add::) | test(trash::) | test(prompt_tests::) | test(notices) | test(yolo_tests::)'`.
- The first run (ed86c5e7-3f63-4619-9a56-dfb11f3c3df9) failed three new Settings checks. They required a wrapped text
  block to fit at once. The corrected checks verify that the last line starts below the viewport and End brings it into
  view. All three passed with the same command filtered to `test(save_refusal_scrolls_before_retry)`
  (a7b920ab-4fdc-4ff4-845e-2d921bce2d1e) before the full selection passed.
- The full screenshot comparison passed at 2726a33b with no differences (`scripts/check-gui-goldens.py --jobs 16`
  through the recorder, run 90cb2b99-9c64-4c1f-ac9b-3c659711903a).
- Formatting, diff, instructions, TODO and changelog checks passed. All 335 test delays had a rationale. The spec
  checker reported zero errors and 371 warnings. The three involving touched files concern existing Trash history
  wording and unrelated TODO routing.
- Reused the runtime and screenshot checks for eca9647e. Only a launcher comment changed after those runs. Repeated
  formatting, diff and spec checks on the correction. The Linux test harness exercised both Linux and default Mac
  keyboard navigation with real text metrics. No native Mac run because the change uses the shared dialog controls and
  the tests set both navigation modes directly.

### Review gate

Opus reviewed the change at high effort. I corrected the comments and linked the new tests to their rules. An
independent review confirmed the existing click behavior for a scrollable control also applies to messages. Spec
compliance was reviewed, then corrected locally. The launcher comment now points to the rule for an answer scrolled out
of view. The first press reveals it without confirming. The user-facing wording review found no issues.
