# Launcher sandbox confirmation guard checks drawn bounds and full clipping only, allowing unshown Enter/Space confirm

Reviewed commit: f69dc6008c53e45914a6985bd166a3d41b6687d4

## TLDR

When focus is on "Create and launch" in the launcher's sandbox creation confirmation and the user has scrolled up to
read the billing terms, pressing Enter or Space twice quickly (or pressing End or PageDown then Enter before the next
frame displays) can immediately confirm and bill a Tensorlake sandbox while the button is still off screen. If the
button is only partly clipped so a 1 px sliver peeks into the viewport while its label is clipped off screen, Enter or
Space also confirms immediately instead of revealing it first.

## Details

Bucket: `high` (borderline `high`/`other`: can immediately confirm a billed Tensorlake sandbox creation before the
revealed or readable button is shown on screen; not `highest` because the user already opened and saw the confirmation
whose size and billing terms did not change, and no user data, credentials, processes, or security boundary are
compromised; triage may lower to `other` if the fast double-press and partial-clip windows are judged narrow).

From the trailing review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `scrollable_question` / `focus::fully_clipped` relies on drawn bounds and misses partial clipping

Reviewer record `sandbox-create-flows/l2` (finding, log line 13); location:
`crates/gui/farhelm-gui/src/launcher/view/sandbox_question.rs:198-213` and
`crates/gui/farhelm-gui/src/focus.rs:1264-1287`.

- Reviewed commit: `f69dc6008c53e45914a6985bd166a3d41b6687d4`
- Suggested bucket: `other` (borderline `high`; elevated to `high` for unattended bucket-uncertainty surfacing)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `CONTRACT/helm-connection.md`, `R-5NHH8` (general sub-second early input acceptance; however,
  `R-YT23K`, `R-G9KB0`, and `R-TS3VJ` hold named confirmation guards to shown frames, `focus::fully_clipped`'s own
  comment explicitly intends to guard against unpresented reveals, and the partial-clipping half is not a timing race)
- Caveats: Source analysis against GPUI's redraw-before-key contract (`R-TS3VJ`, `prompt.rs:1036`,
  `test_support.rs:785`); not executed in a live GPUI test. Confirmed that centered `hosts/setup.rs` `confirm_creation`
  does not share this gap because `DialogFrame` pins footer answers outside `body_scroll`.

In `launcher/view/sandbox_question.rs:198-213`, `scrollable_question` installs a `capture_key_down` listener that checks
`focus::fully_clipped(&focused, window, cx)` on unmodified non-held Enter or Space, stopping propagation and calling
`focus::reveal_control(&focused, window, cx)` (`focus.rs:1467-1515`, which calls `region.set_offset(offset)` and
`window.refresh()`).

`focus::fully_clipped` (`focus.rs:1264-1287`) reads `entry.bounds` from `state.read(cx).controls`, with the comment
`"Use the drawn bounds here. A requested scroll offset can already refer to a reveal the user hasn't seen yet."` Two
gaps remain:

1. **Shown-vs-drawn race**: Per `R-TS3VJ` (`prompt/CONTRACT.md:173-180`) and `prompt.rs:1036-1048`, GPUI redraws a dirty
   window (running layout and `prepaint`) before dispatching a key event while only presenting that frame at the next
   display refresh (`on_next_frame` / `prompt::when_shown`). During that dirty redraw before a second Enter/Space (or
   End/PageDown followed immediately by Enter), `focus::record()` (`focus.rs:1182-1237`) overwrites `entry.bounds` with
   the newly scrolled-in-view, unpresented bounds. `focus::fully_clipped` then returns `false`, letting Enter/Space
   reach `prompt-confirm`'s button and `Prompt::answer(Which::Confirm, ...)`, which submits immediately because
   `Prompt.wording == Prompt.drawn_wording`. Existing `check_hidden_creation_answer` (`sandbox_view_tests.rs:488`) did
   not catch this because `test_support::keys` advances a shown frame between keystrokes.
2. **Partial clipping**: `focus::fully_clipped` checks `visible.intersect(&region.handle.bounds()).is_empty()`. If
   PageUp or wheel scrolling leaves even 1 px of `Create and launch` overlapping the notices viewport with its label
   clipped off screen, `fully_clipped` returns `false` and Enter/Space confirms immediately instead of revealing the
   button first.

How to verify: Scroll the launcher's inline sandbox creation confirmation so `Create and launch` is out of view while
focused, dispatch two Enter events without an intervening presented frame (only dirty redraw between them), and observe
the second Enter confirming; separately scroll so 1 px of the button overlaps the viewport and press Enter.

Fix: Track shown-frame clip state via `crate::prompt::when_shown` (matching `focus::highlight` / `menu_highlight_shown`
at `focus.rs:1844-1870`), and require the focused confirmation button to be wholly visible (not merely non-empty
intersection) in its scroll viewports before Enter or Space can activate it.

### Provenance

Trailing code review of `2698b7e7f6220b0c295c14e140a5323af50df4fc..47a0a6f85288a3a81cad91b8d58f3862e950823b` (run
`e17639ab-9b39-43bb-a9a3-e96b710e26aa`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `sandbox-create-flows/l2` (finding), group `sandbox-create-flows`, findings log line 13
