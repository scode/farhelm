### What this was about

Opening a dialog could leave the window stuck over information you needed to fill it in. On Linux the window buttons
Farhelm draws stopped responding. Pressing the title bar could also close the quick switcher or Keyboard shortcuts.

### Things you should know

You can now move the window without closing a dialog or taking focus from it. The Linux title bar also accepts
double-clicks and its Minimize, Maximize or Restore, and Close buttons. Close still follows the normal close path for
that window. On Mac, you can drag or double-click the empty background of the title band. Tabs, text, buttons and the
sidebar resize edge behind the dialog stay inactive.

A title-bar gesture leaves the switcher and Keyboard shortcuts open. A later click on the backdrop still dismisses them.
Approval cards above a dialog keep taking answers.

### Open questions and possible follow-ups

None.

### PRs

- [#7076](https://github.com/scode/farhelm/pull/7076/changes) Keep window controls usable during dialogs.

### Checks run, reused and skipped

- All 301 selected tests passed on Linux x86-64 at `ebf85149f961` in recorded run
  `19bb8afe-e0ac-49e8-99ec-4dba2c412aa8`, with four slots and no retries. Used
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(approvals::region_tests::) | test(templates::armed_tests::) | test(desktop::) | test(layers_tests::) | test(shortcuts::tests::) | test(session_list::quick_switcher::tests::)'`
  to check window gestures, dismissal, approval cards, focus and shortcut sequences. The test checkout matched the final
  PR tree exactly. Reused the agent instruction check from `c3afaaa59066` because no file paths or instructions changed
  after it ran.
- Formatting, whitespace, changelog, spec structure, agent instructions and test-delay checks passed. Skipped the full
  suite and screenshots because the risk was pointer dispatch and dialog placement, both exercised through simulated
  windows. The Linux worker exercised Mac gesture decisions on simulated rows. It could not run the Mac-only real-row
  tests or verify native window movement on Mac.

### Review gate

Opus high found that a Mac title-bar press could bypass input tracking, leaving a delayed response free to move focus.
Window gestures now run after the app counts the press. Review also led to excluding covered dialogs and cards from drag
targets, using the same bar height for placement and the backdrop in tests, and adding coverage for activation,
approvals and dismissal. No in-app wording changed, so the wording review did not apply.

The full spec review caught a right-click or middle-click on the Mac title band dismissing a popup. A second reviewer
verified the corrections through `18773bfd5da6` in a clean delta review. Only the primary button can drag or zoom.

### Landing

You can now move, zoom, minimize or close the window while a dialog is open.

This landed together with eight other plans. One of them keeps a screen reader from moving focus behind a dialog
(#7077), and another lets the keyboard scroll dialog messages (#7079). A reviewer read them together. Pressing the title
bar moves no focus, so neither gets in the way of the other. Main had also gained the previous landing round's eight
changes to Settings, Hosts, the Stop dialogs and the rule documents (#7066, #7067, #7070 to #7075), a refresh of the
docs site (#7050), the container note and permission help changes in the session launcher (#7064, #7068) and the
changelog for v0.48.0 (text only). None of it interacts with this. The TODO list and the history of rule decisions
conflicted in the rebase, and I kept both sides.

I corrected one bug in the PR. On a Mac, if a menu or question was open over a dialog and you dragged or double-clicked
the empty title band, the window moved but the menu stayed open. Now the press closes it, as a press anywhere else
outside it does, and the dialog stays open. A new test failed without the correction and passes with it. It runs the Mac
behavior in a simulated window on Linux. Nobody has tried it on a real Mac.

I also fixed a test that would have pressed the wrong spot when run on a Mac, and a document that still said the title
bar does nothing while a dialog is open.

This plan got one independent reviewer, plus a separate full review by two others as a spot check on that approach. The
single reviewer found nothing. Both of the others found the Mac bug. Because of that miss, I'll use full reviews from
now on for changes to how the window handles presses around a dialog. A follow-up review by three new reviewers found
the correction sound. They asked only for a rule reference to come out of its code comment, and it did. An independent
reviewer also compared all nine plans with each other and with what main had gained, and found no conflict in behavior.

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
