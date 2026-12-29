### What this was about

A mouse release could approve a request or close a terminal tab after the button had stopped taking clicks and come
back. On Linux a pause could turn a double-click into two separate clicks. In the menu for several marked sessions,
Delete could move under the pointer just as the menu was closing. These three fixes keep the original press from
triggering an unintended action.

### Things you should know

- A frame that draws a button busy or unavailable ends the press. I also made locked options in an agent's question stop
  taking clicks so a press can't survive a disconnect. Launch still takes a click to explain an incomplete draft.
- On Linux, a double-click on a tab's × should close one tab. When Farhelm took too long to handle the second press, it
  could close the next tab too. Farhelm now uses the time Wayland gives each press. Nearby presses of the same button
  less than 400 ms apart count together. At 400 ms or more they count separately, even if the app handles them back to
  back.
- When the actions change or too few marked sessions remain, the closing menu has no items to click. As with the
  single-session menu, a click can reach the page behind it.

### Open questions and possible follow-ups

I recommend stopping here. A change to a description alone can still move an item. The agreed behavior keeps the menu
open in that case, and changing that would need a separate decision. The Linux fix assumes the input source supplies
meaningful timestamps. A synthetic pointer that always sends the same time can make separate nearby presses look like a
double-click. There was no evidence of such a source in the project's tests.

### PRs

