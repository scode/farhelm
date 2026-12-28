### What this was about

After Replace asked for permission to start a YOLO session, Cancel could have keyboard focus below the bottom of the
list. Opening a host from the attention list could also leave its connection failure offscreen. Both jumps now finish
without another keypress or click.

### Things you should know

The maintainer asked for fixes only where an idle window reproduced the problem. In a list of 60 sessions, Cancel was
about 250 pixels below the viewport. With Mac click behavior, Details left the host button more than 700 pixels below
it. The Linux test click moved focus to a button that disappeared, which supplied the extra draw and hid the bug. Both
views now request a draw after layout. A question or diagnostic taller than the window can still require scrolling.

In Keyboard shortcuts, the entry for M now explains how to reach the next session. M marks or unmarks the session whose
name has focus. Press Tab until you reach the next name. On Mac, Option+Tab works even when Keyboard navigation is off.
Switch back to Sessions first if Hosts is open. No keys or permission checks changed.

### Open questions and possible follow-ups

I recommend stopping here for these two jumps. Both reproduced failures have regression tests. I recorded the findings
in [User experience tweaks](../../efforts/user-experience-tweaks.md) and left the broader effort open as requested. No
new decision is needed for this follow-up.

### PRs

- [#7179 Scroll to Replace answers and host errors in idle windows](https://github.com/scode/farhelm/pull/7179/changes)

### Checks run, reused and skipped

- All 167 selected tests passed on Linux at 8eec8bc4 (95a04b76-0aee-46e8-adea-ff0616c212d8).
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Idle Replace and host jumps, session shortcuts' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(session_list::lifecycle_tests::) | test(hosts::tests::) | test(session_list::attention::tests::) | test(shortcuts::tests::)'`.
  This covered both shortcut tables, both host attention routes under both click behaviors, small windows, focus and
  permission answers. No runtime skips. The filter excluded 7,412 unrelated tests. The Linux worker simulated Mac clicks
  and tested the Mac text. No native Mac window or unrelated workspace suites ran for this shared GUI change.
- Earlier runs of that command exposed the idle Replace failure (166/167, a705aac1-42d4-47db-a547-f88844df3c88), then
  two small-window setup assumptions after the fix (165/167, f7ab50b7-6bef-4e3d-aae5-0a48b5e86c5e). The tests now
  navigate back from Cancel and only measure the first row when it must stay visible.
- Narrow runs used the same command with the filters below. The isolated Replace failure
  (8da8912c-9f69-4c10-b9b2-d6c905151e8f) passed after the fix (44e4d5e9-cb96-484a-8abb-1fb75d129ec9). Both small-window
  failures reproduced together (a0ac8d4c-c713-4a16-8fb3-5b24971f7f95). Those three checks then passed with the new Mac
  host case failing (22515e4f-4cd0-4b78-a198-621d906a0f8a). The host-only launch was interrupted before recording a run.
  The retry confirmed the offscreen position (476e9620-100c-4bf1-a36b-a5d3b4e80ec0) and the fix passed
  (78b5bf14-44ad-48ed-b8f1-26da63c8b7d2). All six retained failures were readable.
  - `-E 'test(=session_list::lifecycle_tests::a_yolo_question_below_its_rows_last_line_is_scrolled_into_view_too)'`
  - `-E 'test(=session_list::lifecycle_tests::a_yolo_question_too_tall_for_the_list_shows_its_answers_when_it_returns) | test(=session_list::lifecycle_tests::tab_shows_every_control_of_a_row_whose_question_is_too_tall)'`
  - `-E 'test(=session_list::lifecycle_tests::a_yolo_question_too_tall_for_the_list_shows_its_answers_when_it_returns) | test(=session_list::lifecycle_tests::tab_shows_every_control_of_a_row_whose_question_is_too_tall) | test(=session_list::lifecycle_tests::a_yolo_question_below_its_rows_last_line_is_scrolled_into_view_too) | test(=hosts::tests::attention_reveals_and_copies_only_the_chosen_hosts_connection_failure)'`
  - `-E 'test(=hosts::tests::attention_reveals_and_copies_only_the_chosen_hosts_connection_failure)'`
- Rendered 828 pictures at 296fd1b3 (ca7c1e37-3c30-465b-952a-90a087e5a632) at 8eec8bc4
  (ca4f950d-4e84-4215-8f38-0b4f86bb4e7c) and after wording review at 9d0849da (e79248ee-bb0a-41ab-bf6e-6cdde3a8dc71).
  `env FARHELM_GOLDENS_DIR=<refs> python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16 --update`.
  One additional launch stopped before recording a run. Inspected and published the two changed Keyboard shortcuts
  pictures. The scroll and focus results at 8eec8bc4 still apply because subsequent changes only affected comments,
  shortcut wording, test expectations and the screenshot manifest. All 10 shortcut tests passed again at 9d0849da with
  `-E 'test(shortcuts::tests::)'` (ee90ce63-bb18-4fe7-8651-710aac021578).
- Formatting, diff, test delays, instruction, changelog, TODO and spec checks passed. The spec check reported 366
  warnings, including two pre-existing warnings associated with touched paths.

### Review gate

Opus found the Mac click case and recommended using real fonts for the Replace check. The second review cleared both
fixes and found a test selector that could miss a visible row. I corrected it before the passing suite. Both reviews
accepted the visual changes. The whole-stack spec review cleared both behaviors. I corrected two comments locally and
verified their references. The wording review led to naming the focused session by what users see and leading with
Option+Tab on Mac.
