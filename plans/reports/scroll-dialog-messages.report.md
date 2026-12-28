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

### Landing

You can now reach and scroll a long message in a dialog from the keyboard.

This landed together with eight other plans. Two of them also change dialogs: one keeps the window's title bar working
(#7076) and the other keeps a screen reader from moving focus behind a dialog (#7077). The new stops are inside the
dialog, so a screen reader can still reach them. Main had also gained the previous landing round's eight changes to
Settings, Hosts, the Stop dialogs and the rule documents (#7066, #7067, #7070 to #7075), a refresh of the docs site
(#7050), the container note and permission help changes in the session launcher (#7064, #7068) and the changelog for
v0.48.0 (text only). Of those, #7066 can put a longer explanation in the Stop and Suspend dialogs, and #7070 changes
when Hosts shows a failure. Neither depends on how messages scroll. Only the TODO list conflicted in the rebase, and the
code landed as delivered.

I corrected two pieces of text in the PR. A guide for people building dialogs still said this scrolling had to be turned
on for each dialog, and a comment quoted a rule's old wording.

Two independent reviewers covered it in full and found only that outdated text. A follow-up review of the round's
corrections, by three new reviewers, found nothing wrong with this one. An independent reviewer also compared all nine
plans with each other and with what main had gained, and found no conflict in behavior.

The executor's note about the session list guide still stands. It needs a docs refresh, which code plans leave alone.

This landing adds no follow-ups about the change itself. The only other things I left are three older style warnings,
described with the checks below.

On the test worker (arm64 Linux) I ran the desktop interface's unit tests with all nine plans in place. All 7,244 that
ran passed (`5db45547-ebeb-4e48-9a3c-f7eff6bcf138`). After making the corrections for this round I ran them again, and
all 7,249 passed (`34c15678-2234-4b92-bd01-a6b1fe4b2564`). I also ran them after two earlier versions of the
corrections, and those runs passed too (`802103c3-6b65-493e-97c9-70d5b6142333`, `9c40d011-6812-4297-b488-107850144a20`).
The final run skipped 19 tests that are marked to be run separately, mostly benchmarks.

I also ran the three new tests for the title band (#7076), Stop while disconnected (#7080) and a refused `/clear`
(#7083) with those corrections taken out. All three failed as expected (`fe474869-f870-4821-b216-f450035ef97a`). I did
the same for the later corrections to #7080 and #7083, taking them out one part at a time. Each time the tests for the
missing part failed (`b1cace8a-191e-4907-8190-52109f864d61`, `0a58e2ca-9007-49a1-b6a7-fd3ab4c58713`,
`85a594d7-331f-43a0-9335-72d7b938a959`).

I compared every reference screenshot of the desktop interface with its accepted picture on a rented Linux machine
(x86_64). They all matched (`cde4dd9d-4639-46e2-8a7e-3aa62f7be7ee`). That was before the corrections. Those change how
presses and connection events are handled, plus tests and text, but not how anything is drawn, so the comparison still
counts.

The Rust linter passed for the desktop interface before and after the corrections, including on the final code. I
allowed three style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a
roundabout error check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them
because they are unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the helm, supervisor and protocol tests because no plan changes their code. I skipped the end-to-end and
installer tests because the unit tests drive the changed dialogs, launcher and chat with a stand-in for the helm, and no
plan touches the installer. I didn't rerun the tests of the GPUI copy we maintain (#7077). The executor's run
(`a2f9c1cf-fd43-43fa-8b28-b39e5c473dbf`) still counts because the rebase didn't change those files. I ran nothing on a
Mac because this round's test machines run Linux.

The spec check reported no errors and 370 warnings, one fewer than main before this round. The formatting, whitespace,
changelog, instruction, TODO and test delay checks passed for the changed files. The whitespace check flags only a
generated patch file for GPUI, where the spaces are part of the format. While I was checking, main gained the v0.48.0
changelog. I moved the plans onto it, gave three of them their own changelog entries (#7069, #7077, #7082), and reran
the spec, changelog and whitespace checks. Nothing outside the changelog files changed, so the earlier test and linter
results still count. Main now matches that final tree, apart from status changes in the plan queue.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(a_veiled_title_band_press_closes_a_menu_over_the_dialog)
  or test(offline_stop_follows_work_that_changed_out_of_view)
  or test(a_clear_refusal_survives_the_step_between_two_turns)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(offline_escape_counts_a_change_that_waited_out_of_view)
  or test(a_clear_refusal_survives_the_step_between_two_turns)
  or test(a_clear_refusal_ends_with_a_message_that_never_went)'
python3 scripts/check-gui-goldens.py --jobs 16
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check -p farhelm-gui
git diff --check <base> <tip>
```
