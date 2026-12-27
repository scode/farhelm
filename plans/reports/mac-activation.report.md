## What this was about

On a Mac, clicking to bring Farhelm forward could stop a session without a question, replace the clipboard with a
directory or command, open a link, or send the click to a terminal program. The maintainer chose to use that click only
to activate the window.

Farhelm ignores the press, motion and release, including the rest of a double- or triple-click. A fresh click works
normally. Dragging an inactive window by the empty title bar still moves it. Linux keeps its existing behavior.

## Things you should know

Nobody has tried this change on a Mac yet. The shared test Mac remained unreachable. The decision on this plan allows
delivery after checking from Linux. The Mac window now marks the press before translating Control-click into a right
click. Otherwise the terminal could receive that press and the next ordinary click could go missing.

On a Mac, bring Farhelm forward by clicking over Stop, a copy button, a printed link and a terminal program that uses
the mouse. Repeat with Control held down. After each attempt, check that the first ordinary click works. Use a
disposable session for Stop. Also drag the window by its title bar while it is in the background.

## Open questions and possible follow-ups

No decision remains. Native testing is still useful because simulated events cannot establish which presses macOS marks
or how it handles the release after a drag.

## PRs

- [#6956](https://github.com/scode/farhelm/pull/6956/changes) Use the first Mac click only to raise the window.

## Checks run, reused and skipped

- On Linux, `cargo check --target aarch64-apple-darwin` passed for the vendored Mac window code in a scratch crate using
  `gpui_platform` with `font-kit` and `runtime_shaders`. The first attempt needed the documented placeholder for the
  Mac-generated Metal shader. This checks Rust types only, without linking or running the app.
- The spec check found no errors and 384 warnings. The instruction, changelog, patch application and whitespace checks
  passed. Checked formatting with dprint on changed Markdown and the new archive entry separately. The archive as a
  whole still has earlier formatting differences. Its older entries are frozen.
- Reused 362 passing Linux GUI tests at `204a171a`, run `7eb36cc1-7f25-4a26-9331-60c3d0fbe2fc`, including Stop, copy,
  text selection, terminal reporting, chat links and file drops after dragging the title bar.
  `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'activation_click|desktop::tests::|focus_tests::|session_pane::header_tests::|session_pane::details_tests::|terminal::attached::tests::.*(mouse|click|link|drag)|direct_agent::.*link|components::tests::.*button|a_printed_web_address_opens_on_click|text_selection' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/activation_click|desktop::tests::|focus_tests::|session_pane::header_tests::|session_pane::details_tests::|terminal::attached::tests::.*(mouse|click|link|drag)|direct_agent::.*link|components::tests::.*button|a_printed_web_address_opens_on_click|text_selection/)'`
- Reused 20 passing Linux GPUI tests at the same revision, run `64d7791c-7be1-4499-a481-3a1e66c56dc5`.
  `python3 scripts/record-test-run.py --kind development --selection 'vendored gpui native keys, driver record, hitbox occlusion, accessibility press, motion preference, activation token, ellipsis and right-to-left wrapping' --concurrency 'libtest default threads' -- cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support --test native_key_metadata --test driver_record --test hitbox_occlusion --test accessibility_press --test reduce_motion --test activation_token --test mixed_font_ellipsis --test right_to_left_wrap`
- Reused GUI Clippy with warnings denied and the test-delay check from `1dd0f967`, after replacing a redundant test
  closure with the same function. That was the only Rust edit after the tests. The rebase preserved the patch. Dictation
  checks the modifier keys when the window activates, the updater changes startup configuration and text fields handle
  paste differently. None changes mouse dispatch. Host, supervisor and release work was unrelated. Skipped the workspace
  suite because the change concerns desktop pointer input.

## Review gate

Opus found that a native drag could swallow the next file drop, Control-click could pass through, and existing text
selection could clear. Fixed all three, clarified repeat clicks and added regression tests. Spec review deferred to
landing (#6855). Skipped the wording review because no in-app text changed.