- [#7224](https://github.com/scode/farhelm/pull/7224/changes) ends interrupted presses on buttons.
- [#7227](https://github.com/scode/farhelm/pull/7227/changes) uses Wayland event times to count clicks.
- [#7229](https://github.com/scode/farhelm/pull/7229/changes) prevents clicks on shifting items in a closing
  marked-session menu.

### Checks run, reused and skipped

All runtime tests went through the test recorder on Linux. GUI checks used `cargo nextest run -p farhelm-gui --lib` with
name filters. Both vendor checks used the recorded `cargo test --locked` selections from the validation guide.

- Before the fix, the first GUI test build lacked two test imports (`ce918673-38f8-4252-b77d-6d7c03430b8b`). After
  fixing that, the tab test reproduced an unwanted second close. The approval test assumed a 24 px move where the card
  moved 6 px (`0ae986e8-01e5-4bbf-a37b-6c2a4be447d3`). Checking for actual movement and a disabled button instead
  reproduced an unintended approval (`ab7f178b-090a-44a1-b040-a435a9dbae84`).
- At `984d40a6`, eight selected GUI tests passed for approvals, tabs, locked forms and held clicks
  (`7865edeb-4ecc-4b4d-b8b5-a754296d3b4c`). All 22 vendored GPUI tests in the validation guide passed
  (`ae48e50c-05c0-42d3-8941-c436ca7334d0`). Reused those checks because the later changes leave the shared button
  handling and those callers alone.
- At `e4a3c8d7`, all 14 selected Linux platform tests passed, including the 400 ms boundary and timestamp wrap
  (`7c099d14-3c9a-4d56-8496-6e0edb39562c`). Reviewed the event wiring in source. No live compositor was needed for the
  counting tests. Farhelm builds without X11.
- All 34 GUI context menu tests passed at `8ce76b1a` (`7c0553b0-bdcb-4ce3-b875-97e33f79f46f`). After strengthening the
  two new tests, both passed at `a472b547` (`fefe7ce0-e836-4a21-a100-7f9f9bd76a1b`). Only those tests changed. Each
  checks that the same click really can delete or restart after the menu reopens.
- Checked the vendor patches against the source, formatting, instructions, changelog fragments, test delays and specs.
  The spec checker reported 366 warnings and no errors. I left unrelated formatting in the vendored input method code
  alone. Skipped screenshot comparisons because no stable frame changed and wider suites because the selected tests
  exercise the affected input paths.

GUI filters for `--no-fail-fast -E` in run order

- `test(/needs_a_fresh_press_after_the_/)` for the build and first reproduction
- `test(/a_moved_approval_needs_a_fresh_press_after_the_pause/)` for the approval retry
- `test(/needs_a_fresh_press_after_the_|a_click_held_through_a_reword|a_click_held_while_a_target_changes|the_options_say_they_are_unavailable|a_double_click_on_a_close_button|the_answers_pause_when_the_card_moves|a_dropped_connection_is_settled/)`
  after the fix
- `test(/session_list::context_menu_tests::/)`
- `test(/a_closing_marked_menu_cannot_move_/)`

Vendor checks

`python3 scripts/record-test-run.py --kind development --selection 'vendored gpui native keys, driver record, hitbox occlusion, accessibility press, interrupted press, motion preference, activation token, ellipsis and right-to-left wrapping' --concurrency 'libtest default threads' -- cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support --test native_key_metadata --test driver_record --test hitbox_occlusion --test accessibility_press --test interrupted_press --test reduce_motion --test activation_token --test mixed_font_ellipsis --test right_to_left_wrap`

`python3 scripts/record-test-run.py --kind development --selection 'vendored gpui_platform_linux clipboard, native keys, drop position and click timing' --concurrency 'libtest default threads' -- cargo test --locked -p gpui_platform_linux --lib -- attachment_clipboard native_key_metadata motion_during_uri_read wayland_click`

### Review outcome

Independent Opus reviews covered each PR. I addressed the locked options, clarified when a press ends, expanded the
Linux release note and checked the closing menu over two draws. No in-app wording changed, so the wording review did not
apply. The whole-stack spec review found two issues. I clarified that buttons which still accept a click to explain a
refusal keep their press, and linked Linux click counting to the terminal's web and file rules. I verified both fixes
locally.

### Landing

An old click can no longer approve a request, close a terminal tab or hit Delete in a menu that is just closing.

This landed first of four plans in the round. The others were protect-dictated-speech, credential-copy-cleanup and
chat-sessions-after-failures. Main had only gained import-waits-for-recipe-delete
([#7217](https://github.com/scode/farhelm/pull/7217/changes)) since the work began. Two independent reviewers checked
the whole change again and found nothing to fix. A third compared everything landing together and found no conflict. The
closest contact is with the dictation work. If you hold a press on a recording button while the button becomes
unavailable, that press is now dropped, which is what both changes want.

I changed nothing. The limits in the executor's report still stand, and I agree there is nothing to follow up on now. I
didn't test double-clicks on a live Linux desktop. The tests give the click counting code made-up press times instead.
That the real Wayland times reach it was only checked by reading the code.

**Run at landing, for all four plans together.** The unit tests of the parts these plans touch passed on Linux cloud
machines, because the test worker couldn't be reached. Another 43 aren't part of a normal run, such as benchmarks and
tests that need a real Mac, so these runs left them out. The passing tests were 7,631 for the desktop app
(`53ff14a8-d35e-4a3e-aea8-9b9e2cbdd99d`), 3,524 for the helm and protocol (`96edc649-fa79-4060-a823-bc025ad7268a`) and
3,055 for the supervisor (`f5f38249-b658-4f1b-a387-6910787e4c7d`). The desktop app's tests and the screenshot comparison
below ran before the repair described in the chat-sessions-after-failures notes was final. I didn't repeat them, because
the repair only changes the supervisor. The helm, protocol and supervisor tests ran on the final version. The full Linux
screenshot comparison matched (`51b04930-0710-4587-981c-c7e82c1d2ff3`). The tests for our changes to the GPUI library
passed too, 22 for the library itself (`a1aa4eb1-764e-4beb-8103-6f0cf7ca7ae0`) and 14 for its Linux part
(`5cb85e95-0655-45ef-875d-e7ef344ed751`). A lint of the whole project passed. I turned off three style rules that
earlier landings found main already breaks. The formatting, specification, changelog, instruction, TODO and test delay
checks passed. The Markdown check only complained about old entries in the triage archive, which were like that before.

**Skipped.** End-to-end tests with real hosts, sandboxes and containers. The unit tests cover the changed paths with
stand-ins. I ran nothing on a Mac.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-helm -p farhelm-helm-client -p farhelm-proto --lib
cargo nextest run --locked -p farhelm-supervisor --lib
python3 scripts/check-gui-goldens.py
cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support \
  --test native_key_metadata --test driver_record --test hitbox_occlusion --test accessibility_press \
  --test interrupted_press --test reduce_motion --test activation_token --test mixed_font_ellipsis \
  --test right_to_left_wrap
cargo test --locked -p gpui_platform_linux --lib -- \
  attachment_clipboard native_key_metadata motion_during_uri_read wayland_click
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
```
