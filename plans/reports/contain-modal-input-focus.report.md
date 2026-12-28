### What this was about

A screen reader could put keyboard focus in a field behind a dialog, question or menu. Even if focus snapped back on the
next frame, text from an input method could already have gone to the wrong field. On Linux, pressing the button that
opened a menu could also move focus behind it before release.

### Things you should know

Farhelm now checks the destination before focus moves. Testing caught an editor that handled the request itself, so the
check covers both the editor and the default handler. Approval controls remain reachable where allowed, and pressing the
opener still toggles the menu.

A refused request can leave Delete focused. Before the next frame settles, the first intercepted key cannot accidentally
activate that button, even if a screen reader asks for the same button again. Moving focus really does end this
protection. If you move from Cancel to Delete and back, Enter and Escape work immediately.

### Open questions and possible follow-ups

No decision needed. The tests send real accessibility actions inside the GUI test window. Native screen reader and input
method integration on a desktop remains unverified because the automated checks run on a headless Linux worker.

### PRs

- [Keep input-method text inside the active dialog or menu (#7077)](https://github.com/scode/farhelm/pull/7077/changes)

### Checks run, reused and skipped

- On the final tree `4dd932f64c`, 455 selected GUI tests passed, including commits before redraw, Linux press and
  release, independent approvals, focus return and immediate key dispatch. Run `f3571136-608e-4c29-9d53-6cfefbca029a`
  used the identical tree at `8bc38f7dca` with
  `python3 scripts/record-test-run.py --kind development --runner nextest --selection focus6 --concurrency 4 -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/focus_tests::|layers_tests::|session_list::menu_tests::|session_pane::header_tests::|actions_tests::|prompt_tests::|accessibility|host_text::/)'`.
- Two new tests failed in `9ac6159d-a663-4561-9526-5658660a272c`. Moving the check ahead of the editor's handler fixed
  both in `1a3e9217-b2b8-4e85-b3c9-4e703eef21d2`. Expanded runs passed after each guard change
  (`b5c272fb-140b-4f66-9bde-2189d805ad8a`, `5c14417a-9982-449e-9ee5-f7f4c3b4dc96`,
  `2ae1698a-15aa-48b9-bfea-506a214b0546`). The final runs supersede earlier runtime evidence.
- The 20 standalone GPUI tests passed for the vendored library (`a2f9c1cf-fd43-43fa-8b28-b39e5c473dbf`,
  `python3 scripts/record-test-run.py --kind development --selection 'vendored gpui native keys, driver record, hitbox occlusion, accessibility press, motion preference, activation token, ellipsis and right-to-left wrapping' --concurrency 'libtest default threads' -- cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support --test native_key_metadata --test driver_record --test hitbox_occlusion --test accessibility_press --test reduce_motion --test activation_token --test mixed_font_ellipsis --test right_to_left_wrap`).
  Replaying the patch produced identical sources. Reverse application, Rust and Markdown formatting, whitespace outside
  generated patch context, agent instructions, changelog and test delay checks passed. Spec checks reported 370 warnings
  and zero errors.
- GUI Clippy with `--no-deps` completed on the earlier guard revision `61060731cc`. Strict runs stopped on an oversized
  protocol enum and a cloned reference in an agent action test. Both lines are unchanged and unrelated to focus, so I
  left them alone. No final strict pass claimed.
- I skipped Mac builds, screenshot comparisons and unrelated terminal suites because the change touches shared focus
  dispatch and Linux press handling, with no changes to native Mac code, rendered scenes or terminal handling.

### Review outcome

Resolved the Opus review findings. The full spec review caught the repeated request for Delete. A follow-up review
caught the round trip back to Cancel. The final delta review passed through `4dd932f64c`. I skipped the wording review
because no in-app text changed.

### Landing

A screen reader can no longer move keyboard focus behind an open dialog, menu or question, even for an instant.

This landed together with eight other plans. Two of them also change dialogs: one keeps the window's title bar working
(#7076) and the other lets the keyboard scroll dialog messages (#7079). A screen reader can still reach those messages,
and pressing the title bar moves no focus. Main had also gained the previous landing round's eight changes to Settings,
Hosts, the Stop dialogs and the rule documents (#7066, #7067, #7070 to #7075), a refresh of the docs site (#7050), the
container note and permission help changes in the session launcher (#7064, #7068) and the changelog for v0.48.0 (text
only). None of it changes how this works. Only the TODO list conflicted in the rebase, and the code landed as delivered.

I made two small text corrections in the PR. An earlier fix's changelog entry about screen reader focus warned about the
input method gap this work closes. I first folded this work's entry into that one. Then the earlier entry went into the
v0.48.0 changelog, so this work has its own entry again. I also corrected the description of a password test, which
still said it covered a real screen reader request. The test forces focus to move, to check that focus comes back.

Two independent reviewers covered it in full. One was clean and the other found those two text problems. A follow-up
review of the round's corrections, by three new reviewers, found nothing wrong with this one. An independent reviewer
also compared all nine plans with each other and with what main had gained, and found no conflict in behavior.

The executor's note that nobody has tried this with a real screen reader and input method still stands.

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
