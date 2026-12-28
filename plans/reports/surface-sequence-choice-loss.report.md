## What this was about

A sequence could choose Codex with Guarded in one template, switch to OpenCode in the next and launch with YOLO before
you saw the change. A switch could also silently clear the model or effort you had picked.

## Things you should know

When the final automatic permission is less restrictive than an earlier one, New compares it with the most recent safer
mode and waits for a fresh Launch. In this example the warning shows Guarded → YOLO. Dismiss leaves OpenCode on YOLO.
Launch requests YOLO and the host can still ask for confirmation. Undo restores the starting draft. If you moved on,
Open launcher brings back the form and starts the eight seconds to undo.

An explicit mode on or after the last agent switch still wins unless a later template resets it to the default. A
sequence ending on Command keeps its own YOLO answer. Other lost choices appear in New or in one window notice if the
sequence starts out of sight.

## Open questions and possible follow-ups

None.

## PRs

- [#7113](https://github.com/scode/farhelm/pull/7113/changes) shows permission increases and dropped choices in template
  sequences.

## Checks

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Template sequence disclosure' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(templates::|launcher::|main_view_tests::)/)'`.
Four tests expected the wrong loss explanation in `27222502-2a7a-459c-8fc8-aa066a9abe29`. I corrected the wording and
expectations and added coverage. All 1,588 selected tests passed on the rerun at `79284738` in
`b2e97a9d-f888-4c3e-8981-016b6feb94e8`.

I also ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Template sequence disclosure' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(templates::.*sequence|main_view_tests::|launcher::escalation_tests::)/)'`.
All 78 selected tests passed at `79284738` in `7e152c11-d846-4d1a-8d8b-28df8d398bac`. All 78 passed again on the final
wording at `9633d9b1` in `95a82dbc-b7ba-468f-af24-2483407b5b35`. They include pressing Enter before the warning appears,
opening a parked form, Undo, a pending checkout preview and a refused launch.

I reused these results for the routing and comment changes because neither changes the GUI. I skipped unrelated suites
and live launches because the simulated helm records every create and the window tests inspect the visible and announced
text.

Rust and Markdown formatting, whitespace, TODO, agent instructions and changelog checks passed. The test delay check
timed out once and passed on retry. The spec checker reported 370 warnings and no errors.

## Review gate

Opus found that a second Enter could arrive before the warning reached the screen. I added a presentation check and
corrected how the notice explains dropped choices. Both spec reviewers found that reviews could miss the warning and
Undo rules. I updated the launcher review instructions and corrected a comment about warning timing. The follow-up spec
review passed at `98d33f01`. Gemini 4 Neon reviewed the wording. I clarified which permission was lost and when a notice
refers to unused agent settings. I verified these wording changes locally.
