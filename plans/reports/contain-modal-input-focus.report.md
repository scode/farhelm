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
